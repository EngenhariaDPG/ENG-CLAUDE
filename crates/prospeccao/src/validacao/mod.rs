//! Validação dos contatos: o telefone e o e-mail da Receita ainda são da empresa?
//!
//! A base da Receita traz o contato que a empresa informou na abertura — muitas
//! vezes antigo, ou o do contador que fez o registro. Antes de abordar, o Eng
//! confere cada contato com o que encontrou fora da Receita:
//!
//! - o site da empresa e outras páginas achadas na busca (sites de cadastro de CNPJ
//!   não contam: eles só copiam a Receita);
//! - o Google Maps (opcional, com a chave da conta Google do escritório);
//! - a própria base da Receita: o mesmo telefone/e-mail em muitas empresas é sinal
//!   de contador ou escritório de despachante;
//! - o DNS do domínio do e-mail (o domínio existe e recebe e-mail?).
//!
//! Nada aqui depende da IA. O engenheiro pode confirmar ou corrigir qualquer
//! contato, e a palavra dele vale mais que a de qualquer fonte.

use crate::campanha::{self, Lead, Leads};
use crate::pesquisa::{self, extrair_contatos, host, palavras_nome};
use chrono::NaiveDateTime;
use eng_base::contato::variacoes;
use eng_base::contato::{
    chave_telefone, e_celular, formatar_telefone, normalizar_email, normalizar_telefone,
    problema_telefone, ContatosValidos,
};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_plataforma::texto::normalizar;
use eng_sistema::config::ConfigValidacao;
use eng_sistema::db::{self, Db};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::FromRow;
use std::collections::HashMap;
use std::time::Duration;
use ts_rs::TS;

mod coleta;
mod maps;
mod repositorio;
#[cfg(test)]
mod testes;

use coleta::*;
pub use maps::*;
pub use repositorio::ContatosDoLead;
use repositorio::{ApoioValidacao, ContatoNovo};

// ===================================================================== tipos

/// Onde um contato apareceu.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct FonteContato {
    /// receita, site, busca, rede_social, maps, diretorio, dominio, pesquisa, engenheiro
    pub tipo: String,
    /// Endereço da fonte.
    #[serde(default)]
    pub url: Option<String>,
    /// Título para a tela.
    #[serde(default)]
    pub titulo: String,
}

impl FonteContato {
    /// Fonte independente da Receita (confirma o contato).
    pub fn independente(&self) -> bool {
        matches!(
            self.tipo.as_str(),
            "site" | "busca" | "rede_social" | "maps" | "dominio"
        )
    }
}

/// Um contato do lead, com o que a validação concluiu.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct ContatoLead {
    /// Identificador no banco.
    pub id: i64,
    /// Lead (id).
    pub lead_id: i64,
    /// Telefone, WhatsApp ou e-mail.
    pub tipo: String,
    /// O número ou o endereço.
    pub valor: String,
    /// Veio da Receita.
    pub da_receita: bool,
    /// Onde o contato apareceu.
    #[ts(as = "Option<Vec<FonteContato>>")]
    pub fontes: Option<Json<Vec<FonteContato>>>,
    /// Confirmado, achado fora da Receita, só na Receita, provável contador, inválido….
    pub status: String,
    /// Observação livre.
    pub observacao: Option<String>,
    /// Quando foi alterado pela última vez.
    pub atualizado_em: NaiveDateTime,
}

/// O que o Google Maps disse sobre a empresa (guardado por até 30 dias).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
pub struct InfoMaps {
    /// Identificador do lugar no Google Maps.
    pub place_id: String,
    /// Nome no Google Maps.
    #[serde(default)]
    pub nome: Option<String>,
    /// Endereço (rua, número, complemento).
    #[serde(default)]
    pub endereco: Option<String>,
    /// Telefone.
    #[serde(default)]
    pub telefone: Option<String>,
    /// Site.
    #[serde(default)]
    pub site: Option<String>,
    /// OPERATIONAL, CLOSED_TEMPORARILY, CLOSED_PERMANENTLY
    #[serde(default)]
    pub situacao: Option<String>,
    /// Quando o Maps foi consultado.
    pub consultado_em: NaiveDateTime,
    /// Nenhum resultado parecido com a empresa.
    #[serde(default)]
    pub nao_achou: bool,
}

/// A validação dos contatos de um lead.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Validacao {
    /// confirmado, divergente, sem_confirmacao, problema, fechada
    pub situacao: String,
    /// O resultado em linguagem de gente.
    pub resumo: String,
    /// Os contatos escolhidos (o melhor de cada tipo)
    pub escolhidos: ContatosValidos,
    /// Todos os contatos e o status de cada um.
    pub contatos: Vec<ContatoLead>,
    /// O que o Google Maps disse.
    pub maps: Option<InfoMaps>,
    /// Avisos.
    pub avisos: Vec<String>,
    /// Quando foi validado.
    pub validado_em: Option<NaiveDateTime>,
}

/// Os status dos contatos (código, rótulo)
pub const STATUS: [(&str, &str); 7] = [
    ("confirmado", "Confirmado"),
    ("encontrado", "Achado fora da Receita"),
    ("so_receita", "Só na Receita"),
    ("suspeito_contador", "Provável contador"),
    ("invalido", "Inválido"),
    ("confirmado_engenheiro", "Confirmado por você"),
    ("errado_engenheiro", "Marcado como errado"),
];

fn manual(status: &str) -> bool {
    status.ends_with("_engenheiro")
}

fn descartado(status: &str) -> bool {
    matches!(
        status,
        "suspeito_contador" | "invalido" | "errado_engenheiro"
    )
}

fn dominio_email(e: &str) -> Option<&str> {
    e.split_once('@').map(|(_, d)| d)
}

/// E-mail com cara de escritório de contabilidade.
fn email_de_contador(e: &str) -> bool {
    pesquisa::parece_contabilidade(e)
}

/// A empresa do lead é ela mesma um escritório de contabilidade.
pub(super) fn lead_e_contabilidade(lead: &Lead) -> bool {
    pesquisa::e_contabilidade(&pesquisa::Alvo {
        razao_social: lead.razao_social.clone(),
        nome_fantasia: lead.nome_fantasia.clone(),
        ..Default::default()
    })
}

/// Endereço de escritório de contabilidade numa empresa que não é de contabilidade: o contato e o
/// site são do contador que fez o cadastro, não da empresa.
pub(super) fn do_contador(endereco: &str, lead: &Lead) -> bool {
    pesquisa::parece_contabilidade(endereco) && !lead_e_contabilidade(lead)
}

// ===================================================================== base da Receita

/// Em quantas OUTRAS empresas (CNPJ básico diferente) o telefone aparece.
pub async fn empresas_com_telefone(db: &Db, telefone: &str, cnpj: &str) -> Resultado<i64> {
    let v = variacoes(telefone);
    if v.is_empty() {
        return Ok(0);
    }
    let basico: i64 = cnpj.get(..8).and_then(|b| b.parse().ok()).unwrap_or(-1);
    ApoioValidacao::empresas_com_telefone(db, &v, basico).await
}

/// Em quantas outras empresas da base o e-mail aparece.
pub async fn empresas_com_email(db: &Db, email: &str, cnpj: &str) -> Resultado<i64> {
    let basico: i64 = cnpj.get(..8).and_then(|b| b.parse().ok()).unwrap_or(-1);
    ApoioValidacao::empresas_com_email(db, email, basico).await
}

// ===================================================================== DNS do e-mail

/// O domínio recebe e-mail? `Some(problema)`, `None` = ok ou não deu para saber.
async fn problema_dominio(
    http: &reqwest::Client,
    cfg: &ConfigValidacao,
    dominio: &str,
) -> Option<String> {
    if pesquisa::e_email_generico(dominio) {
        return None;
    }
    let consulta = |tipo: &'static str| {
        http.get(&cfg.dns_url)
            .query(&[("name", dominio), ("type", tipo)])
            .header("Accept", "application/dns-json")
            .send()
    };
    let ler = |r: reqwest::Response| async move { r.json::<Value>().await.ok() };
    let mx = ler(consulta("MX").await.ok()?).await?;
    match mx["Status"].as_i64() {
        Some(3) => return Some(format!("o domínio {dominio} não existe")),
        Some(0) => {}
        _ => return None, // falha do DNS: não dá para afirmar nada
    }
    let tem = |v: &Value, tipo: i64| {
        v["Answer"]
            .as_array()
            .is_some_and(|a| a.iter().any(|x| x["type"].as_i64() == Some(tipo)))
    };
    if tem(&mx, 15) {
        return None;
    }
    // sem MX, o e-mail ainda pode ir para o endereço do domínio (registro A)
    let a = ler(consulta("A").await.ok()?).await?;
    if a["Status"].as_i64() == Some(0) && !tem(&a, 1) {
        return Some(format!("o domínio {dominio} não recebe e-mail"));
    }
    None
}

// ===================================================================== validação

/// Opções de uma validação.
#[derive(Debug, Clone, Copy, Default)]
pub struct Opcoes {
    /// Consultar o Google Maps (se configurado e ainda não consultado nos últimos 30 dias).
    pub maps: bool,
    /// Consultar o Maps de novo mesmo com consulta recente.
    pub maps_de_novo: bool,
}

/// Valida os contatos do lead e grava o resultado.
pub async fn validar(
    db: &Db,
    cfg: &ConfigValidacao,
    lead_id: i64,
    op: Opcoes,
) -> Resultado<Validacao> {
    let lead = campanha::lead_buscar(db, lead_id).await?;
    let http = http()?;
    let mut avisos: Vec<String> = Vec::new();
    let mut a = Achados::default();

    // 1) Receita
    let receita = |t: &str| FonteContato {
        tipo: "receita".into(),
        url: None,
        titulo: t.into(),
    };
    for t in [&lead.telefone1, &lead.telefone2].into_iter().flatten() {
        if normalizar_telefone(t).is_some() {
            a.somar("telefone", t, receita("Cadastro na Receita Federal"), true);
        } else {
            // número quebrado também aparece, para o engenheiro ver
            a.itens.push(Achado {
                tipo: "telefone".into(),
                valor: db::so_digitos(t),
                da_receita: true,
                fontes: vec![receita("Cadastro na Receita Federal")],
            });
        }
    }
    if let Some(e) = &lead.email {
        a.somar("email", e, receita("Cadastro na Receita Federal"), true);
    }

    // 2) site, busca e redes sociais (o que a pesquisa guardou)
    coletar_web(db, &lead, &mut a).await?;

    // 3) Google Maps
    let (maps_antes, _) = ApoioValidacao::maps_do_lead(db, lead_id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Lead".into()))?;
    let mut maps = maps_do_lead(maps_antes);
    let recente = maps
        .as_ref()
        .is_some_and(|m| (db::agora() - m.consultado_em).num_days() < 30);
    if op.maps && (!recente || op.maps_de_novo) {
        if let Some(m) = consultar_maps(db, &http, cfg, &lead, &mut avisos).await? {
            maps = Some(m);
        }
    }
    let mut site = lead
        .site
        .clone()
        .filter(|s| !do_contador(&host(s).unwrap_or_default(), &lead));
    if let Some(m) = maps.as_ref().filter(|m| !m.nao_achou) {
        let fonte = FonteContato {
            tipo: "maps".into(),
            url: Some(url_maps(m)),
            titulo: format!("Google Maps: {}", m.nome.clone().unwrap_or_default()),
        };
        if let Some(t) = &m.telefone {
            a.somar("telefone", t, fonte.clone(), false);
            a.creditar("whatsapp", t, fonte.clone());
        }
        if site.is_none() {
            if let Some(s) = m.site.as_ref().filter(|s| s.starts_with("http")) {
                site = Some(s.clone());
                Leads::completar_site(db, lead_id, s).await?;
            }
        }
    }
    // e-mail no mesmo domínio do site: é da empresa
    if let Some(dominio_site) = site.as_deref().and_then(host) {
        for x in a.itens.iter_mut().filter(|x| x.tipo == "email") {
            if dominio_email(&x.valor).is_some_and(|d| d.trim_start_matches("www.") == dominio_site)
            {
                x.fontes.push(FonteContato {
                    tipo: "dominio".into(),
                    url: site.clone(),
                    titulo: format!("Mesmo domínio do site ({dominio_site})"),
                });
            }
        }
    }

    // 4) status de cada contato
    let antigos: Vec<ContatoLead> = contatos(db, lead_id).await?;
    let mut dominios: HashMap<String, Option<String>> = HashMap::new();
    let limite = cfg.limite_compartilhado.max(2) as i64;
    let mut novos: Vec<(Achado, String, Option<String>)> = Vec::new();
    for x in a.itens {
        let mut obs: Vec<String> = Vec::new();
        let independente = x.fontes.iter().any(FonteContato::independente);
        let mut problema: Option<String> = None;
        let mut compartilhado = 0;
        if x.tipo == "email" {
            match normalizar_email(&x.valor) {
                None => problema = Some("endereço de e-mail mal formado".into()),
                Some(e) => {
                    if cfg.verificar_email_dominio {
                        let d = dominio_email(&e).unwrap_or("").to_string();
                        if !dominios.contains_key(&d) {
                            let p = problema_dominio(&http, cfg, &d).await;
                            dominios.insert(d.clone(), p);
                        }
                        problema = dominios[&d].clone();
                    }
                    if x.da_receita {
                        compartilhado = empresas_com_email(db, &e, &lead.cnpj).await?;
                    }
                }
            }
        } else {
            problema = problema_telefone(&x.valor);
            if x.da_receita && problema.is_none() {
                compartilhado = empresas_com_telefone(db, &x.valor, &lead.cnpj).await?;
            }
        }
        if compartilhado > 0 {
            obs.push(format!(
                "aparece em mais {compartilhado} empresa(s) na base da Receita"
            ));
        }
        let do_escritorio =
            x.tipo == "email" && email_de_contador(&x.valor) && !lead_e_contabilidade(&lead);
        let contador = compartilhado >= limite || do_escritorio;
        let mut status = if let Some(p) = &problema {
            obs.insert(0, p.clone());
            "invalido"
        } else if do_escritorio {
            // e-mail de escritório de contabilidade: mesmo que apareça num site, é do contador
            obs.insert(
                0,
                "e-mail de escritório de contabilidade (o contador que fez o cadastro)".into(),
            );
            "suspeito_contador"
        } else if independente {
            if x.da_receita {
                "confirmado"
            } else {
                "encontrado"
            }
        } else if contador {
            obs.insert(
                0,
                "provável contador ou escritório que fez o cadastro".into(),
            );
            "suspeito_contador"
        } else if x.da_receita {
            "so_receita"
        } else {
            "encontrado"
        }
        .to_string();
        // a palavra do engenheiro vale mais
        if let Some(ant) = antigos.iter().find(|c| {
            c.tipo == x.tipo
                && Achados::chave(&c.tipo, &c.valor) == Achados::chave(&x.tipo, &x.valor)
        }) {
            if manual(&ant.status) {
                status = ant.status.clone();
            }
        }
        let obs = (!obs.is_empty()).then(|| obs.join("; "));
        novos.push((x, status, obs));
    }

    // 5) grava mantendo os ids (a tela guarda o id); contatos manuais que não apareceram ficam
    let manter: Vec<i64> = antigos
        .iter()
        .filter(|c| manual(&c.status))
        .map(|c| c.id)
        .collect();
    let gravar: Vec<ContatoNovo> = novos
        .iter()
        .map(|(x, status, obs)| ContatoNovo {
            tipo: &x.tipo,
            valor: &x.valor,
            da_receita: x.da_receita,
            fontes: &x.fontes,
            status,
            observacao: obs.as_deref(),
        })
        .collect();
    ContatosDoLead::trocar(db, lead_id, &gravar, manter).await?;

    let mut v = resumir(db, lead_id, maps.clone(), avisos).await?;
    Leads::gravar_validacao(db, lead_id, &v.situacao, &v.escolhidos, maps.as_ref()).await?;
    let mut texto = format!("Contatos validados: {}", v.resumo);
    if !v.avisos.is_empty() {
        texto.push_str(&format!(" Avisos: {}", v.avisos.join("; ")));
    }
    campanha::evento_db(db, lead_id, "validacao", &texto).await?;
    v.validado_em = Some(db::agora());
    Ok(v)
}

/// Contatos guardados do lead.
pub async fn contatos(db: &Db, lead_id: i64) -> Resultado<Vec<ContatoLead>> {
    ContatosDoLead::listar(db, lead_id).await
}

fn pontos(c: &ContatoLead) -> i32 {
    let base = match c.status.as_str() {
        "confirmado_engenheiro" => 100,
        "confirmado" => 80,
        "encontrado" => 60,
        "so_receita" => 30,
        _ => return -1,
    };
    let f = c.fontes.as_ref().map(|f| f.0.as_slice()).unwrap_or(&[]);
    let mais = |t: &str| if f.iter().any(|x| x.tipo == t) { 1 } else { 0 };
    base + 5 * mais("maps")
        + 4 * mais("site")
        + 3 * mais("dominio")
        + 2 * mais("busca")
        + mais("rede_social")
}

/// Escolhe os contatos e monta a situação e o resumo (sem gravar).
pub fn escolher(
    contatos: &[ContatoLead],
    maps: Option<&InfoMaps>,
) -> (String, String, ContatosValidos) {
    let melhor = |f: &dyn Fn(&ContatoLead) -> bool| {
        contatos
            .iter()
            .filter(|c| f(c) && pontos(c) >= 0)
            .max_by_key(|c| (pontos(c), c.da_receita, -c.id))
            .map(|c| c.valor.clone())
    };
    let telefone = melhor(&|c| c.tipo == "telefone");
    let whatsapp = melhor(&|c| c.tipo == "whatsapp")
        .or_else(|| melhor(&|c| c.tipo == "telefone" && e_celular(&c.valor)));
    let email = melhor(&|c| c.tipo == "email");
    let descartados: Vec<String> = contatos
        .iter()
        .filter(|c| descartado(&c.status))
        .map(|c| c.valor.clone())
        .collect();
    let receita_ok = contatos.iter().any(|c| {
        c.da_receita && matches!(c.status.as_str(), "confirmado" | "confirmado_engenheiro")
    });
    let achou_fora = contatos.iter().any(|c| {
        !c.da_receita && matches!(c.status.as_str(), "encontrado" | "confirmado_engenheiro")
    });
    let fechada = maps
        .and_then(|m| m.situacao.as_deref())
        .is_some_and(|s| s == "CLOSED_PERMANENTLY");
    let utilizavel = telefone.is_some() || email.is_some() || whatsapp.is_some();
    let situacao = if fechada {
        "fechada"
    } else if receita_ok {
        "confirmado"
    } else if achou_fora {
        "divergente"
    } else if !utilizavel
        || contatos
            .iter()
            .filter(|c| c.da_receita)
            .all(|c| descartado(&c.status))
            && !contatos.is_empty()
    {
        "problema"
    } else {
        "sem_confirmacao"
    };
    let mut partes: Vec<String> = Vec::new();
    for c in contatos {
        let valor = if c.tipo == "email" {
            c.valor.clone()
        } else {
            formatar_telefone(&c.valor)
        };
        let onde: Vec<String> = c
            .fontes
            .as_ref()
            .map(|f| {
                let mut v: Vec<String> =
                    f.0.iter()
                        .filter(|x| x.independente())
                        .map(|x| rotulo_fonte(&x.tipo).to_string())
                        .collect();
                v.dedup();
                v
            })
            .unwrap_or_default();
        let s = match c.status.as_str() {
            "confirmado" => format!("{valor} (Receita) confirmado em {}", onde.join(", ")),
            "encontrado" => format!(
                "{valor} achado em {}",
                if onde.is_empty() {
                    "pesquisa".into()
                } else {
                    onde.join(", ")
                }
            ),
            "so_receita" => format!("{valor} só aparece na Receita"),
            "suspeito_contador" => format!("{valor} parece ser do contador"),
            "invalido" => format!("{valor} inválido"),
            "confirmado_engenheiro" => format!("{valor} confirmado por você"),
            "errado_engenheiro" => format!("{valor} marcado como errado"),
            _ => continue,
        };
        let s = match &c.observacao {
            Some(o) if !matches!(c.status.as_str(), "confirmado" | "encontrado") => {
                format!("{s} ({o})")
            }
            _ => s,
        };
        partes.push(s);
    }
    let mut resumo = match situacao {
        "fechada" => "o Google Maps diz que a empresa FECHOU definitivamente. ".to_string(),
        "divergente" => {
            "os contatos da Receita não foram confirmados, mas há outros achados na internet. "
                .into()
        }
        "problema" => "nenhum contato utilizável. ".into(),
        "sem_confirmacao" => "nada confirmou os contatos da Receita (use com cuidado). ".into(),
        _ => String::new(),
    };
    if maps.is_some_and(|m| m.nao_achou) {
        resumo.push_str("Não achei a empresa no Google Maps. ");
    }
    resumo.push_str(&if partes.is_empty() {
        "nenhum telefone ou e-mail.".to_string()
    } else {
        format!("{}.", partes.join("; "))
    });
    (
        situacao.into(),
        resumo,
        ContatosValidos {
            telefone,
            whatsapp,
            email,
            descartados,
        },
    )
}

/// Nome do tipo de fonte para a tela.
pub fn rotulo_fonte(tipo: &str) -> &'static str {
    match tipo {
        "receita" => "Receita",
        "site" => "site da empresa",
        "busca" => "outro site",
        "rede_social" => "rede social",
        "maps" => "Google Maps",
        "diretorio" => "site de CNPJ (cópia da Receita)",
        "dominio" => "domínio do site",
        "engenheiro" => "você",
        _ => "pesquisa",
    }
}

async fn resumir(
    db: &Db,
    lead_id: i64,
    maps: Option<InfoMaps>,
    avisos: Vec<String>,
) -> Resultado<Validacao> {
    let lista = contatos(db, lead_id).await?;
    let (situacao, resumo, escolhidos) = escolher(&lista, maps.as_ref());
    Ok(Validacao {
        situacao,
        resumo,
        escolhidos,
        contatos: lista,
        maps,
        avisos,
        validado_em: None,
    })
}

/// A validação guardada do lead (sem refazer nada).
pub async fn ver(db: &Db, lead_id: i64) -> Resultado<Validacao> {
    let (maps, validado_em) = ApoioValidacao::maps_do_lead(db, lead_id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Lead".into()))?;
    let mut v = resumir(db, lead_id, maps_do_lead(maps), vec![]).await?;
    v.validado_em = validado_em;
    if validado_em.is_none() {
        v.situacao = "pendente".into();
        v.resumo = "Contatos ainda não validados.".into();
    }
    Ok(v)
}

/// Regrava a escolha depois de uma mudança manual.
async fn regravar(db: &Db, lead_id: i64, evento: &str) -> Resultado<Validacao> {
    let mut v = ver(db, lead_id).await?;
    let (situacao, resumo, escolhidos) = escolher(&v.contatos, v.maps.as_ref());
    v.situacao = situacao;
    v.resumo = resumo;
    v.escolhidos = escolhidos;
    Leads::regravar_validacao(db, lead_id, &v.situacao, &v.escolhidos).await?;
    campanha::evento_db(db, lead_id, "validacao", evento).await?;
    v.validado_em = v.validado_em.or(Some(db::agora()));
    Ok(v)
}

/// O engenheiro diz se o contato está certo (`Some(true)`), errado (`Some(false)`)
/// ou devolve a decisão para a validação automática (`None`).
pub async fn marcar(
    db: &Db,
    cfg: &ConfigValidacao,
    contato_id: i64,
    certo: Option<bool>,
) -> Resultado<Validacao> {
    let c = ContatosDoLead::buscar(db, contato_id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Contato".into()))?;
    let valor = if c.tipo == "email" {
        c.valor.clone()
    } else {
        formatar_telefone(&c.valor)
    };
    match certo {
        Some(ok) => {
            let status = if ok {
                "confirmado_engenheiro"
            } else {
                "errado_engenheiro"
            };
            ContatosDoLead::marcar(db, contato_id, status).await?;
            regravar(
                db,
                c.lead_id,
                &format!(
                    "{valor} marcado como {} pelo engenheiro",
                    if ok { "certo" } else { "errado" }
                ),
            )
            .await
        }
        None => {
            ContatosDoLead::marcar(db, contato_id, "so_receita").await?;
            validar(db, cfg, c.lead_id, Opcoes::default()).await
        }
    }
}

/// O engenheiro acrescenta um contato que descobriu (ligou, visitou…).
pub async fn adicionar(db: &Db, lead_id: i64, tipo: &str, valor: &str) -> Resultado<Validacao> {
    let (tipo, normal) = match tipo {
        "telefone" | "whatsapp" => (
            tipo,
            normalizar_telefone(valor)
                .ok_or_else(|| Erro::validacao("valor", "Telefone com DDD, 10 ou 11 dígitos"))?,
        ),
        "email" => (
            "email",
            normalizar_email(valor).ok_or_else(|| Erro::validacao("valor", "E-mail inválido"))?,
        ),
        _ => return Err(Erro::validacao("tipo", "Use telefone, whatsapp ou email")),
    };
    campanha::lead_buscar(db, lead_id).await?;
    let fonte = vec![FonteContato {
        tipo: "engenheiro".into(),
        url: None,
        titulo: "Informado pelo engenheiro".into(),
    }];
    ContatosDoLead::adicionar_confirmado(db, lead_id, tipo, &normal, &fonte).await?;
    let mostrar = if tipo == "email" {
        normal.clone()
    } else {
        formatar_telefone(&normal)
    };
    regravar(
        db,
        lead_id,
        &format!("Contato {mostrar} informado pelo engenheiro"),
    )
    .await
}

// ===================================================================== em lote

/// O que a validação de uma campanha fez.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct ResultadoLote {
    /// Leads validados.
    pub validados: u32,
    /// Com os contatos confirmados.
    pub confirmados: u32,
    /// Com contato novo achado fora da Receita.
    pub divergentes: u32,
    /// Sem confirmação.
    pub sem_confirmacao: u32,
    /// Com problema.
    pub problemas: u32,
    /// Empresas fechadas (Google Maps)
    pub fechadas: u32,
    /// Consultas ao Google Maps.
    pub consultas_maps: u32,
    /// Erros.
    pub erros: u32,
    /// Avisos.
    pub avisos: Vec<String>,
}

/// Valida os leads de uma campanha: só os nunca validados (`so_pendentes`) ou todos.
/// O Maps (se `usar_maps`) só é consultado para quem vai ser abordado: nota ≥ `nota_minima`
/// ou mensagens prontas, aprovado, contatado — assim a cota do mês não vai em quem fica de fora.
#[allow(clippy::too_many_arguments)]
pub async fn validar_campanha(
    db: &Db,
    cfg: &ConfigValidacao,
    campanha_id: i64,
    so_pendentes: bool,
    etapas: &[&str],
    usar_maps: bool,
    nota_minima: i32,
    t: &Trabalho,
) -> Resultado<ResultadoLote> {
    let ids = ApoioValidacao::leads_da_campanha(db, campanha_id, so_pendentes, etapas, nota_minima)
        .await?;
    validar_lista(db, cfg, ids, usar_maps, t).await
}

/// Valida um grupo escolhido de leads da campanha (o trabalho em lote da tela), com a mesma
/// regra do Maps de [`validar_campanha`]. Descartados, convertidos e os que estão sendo
/// pesquisados ficam de fora.
pub async fn validar_leads(
    db: &Db,
    cfg: &ConfigValidacao,
    campanha_id: i64,
    ids: &[i64],
    usar_maps: bool,
    nota_minima: i32,
    t: &Trabalho,
) -> Resultado<ResultadoLote> {
    let lista = ApoioValidacao::leads_escolhidos(db, campanha_id, ids, nota_minima).await?;
    validar_lista(db, cfg, lista, usar_maps, t).await
}

/// Valida a lista `(lead, vale o Maps)`, contando o resultado.
async fn validar_lista(
    db: &Db,
    cfg: &ConfigValidacao,
    ids: Vec<(i64, bool)>,
    usar_maps: bool,
    t: &Trabalho,
) -> Resultado<ResultadoLote> {
    t.etapa("Validando contatos", ids.len() as u64, "leads");
    let mut r = ResultadoLote::default();
    let uso_antes = uso_maps(db).await?;
    for (id, vale_maps) in ids {
        if t.cancelado() {
            break;
        }
        match validar(
            db,
            cfg,
            id,
            Opcoes {
                maps: usar_maps && vale_maps,
                maps_de_novo: false,
            },
        )
        .await
        {
            Ok(v) => {
                r.validados += 1;
                match v.situacao.as_str() {
                    "confirmado" => r.confirmados += 1,
                    "divergente" => r.divergentes += 1,
                    "fechada" => r.fechadas += 1,
                    "problema" => r.problemas += 1,
                    _ => r.sem_confirmacao += 1,
                }
                for a in v.avisos {
                    if !r.avisos.contains(&a) && r.avisos.len() < 5 {
                        r.avisos.push(a);
                    }
                }
            }
            Err(e) => {
                r.erros += 1;
                tracing::warn!("validação do lead {id}: {e}");
            }
        }
        t.somar(1);
    }
    r.consultas_maps = (uso_maps(db).await? - uso_antes).max(0) as u32;
    Ok(r)
}

impl ResultadoLote {
    /// O resultado em linguagem de gente.
    pub fn texto(&self) -> String {
        let mut s = format!(
            "{} lead(s) validado(s): {} confirmado(s), {} com contato novo, {} sem confirmação, {} com problema",
            self.validados, self.confirmados, self.divergentes, self.sem_confirmacao, self.problemas
        );
        if self.fechadas > 0 {
            s.push_str(&format!(", {} fechada(s)", self.fechadas));
        }
        if self.consultas_maps > 0 {
            s.push_str(&format!(
                "; {} consulta(s) ao Google Maps",
                self.consultas_maps
            ));
        }
        if self.erros > 0 {
            s.push_str(&format!("; {} erro(s)", self.erros));
        }
        if !self.avisos.is_empty() {
            s.push_str(&format!(". Avisos: {}", self.avisos.join("; ")));
        }
        s
    }
}
