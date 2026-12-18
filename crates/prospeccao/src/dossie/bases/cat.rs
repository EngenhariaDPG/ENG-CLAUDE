//! Acidentes de trabalho por setor e cidade (F24-R06): as Comunicações de Acidente de Trabalho (CAT) do INSS, no
//! portal CKAN `dadosabertos.inss.gov.br` (um zip por mês, cerca de 5 MB, com um CSV latin1 `;` dentro). Ficam os 12
//! meses mais novos, das UFs da base da Receita, e só o que diz da empresa e do setor: o CNPJ do empregador, a data,
//! o município do empregador, a classe do CNAE, o tipo (típico, trajeto, doença) e se houve morte. Nada da pessoa
//! acidentada (idade, sexo, ocupação, lesão) é guardado.

use super::comum::{self, campo, Colunas, Recurso};
use super::fase24_repositorio::{Acidente, Setores};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;

/// O portal de dados abertos do INSS (a variável `ENG_BASE_CAT` troca nos testes).
const PORTAL: &str = "https://dadosabertos.inss.gov.br";

/// O conjunto das CAT do plano de dados abertos atual.
const CONJUNTO: &str =
    "comunicacoes-de-acidente-de-trabalho-cat-plano-de-dados-abertos-jun-2023-a-dez-2027";

/// Os meses guardados.
const MESES: usize = 12;

/// As colunas da CAT, achadas no cabeçalho (a primeira "CNAE2.0 Empregador" é o código; a segunda, o nome).
struct Indices {
    cnae: usize,
    municipio: usize,
    data: Option<usize>,
    tipo: Option<usize>,
    obito: Option<usize>,
    cnpj: Option<usize>,
}

impl Indices {
    fn de(c: &Colunas) -> Resultado<Self> {
        Ok(Indices {
            cnae: c.exigir(
                "CAT",
                "do CNAE do empregador",
                &["CNAE2.0 Empregador", "CNAE"],
            )?,
            municipio: c.exigir(
                "CAT",
                "do município do empregador",
                &["Munic Empr", "Município Empregador"],
            )?,
            data: c.achar(&["Data Acidente"]),
            tipo: c.achar(&["Tipo do Acidente"]),
            obito: c.achar(&["Indica Óbito Acidente", "Óbito"]),
            cnpj: c.achar(&["CNPJ/CEI Empregador", "CNPJ"]),
        })
    }

    /// Uma linha da CAT ("351880-Guarulhos" vira 351880; "4120" fica como está).
    fn acidente(&self, l: &[String], ufs: &[String]) -> Option<Acidente> {
        let m: String = campo(l, Some(self.municipio))
            .trim()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        let municipio: i32 = m.get(..6)?.parse().ok()?;
        if !comum::uf_aceita(ufs, comum::uf_do_codigo(municipio as u32)) {
            return None;
        }
        let d = eng_plataforma::texto::so_digitos(campo(l, Some(self.cnae)));
        let cnae = d.get(..4).filter(|c| *c != "0000")?.to_string();
        Some(Acidente {
            cnpj: comum::cnpj(campo(l, self.cnpj)),
            data: comum::data(campo(l, self.data)),
            municipio,
            cnae,
            tipo: comum::texto(campo(l, self.tipo), 30),
            obito: eng_plataforma::texto::normalizar(campo(l, self.obito)).trim() == "sim",
        })
    }
}

/// Lê o CSV de um mês das CAT.
pub fn ler<R: std::io::Read>(leitor: R, ufs: &[String]) -> Resultado<Vec<Acidente>> {
    let mut lista = Vec::new();
    let mut idx = None;
    comum::ler_csv(leitor, "CAT", |c, l| {
        let i = match &idx {
            Some(i) => i,
            None => idx.insert(Indices::de(c)?),
        };
        lista.extend(i.acidente(l, ufs));
        Ok(())
    })?;
    Ok(lista)
}

/// Lê o arquivo baixado: o zip do INSS (com CSV, JSON e XML dentro) ou o CSV solto.
fn ler_arquivo(caminho: &std::path::Path, ufs: &[String]) -> Resultado<Vec<Acidente>> {
    let mut inicio = [0u8; 2];
    {
        use std::io::Read;
        std::fs::File::open(caminho)?.read_exact(&mut inicio).ok();
    }
    if &inicio != b"PK" {
        return ler(std::fs::File::open(caminho)?, ufs);
    }
    let mut z = zip::ZipArchive::new(std::fs::File::open(caminho)?)
        .map_err(|e| Erro::Regra(format!("CAT: {e}")))?;
    let i = (0..z.len())
        .find(|&i| {
            z.name_for_index(i)
                .is_some_and(|n| n.to_lowercase().ends_with(".csv"))
        })
        .ok_or_else(|| Erro::Regra("CAT: o zip não tem o CSV".into()))?;
    let f = z
        .by_index(i)
        .map_err(|e| Erro::Regra(format!("CAT: {e}")))?;
    ler(f, ufs)
}

/// O mês do arquivo pelo endereço ("…CAT.202610.ZIP" → "202610").
fn mes(r: &Recurso) -> Option<String> {
    let u = r.url.to_uppercase();
    let depois = u.rsplit_once("CAT.")?.1;
    let am: String = depois.chars().take_while(char::is_ascii_digit).collect();
    (am.len() == 6).then_some(am)
}

/// Os arquivos dos meses mais novos, do mais novo para o mais velho (um por mês).
pub fn escolher(recursos: Vec<Recurso>) -> Vec<(String, Recurso)> {
    let mut l: Vec<(String, Recurso)> = recursos
        .into_iter()
        .filter_map(|r| mes(&r).map(|m| (m, r)))
        .collect();
    l.sort_by(|a, b| b.0.cmp(&a.0));
    l.dedup_by(|a, b| a.0 == b.0);
    l.truncate(MESES);
    l
}

/// Baixa os 12 meses mais novos e troca a cópia local.
pub async fn importar(db: &Db, ufs: &[String], t: &Trabalho) -> Resultado<u64> {
    let portal = comum::endereco("cat", PORTAL);
    let pacote = comum::pacote_ckan("CAT", &portal, CONJUNTO).await?;
    let meses = escolher(comum::recursos(&pacote, &["ZIP", "CSV"]));
    if meses.is_empty() {
        return Err(Erro::Regra(
            "CAT: o portal não tem arquivo para baixar".into(),
        ));
    }
    let mut lista = Vec::new();
    for (am, r) in &meses {
        if t.cancelado() {
            return Err(Erro::Regra("Importação cancelada".into()));
        }
        let caminho = super::baixar(&r.url, "cat.arquivo", t).await?;
        t.texto(format!("CAT {}/{}: lendo os acidentes", &am[4..], &am[..4]));
        let (c, u) = (caminho.clone(), ufs.to_vec());
        let parte = tokio::task::spawn_blocking(move || ler_arquivo(&c, &u))
            .await
            .map_err(|e| Erro::Regra(format!("CAT: {e}")))??;
        let _ = std::fs::remove_file(&caminho);
        lista.extend(parte);
    }
    let (novo, velho) = (&meses[0].0, &meses[meses.len() - 1].0);
    let referencia = format!(
        "INSS, CAT de {}/{} a {}/{}",
        &velho[4..],
        &velho[..4],
        &novo[4..],
        &novo[..4]
    );
    Setores::substituir_acidentes(db, &lista, &referencia).await
}


/// [F26-R06] O relatório de funcionamento: pergunta ao portal do INSS os meses das CAT, sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    let portal = comum::endereco("cat", PORTAL);
    let pacote = comum::pacote_ckan("CAT", &portal, CONJUNTO).await?;
    let meses = escolher(comum::recursos(&pacote, &["ZIP", "CSV"]));
    match meses.first() {
        Some((am, _)) => Ok(format!("{} mês(es); o mais novo: {}/{}", meses.len(), &am[4..], &am[..4])),
        None => Err(Erro::Regra("CAT: o portal não tem arquivo para baixar".into())),
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// Um mês de CAT de mentira, no formato do INSS (colunas repetidas, latin1, campos com espaço no fim).
    pub(crate) fn csv() -> Vec<u8> {
        let t = "Agente  Causador  Acidente;Data Acidente;CBO;CBO;CNAE2.0 Empregador;CNAE2.0 Empregador;\
                 Indica Óbito Acidente;Munic Empr;Sexo;Tipo do Acidente;UF Munic. Empregador;Data Acidente;\
                 CNPJ/CEI Empregador\n\
                 Maquina, Nic        ;11/09/2026;414210;414210-Apontador;4120;Construcao de Edific;Não        ;\
                 313670-Juiz de Fora ;Masculino;Típico              ;Minas Gerais;11/09/2026;11222333000181\n\
                 Queda               ;12/09/2026;414210;414210-Apontador;4120;Construcao de Edific;Sim        ;\
                 313670-Juiz de Fora ;Masculino;Típico              ;Minas Gerais;12/09/2026;112223330001\n\
                 Veiculo             ;13/09/2026;414210;414210-Apontador;5611;Restaurantes        ;Não        ;\
                 313670-Juiz de Fora ;Feminino ;Trajeto             ;Minas Gerais;13/09/2026;22333444000190\n\
                 Veiculo             ;13/09/2026;414210;414210-Apontador;4120;Construcao de Edific;Não        ;\
                 355030-Sao Paulo    ;Feminino ;Trajeto             ;São Paulo   ;13/09/2026;33444555000101\n";
        t.chars().map(|c| c as u32 as u8).collect()
    }

    /// [F24-R06] o mês da CAT: só MG, o município de 6 algarismos, a classe do CNAE, a morte e o CNPJ (o CEI fica
    /// sem CNPJ); nada da pessoa.
    #[test]
    fn f24_r06_le_as_cat() {
        let l = ler(csv().as_slice(), &["MG".into()]).unwrap();
        assert_eq!(l.len(), 3);
        assert_eq!(
            (
                l[0].municipio,
                l[0].cnae.as_str(),
                l[0].obito,
                l[0].cnpj.as_deref()
            ),
            (313670, "4120", false, Some("11222333000181"))
        );
        assert!(l[1].obito);
        assert_eq!(l[1].cnpj, None);
        assert_eq!(l[2].tipo.as_deref(), Some("Trajeto"));
        assert_eq!(l[0].data, chrono::NaiveDate::from_ymd_opt(2026, 9, 11));
    }

    /// [F24-R06] os 12 meses mais novos do portal, um por mês, o mais novo primeiro.
    #[test]
    fn f24_r06_escolhe_os_meses() {
        let r = |am: &str, ext: &str| Recurso {
            url: format!("https://s3/Grupos/D.SDA.PDA.005.CAT.{am}.{ext}"),
            nome: am.into(),
            data: String::new(),
        };
        let mut lista: Vec<Recurso> = (1..=12).map(|m| r(&format!("2025{m:02}"), "ZIP")).collect();
        lista.extend((1..=10).map(|m| r(&format!("2026{m:02}"), "ZIP")));
        lista.push(r("202610", "CSV"));
        lista.push(Recurso {
            url: "https://s3/glossario.xlsx".into(),
            nome: "Glossário".into(),
            data: String::new(),
        });
        let e = escolher(lista);
        assert_eq!(e.len(), 12);
        assert_eq!((e[0].0.as_str(), e[11].0.as_str()), ("202610", "202511"));
    }

    /// [F24-R06] o portal de verdade (precisa de internet; `cargo test -- --ignored`): o mês mais novo é lido.
    #[tokio::test]
    #[ignore]
    async fn f24_r06_cat_de_verdade() {
        let pacote = comum::pacote_ckan("CAT", PORTAL, CONJUNTO).await.unwrap();
        let meses = escolher(comum::recursos(&pacote, &["ZIP", "CSV"]));
        assert_eq!(meses.len(), MESES);
        let destino = std::env::temp_dir().join("eng-cat-de-verdade.zip");
        let bytes = reqwest::get(&meses[0].1.url)
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap();
        std::fs::write(&destino, bytes).unwrap();
        let l = ler_arquivo(&destino, &["MG".into()]).unwrap();
        let _ = std::fs::remove_file(&destino);
        assert!(l.len() > 500, "só {} acidentes em MG", l.len());
        assert!(l.iter().filter(|a| a.cnpj.is_some()).count() > l.len() / 2);
    }
}
