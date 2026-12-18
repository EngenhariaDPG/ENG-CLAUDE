//! Transportadoras de carga (F10-R02): o RNTRC (Registro Nacional de Transportadores Rodoviários de Cargas) da ANTT,
//! no portal CKAN `dados.antt.gov.br` (conjunto `rntrc`, um CSV por mês, cerca de 130 MB). O portal não documenta as
//! colunas: a leitura procura cada uma por nomes parecidos e diz quais colunas o arquivo tem se faltar o CNPJ.
//!
//! O Eng guarda só pessoa jurídica (a empresa e a cooperativa); o autônomo (CPF) fica de fora. Transportadora de carga
//! é cliente de rigging, de laudo de munck e guindaste e de NR-11 e NR-12: tema "icamento".

use super::baixar;
use super::comum::{self, campo};
use super::registros_repositorio::{Transportador, Transportadores};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;
use std::collections::HashMap;
use std::io::Read;

/// O portal de dados abertos da ANTT (a variável `ENG_BASE_RNTRC` troca nos testes).
const PORTAL: &str = "https://dados.antt.gov.br";

/// Lê o CSV do RNTRC: uma transportadora por CNPJ (a linha que aparece primeiro vale).
pub fn ler<R: Read>(leitor: R) -> Resultado<Vec<Transportador>> {
    let mut por_cnpj: HashMap<String, Transportador> = HashMap::new();
    let mut ordem = Vec::new();
    let mut idx = None;
    comum::ler_csv(leitor, "RNTRC", |c, l| {
        let i = match &idx {
            Some(i) => i,
            None => idx.insert(Indices::de(c)?),
        };
        let Some(cnpj) = comum::cnpj(campo(l, Some(i.cnpj))) else {
            return Ok(());
        };
        if !por_cnpj.contains_key(&cnpj) {
            ordem.push(cnpj.clone());
            por_cnpj.insert(
                cnpj.clone(),
                Transportador {
                    cnpj,
                    numero: comum::texto(campo(l, i.numero), 20),
                    nome: comum::texto(campo(l, i.nome), 250),
                    categoria: comum::texto(campo(l, i.categoria), 60),
                    situacao: comum::texto(campo(l, i.situacao), 60),
                    municipio: comum::texto(campo(l, i.municipio), 120),
                    uf: comum::texto(campo(l, i.uf), 2)
                        .filter(|u| u.len() == 2)
                        .map(|u| u.to_uppercase()),
                    cadastro: comum::data(campo(l, i.cadastro)),
                },
            );
        }
        Ok(())
    })?;
    Ok(ordem
        .into_iter()
        .filter_map(|c| por_cnpj.remove(&c))
        .collect())
}

/// As colunas do RNTRC, achadas no cabeçalho.
struct Indices {
    cnpj: usize,
    numero: Option<usize>,
    nome: Option<usize>,
    categoria: Option<usize>,
    situacao: Option<usize>,
    municipio: Option<usize>,
    uf: Option<usize>,
    cadastro: Option<usize>,
}

impl Indices {
    fn de(c: &comum::Colunas) -> Resultado<Self> {
        Ok(Indices {
            cnpj: c.exigir(
                "RNTRC",
                "do CNPJ",
                &[
                    "cpf cnpj transportador",
                    "cpfcnpjtransportador",
                    "cpf cnpj",
                    "cnpj",
                ],
            )?,
            numero: c.achar(&["numero rntrc", "nr rntrc", "rntrc"]),
            nome: c.achar(&["nome transportador", "razao social", "nome"]),
            categoria: c.achar(&["categoria transportador", "categoria", "tipo transportador"]),
            situacao: c.achar(&["situacao rntrc", "situacao"]),
            municipio: c.achar(&["municipio", "cidade"]),
            uf: c.achar(&["uf", "estado"]),
            cadastro: c.achar(&[
                "data primeiro cadastro",
                "data cadastro",
                "data inicio",
                "data",
            ]),
        })
    }
}

/// Baixa o CSV mais novo e troca a cópia local.
pub async fn importar(db: &Db, t: &Trabalho) -> Resultado<u64> {
    let portal = comum::endereco("rntrc", PORTAL);
    let r = comum::recurso_ckan("RNTRC", &portal, "rntrc", &["CSV"]).await?;
    let caminho = baixar(&r.url, "rntrc.csv", t).await?;
    t.texto("RNTRC: lendo o arquivo");
    let c = caminho.clone();
    let lista = tokio::task::spawn_blocking(move || ler(std::fs::File::open(&c)?))
        .await
        .map_err(|e| Erro::Regra(format!("RNTRC: {e}")))??;
    let _ = std::fs::remove_file(&caminho);
    Transportadores::substituir(db, &lista, &format!("ANTT, {}", r.nome)).await
}

/// As evidências do Raio-X (fortes: registro oficial).
pub fn evidencias(l: &[Transportador], cnpj: &str) -> Vec<crate::dossie::Evidencia> {
    l.iter()
        .take(2)
        .map(|t| {
            let mut e = crate::dossie::evidencia(
                "rntrc",
                format!(
                    "{}Transportadora de carga registrada na ANTT (RNTRC{}){}{}",
                    if t.cnpj == cnpj {
                        ""
                    } else {
                        "Outra unidade da empresa: "
                    },
                    t.numero
                        .as_ref()
                        .map(|n| format!(" nº {n}"))
                        .unwrap_or_default(),
                    t.categoria
                        .as_ref()
                        .map(|c| format!(", {}", c.to_lowercase()))
                        .unwrap_or_default(),
                    t.situacao
                        .as_ref()
                        .map(|s| format!(", situação {}", s.to_lowercase()))
                        .unwrap_or_default(),
                ),
                "forte",
                Some("https://consultapublica.antt.gov.br/Site/ConsultaRNTRC.aspx".into()),
            );
            e.tema = Some("icamento".into());
            e.data = t.cadastro;
            e
        })
        .collect()
}

/// Procura o CNPJ na cópia local.
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("rntrc", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "rntrc").await {
        Ok(false) => {
            return x.consulta(
                "rntrc",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("rntrc", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match Transportadores::por_cnpj(db, cnpj).await {
        Ok(l) if l.is_empty() => x.consulta("rntrc", "nada", "Sem registro no RNTRC"),
        Ok(l) => {
            x.consulta("rntrc", "ok", format!("{} registro(s) no RNTRC", l.len()));
            x.evidencias.extend(evidencias(&l, cnpj));
        }
        Err(e) => x.consulta("rntrc", "falhou", e.to_string()),
    }
}


/// [F26-R06] O relatório de funcionamento: pergunta ao portal da ANTT o arquivo mais novo, sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    let portal = comum::endereco("rntrc", PORTAL);
    let r = comum::recurso_ckan("RNTRC", &portal, "rntrc", &["CSV"]).await?;
    Ok(format!("arquivo mais novo: {}", r.nome))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F10-R02] o CSV da ANTT: as colunas pelo nome, só CNPJ, um por empresa.
    #[test]
    fn f10_r02_le_o_rntrc() {
        let csv = "nome_transportador;cpfcnpjtransportador;numero_rntrc;data_primeiro_cadastro;situacao_rntrc;cep;municipio;uf;categoria_transportadora\n\
            TRANSPORTES EXEMPLO LTDA;11222333000181;012345678;15/03/2010;ATIVO;36000000;JUIZ DE FORA;MG;ETC\n\
            TRANSPORTES EXEMPLO LTDA;11222333000181;012345678;15/03/2010;ATIVO;36000000;JUIZ DE FORA;MG;ETC\n\
            FULANO;***456789**;099999999;01/01/2020;ATIVO;36000000;JUIZ DE FORA;MG;TAC\n";
        let l = ler(csv.as_bytes()).unwrap();
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].numero.as_deref(), Some("012345678"));
        assert_eq!(
            (l[0].municipio.as_deref(), l[0].uf.as_deref()),
            (Some("JUIZ DE FORA"), Some("MG"))
        );
        let ev = evidencias(&l, "11222333000181");
        assert_eq!(
            ev[0].fato,
            "Transportadora de carga registrada na ANTT (RNTRC nº 012345678), etc, situação ativo"
        );
        assert_eq!(ev[0].tema.as_deref(), Some("icamento"));
        let erro = ler("nome;cidade\nX;Y\n".as_bytes())
            .unwrap_err()
            .to_string();
        assert!(
            erro.contains("coluna do CNPJ") && erro.contains("cidade"),
            "{erro}"
        );
    }
}
