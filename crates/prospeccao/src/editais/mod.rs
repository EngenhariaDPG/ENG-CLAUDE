//! Editais abertos (ADR 0033, fase 4 do Eng como apoiador de vendas): as licitações com proposta
//! aberta no PNCP (Lei 14.133, todo o país) cujo objeto fala dos serviços do escritório. A busca
//! roda em segundo plano pelas UFs e modalidades escolhidas e guarda o que casa com as palavras;
//! você marca interesse (vira oportunidade com origem "licitação", com o órgão cadastrado) ou
//! descarta. O que você decidiu nunca é apagado; o resto do cache é refeito a cada busca.

pub mod repositorio;

use crate::receita;
use chrono::{Duration, NaiveDate, NaiveDateTime};
use eng_crm::crm::{self, DadosOportunidade, OrigemComercial};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_plataforma::tempo::data_br;
use eng_plataforma::texto::normalizar;
use eng_sistema::db::{self, auditar, Db};
use eng_sistema::parametros;
use futures_util::StreamExt;
use repositorio::{Editais, EditalNovo};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json;
use sqlx::FromRow;
use ts_rs::TS;

/// A consulta de contratações com proposta aberta do PNCP.
const PROPOSTAS: &str = "https://pncp.gov.br/api/consulta/v1/contratacoes/proposta";
/// Linhas por página (o máximo da API).
const POR_PAGINA: u32 = 50;
/// Páginas por UF e modalidade, no máximo (2.000 editais).
const MAX_PAGINAS: u32 = 40;
/// Onde a configuração fica guardada (parâmetros do banco).
const CHAVE_CONFIG: &str = "editais_config";

/// O que buscar: UFs, modalidades, palavras e até quantos dias à frente.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[serde(default)]
pub struct ConfigEditais {
    /// UFs (siglas).
    pub ufs: Vec<String>,
    /// Modalidades do PNCP: 4 concorrência eletrônica, 5 concorrência presencial, 6 pregão
    /// eletrônico, 7 pregão presencial, 8 dispensa, 9 inexigibilidade.
    pub modalidades: Vec<i32>,
    /// Palavras no objeto (sem acento, sem diferença de maiúsculas).
    pub palavras: Vec<String>,
    /// Propostas que encerram até tantos dias à frente.
    pub dias: i64,
}

impl Default for ConfigEditais {
    fn default() -> Self {
        ConfigEditais {
            ufs: vec!["MG".into()],
            modalidades: vec![6, 8, 4],
            palavras: [
                "laudo",
                "nr-13",
                "nr 13",
                "nr-35",
                "linha de vida",
                "pmoc",
                "ar condicionado",
                "climatizacao",
                "vaso de pressao",
                "caldeira",
                "spda",
                "para-raios",
                "guindaste",
                "icamento",
                "ponte rolante",
                "inspecao de seguranca",
                "responsavel tecnico",
            ]
            .map(String::from)
            .to_vec(),
            dias: 60,
        }
    }
}

impl ConfigEditais {
    /// Confere: UFs válidas, modalidades conhecidas, palavras sem repetir, de 7 a 180 dias.
    pub fn conferir(mut self) -> Resultado<Self> {
        self.ufs = receita::validar_ufs(&self.ufs)?;
        if self.ufs.is_empty() {
            return Err(Erro::validacao("ufs", "Escolha ao menos uma UF"));
        }
        self.modalidades.retain(|m| (4..=9).contains(m));
        self.modalidades.sort_unstable();
        self.modalidades.dedup();
        if self.modalidades.is_empty() {
            return Err(Erro::validacao(
                "modalidades",
                "Escolha ao menos uma modalidade",
            ));
        }
        let mut palavras: Vec<String> = self
            .palavras
            .iter()
            .map(|p| normalizar(p.trim()))
            .filter(|p| p.chars().count() >= 3)
            .collect();
        palavras.sort();
        palavras.dedup();
        if palavras.is_empty() {
            return Err(Erro::validacao(
                "palavras",
                "Informe ao menos uma palavra (3 letras ou mais)",
            ));
        }
        self.palavras = palavras;
        self.dias = self.dias.clamp(7, 180);
        Ok(self)
    }
}

/// A configuração gravada (ou a padrão).
pub async fn config(db: &Db) -> Resultado<ConfigEditais> {
    Ok(parametros::ler(db, CHAVE_CONFIG)
        .await?
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default())
}

/// Grava a configuração.
pub async fn salvar_config(db: &Db, c: ConfigEditais) -> Resultado<ConfigEditais> {
    let c = c.conferir()?;
    let texto = serde_json::to_string(&c).map_err(|e| Erro::Io(e.to_string()))?;
    parametros::gravar(db, CHAVE_CONFIG, &texto).await?;
    Ok(c)
}

/// Um edital lido da API (antes de casar com as palavras).
#[derive(Debug, Clone, PartialEq)]
pub struct EditalLido {
    /// Número de controle do PNCP ("cnpj-1-000123/2026").
    pub numero: String,
    /// CNPJ do órgão.
    pub orgao_cnpj: String,
    /// Órgão.
    pub orgao: String,
    /// Município.
    pub municipio: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// Modalidade.
    pub modalidade: String,
    /// Objeto.
    pub objeto: String,
    /// Valor estimado.
    pub valor: Option<f64>,
    /// Encerramento das propostas.
    pub encerra_em: Option<NaiveDateTime>,
    /// Link do sistema de origem (portal da compra), se houver.
    pub link_origem: Option<String>,
}

/// Os editais de uma página da consulta.
pub fn ler_pagina(v: &Value) -> Vec<EditalLido> {
    let data = |s: &Value| {
        s.as_str()
            .and_then(|d| NaiveDateTime::parse_from_str(d.get(..19)?, "%Y-%m-%dT%H:%M:%S").ok())
    };
    v["data"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    Some(EditalLido {
                        numero: x["numeroControlePNCP"].as_str()?.to_string(),
                        orgao_cnpj: x["orgaoEntidade"]["cnpj"]
                            .as_str()
                            .unwrap_or("")
                            .to_string(),
                        orgao: x["orgaoEntidade"]["razaoSocial"]
                            .as_str()
                            .unwrap_or("")
                            .to_string(),
                        municipio: x["unidadeOrgao"]["municipioNome"]
                            .as_str()
                            .map(String::from),
                        uf: x["unidadeOrgao"]["ufSigla"].as_str().map(String::from),
                        modalidade: x["modalidadeNome"].as_str().unwrap_or("").to_string(),
                        objeto: x["objetoCompra"].as_str()?.trim().to_string(),
                        valor: x["valorTotalEstimado"].as_f64(),
                        encerra_em: data(&x["dataEncerramentoProposta"]),
                        link_origem: x["linkSistemaOrigem"]
                            .as_str()
                            .filter(|l| l.starts_with("http"))
                            .map(String::from),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// As palavras (já normalizadas) que aparecem no objeto começando uma palavra ("laudo" casa com
/// "laudos", mas "icamento" não casa com "medicamentos").
pub fn casar(objeto: &str, palavras: &[String]) -> Vec<String> {
    let o = normalizar(objeto);
    palavras
        .iter()
        .filter(|p| {
            o.match_indices(p.as_str()).any(|(i, _)| {
                o[..i]
                    .chars()
                    .next_back()
                    .is_none_or(|c| !c.is_alphanumeric())
            })
        })
        .cloned()
        .collect()
}

/// O link do edital no PNCP ("cnpj-1-000123/2026" → ".../editais/cnpj/2026/123").
pub fn link_pncp(numero: &str) -> Option<String> {
    let (antes, ano) = numero.split_once('/')?;
    let mut p = antes.split('-');
    let cnpj = p.next()?;
    let seq: i64 = p.nth(1)?.parse().ok()?;
    Some(format!(
        "https://pncp.gov.br/app/editais/{cnpj}/{ano}/{seq}"
    ))
}

/// O que a busca fez.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct ResultadoBuscaEditais {
    /// Editais abertos olhados.
    pub olhados: u32,
    /// Os que falam dos seus serviços.
    pub encontrados: u32,
    /// Destes, os que ainda não estavam na lista.
    pub novos: u32,
    /// Consultas que falharam (UF/modalidade/página).
    pub falhas: Vec<String>,
}

impl ResultadoBuscaEditais {
    /// O resultado em uma frase.
    pub fn texto(&self) -> String {
        let mut s = format!(
            "{} editais abertos olhados, {} falam dos seus serviços ({} novos)",
            self.olhados, self.encontrados, self.novos
        );
        if !self.falhas.is_empty() {
            s.push_str(&format!("; {} consulta(s) falharam", self.falhas.len()));
        }
        s
    }
}

/// Uma página da consulta (com uma nova tentativa).
async fn pagina(
    http: &reqwest::Client,
    uf: &str,
    modalidade: i32,
    ate: NaiveDate,
    n: u32,
) -> std::result::Result<Value, String> {
    let q = [
        ("dataFinal", ate.format("%Y%m%d").to_string()),
        ("codigoModalidadeContratacao", modalidade.to_string()),
        ("uf", uf.to_string()),
        ("pagina", n.to_string()),
        ("tamanhoPagina", POR_PAGINA.to_string()),
    ];
    let mut ultimo = String::new();
    for _ in 0..2 {
        match http.get(PROPOSTAS).query(&q).send().await {
            Ok(r) if r.status().is_success() => {
                return r.json().await.map_err(|e| e.without_url().to_string())
            }
            // sem conteúdo: nenhuma contratação nessa combinação
            Ok(r) if r.status().as_u16() == 204 => return Ok(Value::Null),
            Ok(r) => ultimo = format!("respondeu {}", r.status()),
            Err(e) => ultimo = e.without_url().to_string(),
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
    Err(ultimo)
}

/// [F26-R06] Pergunta ao PNCP a primeira página da primeira UF e modalidade configuradas, sem guardar nada (o
/// relatório de funcionamento). Devolve a frase do que veio.
pub async fn sondar(db: &Db) -> Resultado<String> {
    let cfg = config(db).await?.conferir()?;
    let (Some(uf), Some(modalidade)) = (cfg.ufs.first(), cfg.modalidades.first()) else {
        return Err(Erro::Regra("Licitações: escolha as UFs e as modalidades".into()));
    };
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(40))
        .user_agent(eng_sistema::navegador::AGENTE)
        .build()
        .map_err(|e| Erro::Io(e.to_string()))?;
    let v = pagina(&http, uf, *modalidade, db::hoje() + Duration::days(cfg.dias), 1)
        .await
        .map_err(|e| Erro::Regra(format!("PNCP: {e}")))?;
    let lidos = ler_pagina(&v).len();
    Ok(format!(
        "PNCP respondeu: {lidos} edital(is) na primeira página de {uf}, {} página(s) ao todo",
        v["totalPaginas"].as_u64().unwrap_or(if v.is_null() { 0 } else { 1 })
    ))
}

/// Busca os editais abertos em segundo plano e guarda os que casam com as palavras.
pub async fn buscar(db: &Db, t: &Trabalho) -> Resultado<ResultadoBuscaEditais> {
    let cfg = config(db).await?.conferir()?;
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(40))
        .user_agent(eng_sistema::navegador::AGENTE)
        .build()
        .map_err(|e| Erro::Io(e.to_string()))?;
    let ate = db::hoje() + Duration::days(cfg.dias);
    let combinacoes: Vec<(String, i32)> = cfg
        .ufs
        .iter()
        .flat_map(|u| cfg.modalidades.iter().map(move |m| (u.clone(), *m)))
        .collect();
    t.etapa("Consultando o PNCP", combinacoes.len() as u64, "consultas");
    let inicio = db::agora();
    let mut r = ResultadoBuscaEditais::default();
    for (uf, modalidade) in combinacoes {
        if t.cancelado() {
            return Ok(r);
        }
        // a primeira página diz quantas são; as outras vêm 4 de cada vez (o PNCP é lento)
        let primeira = match pagina(&http, &uf, modalidade, ate, 1).await {
            Ok(v) => v,
            Err(e) => {
                r.falhas.push(format!("{uf}/{modalidade}: {e}"));
                t.somar(1);
                continue;
            }
        };
        let total = (primeira["totalPaginas"].as_u64().unwrap_or(1) as u32).clamp(1, MAX_PAGINAS);
        processar_pagina(db, &primeira, &cfg.palavras, &mut r).await?;
        let resto: Vec<(u32, std::result::Result<Value, String>)> =
            futures_util::stream::iter(2..=total)
                .map(|n| {
                    let http = &http;
                    let uf = &uf;
                    async move { (n, pagina(http, uf, modalidade, ate, n).await) }
                })
                .buffer_unordered(4)
                .collect()
                .await;
        for (n, v) in resto {
            match v {
                Ok(v) => processar_pagina(db, &v, &cfg.palavras, &mut r).await?,
                Err(e) => r.falhas.push(format!("{uf}/{modalidade}/página {n}: {e}")),
            }
        }
        t.somar(1);
    }
    // busca completa e sem falha: o cache dos editais sem decisão passa a ser só o que ela viu
    if r.falhas.is_empty() && !t.cancelado() {
        Editais::limpar_nao_vistos(db, inicio).await?;
    }
    parametros::gravar(db, "editais_buscado_em", &db::agora().to_string()).await?;
    Ok(r)
}

/// Lê a página e guarda os editais que casam.
async fn processar_pagina(
    db: &Db,
    v: &Value,
    palavras: &[String],
    r: &mut ResultadoBuscaEditais,
) -> Resultado<()> {
    let lidos = ler_pagina(v);
    r.olhados += lidos.len() as u32;
    guardar(db, &lidos, palavras, r).await
}

/// Guarda os que casam com as palavras (o que você já decidiu fica como está).
async fn guardar(
    db: &Db,
    lidos: &[EditalLido],
    palavras: &[String],
    r: &mut ResultadoBuscaEditais,
) -> Resultado<()> {
    for e in lidos {
        let achou = casar(&e.objeto, palavras);
        if achou.is_empty() {
            continue;
        }
        r.encontrados += 1;
        let link = e.link_origem.clone().or_else(|| link_pncp(&e.numero));
        let novo = EditalNovo {
            numero: &e.numero,
            orgao_cnpj: &e.orgao_cnpj,
            orgao: &e.orgao,
            municipio: e.municipio.as_deref(),
            uf: e.uf.as_deref(),
            modalidade: &e.modalidade,
            objeto: &e.objeto,
            valor: e
                .valor
                .and_then(|v| Decimal::try_from(v).ok())
                .map(|v| v.round_dp(2)),
            encerra_em: e.encerra_em,
            link: link.as_deref(),
            palavras: &achou,
        };
        if Editais::gravar(db, &novo).await? {
            r.novos += 1;
        }
    }
    Ok(())
}

/// Um edital guardado.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Edital {
    /// Número de controle do PNCP.
    pub numero: String,
    /// CNPJ do órgão.
    pub orgao_cnpj: String,
    /// Órgão.
    pub orgao: String,
    /// Município.
    pub municipio: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// Modalidade.
    pub modalidade: String,
    /// Objeto.
    pub objeto: String,
    /// Valor estimado.
    #[ts(type = "string | null")]
    pub valor: Option<Decimal>,
    /// Encerramento das propostas.
    pub encerra_em: Option<NaiveDateTime>,
    /// Onde abrir.
    pub link: Option<String>,
    /// As palavras que casaram.
    #[ts(as = "Vec<String>")]
    pub palavras: Json<Vec<String>>,
    /// novo, interesse, descartado.
    pub situacao: String,
    /// Oportunidade criada (id).
    pub oportunidade_id: Option<i64>,
    /// Código da oportunidade.
    pub oportunidade_codigo: Option<String>,
    /// Por que descartou.
    pub motivo: Option<String>,
    /// Quando o Eng achou.
    pub encontrado_em: NaiveDateTime,
}

/// Filtro dos editais.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroEditais {
    /// novo, interesse, descartado (vazio: novos e com interesse).
    pub situacao: Option<String>,
    /// Objeto, órgão ou município.
    pub texto: Option<String>,
    /// Também os que já encerraram.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub encerrados: bool,
}

/// Os editais guardados.
pub async fn listar(db: &Db, f: &FiltroEditais) -> Resultado<Vec<Edital>> {
    Editais::listar(db, f).await
}

/// A tela: a configuração, quando foi a última busca e os editais.
#[derive(Debug, Clone, Serialize, TS)]
pub struct PainelEditais {
    /// O que buscar.
    pub config: ConfigEditais,
    /// Quando buscou pela última vez.
    pub buscado_em: Option<String>,
    /// Os editais.
    pub editais: Vec<Edital>,
}

/// Quantos dias faz da última busca no PNCP (nenhuma: `None`), para o quadro "O que está ligado".
pub async fn dias_desde_a_busca(db: &Db) -> Resultado<Option<i64>> {
    let quando: Option<String> = parametros::ler(db, "editais_buscado_em").await?;
    Ok(quando
        .and_then(|q| {
            q.get(..10)
                .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        })
        .map(|d| (db::hoje() - d).num_days().max(0)))
}

/// A configuração, a última busca e a lista.
pub async fn painel(db: &Db, f: &FiltroEditais) -> Resultado<PainelEditais> {
    Ok(PainelEditais {
        config: config(db).await?,
        buscado_em: parametros::ler(db, "editais_buscado_em").await?,
        editais: listar(db, f).await?,
    })
}

/// O que a tela manda para marcar interesse.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosInteresse {
    /// Serviço do catálogo.
    pub servico_id: Option<i64>,
    /// Valor da sua proposta (vazio: o estimado do edital).
    #[ts(type = "string | null")]
    pub valor_estimado: Option<Decimal>,
}

/// Interesse: o órgão é achado pelo CNPJ ou cadastrado, e o edital vira oportunidade (origem
/// "licitação", próximo passo 3 dias antes de encerrar as propostas).
pub async fn interesse(db: &Db, numero: &str, d: DadosInteresse) -> Resultado<crm::Oportunidade> {
    let e = Editais::buscar(db, numero).await?;
    if e.oportunidade_id.is_some() {
        return Err(Erro::Regra("Este edital já virou oportunidade".into()));
    }
    let servico = crm::servico_do_catalogo(db, d.servico_id).await?;
    let empresa_id = orgao_cadastrado(db, &e).await?;
    let encerra = e.encerra_em.map(|x| x.date());
    let dados = DadosOportunidade {
        empresa_id,
        titulo: format!("Edital: {}", e.objeto).chars().take(200).collect(),
        servico_id: Some(servico),
        valor_estimado: d.valor_estimado.or(e.valor),
        origem_comercial: Some(OrigemComercial::Licitacao),
        origem_detalhe: Some(
            format!(
                "{} {}{}",
                e.modalidade,
                e.numero,
                encerra
                    .map(|x| format!(" · propostas até {}", data_br(x)))
                    .unwrap_or_default()
            )
            .chars()
            .take(200)
            .collect(),
        ),
        proxima_atividade_em: Some(
            encerra
                .map(|x| (x - Duration::days(3)).max(db::hoje()))
                .unwrap_or_else(db::hoje),
        ),
        ..Default::default()
    };
    let mut tx = db.begin().await?;
    let op = crm::op_criar_tx(&mut tx, &dados, servico).await?;
    Editais::marcar(&mut tx, numero, "interesse", Some(op.id), None).await?;
    auditar(
        &mut tx,
        "edital",
        op.id,
        "interesse",
        None::<&()>,
        Some(&numero),
    )
    .await?;
    tx.commit().await?;
    Ok(op)
}

/// O órgão como empresa: pelo CNPJ, ou cadastrado agora (cliente, origem "outro").
async fn orgao_cadastrado(db: &Db, e: &Edital) -> Resultado<i64> {
    if let Some(x) = eng_base::empresa::empresa_por_cnpj(db, &e.orgao_cnpj).await? {
        return Ok(x.id);
    }
    let dados = eng_base::empresa::DadosEmpresa {
        razao_social: eng_base::cnpj::capitalizar(&e.orgao),
        cnpj: Some(e.orgao_cnpj.clone()).filter(|c| c.len() == 14),
        cidade: e.municipio.clone(),
        uf: e.uf.clone(),
        origem: Some("outro".into()),
        observacoes: Some("Órgão público (cadastrado por um edital do PNCP)".into()),
        ..Default::default()
    };
    match eng_base::empresa::empresa_criar(db, dados.clone()).await {
        Ok(x) => Ok(x.id),
        Err(Erro::Validacao { campo, .. }) if campo == "cidade" || campo == "uf" => {
            Ok(eng_base::empresa::empresa_criar(
                db,
                eng_base::empresa::DadosEmpresa {
                    cidade: None,
                    uf: None,
                    ..dados
                },
            )
            .await?
            .id)
        }
        Err(err) => Err(err),
    }
}

/// Descarta editais (com o motivo); `reabrir` volta para "novo".
pub async fn descartar(db: &Db, numeros: &[String], motivo: Option<String>) -> Resultado<u32> {
    let motivo = db::opcional(&motivo).map(|m| m.chars().take(200).collect::<String>());
    let mut n = 0;
    for numero in numeros {
        let mut tx = db.begin().await?;
        if Editais::marcar(&mut tx, numero, "descartado", None, motivo.as_deref()).await? {
            auditar(&mut tx, "edital", 0, "descartar", None::<&()>, Some(numero)).await?;
            n += 1;
        }
        tx.commit().await?;
    }
    Ok(n)
}

/// Volta um edital descartado para "novo".
pub async fn reabrir(db: &Db, numero: &str) -> Resultado<()> {
    let mut tx = db.begin().await?;
    Editais::marcar(&mut tx, numero, "novo", None, None).await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_pagina_e_casa_as_palavras() {
        let v: Value = serde_json::from_str(
            r#"{"data":[{"numeroControlePNCP":"18338145000162-1-000006/2026","objetoCompra":"Contratação de empresa para elaboração de LAUDO de SPDA e manutenção de ar-condicionado (PMOC)",
            "orgaoEntidade":{"cnpj":"18338145000162","razaoSocial":"MUNICIPIO DE CHIADOR"},"unidadeOrgao":{"municipioNome":"Chiador","ufSigla":"MG"},
            "modalidadeNome":"Pregão - Eletrônico","valorTotalEstimado":58182.34,"dataEncerramentoProposta":"2026-11-09T09:00:00","linkSistemaOrigem":null},
            {"objetoCompra":"sem número"}],"paginasRestantes":0}"#,
        )
        .unwrap();
        let l = ler_pagina(&v);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].uf.as_deref(), Some("MG"));
        assert_eq!(l[0].encerra_em.unwrap().to_string(), "2026-11-09 09:00:00");
        let cfg = ConfigEditais::default().conferir().unwrap();
        assert_eq!(
            casar(&l[0].objeto, &cfg.palavras),
            vec!["laudo", "pmoc", "spda"]
        );
        assert_eq!(
            link_pncp("18338145000162-1-000006/2026").as_deref(),
            Some("https://pncp.gov.br/app/editais/18338145000162/2026/6")
        );
        assert!(ConfigEditais {
            ufs: vec![],
            ..Default::default()
        }
        .conferir()
        .is_err());
    }
}
