//! Processos da empresa pelo Diário de Justiça Eletrônico Nacional (API Comunica do PJe, pública,
//! sem chave): as publicações dos últimos dois anos em que a empresa é parte, buscadas pelo nome.
//!
//! A API só responde de dentro do Brasil (de fora dá 403 do CloudFront): no computador do
//! escritório funciona; fora dele a consulta fica "bloqueado".
//!
//! LGPD: o Eng não guarda o texto das publicações nem o nome de ninguém. Fica a contagem de
//! processos por tribunal, se a empresa é autora ou ré, e os assuntos de interesse que aparecem
//! no texto (acidente de trabalho, insalubridade, recuperação judicial…).

use super::{evidencia, Alvo, Extras};
use chrono::{Duration, NaiveDate};
use eng_plataforma::texto::normalizar;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const API: &str = "https://comunicaapi.pje.jus.br/api/v1/comunicacao";
const PAGINAS: u32 = 3;

/// Assuntos procurados no texto: (palavras normalizadas, como aparece na evidência, tema, risco).
const ASSUNTOS: [(&[&str], &str, Option<&str>, bool); 8] = [
    (
        &[
            "acidente de trabalho",
            "acidente do trabalho",
            "acidente tipico",
        ],
        "acidente de trabalho",
        Some("seguranca_trabalho"),
        false,
    ),
    (
        &["insalubridade"],
        "insalubridade",
        Some("seguranca_trabalho"),
        false,
    ),
    (
        &["periculosidade"],
        "periculosidade",
        Some("seguranca_trabalho"),
        false,
    ),
    (
        &["trabalho em altura", "nr-35", "nr 35"],
        "trabalho em altura",
        Some("trabalho_altura"),
        false,
    ),
    (
        &["nr-12", "nr 12", "prensa"],
        "máquina (NR-12)",
        Some("maquinas"),
        false,
    ),
    (
        &["nr-10", "choque eletrico", "descarga eletrica"],
        "eletricidade (NR-10)",
        Some("eletricidade"),
        false,
    ),
    (
        &["recuperacao judicial", "falencia"],
        "recuperação judicial ou falência",
        None,
        true,
    ),
    (&["execucao fiscal"], "execução fiscal", None, true),
];

/// Uma publicação em que a empresa é parte (só o que o Eng guarda).
#[derive(Debug, Clone, PartialEq)]
pub struct Publicacao {
    /// Número do processo.
    pub processo: String,
    /// Sigla do tribunal (TRT3, TJMG…).
    pub tribunal: String,
    /// Classe processual.
    pub classe: Option<String>,
    /// Data da disponibilização.
    pub data: Option<NaiveDate>,
    /// A empresa é ré (polo passivo).
    pub re: bool,
    /// Índices dos [`ASSUNTOS`] que aparecem no texto.
    pub assuntos: Vec<usize>,
    /// Link da publicação.
    pub link: Option<String>,
}

/// O nome para comparar partes: sem acento, sem pontuação e sem o tipo de sociedade.
pub fn chave_parte(nome: &str) -> String {
    let n = normalizar(nome);
    let palavras: Vec<&str> = n
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| {
            !p.is_empty()
                && ![
                    "ltda", "me", "epp", "eireli", "sa", "s", "a", "cia", "limitada",
                ]
                .contains(p)
        })
        .collect();
    palavras.join(" ")
}

fn tirar_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut dentro = false;
    for c in s.chars() {
        match c {
            '<' => dentro = true,
            '>' => {
                dentro = false;
                out.push(' ');
            }
            _ if !dentro => out.push(c),
            _ => {}
        }
    }
    out
}

/// As publicações da resposta em que a empresa (pela razão social) é parte.
pub fn ler(v: &Value, razao_social: &str) -> Vec<Publicacao> {
    let alvo = chave_parte(razao_social);
    if alvo.is_empty() {
        return vec![];
    }
    v["items"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    let parte = x["destinatarios"]
                        .as_array()?
                        .iter()
                        .find(|d| d["nome"].as_str().is_some_and(|n| chave_parte(n) == alvo))?;
                    let texto = normalizar(&tirar_html(x["texto"].as_str().unwrap_or("")));
                    let assuntos = ASSUNTOS
                        .iter()
                        .enumerate()
                        .filter(|(_, (p, ..))| p.iter().any(|p| texto.contains(p)))
                        .map(|(i, _)| i)
                        .collect();
                    Some(Publicacao {
                        processo: x["numeroprocessocommascara"]
                            .as_str()
                            .or(x["numero_processo"].as_str())?
                            .to_string(),
                        tribunal: x["siglaTribunal"].as_str().unwrap_or("").to_string(),
                        classe: x["nomeClasse"].as_str().map(String::from),
                        data: x["data_disponibilizacao"]
                            .as_str()
                            .or(x["datadisponibilizacao"].as_str())
                            .and_then(|d| d.get(..10))
                            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()),
                        re: parte["polo"].as_str() == Some("P"),
                        assuntos,
                        link: x["link"].as_str().map(String::from),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn e_trabalhista(tribunal: &str) -> bool {
    tribunal.starts_with("TRT") || tribunal == "TST"
}

/// As evidências: o resumo dos processos e uma por assunto de interesse.
pub fn evidencias(pubs: &[Publicacao], desde: NaiveDate) -> Vec<super::Evidencia> {
    let processos: BTreeMap<&str, &Publicacao> =
        pubs.iter().map(|p| (p.processo.as_str(), p)).collect();
    if processos.is_empty() {
        return vec![];
    }
    let trab = processos
        .values()
        .filter(|p| e_trabalhista(&p.tribunal))
        .count();
    let re = processos.values().filter(|p| p.re).count();
    let tribunais: BTreeSet<&str> = processos.values().map(|p| p.tribunal.as_str()).collect();
    let mut v = vec![evidencia(
        "djen",
        format!(
            "{} processo(s) com publicação no Diário de Justiça desde {} ({}), {} trabalhista(s); ré em {}",
            processos.len(),
            desde.format("%m/%Y"),
            tribunais.into_iter().collect::<Vec<_>>().join(", "),
            trab,
            re
        ),
        "media",
        Some("https://comunica.pje.jus.br/".into()),
    )];
    v[0].data = pubs.iter().filter_map(|p| p.data).max();
    for (i, (_, nome, tema, risco)) in ASSUNTOS.iter().enumerate() {
        let com: Vec<&Publicacao> = pubs.iter().filter(|p| p.assuntos.contains(&i)).collect();
        let Some(ultima) = com.iter().max_by_key(|p| p.data) else {
            continue;
        };
        let n: BTreeSet<&str> = com.iter().map(|p| p.processo.as_str()).collect();
        let mut e = evidencia(
            "djen",
            format!(
                "Publicação de processo {}({}, {}) fala em {nome}{}",
                if e_trabalhista(&ultima.tribunal) {
                    "trabalhista "
                } else {
                    ""
                },
                ultima.tribunal,
                ultima
                    .data
                    .map(|d| d.format("%d/%m/%Y").to_string())
                    .unwrap_or_default(),
                if n.len() > 1 {
                    format!(" (em {} processos)", n.len())
                } else {
                    String::new()
                }
            ),
            "forte",
            ultima.link.clone(),
        );
        e.tema = tema.map(String::from);
        e.risco = *risco;
        e.data = ultima.data;
        v.push(e);
    }
    v
}

/// Busca as publicações pelo nome da empresa (razão social), nos últimos dois anos.
pub async fn coletar(http: &reqwest::Client, alvo: &Alvo, x: &mut Extras) {
    let nome = alvo.razao_social.trim();
    if nome.is_empty() {
        return x.consulta("djen", "pulado", "Empresa sem razão social");
    }
    let hoje = eng_sistema::db::agora().date();
    let desde = hoje - Duration::days(730);
    let mut pubs = Vec::new();
    for pagina in 1..=PAGINAS {
        let r = http
            .get(API)
            .query(&[
                ("nomeParte", nome.to_string()),
                ("dataDisponibilizacaoInicio", desde.to_string()),
                ("dataDisponibilizacaoFim", hoje.to_string()),
                ("pagina", pagina.to_string()),
                ("itensPorPagina", "100".to_string()),
            ])
            .timeout(std::time::Duration::from_secs(40))
            .send()
            .await;
        let r = match r {
            Ok(r) => r,
            Err(e) => return x.consulta("djen", "falhou", e.without_url().to_string()),
        };
        match r.status().as_u16() {
            200 => {}
            403 => {
                return x.consulta(
                    "djen",
                    "bloqueado",
                    "O Diário de Justiça só responde de dentro do Brasil",
                )
            }
            429 => {
                return x.consulta(
                    "djen",
                    "bloqueado",
                    "Limite de consultas do Diário de Justiça; tente em 1 minuto",
                )
            }
            s => return x.consulta("djen", "falhou", format!("O DJEN respondeu {s}")),
        }
        let v: Value = match r.json().await {
            Ok(v) => v,
            Err(e) => return x.consulta("djen", "falhou", e.without_url().to_string()),
        };
        let n = v["items"].as_array().map(Vec::len).unwrap_or(0);
        pubs.extend(ler(&v, nome));
        if n < 100 {
            break;
        }
        // a API pede no máximo uma consulta por segundo
        tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    }
    let ev = evidencias(&pubs, desde);
    if ev.is_empty() {
        return x.consulta(
            "djen",
            "nada",
            "Nenhuma publicação no Diário de Justiça nos últimos 2 anos",
        );
    }
    let processos: BTreeSet<&str> = pubs.iter().map(|p| p.processo.as_str()).collect();
    x.consulta("djen", "ok", format!("{} processo(s)", processos.len()));
    x.evidencias.extend(ev);
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_a_empresa_como_parte_e_assuntos_sem_nomes() {
        // campos da API (lidos pelo robô público vbarcelosbt/API_DJEN; a API não responde de fora do Brasil)
        let v = serde_json::json!({"count": 3, "items": [
            {"id": 1, "numero_processo": "00100001220245030036", "numeroprocessocommascara": "0010000-12.2024.5.03.0036",
             "siglaTribunal": "TRT3", "nomeClasse": "AÇÃO TRABALHISTA - RITO ORDINÁRIO", "data_disponibilizacao": "2026-03-10",
             "texto": "<p>Reclamante JOÃO DA SILVA pede adicional de <b>insalubridade</b> e indenização por acidente de trabalho</p>",
             "link": "https://pje.trt3.jus.br/x", "destinatarios": [{"nome": "JOÃO DA SILVA", "polo": "A"},
             {"nome": "TRANSMOVIMENTO LTDA", "polo": "P"}]},
            {"id": 2, "numero_processo": "50000001020258130145", "siglaTribunal": "TJMG", "data_disponibilizacao": "2025-05-02",
             "texto": "Cumprimento de sentença", "destinatarios": [{"nome": "Transmovimento Ltda.", "polo": "A"}]},
            {"id": 3, "numero_processo": "1", "siglaTribunal": "TJSP", "texto": "recuperação judicial",
             "destinatarios": [{"nome": "TRANSMOVIMENTO SERVICOS SA", "polo": "P"}]}
        ]});
        let p = ler(&v, "TRANSMOVIMENTO LTDA");
        assert_eq!(p.len(), 2, "o terceiro é outra empresa");
        assert!(p[0].re && !p[1].re);
        let ev = evidencias(&p, NaiveDate::from_ymd_opt(2024, 11, 6).unwrap());
        assert_eq!(
            ev[0].fato,
            "2 processo(s) com publicação no Diário de Justiça desde 11/2024 (TJMG, TRT3), 1 trabalhista(s); ré em 1"
        );
        assert_eq!(
            ev[1].fato,
            "Publicação de processo trabalhista (TRT3, 10/03/2026) fala em acidente de trabalho"
        );
        assert_eq!(ev[1].tema.as_deref(), Some("seguranca_trabalho"));
        assert_eq!(
            ev[2].fato,
            "Publicação de processo trabalhista (TRT3, 10/03/2026) fala em insalubridade"
        );
        assert_eq!(ev.len(), 3);
        assert!(
            ev.iter().all(|e| !e.fato.contains("JOÃO")),
            "sem nomes de pessoas"
        );
    }
}
