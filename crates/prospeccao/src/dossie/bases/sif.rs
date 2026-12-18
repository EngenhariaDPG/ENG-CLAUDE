//! Estabelecimentos registrados no Serviço de Inspeção Federal (MAPA, portal de dados abertos da
//! Agricultura): CSV UTF-8 separado por `;`, uma linha por ocorrência do estabelecimento. O Eng
//! guarda um por número de SIF.
//!
//! Frigorífico, laticínio e entreposto de pescado têm caldeira (NR-13), câmara fria e
//! refrigeração por amônia (NR-36): tema "alimentos".

use super::repositorio::{EstabelecimentoSif, Sif};
use super::{baixar, consertar_utf8};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;
use std::collections::BTreeMap;
use std::io::Read;

const URL: &str = "https://dados.agricultura.gov.br/dataset/062166e3-b515-4274-8e7d-68aadd64b820/resource/97277e92-264a-4dc0-9aea-f87b8ea93798/download/sigsifestabelecimentosregistradosnosif.csv";

fn campo(s: &[u8]) -> Option<String> {
    let t = consertar_utf8(String::from_utf8_lossy(s).trim());
    let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
    (!t.is_empty()).then_some(t)
}

/// Os estabelecimentos do CSV (um por número de SIF; o primeiro com CNPJ vale).
pub fn ler<R: Read>(leitor: R) -> Resultado<Vec<EstabelecimentoSif>> {
    let mut r = csv::ReaderBuilder::new()
        .delimiter(b';')
        .flexible(true)
        .from_reader(leitor);
    let cab: Vec<String> = r
        .byte_headers()
        .map_err(|e| Erro::Regra(format!("SIF: {e}")))?
        .iter()
        .map(|c| {
            String::from_utf8_lossy(c)
                .trim()
                .trim_start_matches('\u{feff}')
                .to_string()
        })
        .collect();
    let col = |n: &str| cab.iter().position(|c| c == n);
    let (Some(c_cnpj), Some(c_sif)) = (col("CPF_CNPJ"), col("NR_SIF")) else {
        return Err(Erro::Regra("SIF: o arquivo mudou de formato".into()));
    };
    let pega = |reg: &csv::ByteRecord, n: &str| col(n).and_then(|c| reg.get(c)).and_then(campo);
    let mut por_sif: BTreeMap<i32, EstabelecimentoSif> = BTreeMap::new();
    let mut reg = csv::ByteRecord::new();
    while r
        .read_byte_record(&mut reg)
        .map_err(|e| Erro::Regra(format!("SIF: {e}")))?
    {
        let Some(numero) = reg
            .get(c_sif)
            .and_then(campo)
            .and_then(|s| s.parse::<i32>().ok())
        else {
            continue;
        };
        let cnpj = reg
            .get(c_cnpj)
            .and_then(campo)
            .map(|c| eng_plataforma::texto::so_digitos(&c))
            .filter(|c| c.len() == 14);
        // pessoa física (CPF) fica de fora
        if cnpj.is_none() {
            continue;
        }
        por_sif.entry(numero).or_insert_with(|| EstabelecimentoSif {
            numero_sif: numero,
            cnpj,
            razao_social: pega(&reg, "RAZAO_SOCIAL").map(|s| s.chars().take(250).collect()),
            nome_fantasia: pega(&reg, "NOME_FANTASIA").map(|s| s.chars().take(250).collect()),
            municipio: pega(&reg, "MUNICIPIO").map(|s| s.chars().take(120).collect()),
            uf: pega(&reg, "UF").filter(|u| u.len() == 2),
            area: pega(&reg, "AREA_CATEGORIA").map(|s| s.chars().take(120).collect()),
            categoria: pega(&reg, "CATEGORIA_CLASSE").map(|s| s.chars().take(300).collect()),
            situacao: pega(&reg, "SITUACAO").map(|s| s.chars().take(10).collect()),
        });
    }
    Ok(por_sif.into_values().collect())
}

/// Baixa o CSV e troca a cópia local.
pub async fn importar(db: &Db, t: &Trabalho) -> Resultado<u64> {
    let caminho = baixar(URL, "sif.csv", t).await?;
    t.texto("SIF: lendo o arquivo");
    let c = caminho.clone();
    let lista = tokio::task::spawn_blocking(move || ler(std::fs::File::open(&c)?))
        .await
        .map_err(|e| Erro::Regra(format!("SIF: {e}")))??;
    let _ = std::fs::remove_file(&caminho);
    let referencia = format!("MAPA, {}", eng_sistema::db::agora().format("%d/%m/%Y"));
    Sif::substituir(db, &lista, &referencia).await?;
    Ok(lista.len() as u64)
}

/// As evidências dos registros no SIF (fortes: cadastro oficial).
pub fn evidencias(l: &[EstabelecimentoSif], cnpj: &str) -> Vec<crate::dossie::Evidencia> {
    l.iter()
        .take(3)
        .map(|e| {
            let ativo = e.situacao.as_deref() == Some("A");
            let mut ev = crate::dossie::evidencia(
                "sif",
                format!(
                    "{}SIF nº {} (Ministério da Agricultura){}: {}{}",
                    if e.cnpj.as_deref() == Some(cnpj) {
                        ""
                    } else {
                        "Outra unidade da empresa tem "
                    },
                    e.numero_sif,
                    e.municipio
                        .as_ref()
                        .map(|m| format!(
                            " em {m}{}",
                            e.uf.as_ref().map(|u| format!("/{u}")).unwrap_or_default()
                        ))
                        .unwrap_or_default(),
                    e.categoria
                        .clone()
                        .or(e.area.clone())
                        .unwrap_or_else(|| "estabelecimento de alimentos".into())
                        .to_lowercase(),
                    if ativo { "" } else { " (registro não ativo)" }
                ),
                if ativo { "forte" } else { "media" },
                Some("https://sigsif.agricultura.gov.br/".into()),
            );
            ev.tema = Some("alimentos".into());
            ev
        })
        .collect()
}

/// Procura o CNPJ (e as outras unidades da empresa) na cópia local.
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("sif", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "sif").await {
        Ok(false) => {
            return x.consulta(
                "sif",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("sif", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match Sif::por_cnpj(db, cnpj).await {
        Ok(l) if l.is_empty() => x.consulta("sif", "nada", "Sem registro no SIF"),
        Ok(l) => {
            x.consulta("sif", "ok", format!("{} registro(s) no SIF", l.len()));
            x.evidencias.extend(evidencias(&l, cnpj));
        }
        Err(e) => x.consulta("sif", "falhou", e.to_string()),
    }
}


/// [F26-R06] O relatório de funcionamento: o arquivo do SIF existe no portal, sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    if super::comum::existe(URL).await {
        Ok("o arquivo do MAPA responde".into())
    } else {
        Err(Erro::Regra("SIF: o arquivo do MAPA não respondeu (endereço mudou?)".into()))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_csv_do_mapa() {
        // cabeçalho e linhas reais (06/11/2026), inclusive o texto com acento estragado
        let csv = "CPF_CNPJ;RAZAO_SOCIAL;NOME_FANTASIA;NR_SIF;DATA_RESERVA;DT_REGISTRO;NUMERO_PROCESSO;SITUACAO;LOGRADOURO;BAIRRO;CEP;MUNICIPIO;UF;TELEFONE;EMAIL;AREA_CATEGORIA;CATEGORIA_CLASSE;DATA_OCORRENCIA;DESCRICAO_OCORRENCIA\r\n\
            13.600.911/0001-00;VAL\u{c3}\u{87}A MARICULTURA S/A;;3609;1993-06-22 00:00:00;2015-07-30 00:00:00;21012;A;EST;;45400000;VALEN\u{c3}\u{87}A;BA;;;PESCADO;UNIDADE DE BENEF. DE PESCADO;;\r\n\
            13.600.911/0001-00;VAL\u{c3}\u{87}A MARICULTURA S/A;;3609;1993-06-22 00:00:00;2015-07-30 00:00:00;21012;A;EST;;45400000;VALEN\u{c3}\u{87}A;BA;;;PESCADO;UNIDADE DE BENEF. DE PESCADO;2023-07-28 00:00:00;China\r\n\
            123.456.789-00;FULANO;;99;;;;A;;;;X;MG;;;MEL;;;\r\n";
        let l = ler(csv.as_bytes()).unwrap();
        assert_eq!(l.len(), 1, "um por SIF, sem pessoa física");
        assert_eq!(l[0].municipio.as_deref(), Some("VALENÇA"));
        let ev = evidencias(&l, "13600911000100");
        assert_eq!(
            ev[0].fato,
            "SIF nº 3609 (Ministério da Agricultura) em VALENÇA/BA: unidade de benef. de pescado"
        );
        assert_eq!(ev[0].tema.as_deref(), Some("alimentos"));
    }
}
