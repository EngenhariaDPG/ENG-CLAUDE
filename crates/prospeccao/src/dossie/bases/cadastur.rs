//! Hotéis e pousadas (F10-R03): os meios de hospedagem do Cadastur (Ministério do Turismo), no portal CKAN
//! `dados.turismo.gov.br` (conjunto `meios-de-hospedagem`, uma planilha xlsx por trimestre, cerca de 3 MB; os anos
//! antigos vieram em CSV). As colunas vêm pelo nome; a planilha pode ter título em cima do cabeçalho.
//!
//! Hotel tem ar-condicionado em cada quarto, central de água gelada ou VRF: cliente de PMOC (Lei 13.589). Tema
//! "climatizacao".

use super::baixar;
use super::comum::{self, campo, Colunas};
use super::registros_repositorio::{Hospedagem, Hospedagens};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;

/// O portal de dados abertos do Turismo (a variável `ENG_BASE_CADASTUR` troca nos testes).
const PORTAL: &str = "https://dados.turismo.gov.br";

/// As colunas do Cadastur, achadas no cabeçalho.
struct Indices {
    cnpj: usize,
    nome: Option<usize>,
    razao: Option<usize>,
    tipo: Option<usize>,
    situacao: Option<usize>,
    municipio: Option<usize>,
    uf: Option<usize>,
    telefone: Option<usize>,
    email: Option<usize>,
    site: Option<usize>,
}

impl Indices {
    fn de(c: &Colunas) -> Resultado<Self> {
        Ok(Indices {
            cnpj: c.exigir(
                "Cadastur",
                "do CNPJ",
                &["cnpj", "cpf cnpj", "numero do cnpj"],
            )?,
            nome: c.achar(&["nome fantasia", "nome do empreendimento"]),
            razao: c.achar(&["razao social", "nome"]),
            tipo: c.achar(&[
                "tipo de meio de hospedagem",
                "tipo de atividade",
                "subtipo",
                "atividade",
                "tipo",
                "categoria",
            ]),
            situacao: c.achar(&["situacao do cadastro", "situacao"]),
            municipio: c.achar(&["municipio", "cidade"]),
            uf: c.achar(&["uf", "estado"]),
            telefone: c.achar(&["telefone comercial", "telefone", "celular"]),
            email: c.achar(&["email comercial", "e mail", "email"]),
            site: c.achar(&["site", "website", "pagina"]),
        })
    }

    /// Uma linha da planilha.
    fn hospedagem(&self, l: &[String]) -> Option<Hospedagem> {
        let cnpj = comum::cnpj(campo(l, Some(self.cnpj)))?;
        Some(Hospedagem {
            cnpj,
            nome: comum::texto(campo(l, self.nome), 250)
                .or_else(|| comum::texto(campo(l, self.razao), 250)),
            tipo: comum::texto(campo(l, self.tipo), 120),
            situacao: comum::texto(campo(l, self.situacao), 60),
            municipio: comum::texto(campo(l, self.municipio), 120),
            uf: comum::texto(campo(l, self.uf), 2)
                .filter(|u| u.len() == 2)
                .map(|u| u.to_uppercase()),
            telefone: comum::texto(campo(l, self.telefone), 60),
            email: comum::texto(campo(l, self.email), 200).filter(|e| e.contains('@')),
            site: comum::texto(campo(l, self.site), 250),
        })
    }
}

/// As linhas da planilha (a primeira com "CNPJ" é o cabeçalho).
pub fn ler_linhas(linhas: &[Vec<String>]) -> Resultado<Vec<Hospedagem>> {
    let i = comum::linha_do_cabecalho(linhas, &["cnpj"])
        .ok_or_else(|| Erro::Regra("Cadastur: a planilha não tem a coluna do CNPJ".into()))?;
    let idx = Indices::de(&Colunas::new(&linhas[i]))?;
    Ok(linhas[i + 1..]
        .iter()
        .filter_map(|l| idx.hospedagem(l))
        .collect())
}

/// Lê o arquivo baixado (xlsx ou CSV).
fn ler_arquivo(caminho: &std::path::Path) -> Resultado<Vec<Hospedagem>> {
    let bytes_iniciais = {
        use std::io::Read;
        let mut b = [0u8; 2];
        std::fs::File::open(caminho)?.read_exact(&mut b).ok();
        b
    };
    if &bytes_iniciais == b"PK" {
        return ler_linhas(&comum::planilha(caminho, "Cadastur")?);
    }
    let mut lista = Vec::new();
    let mut idx = None;
    comum::ler_csv(std::fs::File::open(caminho)?, "Cadastur", |c, l| {
        let i = match &idx {
            Some(i) => i,
            None => idx.insert(Indices::de(c)?),
        };
        lista.extend(i.hospedagem(l));
        Ok(())
    })?;
    Ok(lista)
}

/// Baixa a planilha mais nova e troca a cópia local.
pub async fn importar(db: &Db, t: &Trabalho) -> Resultado<u64> {
    let portal = comum::endereco("cadastur", PORTAL);
    let r =
        comum::recurso_ckan("Cadastur", &portal, "meios-de-hospedagem", &["XLSX", "CSV"]).await?;
    let caminho = baixar(&r.url, "cadastur.arquivo", t).await?;
    t.texto("Cadastur: lendo a planilha");
    let c = caminho.clone();
    let lista = tokio::task::spawn_blocking(move || ler_arquivo(&c))
        .await
        .map_err(|e| Erro::Regra(format!("Cadastur: {e}")))??;
    let _ = std::fs::remove_file(&caminho);
    Hospedagens::substituir(db, &lista, &format!("Turismo, {}", r.nome)).await
}

/// As evidências do Raio-X (fortes: cadastro oficial).
pub fn evidencias(l: &[Hospedagem], cnpj: &str) -> Vec<crate::dossie::Evidencia> {
    l.iter()
        .take(3)
        .map(|h| {
            let mut e = crate::dossie::evidencia(
                "cadastur",
                format!(
                    "{}{} no Cadastur (Ministério do Turismo){}{}",
                    if h.cnpj == cnpj {
                        ""
                    } else {
                        "Outra unidade da empresa: "
                    },
                    h.tipo
                        .clone()
                        .unwrap_or_else(|| "Meio de hospedagem".into()),
                    h.municipio
                        .as_ref()
                        .map(|m| format!(
                            " em {m}{}",
                            h.uf.as_ref().map(|u| format!("/{u}")).unwrap_or_default()
                        ))
                        .unwrap_or_default(),
                    h.situacao
                        .as_ref()
                        .map(|s| format!(", cadastro {}", s.to_lowercase()))
                        .unwrap_or_default(),
                ),
                "forte",
                Some("https://cadastur.turismo.gov.br/".into()),
            );
            e.tema = Some("climatizacao".into());
            e
        })
        .collect()
}

/// Procura o CNPJ na cópia local.
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("cadastur", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "cadastur").await {
        Ok(false) => {
            return x.consulta(
                "cadastur",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("cadastur", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match Hospedagens::por_cnpj(db, cnpj).await {
        Ok(l) if l.is_empty() => x.consulta("cadastur", "nada", "Sem cadastro no Cadastur"),
        Ok(l) => {
            x.consulta(
                "cadastur",
                "ok",
                format!("{} cadastro(s) no Cadastur", l.len()),
            );
            x.evidencias.extend(evidencias(&l, cnpj));
        }
        Err(e) => x.consulta("cadastur", "falhou", e.to_string()),
    }
}


/// [F26-R06] O relatório de funcionamento: pergunta ao portal do Turismo o arquivo mais novo, sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    let portal = comum::endereco("cadastur", PORTAL);
    let r = comum::recurso_ckan("Cadastur", &portal, "meios-de-hospedagem", &["XLSX", "CSV"]).await?;
    Ok(format!("arquivo mais novo: {}", r.nome))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F10-R03] a planilha do Turismo com título em cima: o cabeçalho é achado e só entra CNPJ.
    #[test]
    fn f10_r03_le_o_cadastur() {
        let l = |c: &[&str]| c.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let linhas = vec![
            l(&["Cadastur - Meios de Hospedagem - 4º trimestre"]),
            l(&[]),
            l(&[
                "Nº do Cadastro",
                "CNPJ",
                "Nome Fantasia",
                "Razão Social",
                "Tipo de Atividade",
                "Situação",
                "Município",
                "UF",
                "Telefone Comercial",
                "E-mail Comercial",
                "Site",
            ]),
            l(&[
                "1",
                "11.222.333/0001-81",
                "Hotel Exemplo",
                "HOTEL EXEMPLO LTDA",
                "Hotel",
                "Em Operação",
                "Juiz de Fora",
                "MG",
                "(32) 3215-0000",
                "contato@hotelexemplo.com.br",
                "",
            ]),
            l(&[
                "2",
                "",
                "Pousada do Fulano",
                "",
                "Pousada",
                "Em Operação",
                "Juiz de Fora",
                "MG",
                "",
                "",
                "",
            ]),
        ];
        let h = ler_linhas(&linhas).unwrap();
        assert_eq!(h.len(), 1);
        assert_eq!(
            (h[0].nome.as_deref(), h[0].tipo.as_deref()),
            (Some("Hotel Exemplo"), Some("Hotel"))
        );
        let ev = evidencias(&h, "11222333000181");
        assert_eq!(
            ev[0].fato,
            "Hotel no Cadastur (Ministério do Turismo) em Juiz de Fora/MG, cadastro em operação"
        );
        assert_eq!(ev[0].tema.as_deref(), Some("climatizacao"));
    }
}
