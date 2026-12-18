//! Empresas punidas (F10-R01): o CEIS (Cadastro de Empresas Inidôneas e Suspensas) e o CNEP (Cadastro Nacional de
//! Empresas Punidas) da CGU, baixados do Portal da Transparência. Cada cadastro sai num zip por dia com um CSV
//! separado por `;`, em latin-1; o arquivo do dia aparece durante o dia, então o Eng tenta os 7 dias anteriores.
//!
//! A sanção é risco, não venda: aparece em vermelho na ficha da empresa e no "atenção" do Raio-X, e tira a empresa
//! do público das campanhas (F10-R05).

use super::comum::{self, Colunas};
use super::registros_repositorio::{Sancao, Sancoes};
use super::{baixar, latin1};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::{self, Db};
use std::io::Read;

/// O Portal da Transparência (a variável `ENG_BASE_SANCOES` troca nos testes).
const PORTAL: &str = "https://portaldatransparencia.gov.br/download-de-dados";
/// Os dois cadastros: o código no endereço e o nome na tela.
const CADASTROS: [(&str, &str); 2] = [("ceis", "CEIS"), ("cnep", "CNEP")];

/// Lê o CSV de um cadastro (só pessoa jurídica).
pub fn ler<R: Read>(leitor: R, cadastro: &str) -> Resultado<Vec<Sancao>> {
    let base = format!("{cadastro}: ");
    let mut r = csv::ReaderBuilder::new()
        .delimiter(b';')
        .flexible(true)
        .from_reader(leitor);
    let cab: Vec<String> = r
        .byte_headers()
        .map_err(|e| Erro::Regra(format!("{base}{e}")))?
        .iter()
        .map(latin1)
        .collect();
    let c = Colunas::new(&cab);
    let c_cnpj = c.exigir(cadastro, "do CNPJ", &["cpf ou cnpj do sancionado", "cnpj"])?;
    let col = |n: &[&str]| c.achar(n);
    let (c_nome, c_cat, c_orgao, c_uf) = (
        col(&["razao social cadastro receita", "nome do sancionado"]),
        col(&["categoria da sancao"]),
        col(&["orgao sancionador"]),
        col(&["uf orgao sancionador"]),
    );
    let (c_ini, c_fim, c_pub) = (
        col(&["data inicio sancao"]),
        col(&["data final sancao"]),
        col(&["data publicacao"]),
    );
    let (c_proc, c_fund) = (col(&["numero do processo"]), col(&["fundamentacao legal"]));
    let mut lista = Vec::new();
    let mut reg = csv::ByteRecord::new();
    while r
        .read_byte_record(&mut reg)
        .map_err(|e| Erro::Regra(format!("{base}{e}")))?
    {
        let campo = |i: Option<usize>| i.and_then(|i| reg.get(i)).map(latin1).unwrap_or_default();
        let Some(cnpj) = comum::cnpj(&campo(Some(c_cnpj))) else {
            continue;
        };
        lista.push(Sancao {
            cadastro: cadastro.to_string(),
            cnpj,
            nome: comum::texto(&campo(c_nome), 250),
            categoria: comum::texto(&campo(c_cat), 300),
            orgao: comum::texto(&campo(c_orgao), 300),
            uf_orgao: comum::texto(&campo(c_uf), 2).filter(|u| u.len() == 2),
            inicio: comum::data(&campo(c_ini)),
            fim: comum::data(&campo(c_fim)),
            publicacao: comum::data(&campo(c_pub)),
            processo: comum::texto(&campo(c_proc), 120),
            fundamentacao: comum::texto(&campo(c_fund), 500),
        });
    }
    Ok(lista)
}

/// O CSV de dentro do zip.
fn ler_zip(caminho: &std::path::Path, cadastro: &str) -> Resultado<Vec<Sancao>> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(caminho)?)
        .map_err(|e| Erro::Regra(format!("{cadastro}: {e}")))?;
    for i in 0..z.len() {
        let arq = z
            .by_index(i)
            .map_err(|e| Erro::Regra(format!("{cadastro}: {e}")))?;
        if arq.name().to_lowercase().ends_with(".csv") {
            return ler(arq, cadastro);
        }
    }
    Err(Erro::Regra(format!("{cadastro}: o zip não tem o CSV")))
}

/// Baixa o arquivo mais novo de um cadastro (hoje ou até 7 dias antes). Devolve o caminho e o dia.
async fn baixar_mais_novo(
    codigo: &str,
    t: &Trabalho,
) -> Resultado<(std::path::PathBuf, chrono::NaiveDate)> {
    let portal = comum::endereco("sancoes", PORTAL);
    let mut ultimo = None;
    for atras in 0..8u64 {
        let dia = db::hoje() - chrono::Days::new(atras);
        let url = format!(
            "{}/{codigo}/{}",
            portal.trim_end_matches('/'),
            dia.format("%Y%m%d")
        );
        // o arquivo do dia sai durante o dia: o que ainda não existe é pulado sem as esperas do download
        if !comum::existe(&url).await {
            continue;
        }
        match baixar(&url, &format!("{codigo}.zip"), t).await {
            Ok(c) => return Ok((c, dia)),
            Err(e) => ultimo = Some(e),
        }
    }
    Err(Erro::Regra(format!(
        "{}: o Portal da Transparência não tem o arquivo dos últimos 7 dias{}",
        codigo.to_uppercase(),
        ultimo.map(|e| format!(" ({e})")).unwrap_or_default()
    )))
}

/// Baixa os dois cadastros e troca a cópia local. Devolve quantas sanções de pessoa jurídica guardou.
pub async fn importar(db: &Db, t: &Trabalho) -> Resultado<u64> {
    let mut todas = Vec::new();
    let mut dias = Vec::new();
    for (codigo, nome) in CADASTROS {
        let (caminho, dia) = baixar_mais_novo(codigo, t).await?;
        t.texto(format!("{nome}: lendo o arquivo"));
        let c = caminho.clone();
        let lista = tokio::task::spawn_blocking(move || ler_zip(&c, nome))
            .await
            .map_err(|e| Erro::Regra(format!("{nome}: {e}")))??;
        let _ = std::fs::remove_file(&caminho);
        todas.extend(lista);
        dias.push(format!("{nome} {}", dia.format("%d/%m/%Y")));
    }
    Sancoes::substituir(db, &todas, &format!("CGU, {}", dias.join(" e "))).await?;
    Ok(todas.len() as u64)
}

/// A sanção vale hoje (começou e não acabou).
pub fn em_vigor(s: &Sancao, hoje: chrono::NaiveDate) -> bool {
    s.inicio.is_none_or(|i| i <= hoje) && s.fim.is_none_or(|f| f >= hoje)
}

/// A frase da sanção: "CEIS: Impedimento de licitar (Prefeitura de X/MG), de 01/02/2026 até 01/02/2028".
pub fn frase(s: &Sancao) -> String {
    let br = |d: Option<chrono::NaiveDate>| d.map(eng_plataforma::tempo::data_br);
    format!(
        "{}: {}{}{}{}",
        s.cadastro,
        s.categoria.clone().unwrap_or_else(|| "sanção".into()),
        s.orgao
            .as_ref()
            .map(|o| format!(
                " ({o}{})",
                s.uf_orgao
                    .as_ref()
                    .map(|u| format!("/{u}"))
                    .unwrap_or_default()
            ))
            .unwrap_or_default(),
        br(s.inicio)
            .map(|d| format!(", de {d}"))
            .unwrap_or_default(),
        br(s.fim)
            .map(|d| format!(" até {d}"))
            .unwrap_or_else(|| ", sem data de fim".into()),
    )
}

/// As evidências do Raio-X: risco (vai para "atenção" e nunca indica serviço).
pub fn evidencias(l: &[Sancao], hoje: chrono::NaiveDate) -> Vec<crate::dossie::Evidencia> {
    l.iter()
        .filter(|s| em_vigor(s, hoje))
        .take(5)
        .map(|s| {
            let mut e = crate::dossie::evidencia(
                "sancoes",
                format!("Empresa punida — {}", frase(s)),
                "forte",
                Some("https://portaldatransparencia.gov.br/sancoes/consulta".into()),
            );
            e.risco = true;
            e.data = s.inicio;
            e
        })
        .collect()
}

/// Procura o CNPJ (e as outras unidades da mesma empresa) na cópia local.
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("sancoes", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "sancoes").await {
        Ok(false) => {
            return x.consulta(
                "sancoes",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("sancoes", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match Sancoes::por_cnpj(db, cnpj).await {
        Ok(l) => {
            let ev = evidencias(&l, db::hoje());
            if ev.is_empty() {
                x.consulta("sancoes", "nada", "Sem sanção em vigor no CEIS e no CNEP");
            } else {
                x.consulta(
                    "sancoes",
                    "ok",
                    format!("{} sanção(ões) em vigor", ev.len()),
                );
            }
            x.evidencias.extend(ev);
        }
        Err(e) => x.consulta("sancoes", "falhou", e.to_string()),
    }
}

/// As sanções em vigor de uma empresa (o aviso da ficha). Vazio sem a base importada.
pub async fn em_vigor_do_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<String>> {
    let hoje = db::hoje();
    Ok(Sancoes::por_cnpj(db, cnpj)
        .await?
        .iter()
        .filter(|s| em_vigor(s, hoje))
        .map(frase)
        .collect())
}


/// [F26-R06] O relatório de funcionamento: procura o arquivo mais novo de cada cadastro (CEIS e CNEP), sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    let portal = comum::endereco("sancoes", PORTAL);
    let mut achados = Vec::new();
    for (codigo, nome) in CADASTROS {
        let mut dia_achado = None;
        for atras in 0..8u64 {
            let dia = db::hoje() - chrono::Days::new(atras);
            let url = format!("{}/{codigo}/{}", portal.trim_end_matches('/'), dia.format("%Y%m%d"));
            if comum::existe(&url).await {
                dia_achado = Some(dia);
                break;
            }
        }
        match dia_achado {
            Some(d) => achados.push(format!("{nome} de {}", d.format("%d/%m/%Y"))),
            None => {
                return Err(Erro::Regra(format!(
                    "{nome}: o Portal da Transparência não tem o arquivo dos últimos 7 dias"
                )))
            }
        }
    }
    Ok(format!("arquivos mais novos: {}", achados.join(" e ")))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F10-R01] o CSV da CGU (cabeçalho do leiaute, latin-1): só pessoa jurídica; a sanção vencida não vale.
    #[test]
    fn f10_r01_le_o_ceis_e_monta_o_aviso() {
        let csv = "\"CADASTRO\";\"CÓDIGO DA SANÇÃO\";\"TIPO DE PESSOA\";\"CPF OU CNPJ DO SANCIONADO\";\"NOME DO SANCIONADO\";\
\"RAZÃO SOCIAL - CADASTRO RECEITA\";\"CATEGORIA DA SANÇÃO\";\"DATA INÍCIO SANÇÃO\";\"DATA FINAL SANÇÃO\";\
\"DATA PUBLICAÇÃO\";\"ÓRGÃO SANCIONADOR\";\"UF ÓRGÃO SANCIONADOR\"\r\n\
\"CEIS\";\"1\";\"J\";\"11.222.333/0001-81\";\"EXEMPLO\";\"CONSTRUTORA EXEMPLO LTDA\";\"Impedimento/proibição de contratar com prazo determinado\";\"01/02/2026\";\"01/02/2028\";\"03/02/2026\";\"Prefeitura Exemplo\";\"MG\"\r\n\
\"CEIS\";\"2\";\"J\";\"44.555.666/0001-50\";\"OUTRA\";\"OUTRA EXEMPLO S.A.\";\"Suspensão\";\"01/01/2020\";\"01/01/2021\";\"\";\"Órgão\";\"RJ\"\r\n\
\"CEIS\";\"3\";\"F\";\"***.456.789-**\";\"FULANO\";\"\";\"Suspensão\";\"01/01/2026\";\"\";\"\";\"Órgão\";\"SP\"\r\n";
        let bytes = encoding_rs::WINDOWS_1252.encode(csv).0.into_owned();
        let l = ler(bytes.as_slice(), "CEIS").unwrap();
        assert_eq!(l.len(), 2, "sem a pessoa física");
        assert_eq!(l[0].cnpj, "11222333000181");
        let hoje = chrono::NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
        let ev = evidencias(&l, hoje);
        assert_eq!(ev.len(), 1, "a de 2020 já acabou");
        assert!(ev[0].risco);
        assert_eq!(
            ev[0].fato,
            "Empresa punida — CEIS: Impedimento/proibição de contratar com prazo determinado (Prefeitura Exemplo/MG), de 01/02/2026 até 01/02/2028"
        );
    }
}
