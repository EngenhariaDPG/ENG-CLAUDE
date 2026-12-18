//! Escolas privadas (F24-R03): os microdados do Censo Escolar da educação básica do INEP
//! (`download.inep.gov.br/dados_abertos/microdados_censo_escolar_<ano>.zip`, cerca de 30 MB, um CSV latin1 com `;`).
//! Ficam só as escolas privadas em atividade (`TP_DEPENDENCIA` 4, `TP_SITUACAO_FUNCIONAMENTO` 1) das UFs da base da
//! Receita, com o CNPJ da escola e o da mantenedora (a rede ou a fundação).
//!
//! A escola tem o que pede engenharia: salas com ar-condicionado (PMOC), gerador, elevador, piscina, cozinha. O Raio-X
//! acha a escola pelo CNPJ dela ou pelo da mantenedora (pela raiz).

use super::comum::{self, campo, Colunas};
use super::fase24_repositorio::{Escola, Escolas};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::db::Db;

/// Onde ficam os arquivos do INEP (a variável `ENG_BASE_INEP_ESCOLAS` troca nos testes).
const ENDERECO: &str = "https://download.inep.gov.br/dados_abertos";

/// O catálogo de escolas do INEP (a ficha pública de cada escola).
const CATALOGO: &str =
    "https://www.gov.br/inep/pt-br/acesso-a-informacao/dados-abertos/inep-data/catalogo-de-escolas";

/// A infraestrutura que interessa: a coluna do censo e o nome para a tela.
const INFRA: [(&str, &str); 9] = [
    ("IN_ENERGIA_GERADOR_FOSSIL", "gerador"),
    ("IN_ACESSIBILIDADE_ELEVADOR", "elevador"),
    ("IN_PISCINA", "piscina"),
    ("IN_QUADRA_ESPORTES_COBERTA", "quadra coberta"),
    ("IN_AUDITORIO", "auditório"),
    ("IN_LABORATORIO_CIENCIAS", "laboratório de ciências"),
    ("IN_COZINHA", "cozinha"),
    ("IN_REFEITORIO", "refeitório"),
    ("IN_ENERGIA_RENOVAVEL", "energia renovável"),
];

/// As colunas do censo, achadas no cabeçalho.
struct Indices {
    codigo: usize,
    dependencia: usize,
    situacao: Option<usize>,
    nome: Option<usize>,
    cnpj: Option<usize>,
    mantenedora: Option<usize>,
    municipio: Option<usize>,
    uf: Option<usize>,
    matriculas: Option<usize>,
    climatizadas: Option<usize>,
    infra: Vec<(usize, &'static str)>,
}

impl Indices {
    fn de(c: &Colunas) -> Resultado<Self> {
        let exata = |n: &str| c.exata(n);
        Ok(Indices {
            codigo: c.exigir("Censo Escolar", "do código da escola", &["CO_ENTIDADE"])?,
            dependencia: c.exigir("Censo Escolar", "da dependência", &["TP_DEPENDENCIA"])?,
            situacao: exata("TP_SITUACAO_FUNCIONAMENTO"),
            nome: exata("NO_ENTIDADE"),
            cnpj: exata("NU_CNPJ_ESCOLA_PRIVADA"),
            mantenedora: exata("NU_CNPJ_MANTENEDORA"),
            municipio: exata("NO_MUNICIPIO"),
            uf: exata("SG_UF"),
            matriculas: exata("QT_MAT_BAS"),
            climatizadas: exata("QT_SALAS_UTILIZA_CLIMATIZADAS"),
            infra: INFRA
                .iter()
                .filter_map(|(col, nome)| exata(col).map(|i| (i, *nome)))
                .collect(),
        })
    }

    /// Uma linha do censo: só escola privada, em atividade, das UFs pedidas e com algum CNPJ.
    fn escola(&self, l: &[String], ano: i32, ufs: &[String]) -> Option<Escola> {
        if campo(l, Some(self.dependencia)) != "4" {
            return None;
        }
        if self.situacao.is_some() && campo(l, self.situacao) != "1" {
            return None;
        }
        let uf = comum::texto(campo(l, self.uf), 2).map(|u| u.to_uppercase());
        if !comum::uf_aceita(ufs, uf.as_deref()) {
            return None;
        }
        let cnpj = comum::cnpj(campo(l, self.cnpj));
        let cnpj_mantenedora = comum::cnpj(campo(l, self.mantenedora));
        if cnpj.is_none() && cnpj_mantenedora.is_none() {
            return None;
        }
        let numero = |i: Option<usize>| campo(l, i).trim().parse::<i32>().ok();
        let infra: Vec<&str> = self
            .infra
            .iter()
            .filter(|(i, _)| campo(l, Some(*i)) == "1")
            .map(|(_, n)| *n)
            .collect();
        Some(Escola {
            codigo: comum::texto(campo(l, Some(self.codigo)), 8)?,
            cnpj,
            cnpj_mantenedora,
            nome: comum::texto(campo(l, self.nome), 250),
            municipio: comum::texto(campo(l, self.municipio), 120),
            uf,
            ano,
            matriculas: numero(self.matriculas),
            salas_climatizadas: numero(self.climatizadas),
            infraestrutura: (!infra.is_empty()).then(|| infra.join(", ")),
        })
    }
}

/// Lê o CSV da educação básica.
pub fn ler<R: std::io::Read>(leitor: R, ano: i32, ufs: &[String]) -> Resultado<Vec<Escola>> {
    let mut lista = Vec::new();
    let mut idx = None;
    comum::ler_csv(leitor, "Censo Escolar", |c, l| {
        let i = match &idx {
            Some(i) => i,
            None => idx.insert(Indices::de(c)?),
        };
        lista.extend(i.escola(l, ano, ufs));
        Ok(())
    })?;
    Ok(lista)
}

/// Abre o zip do INEP e lê o CSV da educação básica que vem dentro.
fn ler_zip(caminho: &std::path::Path, ano: i32, ufs: &[String]) -> Resultado<Vec<Escola>> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(caminho)?)
        .map_err(|e| Erro::Regra(format!("Censo Escolar: {e}")))?;
    let i = (0..z.len())
        .find(|&i| {
            z.name_for_index(i).is_some_and(|n| {
                let n = n.to_lowercase();
                n.contains("ed_basica") && n.ends_with(".csv")
            })
        })
        .ok_or_else(|| {
            Erro::Regra("Censo Escolar: o zip não tem o CSV da educação básica".into())
        })?;
    let f = z
        .by_index(i)
        .map_err(|e| Erro::Regra(format!("Censo Escolar: {e}")))?;
    ler(f, ano, ufs)
}

/// O censo mais novo publicado: tenta o ano passado e volta até três anos.
async fn achar_ano() -> Resultado<(i32, String)> {
    let base = comum::endereco("inep_escolas", ENDERECO);
    let hoje = eng_plataforma::tempo::agora().date();
    // F28-R02: guarda o último erro de rede, para a falha dizer a causa (antes: "não respondeu (internet?)")
    let mut erro = None;
    for ano in (chrono::Datelike::year(&hoje) - 3..chrono::Datelike::year(&hoje)).rev() {
        let url = format!(
            "{}/microdados_censo_escolar_{ano}.zip",
            base.trim_end_matches('/')
        );
        match comum::perguntar(&url).await {
            Ok(true) => return Ok((ano, url)),
            Ok(false) => {}
            Err(e) => erro = Some(e),
        }
    }
    Err(Erro::Regra(match erro {
        Some(e) => format!("Censo Escolar: o INEP não respondeu: {e}"),
        None => "Censo Escolar: o INEP não tem o arquivo dos últimos 3 anos (o endereço mudou?)".into(),
    }))
}

/// Baixa o censo mais novo e troca a cópia local.
pub async fn importar(db: &Db, ufs: &[String], t: &Trabalho) -> Resultado<u64> {
    let (ano, url) = achar_ano().await?;
    let caminho = super::baixar(&url, "censo_escolar.zip", t).await?;
    t.texto(format!("Censo Escolar {ano}: lendo as escolas"));
    let (c, u) = (caminho.clone(), ufs.to_vec());
    let lista = tokio::task::spawn_blocking(move || ler_zip(&c, ano, &u))
        .await
        .map_err(|e| Erro::Regra(format!("Censo Escolar: {e}")))??;
    let _ = std::fs::remove_file(&caminho);
    Escolas::substituir(db, &lista, &format!("INEP, censo {ano}")).await
}

/// O fato de uma escola: matrículas, salas com ar-condicionado e a infraestrutura.
fn fato(e: &Escola, cnpj: &str) -> String {
    let mut partes = Vec::new();
    if let Some(m) = e.matriculas.filter(|m| *m > 0) {
        partes.push(format!(
            "{} matrículas",
            eng_plataforma::dinheiro::milhar(m as u64)
        ));
    }
    if let Some(s) = e.salas_climatizadas.filter(|s| *s > 0) {
        partes.push(format!("{s} salas com ar-condicionado"));
    }
    partes.extend(e.infraestrutura.iter().cloned());
    format!(
        "{} {} no Censo Escolar {} (INEP){}{}",
        if e.cnpj.as_deref() == Some(cnpj) {
            "Escola privada"
        } else {
            "Escola da mesma mantenedora:"
        },
        e.nome.as_deref().unwrap_or("sem nome"),
        e.ano,
        e.municipio
            .as_ref()
            .map(|m| format!(
                " em {m}{}",
                e.uf.as_ref().map(|u| format!("/{u}")).unwrap_or_default()
            ))
            .unwrap_or_default(),
        if partes.is_empty() {
            String::new()
        } else {
            format!(": {}", partes.join(", "))
        },
    )
}

/// As evidências do Raio-X (fortes: censo oficial), no máximo 3 escolas.
pub fn evidencias(l: &[Escola], cnpj: &str) -> Vec<crate::dossie::Evidencia> {
    l.iter()
        .take(3)
        .map(|e| {
            let mut ev = crate::dossie::evidencia(
                "inep_escolas",
                fato(e, cnpj),
                "forte",
                Some(CATALOGO.into()),
            );
            let gerador = e
                .infraestrutura
                .as_deref()
                .is_some_and(|i| i.contains("gerador"));
            ev.tema = if e.salas_climatizadas.unwrap_or(0) > 0 {
                Some("climatizacao".into())
            } else if gerador {
                Some("eletricidade".into())
            } else {
                None
            };
            ev
        })
        .collect()
}

/// Procura o CNPJ (da escola ou da mantenedora) na cópia local.
pub async fn coletar(db: &Db, alvo: &crate::dossie::Alvo, x: &mut crate::dossie::Extras) {
    let Some(cnpj) = &alvo.cnpj else {
        return x.consulta("inep_escolas", "pulado", "Empresa sem CNPJ");
    };
    match super::repositorio::Bases::importada(db, "inep_escolas").await {
        Ok(false) => {
            return x.consulta(
                "inep_escolas",
                "pulado",
                "Base não importada (Configurações → Bases públicas)",
            )
        }
        Err(e) => return x.consulta("inep_escolas", "falhou", e.to_string()),
        Ok(true) => {}
    }
    match Escolas::por_cnpj(db, cnpj).await {
        Ok(l) if l.is_empty() => x.consulta("inep_escolas", "nada", "Sem escola no Censo Escolar"),
        Ok(l) => {
            x.consulta(
                "inep_escolas",
                "ok",
                format!("{} escola(s) no Censo Escolar", l.len()),
            );
            x.evidencias.extend(evidencias(&l, cnpj));
        }
        Err(e) => x.consulta("inep_escolas", "falhou", e.to_string()),
    }
}


/// [F26-R06] O relatório de funcionamento: procura o censo mais novo no INEP, sem baixar.
pub(super) async fn sondar() -> Resultado<String> {
    let (ano, _) = achar_ano().await?;
    Ok(format!("censo mais novo: {ano}"))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F24-R03] o CSV do censo: só escola privada em atividade, das UFs pedidas, com CNPJ; a infraestrutura vem
    /// pela coluna exata (QT_MAT_BAS e não QT_MAT_BAS_FEM).
    #[test]
    fn f24_r03_le_o_censo_escolar() {
        let csv = "NU_ANO_CENSO;SG_UF;NO_MUNICIPIO;NO_ENTIDADE;CO_ENTIDADE;TP_DEPENDENCIA;TP_SITUACAO_FUNCIONAMENTO;\
                   NU_CNPJ_ESCOLA_PRIVADA;NU_CNPJ_MANTENEDORA;QT_MAT_BAS_FEM;QT_MAT_BAS;QT_SALAS_UTILIZA_CLIMATIZADAS;\
                   IN_PISCINA;IN_ACESSIBILIDADE_ELEVADOR;IN_ENERGIA_GERADOR_FOSSIL\n\
                   2025;MG;Juiz de Fora;COLÉGIO EXEMPLO;31000001;4;1;11222333000181;99888777000166;400;820;24;1;1;0\n\
                   2025;MG;Juiz de Fora;ESCOLA ESTADUAL;31000002;2;1;;;100;300;0;0;0;0\n\
                   2025;MG;Juiz de Fora;COLÉGIO FECHADO;31000003;4;2;11222333000262;;0;0;0;0;0;0\n\
                   2025;MG;Matias Barbosa;COLÉGIO EXEMPLO II;31000004;4;1;;99888777000166;50;90;0;0;0;1\n\
                   2025;SP;Campinas;COLÉGIO SP;35000001;4;1;22333444000190;;50;90;0;0;0;0\n";
        let latin1: Vec<u8> = csv.chars().map(|c| c as u32 as u8).collect();
        let l = ler(latin1.as_slice(), 2025, &["MG".into()]).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].nome.as_deref(), Some("COLÉGIO EXEMPLO"));
        assert_eq!(
            (l[0].matriculas, l[0].salas_climatizadas),
            (Some(820), Some(24))
        );
        assert_eq!(l[0].infraestrutura.as_deref(), Some("elevador, piscina"));
        let ev = evidencias(&l, "11222333000181");
        assert_eq!(
            ev[0].fato,
            "Escola privada COLÉGIO EXEMPLO no Censo Escolar 2025 (INEP) em Juiz de Fora/MG: 820 matrículas, \
             24 salas com ar-condicionado, elevador, piscina"
        );
        assert_eq!(ev[0].tema.as_deref(), Some("climatizacao"));
        assert!(ev[1]
            .fato
            .starts_with("Escola da mesma mantenedora: COLÉGIO EXEMPLO II"));
        assert_eq!(ev[1].tema.as_deref(), Some("eletricidade"));
    }
}
