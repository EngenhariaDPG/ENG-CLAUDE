//! Raio-X do cliente: um relatório curto para o vendedor entender a empresa antes de
//! falar com ela — quem é, que porte tem, o que aparece na internet, que sinais indicam
//! necessidade dos serviços do escritório, o que pode atrapalhar e como abordar.
//!
//! Desde a 2.23 (ADR 0026) é o dossiê da empresa, feito de **evidências** (fatos curtos com fonte,
//! link e data) vindas da Receita, do site, da busca e das fontes públicas de [`crate::dossie`].
//!
//! Duas camadas:
//! - **regras** (sempre): evidências por tema, necessidades (tema com evidência), serviços do
//!   catálogo que atendem cada necessidade (`servico_catalogo.temas`), atenção e perguntas;
//! - **IA** (opcional): lê só a lista numerada de evidências e devolve resumo, necessidades citando
//!   as evidências, perguntas e abordagem. A conferência descarta tema fora do vocabulário,
//!   necessidade sem evidência e citação que não existe; a IA não escolhe serviço.

#![allow(clippy::type_complexity)]

mod com_ia;
mod entrada;
mod modelo;
pub mod obrigacoes;
pub mod repositorio;
mod sinais;

use crate::campanha::{Lead, LeadConvertido};
use chrono::{NaiveDate, NaiveDateTime};
use com_ia::chamar_ia;
pub use com_ia::{
    catalogo, conferir_ia, evidencias_do_prompt, hipoteses_do_cnae, juntar, limpar_citacoes,
    prompt, MAX_EVIDENCIAS_IA,
};
use eng_base::cnpj::capitalizar;
pub use eng_crm::catalogo::temas::tema_do_texto;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::Reacao;
use eng_plataforma::texto::normalizar;
use eng_plataforma::Tx;
use eng_sistema::config::Config;
use eng_sistema::db::{self, Db};
use eng_sistema::ia::{Esquema, Ia};
pub use entrada::{entrada_cnpj, entrada_empresa, entrada_lead};
use repositorio::{ApoioRaioX, RaiosX};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub use sinais::{atende, necessidades, regras, servicos_dos_temas};
use ts_rs::TS;

pub use eng_crm::catalogo::temas::{tema, temas, Tema, TemaDisponivel, TEMAS};
pub use modelo::*;

// ===================================================================== gravação

async fn gravar(
    db: &Db,
    coluna: &str,
    id: i64,
    rx: &RaioX,
    fontes: Option<&[FonteTexto]>,
) -> Resultado<()> {
    let origem = if rx.ia.is_some() { "ia" } else { "regras" };
    RaiosX::gravar(db, coluna, id, origem, rx, fontes).await
}

/// Só a análise da IA do lead (a fila usa para a nota antes de montar o Raio-X).
pub async fn analisar_lead(db: &Db, cfg: &Config, ia: &Ia, lead_id: i64) -> Resultado<ParteIa> {
    let lead = crate::campanha::lead_buscar(db, lead_id).await?;
    let e = entrada_lead(db, &lead).await?;
    let cat = catalogo(db).await?;
    let hip = hipoteses_do_cnae(db, lead.cnae).await?;
    let base = regras(&e, &cat, &hip);
    let oferta = e.servico_campanha.as_ref().map(|x| x.1.clone());
    chamar_ia(cfg, ia, &e, &base, &cat, oferta.as_deref()).await
}

/// Monta e grava o Raio-X do lead. `ia_pronta`: parte da IA já feita (a fila manda a da análise);
/// `chamar`: fazer a chamada à IA aqui (quando não veio pronta).
pub async fn gerar_lead(
    db: &Db,
    cfg: &Config,
    ia: &Ia,
    lead_id: i64,
    ia_pronta: Option<ParteIa>,
    chamar: bool,
) -> Resultado<RaioX> {
    let lead = crate::campanha::lead_buscar(db, lead_id).await?;
    let e = entrada_lead(db, &lead).await?;
    let cat = catalogo(db).await?;
    let hip = hipoteses_do_cnae(db, lead.cnae).await?;
    let base = regras(&e, &cat, &hip);
    let parte = match ia_pronta {
        Some(p) => Some(p),
        None if chamar && eng_sistema::ia::disponivel(&cfg.ia) => {
            let oferta = e.servico_campanha.as_ref().map(|x| x.1.clone());
            let p = chamar_ia(cfg, ia, &e, &base, &cat, oferta.as_deref()).await?;
            // análise nova: a nota do lead acompanha (75% IA + 25% Receita, como na fila)
            if let Some(a) = p.aderencia {
                let nota = ((a as f64) * 0.75 + (lead.prioridade as f64) * 0.25).round() as i32;
                crate::campanha::Leads::gravar_analise(
                    db,
                    lead_id,
                    a,
                    nota,
                    &p.resumo,
                    p.justificativa.as_deref(),
                    &p.observacoes,
                )
                .await?;
            }
            Some(p)
        }
        // reaproveita a parte da IA do Raio-X anterior (validação refeita, por exemplo)
        None => ver_lead(db, lead_id).await?.and_then(|r| r.dados.ia),
    };
    let rx = juntar(base, parte, &cat);
    gravar(db, "lead_id", lead_id, &rx, None).await?;
    Ok(rx)
}

/// Fontes de evidência que o dossiê consulta além do site e da busca (ADR 0026).
const FONTES_PUBLICAS: [&str; 19] = [
    "maps",
    "cnes",
    "autocompletar",
    "licitacoes",
    "bndes",
    "djen",
    "pgfn",
    "sif",
    "semad",
    "instagram",
    "facebook",
    // fases 23 e 24: as fontes públicas comuns com o Raio-X da obra
    "obrasgov",
    "diarios",
    "diario_jf",
    "osm",
    "transparencia",
    "vagas",
    "ibama_ctf",
    "inep_escolas",
];

/// Raio-X de uma empresa do CRM: pesquisa na internet e nas fontes públicas (se houver pesquisador),
/// regras e IA. Sem pesquisador, reaproveita o que a pesquisa anterior achou.
pub async fn gerar_empresa(
    db: &Db,
    cfg: &Config,
    ia: &Ia,
    pesq: Option<&mut crate::pesquisa::Pesquisador>,
    empresa_id: i64,
    usar_ia: bool,
    t: &eng_plataforma::tarefa::Trabalho,
) -> Resultado<RaioX> {
    let emp = eng_base::empresa::empresa_buscar(db, empresa_id).await?;
    let anterior = ver_empresa(db, empresa_id).await?;
    let mut pesq = pesq;
    let (fontes, site, redes) = match pesq.as_deref_mut() {
        Some(p) => pesquisar_empresa(db, p, &emp, t).await,
        None => {
            let (f, s, r, _) = reaproveitar(anterior.as_ref());
            (f, s, r)
        }
    };
    let mut e = entrada_empresa(db, empresa_id, fontes.clone(), site, redes).await?;
    e.obrigacoes = obrigacoes::da_atividade(db, e.cnae, &e.secundarios).await?;
    let extras = match pesq {
        Some(p) => {
            let mut alvo = alvo_do_dossie(&e);
            // F24-R01: a chave do Portal da Transparência vem das configurações (Validação dos contatos)
            alvo.transparencia_chave =
                Some(cfg.validacao.transparencia_chave.clone()).filter(|k| !k.trim().is_empty());
            crate::dossie::coletar(db, p, &alvo, t).await?
        }
        None => reaproveitar(anterior.as_ref()).3,
    };
    completar_com_extras(&mut e, extras);
    let cat = catalogo(db).await?;
    let hip = hipoteses_do_cnae(db, e.cnae).await?;
    let base = regras(&e, &cat, &hip);
    let parte = if usar_ia && eng_sistema::ia::disponivel(&cfg.ia) {
        t.texto("A IA está lendo as evidências");
        Some(chamar_ia(cfg, ia, &e, &base, &cat, None).await?)
    } else {
        None
    };
    let rx = juntar(base, parte, &cat);
    gravar(db, "empresa_id", empresa_id, &rx, Some(&fontes)).await?;
    Ok(rx)
}

type Pesquisa = (
    Vec<FonteTexto>,
    Option<String>,
    Vec<String>,
    crate::dossie::Extras,
);

/// Site e busca (o pesquisador de sempre).
async fn pesquisar_empresa(
    db: &Db,
    p: &mut crate::pesquisa::Pesquisador,
    emp: &eng_base::empresa::Empresa,
    t: &eng_plataforma::tarefa::Trabalho,
) -> (Vec<FonteTexto>, Option<String>, Vec<String>) {
    t.texto("Pesquisando a empresa na internet");
    let alvo = crate::pesquisa::Alvo {
        razao_social: emp.razao_social.clone(),
        nome_fantasia: emp.nome_fantasia.clone(),
        cidade: emp.cidade.clone(),
        uf: emp.uf.clone(),
        email: emp.email.clone(),
        cnpj: emp.cnpj.clone().unwrap_or_default(),
    };
    let c = p.pesquisar(db, &alvo).await;
    let fontes = c
        .fontes
        .iter()
        .map(|x| FonteTexto {
            tipo: x.tipo.clone(),
            url: x.url.clone(),
            titulo: x.titulo.clone(),
            texto: x.texto.chars().take(8000).collect(),
        })
        .collect();
    (fontes, c.site.clone(), c.contatos.redes.clone())
}

/// O alvo das fontes públicas a partir da entrada do Raio-X.
fn alvo_do_dossie(e: &Entrada) -> crate::dossie::Alvo {
    crate::dossie::Alvo {
        nome: e.perfil.nome.clone(),
        razao_social: e.perfil.razao_social.clone(),
        cnpj: e.perfil.cnpj.clone().filter(|c| c.len() == 14),
        cidade: e.perfil.cidade.clone(),
        uf: e.perfil.uf.clone(),
        cnae: e.cnae,
        municipio_ibge: None,
        redes: e.presenca.redes.clone(),
        endereco: e.endereco.0.clone(),
        bairro: e.endereco.1.clone(),
        cep: e.endereco.2.clone(),
        // a chave vem das configurações, quem chama põe (`gerar_empresa`)
        transparencia_chave: None,
    }
}

/// Sem pesquisa nova: as páginas e as evidências das fontes públicas do Raio-X anterior.
fn reaproveitar(anterior: Option<&RaioXGravado>) -> Pesquisa {
    let Some(a) = anterior else {
        return (vec![], None, vec![], Default::default());
    };
    let extras = crate::dossie::Extras {
        evidencias: a
            .dados
            .evidencias
            .iter()
            .filter(|x| FONTES_PUBLICAS.contains(&x.fonte.as_str()))
            .cloned()
            .collect(),
        consultas: a.dados.consultas.clone(),
        links: a.dados.links.clone(),
        lugar: None,
    };
    (
        a.fontes.clone(),
        a.dados.presenca.site.clone(),
        a.dados.presenca.redes.clone(),
        extras,
    )
}

/// Junta as fontes públicas na entrada: evidências, consultas, links e o que o Maps completa na
/// presença (link, telefone e site quando faltam).
fn completar_com_extras(e: &mut Entrada, x: crate::dossie::Extras) {
    if let Some(l) = &x.lugar {
        e.presenca.maps = l.link().or(e.presenca.maps.take());
        if e.presenca.telefone.is_none() {
            e.presenca.telefone = l.telefone.clone();
        }
        if e.presenca.site.is_none() {
            e.presenca.site = l.site.clone();
        }
    }
    e.extras = x.evidencias;
    e.consultas = x.consultas;
    e.links = x.links;
}

async fn ver(db: &Db, coluna: &str, id: i64) -> Resultado<Option<RaioXGravado>> {
    let r = RaiosX::ler(db, coluna, id).await?;
    Ok(
        r.map(|(id, origem, gerado_em, dados, fontes)| RaioXGravado {
            id,
            origem,
            gerado_em,
            dados: dados.0,
            fontes: fontes.map(|f| f.0).unwrap_or_default(),
        }),
    )
}

/// [F30-R03] O Raio-X de um CNPJ pela base da Receita e pelas bases importadas: regras, sem internet, sem IA e sem
/// gravar (a empresa da obra do CNO). `None`: o CNPJ não está na base da Receita importada.
pub async fn do_cnpj(db: &Db, cnpj: &str) -> Resultado<Option<RaioXGravado>> {
    let cnpj: String = cnpj.chars().filter(char::is_ascii_digit).collect();
    if cnpj.len() != 14 {
        return Err(Erro::validacao("cnpj", "O CNPJ tem 14 algarismos"));
    }
    let Some(e) = entrada_cnpj(db, &cnpj).await? else {
        return Ok(None);
    };
    let cat = catalogo(db).await?;
    let hip = hipoteses_do_cnae(db, e.cnae).await?;
    Ok(Some(RaioXGravado {
        id: 0,
        origem: "regras".into(),
        gerado_em: eng_plataforma::tempo::agora(),
        dados: regras(&e, &cat, &hip),
        fontes: vec![],
    }))
}

/// O Raio-X guardado do lead.
pub async fn ver_lead(db: &Db, lead_id: i64) -> Resultado<Option<RaioXGravado>> {
    ver(db, "lead_id", lead_id).await
}

/// O Raio-X guardado da empresa.
pub async fn ver_empresa(db: &Db, empresa_id: i64) -> Resultado<Option<RaioXGravado>> {
    ver(db, "empresa_id", empresa_id).await
}

/// Na conversão, o Raio-X do lead passa a ser o da empresa (substitui o anterior, se houver), com as
/// fontes da pesquisa do lead guardadas junto. Roda na transação de quem converteu.
pub async fn passar_para_empresa(tx: &mut Tx<'_>, lead_id: i64, empresa_id: i64) -> Resultado<()> {
    let fontes: Vec<FonteTexto> = crate::campanha::Leads::fontes_completas(tx, lead_id)
        .await?
        .into_iter()
        .map(|(tipo, url, titulo, texto)| FonteTexto {
            tipo,
            url,
            titulo: titulo.unwrap_or_default(),
            texto: texto.unwrap_or_default(),
        })
        .collect();
    RaiosX::passar_para_empresa(tx, lead_id, empresa_id, &fontes).await
}

/// Reação a [`LeadConvertido`]: o Raio-X do lead vai para a empresa nova (ou já existente).
pub fn ao_converter_lead<'a>(tx: &'a mut Tx<'_>, e: &'a LeadConvertido) -> Reacao<'a> {
    Box::pin(passar_para_empresa(tx, e.lead_id, e.empresa_id))
}

/// Erro claro quando não há o que analisar.
pub fn sem_dados() -> Erro {
    Erro::Regra("Sem dados para o Raio-X".into())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tira_site_e_email_do_contador() {
        let f = |tipo: &str, url: &str, texto: &str| FonteTexto {
            tipo: tipo.into(),
            url: url.into(),
            titulo: String::new(),
            texto: texto.into(),
        };
        let mut p = Presenca {
            site: Some("https://novuscontabilidade.com.br/".into()),
            redes: vec!["https://www.instagram.com/novus".into()],
            email: Some("fiscal@novuscontabilidade.com.br".into()),
            paginas_lidas: 3,
            ..Default::default()
        };
        let mut fontes = vec![
            f("site", "https://novuscontabilidade.com.br/", "Abrir empresa"),
            f(
                "busca",
                "https://busca",
                "Novus — https://novuscontabilidade.com.br/x\nTrocar de contador\n\nArsenic — https://arsenic.com.br/\nProjetos",
            ),
        ];
        let a = entrada::sem_contador(
            "Aaa Arsenic Arquitetos Associados Ltda",
            None,
            &mut p,
            &mut fontes,
        )
        .expect("alerta");
        assert!(a.contains("novuscontabilidade.com.br") && a.contains("e-mail"));
        assert_eq!((p.site, p.email, p.paginas_lidas), (None, None, 0));
        assert!(p.redes.is_empty());
        assert_eq!(fontes.len(), 1);
        assert_eq!(
            fontes[0].texto,
            "Arsenic — https://arsenic.com.br/\nProjetos"
        );
        // escritório de contabilidade: o domínio contábil é dele mesmo
        let mut p2 = Presenca {
            site: Some("https://novuscontabilidade.com.br/".into()),
            ..Default::default()
        };
        assert!(
            entrada::sem_contador("Novus Contabilidade Ltda", None, &mut p2, &mut vec![]).is_none()
        );
        assert!(p2.site.is_some());
    }

    fn cat(id: i64, nome: &str, temas: &[&str]) -> ServicoCatalogo {
        ServicoCatalogo {
            id,
            nome: nome.into(),
            temas: temas.iter().map(|t| t.to_string()).collect(),
        }
    }

    fn entrada() -> Entrada {
        Entrada {
            perfil: Perfil {
                nome: "Alfa Construtora".into(),
                razao_social: "Alfa Construtora Ltda".into(),
                porte: Some("Empresa de Pequeno Porte".into()),
                cidade: Some("Juiz de Fora".into()),
                uf: Some("MG".into()),
                idade_anos: Some(12),
                atividade: Some("Construção de edifícios".into()),
                decisor: Some("Maria Souza (Sócia-Administradora)".into()),
                ..Default::default()
            },
            presenca: Presenca { site: Some("https://alfa.com.br/".into()), telefone: Some("3133334444".into()), paginas_lidas: 1, ..Default::default() },
            fontes: vec![FonteTexto {
                tipo: "site".into(),
                url: "https://alfa.com.br/".into(),
                titulo: "Alfa".into(),
                texto: "Executamos fachadas e coberturas com equipe treinada em NR-35 e trabalho em altura. Sobrado não conta.".into(),
            }],
            extras: vec![
                crate::dossie::evidencia("maps", "categoria: Serviço de guindastes".into(), "forte", None),
                crate::dossie::evidencia("autocompletar", "\"alfa construtora obra\" (pesquisado junto com \"alfa construtora\")".into(), "fraca", None),
            ],
            ..Default::default()
        }
    }

    #[test]
    fn regras_numeram_evidencias_e_indicam_pelo_catalogo() {
        let catalogo = vec![
            cat(1, "Linha de vida", &["trabalho_altura", "obras"]),
            cat(2, "Plano de rigging", &["icamento"]),
            cat(3, "PMOC", &["climatizacao"]),
        ];
        let rx = regras(&entrada(), &catalogo, &[]);
        let nums: Vec<u32> = rx.evidencias.iter().map(|x| x.numero).collect();
        assert_eq!(
            nums,
            (1..=nums.len() as u32).collect::<Vec<_>>(),
            "numeradas em ordem"
        );
        assert_eq!(rx.evidencias[0].fonte, "receita", "Receita primeiro");
        let temas: Vec<&str> = rx.necessidades.iter().map(|n| n.tema.as_str()).collect();
        assert_eq!(
            temas,
            vec!["trabalho_altura", "icamento", "obras"],
            "{temas:?}"
        );
        let alt = &rx.necessidades[0];
        assert_eq!(alt.norma, "NR-35");
        assert!(rx.evidencias.iter().any(|x| x.fonte == "site"
            && x.fato.contains("NR-35")
            && alt.evidencias.contains(&x.numero)));
        let auto = rx
            .evidencias
            .iter()
            .find(|x| x.fonte == "autocompletar")
            .unwrap();
        assert_eq!(auto.tema, None, "o nome no autocompletar não vira tema");
        assert_eq!(
            rx.servicos[0].nome, "Linha de vida",
            "duas necessidades (altura e obras)"
        );
        assert!(
            rx.servicos.iter().any(|s| s.nome == "Plano de rigging"),
            "pela categoria do Maps"
        );
        assert!(rx.servicos.iter().all(|s| s.nome != "PMOC"));
        assert!(rx.abordagem.contains("(31) 3333-4444") && rx.abordagem.contains("Maria"));
        assert!(rx.resumo.starts_with(
            "Alfa Construtora é empresa de pequeno porte de Juiz de Fora/MG, aberta há 12 anos."
        ));
        assert_eq!(rx.resumo_origem, "regras");
    }

    #[test]
    fn servico_sem_temas_usa_os_nomes_de_reserva() {
        // um serviço marcado não desliga a reserva dos outros
        let catalogo = vec![
            cat(7, "Laudo NR-35 / Linha de vida", &[]),
            cat(3, "PMOC", &["climatizacao"]),
        ];
        let rx = regras(&entrada(), &catalogo, &[]);
        assert_eq!(rx.servicos[0].servico_id, 7);
    }

    #[test]
    fn ia_so_vale_com_evidencia_e_citacao_que_existe() {
        let j = serde_json::json!({
            "resumo": "Construtora com obras verticais [E2]. Faz içamento [E9].",
            "observacoes": ["Equipe treinada em NR-35 [E2]", "Sem prova [E40]"],
            "aderencia": 140,
            "necessidades": [
                {"tema": "trabalho_altura", "evidencias": [2, 40], "motivo": "fachadas [E2]"},
                {"tema": "climatizacao", "evidencias": [40], "motivo": "inventado"},
                {"tema": "inventado", "evidencias": [2], "motivo": "x"},
                {"tema": "trabalho_altura", "evidencias": [3], "motivo": "repetido"}
            ],
            "perguntas": ["Quem cuida da NR-35?"],
            "abordagem": "Ligar e pedir a Maria.",
            "decisor": ""
        });
        let p = conferir_ia(&j, &[1, 2, 3]);
        assert_eq!(p.aderencia, Some(100));
        assert_eq!(
            p.resumo,
            "Construtora com obras verticais [E2]. Faz içamento."
        );
        assert_eq!(
            p.observacoes,
            vec!["Equipe treinada em NR-35 [E2]", "Sem prova"]
        );
        assert_eq!(
            p.necessidades.len(),
            1,
            "sem evidência válida ou fora do vocabulário: fora"
        );
        assert_eq!(p.necessidades[0].evidencias, vec![2, 3]);
        assert_eq!(p.necessidades[0].motivo.as_deref(), Some("fachadas [E2]"));
        assert_eq!(p.temas, vec!["trabalho_altura"]);
        assert_eq!(p.decisor, None);
        let catalogo = vec![cat(1, "Linha de vida", &["trabalho_altura"])];
        let rx = juntar(RaioX::default(), Some(p), &catalogo);
        assert_eq!(rx.resumo_origem, "ia");
        assert_eq!(
            rx.servicos[0].nome, "Linha de vida",
            "o serviço sai da necessidade pelo catálogo"
        );
    }

    #[test]
    fn prompt_leva_as_evidencias_fortes_primeiro_e_cortadas() {
        let mut ev: Vec<Evidencia> = (1..=40)
            .map(|i| Evidencia {
                numero: i,
                fonte: "busca".into(),
                fato: format!("fato {i}"),
                forca: "fraca".into(),
                ..Default::default()
            })
            .collect();
        ev[39].forca = "forte".into();
        let (txt, nums) = com_ia::evidencias_do_prompt(&ev);
        assert_eq!(nums.len(), com_ia::MAX_EVIDENCIAS_IA);
        assert!(nums.contains(&40), "a forte entra mesmo sendo a última");
        assert!(txt.starts_with("[E1] (busca) fato 1\n"));
    }
}
