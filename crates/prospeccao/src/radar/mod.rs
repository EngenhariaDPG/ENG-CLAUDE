//! Raio-X de oportunidades (2.12, ADR 0021): o radar comercial do painel.
//!
//! Junta três coisas para sugerir oportunidades de negócio:
//! - **notícias**: o Eng lê o Google Notícias (buscas montadas a partir do catálogo, da região do
//!   escritório e dos principais clientes) e os feeds RSS/Atom que o engenheiro cadastrar;
//! - **o catálogo de serviços** e os temas do Raio-X (vasos de pressão, climatização, obras…);
//! - **clientes e leads**, inclusive o que o Raio-X de cada um já descobriu (temas e serviços indicados).
//!
//! Duas camadas, como o Raio-X do cliente: **regras** (sempre — temas pelas palavras, empresas e leads
//! citados pelo nome, região) e **IA local** (opcional — confere se a notícia abre uma oportunidade de
//! verdade, escolhe o serviço do catálogo e o cliente/lead, dá a nota e o motivo; o que não bater com o
//! catálogo ou com os candidatos é descartado). Também sugere oportunidades só com os dados do Eng
//! (serviço relacionado ao que o cliente já comprou, lead quente sem contato, cliente parado).
//!
//! O engenheiro aceita (vira oportunidade no funil ou tarefa) ou descarta; o descarte não volta e pesa
//! contra o tema nas próximas notícias.

use crate::raio_x::{ServicoCatalogo, TEMAS};
use chrono::{DateTime, Duration, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::texto::normalizar;
use eng_sistema::config::Config;
use eng_sistema::db::{auditar, hoje, obrigatorio, Db};
use eng_sistema::ia::{Esquema, Ia};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::types::Json;
use sqlx::FromRow;
use std::collections::HashMap;
use ts_rs::TS;

mod analise;
mod feeds;
// F26-R06: o relatório de funcionamento testa as buscas do radar sem guardar as notícias
pub use feeds::sondar as sondar_feeds;
mod repositorio;
mod sugestoes;
#[cfg(test)]
mod testes;

pub use analise::*;
use eng_plataforma::Repositorio;
pub use feeds::*;
use repositorio::{ApoioRadar, FontesDoRadar, Noticias, NovaSugestao, Sugestoes};
pub use sugestoes::*;

// ===================================================================== modelo

/// Fonte de notícias cadastrada pelo engenheiro (feed RSS ou palavras de busca).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
#[ts(rename = "FonteRadar")]
pub struct Fonte {
    /// Identificador no banco.
    pub id: i64,
    /// Nome da fonte.
    pub nome: String,
    /// `rss` (feed) ou `busca` (palavras no Google Notícias)
    pub tipo: String,
    /// Endereço (rua, número, complemento).
    pub endereco: String,
    /// Ligada.
    pub ativo: bool,
}

/// O que a tela manda para cadastrar ou editar uma fonte.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(optional_fields = nullable)]
pub struct DadosFonte {
    /// Nome da fonte.
    pub nome: String,
    /// `rss` ou `busca`
    pub tipo: String,
    /// Endereço (rua, número, complemento).
    pub endereco: String,
    /// Ligada (padrão: sim)
    #[serde(default = "sim")]
    #[ts(optional = nullable, as = "Option<Option<bool>>")]
    pub ativo: bool,
}
fn sim() -> bool {
    true
}

/// Notícia coletada e, depois da análise, com os temas e a pontuação.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
#[ts(rename = "NoticiaRadar")]
pub struct Noticia {
    /// Identificador no banco.
    pub id: i64,
    /// Endereço da notícia.
    pub url: String,
    /// Título.
    pub titulo: String,
    /// Resumo.
    pub resumo: Option<String>,
    /// Veículo.
    pub veiculo: Option<String>,
    /// Busca ou feed que trouxe a notícia.
    pub origem: Option<String>,
    /// Data de publicação.
    pub publicada_em: Option<NaiveDateTime>,
    /// Quando foi coletada.
    pub coletada_em: NaiveDateTime,
    /// Quando foi analisada.
    pub analisada_em: Option<NaiveDateTime>,
    /// Temas encontrados.
    #[ts(as = "Vec<String>")]
    pub temas: Json<Vec<String>>,
    /// Pontuação (0–100)
    pub pontos: i32,
}

/// Oportunidade sugerida pelo Raio-X (de uma notícia ou dos dados do Eng).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
#[ts(rename = "SugestaoRadar")]
pub struct Sugestao {
    /// Identificador no banco.
    pub id: i64,
    /// `noticia` ou `dados` (dos dados do Eng)
    pub origem: String,
    /// Título da sugestão.
    pub titulo: String,
    /// Por que é uma oportunidade.
    pub motivo: String,
    /// O que fazer primeiro.
    pub primeiro_passo: Option<String>,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Nome do serviço (para mostrar).
    pub servico_nome: Option<String>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Nome da empresa (para mostrar).
    pub empresa_nome: Option<String>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Nome do lead (para mostrar).
    pub lead_nome: Option<String>,
    /// Tema do Raio-X.
    pub tema: Option<String>,
    /// Aderência (0–100)
    pub aderencia: i32,
    /// Quem sugeriu: `regras` ou `ia`
    pub feita_por: String,
    /// Nova, aceita ou descartada.
    pub situacao: String,
    /// Por que foi descartada.
    pub motivo_descarte: Option<String>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Tarefa da agenda (id).
    pub tarefa_id: Option<i64>,
    /// Notícia (id).
    pub noticia_id: Option<i64>,
    /// Título da notícia.
    pub noticia_titulo: Option<String>,
    /// Endereço da notícia.
    pub noticia_url: Option<String>,
    /// Veículo da notícia.
    pub noticia_veiculo: Option<String>,
    /// Data da notícia.
    pub noticia_data: Option<NaiveDateTime>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
}

/// Uma busca de notícias (automática ou cadastrada).
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
#[ts(rename = "BuscaRadar")]
pub struct Busca {
    /// As palavras da busca.
    pub texto: String,
    /// por que esta busca existe ("catálogo: PMOC", "cliente", "cadastrada")
    pub motivo: String,
    /// rss: endereço do feed; busca: vai para o Google Notícias
    pub rss: Option<String>,
}

/// O que uma rodada do Raio-X fez.
#[derive(Debug, Clone, Serialize, Default, TS)]
#[ts(rename = "ResumoRadar")]
pub struct Resumo {
    /// Buscas feitas.
    pub buscas: usize,
    /// Notícias novas guardadas.
    pub noticias_novas: usize,
    /// Notícias analisadas.
    pub analisadas: usize,
    /// Sugestões novas.
    pub sugestoes_novas: usize,
    /// Notícias analisadas pela IA.
    pub com_ia: usize,
    /// Erros.
    pub erros: Vec<String>,
}

// ===================================================================== região e buscas

const ESTADOS: &[(&str, &str)] = &[
    ("AC", "Acre"),
    ("AL", "Alagoas"),
    ("AP", "Amapá"),
    ("AM", "Amazonas"),
    ("BA", "Bahia"),
    ("CE", "Ceará"),
    ("DF", "Distrito Federal"),
    ("ES", "Espírito Santo"),
    ("GO", "Goiás"),
    ("MA", "Maranhão"),
    ("MT", "Mato Grosso"),
    ("MS", "Mato Grosso do Sul"),
    ("MG", "Minas Gerais"),
    ("PA", "Pará"),
    ("PB", "Paraíba"),
    ("PR", "Paraná"),
    ("PE", "Pernambuco"),
    ("PI", "Piauí"),
    ("RJ", "Rio de Janeiro"),
    ("RN", "Rio Grande do Norte"),
    ("RS", "Rio Grande do Sul"),
    ("RO", "Rondônia"),
    ("RR", "Roraima"),
    ("SC", "Santa Catarina"),
    ("SP", "São Paulo"),
    ("SE", "Sergipe"),
    ("TO", "Tocantins"),
];

/// Nome do estado pela UF.
pub fn nome_estado(uf: &str) -> Option<&'static str> {
    ESTADOS
        .iter()
        .find(|(u, _)| u.eq_ignore_ascii_case(uf.trim()))
        .map(|(_, n)| *n)
}

/// Endereço do Google Notícias (RSS) para uma busca.
pub fn url_busca(texto: &str) -> String {
    reqwest::Url::parse_with_params(
        "https://news.google.com/rss/search",
        &[
            ("q", format!("{texto} when:30d")),
            ("hl", "pt-BR".into()),
            ("gl", "BR".into()),
            ("ceid", "BR:pt-419".into()),
        ],
    )
    .map(|u| u.to_string())
    .unwrap_or_default()
}

/// Temas do Raio-X que importam para este escritório (algum serviço do tema está no catálogo), mais
/// "crescimento" (expansão e inauguração abrem obra, laudo e licença em qualquer setor).
fn temas_do_catalogo(catalogo: &[ServicoCatalogo]) -> Vec<&'static crate::raio_x::Tema> {
    TEMAS
        .iter()
        .filter(|t| catalogo.iter().any(|s| atende(s, t)))
        .collect()
}

/// O serviço atende o tema (mesma regra do Raio-X).
fn atende(s: &ServicoCatalogo, t: &crate::raio_x::Tema) -> bool {
    crate::raio_x::atende(s, t.codigo)
}

/// Buscas automáticas (temas do catálogo × região, principais clientes) e as cadastradas.
pub async fn buscas(db: &Db) -> Resultado<Vec<Busca>> {
    let esc = eng_base::escritorio::ver(db).await?;
    let cidade = esc.cidade.clone().filter(|c| !c.trim().is_empty());
    let estado = esc.uf.as_deref().and_then(nome_estado);
    let catalogo = crate::raio_x::catalogo(db).await?;
    let mut out: Vec<Busca> = Vec::new();
    // 1) as fontes do engenheiro primeiro (o limite de buscas nunca corta o que ele cadastrou)
    for f in fontes(db).await?.into_iter().filter(|f| f.ativo) {
        out.push(match f.tipo.as_str() {
            "rss" => Busca {
                texto: f.nome.clone(),
                motivo: "fonte cadastrada".into(),
                rss: Some(f.endereco.clone()),
            },
            _ => Busca {
                texto: f.endereco.clone(),
                motivo: format!("busca cadastrada: {}", f.nome),
                rss: None,
            },
        });
    }
    // 2) principais clientes (mais oportunidades no último ano)
    let clientes = ApoioRadar::principais_clientes(db).await?;
    for (n, cid) in clientes {
        if chave_nome(&n).len() >= 5 {
            // com a cidade do cliente: "Hospital São Lucas" sozinho traz os de todo o Brasil
            let nome = nome_sem_sufixo(&n);
            let cid = cid.filter(|c| !normalizar(&nome).contains(&normalizar(c)));
            out.push(Busca {
                texto: match cid {
                    Some(c) => format!("\"{nome}\" \"{c}\""),
                    None => format!("\"{nome}\""),
                },
                motivo: "cliente".into(),
                rss: None,
            });
        }
    }
    // 3) os temas do catálogo na cidade e no estado do escritório
    for t in temas_do_catalogo(&catalogo) {
        // as duas primeiras palavras do tema que não são siglas de norma
        let palavras: Vec<&str> = t
            .palavras
            .iter()
            .copied()
            .filter(|p| !p.starts_with("nr") && !PALAVRAS_FRACAS.contains(p))
            .take(2)
            .collect();
        for p in palavras {
            if let Some(c) = &cidade {
                out.push(Busca {
                    texto: format!("\"{p}\" \"{c}\""),
                    motivo: format!("tema: {}", t.rotulo),
                    rss: None,
                });
            }
            if let Some(e) = estado {
                out.push(Busca {
                    texto: format!("\"{p}\" \"{e}\""),
                    motivo: format!("tema: {}", t.rotulo),
                    rss: None,
                });
            }
        }
    }
    // 4) investimento na região (nova fábrica, ampliação), que serve a qualquer serviço do catálogo
    for (p, onde) in [
        ("investimento", cidade.as_deref()),
        ("nova fábrica", estado),
        ("ampliação", cidade.as_deref()),
    ] {
        if let Some(o) = onde {
            out.push(Busca {
                texto: format!("\"{p}\" \"{o}\""),
                motivo: "investimento na região".into(),
                rss: None,
            });
        }
    }
    let mut vistos = std::collections::HashSet::new();
    out.retain(|b| vistos.insert((b.texto.to_lowercase(), b.rss.clone())));
    out.truncate(40);
    Ok(out)
}

/// "Construtora Horizonte Ltda" → "Construtora Horizonte" (a notícia não escreve o tipo de sociedade).
pub fn nome_sem_sufixo(nome: &str) -> String {
    let mut n = nome.split(" - ").next().unwrap_or(nome).trim().to_string();
    loop {
        let baixo = n.to_lowercase();
        let Some(corte) = [
            " ltda.", " ltda", " s/a", " s.a.", " s.a", " sa", " me", " epp", " eireli",
        ]
        .iter()
        .find(|s| baixo.ends_with(*s))
        .map(|s| n.len() - s.len()) else {
            break;
        };
        n.truncate(corte);
        n = n.trim_end_matches([',', ' ']).to_string();
    }
    n
}

const ULTIMA: &str = "radar.ultima_rodada";

/// A rodada completa: coletar, analisar (IA nas 12 melhores) e os dados do Eng.
pub async fn atualizar(
    db: &Db,
    cfg: &Config,
    ia: Option<&Ia>,
    com_noticias: bool,
) -> Resultado<Resumo> {
    let mut r = Resumo::default();
    if com_noticias {
        if let Err(e) = coletar(db, &mut r).await {
            r.erros.push(e.to_string());
        }
    }
    analisar(db, cfg, ia, 12, &mut r).await?;
    sugestoes_dos_dados(db, &mut r).await?;
    eng_sistema::parametros::gravar(db, ULTIMA, &eng_sistema::db::agora().to_string()).await?;
    Ok(r)
}

/// Já passou o intervalo desde a última rodada automática?
pub async fn vencido(db: &Db, horas: i64) -> Resultado<bool> {
    let v = eng_sistema::parametros::ler(db, ULTIMA).await?;
    Ok(
        match v.and_then(|s| NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S%.f").ok()) {
            Some(t) => eng_sistema::db::agora() - t > Duration::hours(horas),
            None => true,
        },
    )
}

// ===================================================================== telas

/// As sugestões numa situação.
pub async fn listar(
    db: &Db,
    situacao: Option<String>,
    limite: Option<i64>,
) -> Resultado<Vec<Sugestao>> {
    let s = situacao.unwrap_or_else(|| "nova".into());
    if !["nova", "aceita", "descartada"].contains(&s.as_str()) {
        return Err(Erro::validacao("situacao", "Situação inválida"));
    }
    Sugestoes::listar(db, &s, limite.unwrap_or(100).clamp(1, 500)).await
}

/// Uma sugestão.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Sugestao> {
    Sugestoes::buscar(db, id).await
}

/// As últimas notícias coletadas.
pub async fn noticias(db: &Db, limite: i64) -> Resultado<Vec<Noticia>> {
    Noticias::recentes(db, limite.clamp(1, 500)).await
}

/// Aceita: vira oportunidade no funil (precisa de empresa) ou tarefa na agenda.
pub async fn aceitar(db: &Db, id: i64, acao: &str) -> Resultado<Sugestao> {
    let s = buscar(db, id).await?;
    if s.situacao != "nova" {
        return Err(Erro::Regra("Esta sugestão já foi decidida".into()));
    }
    let mut descricao = s.motivo.clone();
    if let Some(p) = &s.primeiro_passo {
        descricao.push_str(&format!("\nPrimeiro passo: {p}"));
    }
    if let Some(u) = &s.noticia_url {
        descricao.push_str(&format!("\nNotícia: {u}"));
    }
    if acao != "oportunidade" && acao != "tarefa" {
        return Err(Erro::validacao("acao", "Escolha oportunidade ou tarefa"));
    }
    // reserva a sugestão antes de criar (dois cliques não criam duas oportunidades)
    if !Sugestoes::reservar(db, id).await? {
        return Err(Erro::Regra("Esta sugestão já foi decidida".into()));
    }
    let criado: Resultado<(Option<i64>, Option<i64>)> = async {
        Ok(match acao {
            "oportunidade" => {
                let Some(empresa_id) = s.empresa_id else {
                    return Err(Erro::Regra(if s.lead_id.is_some() {
                        "É um lead: converta em empresa na tela do lead (o funil precisa da empresa) ou crie uma tarefa".into()
                    } else {
                        "Sem empresa ligada: crie uma tarefa ou cadastre a empresa primeiro".into()
                    }));
                };
                let o = eng_crm::crm::op_criar(
                    db,
                    eng_crm::crm::DadosOportunidade {
                        empresa_id,
                        titulo: s.titulo.chars().take(200).collect(),
                        servico_id: s.servico_id,
                        origem_comercial: Some(eng_crm::crm::OrigemComercial::Outro),
                        origem_detalhe: Some("Raio-X de oportunidades".into()),
                        ..Default::default()
                    },
                )
                .await?;
                eng_crm::crm::atividade_registrar(
                    db,
                    eng_crm::crm::NovaAtividade {
                        empresa_id,
                        oportunidade_id: Some(o.id),
                        projeto_id: None,
                        tipo: Some(eng_crm::crm::TipoAtividade::Nota),
                        descricao: format!("Raio-X de oportunidades: {descricao}"),
                        data: None,
                        concluida: Some(true),
                        proxima_atividade_em: None,
                    },
                )
                .await?;
                (Some(o.id), None)
            }
            "tarefa" => {
                let mut titulo = s.titulo.clone();
                if let Some(l) = &s.lead_nome {
                    if !titulo.contains(l.as_str()) {
                        titulo = format!("{titulo} ({l})");
                    }
                }
                let t = eng_base::agenda::criar(
                    db,
                    eng_base::agenda::DadosTarefa {
                        titulo: titulo.chars().take(200).collect(),
                        descricao: Some(descricao),
                        data: None,
                        prioridade: Some(2),
                        empresa_id: s.empresa_id,
                        oportunidade_id: None,
                    },
                )
                .await?;
                (None, Some(t.id))
            }
            _ => unreachable!("ação conferida acima"),
        })
    }
    .await;
    let (oportunidade_id, tarefa_id) = match criado {
        Ok(x) => x,
        Err(e) => {
            Sugestoes::devolver(db, id).await?;
            return Err(e);
        }
    };
    let mut tx = db.begin().await?;
    Sugestoes::ligar_criados(&mut tx, id, oportunidade_id, tarefa_id).await?;
    auditar(
        &mut tx,
        "radar_sugestao",
        id,
        "aceitar",
        None::<&()>,
        Some(&json!({ "acao": acao, "oportunidade_id": oportunidade_id, "tarefa_id": tarefa_id })),
    )
    .await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// Descarta a sugestão (pesa contra o tema nas próximas)
pub async fn descartar(db: &Db, id: i64, motivo: Option<String>) -> Resultado<Sugestao> {
    let mut tx = db.begin().await?;
    let motivo_curto =
        eng_sistema::db::opcional(&motivo).map(|m| m.chars().take(200).collect::<String>());
    if !Sugestoes::descartar(&mut tx, id, motivo_curto.as_deref()).await? {
        return Err(Erro::Regra("Esta sugestão já foi decidida".into()));
    }
    auditar(
        &mut tx,
        "radar_sugestao",
        id,
        "descartar",
        None::<&()>,
        Some(&json!({ "motivo": motivo })),
    )
    .await?;
    tx.commit().await?;
    buscar(db, id).await
}

/// As fontes cadastradas.
pub async fn fontes(db: &Db) -> Resultado<Vec<Fonte>> {
    FontesDoRadar::listar(db).await
}

/// Cadastra ou edita uma fonte.
pub async fn fonte_salvar(db: &Db, id: Option<i64>, d: DadosFonte) -> Resultado<Vec<Fonte>> {
    let nome = obrigatorio("nome", "Nome", &d.nome)?;
    let endereco = obrigatorio("endereco", "Endereço ou palavras", &d.endereco)?;
    match d.tipo.as_str() {
        "rss" if !(endereco.starts_with("http://") || endereco.starts_with("https://")) => {
            return Err(Erro::validacao(
                "endereco",
                "Endereço do feed começa com http:// ou https://",
            ));
        }
        "rss" | "busca" => {}
        _ => return Err(Erro::validacao("tipo", "Escolha feed RSS ou busca")),
    }
    let mut tx = db.begin().await?;
    let id = match id {
        Some(id) => {
            FontesDoRadar::atualizar(&mut tx, id, &nome, &d.tipo, &endereco, d.ativo).await?;
            auditar(
                &mut tx,
                "radar_fonte",
                id,
                "editar",
                None::<&()>,
                Some(&json!({ "nome": nome })),
            )
            .await?;
            id
        }
        None => {
            let id = FontesDoRadar::inserir(&mut tx, &nome, &d.tipo, &endereco, d.ativo).await?;
            auditar(
                &mut tx,
                "radar_fonte",
                id,
                "criar",
                None::<&()>,
                Some(&json!({ "nome": nome })),
            )
            .await?;
            id
        }
    };
    let _ = id;
    tx.commit().await?;
    fontes(db).await
}

/// Arquiva a fonte.
pub async fn fonte_arquivar(db: &Db, id: i64) -> Resultado<Vec<Fonte>> {
    FontesDoRadar::arquivar(db, id).await?;
    fontes(db).await
}

/// O que a tela "Fontes e palavras" mostra.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "ConfiguracaoRadar")]
pub struct Configuracao {
    /// buscas que a próxima rodada vai fazer (automáticas e cadastradas)
    pub buscas: Vec<Busca>,
    /// fontes cadastradas pelo engenheiro
    pub fontes: Vec<Fonte>,
    /// quando rodou pela última vez (texto do parâmetro)
    pub ultima_rodada: Option<String>,
    /// notícias guardadas
    pub noticias: i64,
    /// notícias coletadas nos últimos 7 dias
    pub noticias_semana: i64,
}

/// O que a tela de configuração mostra: as buscas automáticas e as cadastradas.
pub async fn configuracao(db: &Db) -> Resultado<Configuracao> {
    let ultima = eng_sistema::parametros::ler(db, ULTIMA).await?;
    let total = Noticias::totais(db).await?;
    Ok(Configuracao {
        buscas: buscas(db).await?,
        fontes: fontes(db).await?,
        ultima_rodada: ultima,
        noticias: total.0,
        noticias_semana: total.1,
    })
}
