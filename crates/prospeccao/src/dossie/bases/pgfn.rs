//! Dívida ativa da União (PGFN, `dadosabertos.pgfn.gov.br`): um zip por sistema a cada
//! trimestre, com CSVs latin1 separados por `;` e cabeçalho. O Eng guarda só pessoa jurídica, das
//! UFs da sua base da Receita, somado por CNPJ e sistema. É sinal de risco, não de venda.
//!
//! Sistemas: FGTS (18 MB), previdenciário (80 MB) e, se você marcar, o não previdenciário
//! (SIDA, 1,4 GB). As colunas mudam de um sistema para outro: a leitura vai pelo cabeçalho.

use super::repositorio::{Divida, Pgfn};
use super::{baixar, latin1, ler_data_br};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::str::FromStr;

const BASE: &str = "https://dadosabertos.pgfn.gov.br";

/// (sistema, nome do arquivo no trimestre)
const ARQUIVOS: [(&str, &str); 3] = [
    ("fgts", "Dados_abertos_FGTS.zip"),
    ("previdenciario", "Dados_abertos_Previdenciario.zip"),
    ("nao_previdenciario", "Dados_abertos_Sistema_SIDA.zip"),
];

/// O trimestre mais novo da listagem da pasta (`2026_trimestre_03/`).
pub fn trimestre_mais_novo(html: &str) -> Option<String> {
    html.split("href=\"")
        .skip(1)
        .filter_map(|r| r.split('"').next())
        .map(|h| h.trim_end_matches('/'))
        .filter(|h| {
            h.len() == 17
                && h.get(4..15) == Some("_trimestre_")
                && h[..4].chars().all(|c| c.is_ascii_digit())
        })
        .max()
        .map(String::from)
}

/// O que se soma de um CNPJ durante a leitura.
#[derive(Default)]
pub struct Soma {
    inscricoes: i32,
    valor: Decimal,
    ajuizadas: i32,
    situacoes: HashMap<String, i32>,
    primeira: Option<chrono::NaiveDate>,
}

/// Lê um CSV de um sistema e soma no mapa (só pessoa jurídica das UFs; vazia = todas).
pub fn somar_csv<R: Read>(
    leitor: R,
    ufs: &[String],
    mapa: &mut HashMap<String, Soma>,
) -> Resultado<u64> {
    let mut r = csv::ReaderBuilder::new()
        .delimiter(b';')
        .flexible(true)
        .from_reader(leitor);
    let cab: Vec<String> = r
        .byte_headers()
        .map_err(|e| Erro::Regra(format!("PGFN: {e}")))?
        .iter()
        .map(latin1)
        .collect();
    let col = |n: &str| cab.iter().position(|c| c == n);
    let (Some(c_cnpj), Some(c_tipo), Some(c_uf), Some(c_valor)) = (
        col("CPF_CNPJ"),
        col("TIPO_PESSOA"),
        col("UF_DEVEDOR"),
        col("VALOR_CONSOLIDADO"),
    ) else {
        return Err(Erro::Regra("PGFN: o arquivo mudou de formato".into()));
    };
    let c_sit = col("SITUACAO_INSCRICAO");
    let c_aju = col("INDICADOR_AJUIZADO");
    let c_data = col("DATA_INSCRICAO");
    let mut lidas = 0u64;
    let mut reg = csv::ByteRecord::new();
    while r
        .read_byte_record(&mut reg)
        .map_err(|e| Erro::Regra(format!("PGFN: {e}")))?
    {
        lidas += 1;
        if !reg
            .get(c_tipo)
            .is_some_and(|t| t.starts_with(b"Pessoa jur"))
        {
            continue;
        }
        let uf = latin1(reg.get(c_uf).unwrap_or_default());
        if !ufs.is_empty() && !ufs.contains(&uf) {
            continue;
        }
        let cnpj = eng_plataforma::texto::so_digitos(&latin1(reg.get(c_cnpj).unwrap_or_default()));
        if cnpj.len() != 14 {
            continue;
        }
        let valor =
            Decimal::from_str(&latin1(reg.get(c_valor).unwrap_or_default())).unwrap_or_default();
        let s = mapa.entry(cnpj).or_default();
        s.inscricoes += 1;
        s.valor += valor;
        if c_aju.and_then(|c| reg.get(c)) == Some(b"SIM") {
            s.ajuizadas += 1;
        }
        if let Some(sit) = c_sit.and_then(|c| reg.get(c)) {
            *s.situacoes.entry(latin1(sit)).or_default() += 1;
        }
        // datas impossíveis (01/01/1000) aparecem na base: só valem de 1950 em diante
        if let Some(d) = c_data
            .and_then(|c| reg.get(c))
            .and_then(|d| ler_data_br(&latin1(d)))
            .filter(|d| chrono::Datelike::year(d) >= 1950)
        {
            s.primeira = Some(s.primeira.map_or(d, |p| p.min(d)));
        }
    }
    Ok(lidas)
}

fn linhas(sistema: &str, mapa: HashMap<String, Soma>) -> Vec<Divida> {
    mapa.into_iter()
        .map(|(cnpj, s)| Divida {
            cnpj,
            sistema: sistema.into(),
            inscricoes: s.inscricoes,
            valor: s.valor.round_dp(2),
            ajuizadas: s.ajuizadas,
            situacao: s
                .situacoes
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
                .map(|(k, _)| k.chars().take(120).collect()),
            primeira_inscricao: s.primeira,
        })
        .collect()
}

fn ler_zip(caminho: &Path, ufs: &[String], t: &Trabalho) -> Resultado<HashMap<String, Soma>> {
    let f = std::fs::File::open(caminho)?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| Erro::Regra(format!("PGFN: {e}")))?;
    let mut mapa = HashMap::new();
    for i in 0..z.len() {
        if t.cancelado() {
            return Err(Erro::Regra("Importação cancelada".into()));
        }
        let arq = z
            .by_index(i)
            .map_err(|e| Erro::Regra(format!("PGFN: {e}")))?;
        if !arq.name().to_lowercase().ends_with(".csv") {
            continue;
        }
        t.texto(format!("PGFN: lendo {}", arq.name()));
        somar_csv(arq, ufs, &mut mapa)?;
    }
    Ok(mapa)
}

/// Baixa o trimestre mais novo e troca a cópia local. Devolve quantas dívidas (CNPJ × sistema).
pub async fn importar(
    db: &Db,
    ufs: &[String],
    nao_previdenciaria: bool,
    t: &Trabalho,
) -> Resultado<u64> {
    t.etapa("PGFN: procurando o trimestre mais novo", 0, "");
    let html = eng_sistema::ia::http()?
        .get(format!("{BASE}/"))
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("PGFN: {}", e.without_url())))?
        .text()
        .await
        .map_err(|e| Erro::Regra(format!("PGFN: {}", e.without_url())))?;
    let tri = trimestre_mais_novo(&html)
        .ok_or_else(|| Erro::Regra("PGFN: não achei nenhum trimestre na listagem".into()))?;
    let mut todas = Vec::new();
    let mut sistemas = Vec::new();
    for (sistema, arquivo) in ARQUIVOS {
        if sistema == "nao_previdenciario" && !nao_previdenciaria {
            continue;
        }
        let caminho = baixar(
            &format!("{BASE}/{tri}/{arquivo}"),
            &format!("pgfn_{arquivo}"),
            t,
        )
        .await?;
        let (c, u, t2) = (caminho.clone(), ufs.to_vec(), t.clone());
        let mapa = tokio::task::spawn_blocking(move || ler_zip(&c, &u, &t2))
            .await
            .map_err(|e| Erro::Regra(format!("PGFN: {e}")))??;
        let _ = std::fs::remove_file(&caminho);
        todas.extend(linhas(sistema, mapa));
        sistemas.push(sistema);
    }
    t.texto("PGFN: gravando no banco");
    let referencia = format!("{tri} ({})", sistemas.join(", ").replace('_', " "));
    Pgfn::substituir(db, &todas, &referencia).await?;
    Ok(todas.len() as u64)
}

/// Nome do sistema para a tela.
pub fn nome_sistema(s: &str) -> &'static str {
    match s {
        "fgts" => "FGTS",
        "previdenciario" => "previdenciária",
        _ => "não previdenciária",
    }
}

/// As evidências (risco) de um CNPJ.
pub fn evidencias(dividas: &[Divida]) -> Vec<crate::dossie::Evidencia> {
    dividas
        .iter()
        .map(|d| {
            let valor: f64 = d.valor.try_into().unwrap_or(0.0);
            let mut e = crate::dossie::evidencia(
                "pgfn",
                format!(
                    "Dívida ativa da União ({}): {} em {} inscrição(ões){}{}",
                    nome_sistema(&d.sistema),
                    crate::dossie::reais(valor),
                    d.inscricoes,
                    if d.ajuizadas > 0 {
                        format!(", {} na Justiça", d.ajuizadas)
                    } else {
                        String::new()
                    },
                    d.situacao
                        .as_ref()
                        .map(|s| format!("; situação: {}", s.to_lowercase()))
                        .unwrap_or_default()
                ),
                "forte",
                Some("https://www.listadevedores.pgfn.gov.br/".into()),
            );
            e.risco = true;
            e.data = d.primeira_inscricao;
            e
        })
        .collect()
}

/// Procura o CNPJ na cópia local.
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("pgfn", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "pgfn").await {
        Ok(false) => {
            return x.consulta(
                "pgfn",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("pgfn", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match Pgfn::por_cnpj(db, cnpj).await {
        Ok(l) if l.is_empty() => x.consulta("pgfn", "nada", "Sem dívida ativa na União"),
        Ok(l) => {
            x.consulta("pgfn", "ok", format!("{} sistema(s) com dívida", l.len()));
            x.evidencias.extend(evidencias(&l));
        }
        Err(e) => x.consulta("pgfn", "falhou", e.to_string()),
    }
}


/// [F26-R06] O relatório de funcionamento: pergunta à PGFN o trimestre mais novo, sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    let html = eng_sistema::ia::http()?
        .get(format!("{BASE}/"))
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("PGFN: {}", e.without_url())))?
        .text()
        .await
        .map_err(|e| Erro::Regra(format!("PGFN: {}", e.without_url())))?;
    trimestre_mais_novo(&html)
        .map(|t| format!("trimestre mais novo: {t}"))
        .ok_or_else(|| Erro::Regra("PGFN: não achei nenhum trimestre na listagem".into()))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_os_dois_formatos_pelo_cabecalho() {
        // cabeçalhos reais (3º trimestre de 2026); o previdenciário não tem RECEITA_PRINCIPAL
        let fgts = b"CPF_CNPJ;TIPO_PESSOA;TIPO_DEVEDOR;NOME_DEVEDOR;UF_DEVEDOR;UNIDADE_RESPONSAVEL;ENTIDADE_RESPONSAVEL;UNIDADE_INSCRICAO;NUMERO_INSCRICAO;TIPO_SITUACAO_INSCRICAO;SITUACAO_INSCRICAO;RECEITA_PRINCIPAL;DATA_INSCRICAO;INDICADOR_AJUIZADO;VALOR_CONSOLIDADO\n\
            01.941.195/0001-37;Pessoa jur\xeddica;Principal;ACME;MG;X;PGFN;X;FG1;Benef\xedcio Fiscal;AJUIZ PARCELADA;FGTS;06/12/2019;SIM;28492.04\n\
            01.941.195/0001-37;Pessoa jur\xeddica;Principal;ACME;MG;X;PGFN;X;FG2;Em cobran\xe7a;AJUIZ PARCELADA;FGTS;01/01/1000;NAO;1000.00\n\
            03.277.407/0001-59;Pessoa jur\xeddica;Principal;OUTRA;SP;X;PGFN;X;FG3;Em cobran\xe7a;ENC PROTESTO;FGTS;08/01/1982;NAO;8037.68\n\
            XXX920.780XX;Pessoa f\xedsica;Principal;FULANO;MG;X;PGFN;X;FG4;Em cobran\xe7a;X;FGTS;08/01/1982;NAO;10.00\n";
        let mut mapa = HashMap::new();
        let n = somar_csv(&fgts[..], &["MG".into()], &mut mapa).unwrap();
        assert_eq!(n, 4);
        assert_eq!(mapa.len(), 1, "só PJ de MG");
        let l = linhas("fgts", mapa);
        assert_eq!(l[0].inscricoes, 2);
        assert_eq!(l[0].valor, Decimal::from_str("29492.04").unwrap());
        assert_eq!(l[0].ajuizadas, 1);
        assert_eq!(l[0].situacao.as_deref(), Some("AJUIZ PARCELADA"));
        assert_eq!(
            l[0].primeira_inscricao,
            chrono::NaiveDate::from_ymd_opt(2019, 12, 6)
        );
        let prev = b"CPF_CNPJ;TIPO_PESSOA;TIPO_DEVEDOR;NOME_DEVEDOR;UF_DEVEDOR;UNIDADE_RESPONSAVEL;NUMERO_INSCRICAO;TIPO_SITUACAO_INSCRICAO;SITUACAO_INSCRICAO;TIPO_CREDITO;DATA_INSCRICAO;INDICADOR_AJUIZADO;VALOR_CONSOLIDADO\n\
            03.277.407/0001-59;Pessoa jur\xeddica;Principal;OUTRA;SP;X;1;Em cobran\xe7a;ATIVA;OUTROS;01/02/2018;NAO;500.5\n";
        let mut mapa = HashMap::new();
        somar_csv(&prev[..], &[], &mut mapa).unwrap();
        assert_eq!(mapa.len(), 1, "UFs vazias = todas");
        let ev = evidencias(&linhas("previdenciario", mapa));
        assert_eq!(
            ev[0].fato,
            "Dívida ativa da União (previdenciária): R$ 501 em 1 inscrição(ões); situação: ativa"
        );
        assert!(ev[0].risco);
    }

    #[test]
    fn acha_o_trimestre_mais_novo() {
        let html = r#"<a href="2025_trimestre_04/">x</a><a href="2026_trimestre_03/">y</a>
            <a href="2026_trimestre_01/">z</a><a href="Dados_abertos_FGTS.zip">w</a>"#;
        assert_eq!(
            trimestre_mais_novo(html).as_deref(),
            Some("2026_trimestre_03")
        );
    }
}
