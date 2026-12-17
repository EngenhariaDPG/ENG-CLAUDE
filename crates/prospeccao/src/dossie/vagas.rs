//! As vagas de emprego que mostram equipamento (fase 24, F24-R04): empresa que anuncia "operador de caldeira",
//! "operador de ponte rolante" ou "técnico de refrigeração" está dizendo qual equipamento tem.
//!
//! Só pela busca que o CRM já usa (o mesmo buscador da pesquisa), sem entrar nos sites de vaga: LinkedIn, Indeed e
//! outros proíbem a raspagem nos termos de uso. Uma busca por empresa: o nome com "vaga" e a cidade. Conta o
//! resultado que cita a empresa (as palavras do nome), fala de vaga e traz um termo de equipamento; o termo diz o
//! tema do catálogo (caldeira → vasos de pressão, ponte rolante → içamento...).

use super::{curto, evidencia, Alvo, Evidencia, Extras};
use crate::pesquisa::{palavras_nome, ResultadoBusca};

/// Os termos de equipamento e o tema do catálogo de cada um (os códigos de `eng_crm::catalogo::temas`).
pub const TERMOS: [(&str, &str); 22] = [
    ("caldeira", "vasos_pressao"),
    ("vaso de pressão", "vasos_pressao"),
    ("compressor", "vasos_pressao"),
    ("autoclave", "vasos_pressao"),
    ("ponte rolante", "icamento"),
    ("munck", "icamento"),
    ("guindaste", "icamento"),
    ("talha", "icamento"),
    ("empilhadeira", "frota_equipamentos"),
    ("operador de máquinas", "maquinas"),
    ("prensa", "maquinas"),
    ("torno", "maquinas"),
    ("refrigeração", "climatizacao"),
    ("ar-condicionado", "climatizacao"),
    ("ar condicionado", "climatizacao"),
    ("chiller", "climatizacao"),
    ("trabalho em altura", "trabalho_altura"),
    ("espaço confinado", "seguranca_trabalho"),
    ("eletricista", "eletricidade"),
    ("subestação", "eletricidade"),
    ("brigadista", "incendio"),
    ("gerador", "eletricidade"),
];

/// Palavras que dizem que o resultado é uma vaga.
const VAGA: [&str; 5] = [
    "vaga",
    "emprego",
    "contrata",
    "oportunidade",
    "trabalhe conosco",
];

/// O texto em minúsculas, para comparar sem se importar com maiúsculas.
fn minusculo(s: &str) -> String {
    s.to_lowercase()
}

/// O primeiro termo de equipamento no texto, com o tema.
pub fn termo_no_texto(texto: &str) -> Option<(&'static str, &'static str)> {
    let t = minusculo(texto);
    TERMOS.iter().find(|(termo, _)| t.contains(termo)).copied()
}

/// O resultado é uma vaga da empresa com um equipamento: cita a maioria das palavras do nome, fala de vaga e
/// traz um termo de equipamento.
pub fn vaga_com_equipamento(
    r: &ResultadoBusca,
    nome: &str,
) -> Option<(&'static str, &'static str)> {
    let texto = format!("{} {}", r.titulo, r.trecho);
    let t = minusculo(&texto);
    // as palavras do nome e do texto do mesmo jeito (sem acento, minúsculas, 4 letras ou mais)
    let (palavras, do_texto) = (palavras_nome(nome), palavras_nome(&texto));
    let do_nome = palavras.iter().filter(|p| do_texto.contains(p)).count();
    let cita_empresa = !palavras.is_empty() && do_nome * 2 >= palavras.len();
    (cita_empresa && VAGA.iter().any(|v| t.contains(v)))
        .then(|| termo_no_texto(&texto))
        .flatten()
}

/// A evidência de uma vaga: média (a busca pode trazer vaga de outra empresa com nome parecido).
pub fn evidencia_da_vaga(r: &ResultadoBusca, termo: &str, tema: &str) -> Evidencia {
    let mut e = evidencia(
        "vagas",
        format!(
            "Vaga que cita \"{termo}\": {} — {}",
            curto(&r.titulo, 120),
            curto(&r.trecho, 160)
        ),
        "media",
        Some(r.url.clone()),
    );
    e.tema = Some(tema.to_string());
    e
}

/// Lê os resultados da busca: uma evidência por termo de equipamento (até 3).
pub fn ler(resultados: &[ResultadoBusca], nome: &str) -> Vec<Evidencia> {
    let mut vistos: Vec<&str> = Vec::new();
    let mut l = Vec::new();
    for r in resultados {
        if let Some((termo, tema)) = vaga_com_equipamento(r, nome) {
            if !vistos.contains(&termo) && l.len() < 3 {
                vistos.push(termo);
                l.push(evidencia_da_vaga(r, termo, tema));
            }
        }
    }
    l
}

/// Uma busca pelo nome com "vaga" e a cidade.
pub async fn coletar(pesq: &mut crate::pesquisa::Pesquisador, alvo: &Alvo, x: &mut Extras) {
    let nome = if alvo.nome.trim().is_empty() {
        alvo.razao_social.trim()
    } else {
        alvo.nome.trim()
    };
    if nome.is_empty() {
        return x.consulta("vagas", "pulado", "Empresa sem nome");
    }
    let consulta = format!("\"{nome}\" vaga {}", alvo.cidade.as_deref().unwrap_or(""));
    match pesq.buscar(consulta.trim()).await {
        Ok(r) if r.is_empty() && pesq.busca_bloqueada() => {
            x.consulta("vagas", "falhou", "O buscador pediu verificação")
        }
        Ok(r) => {
            let l = ler(&r, nome);
            if l.is_empty() {
                x.consulta("vagas", "nada", "Nenhuma vaga com equipamento na busca");
            } else {
                x.consulta(
                    "vagas",
                    "ok",
                    format!("{} vaga(s) citam equipamento", l.len()),
                );
                x.evidencias.extend(l);
            }
        }
        Err(e) => x.consulta("vagas", "falhou", e.to_string()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn r(titulo: &str, trecho: &str) -> ResultadoBusca {
        ResultadoBusca {
            titulo: titulo.into(),
            url: format!("https://exemplo/{}", titulo.len()),
            trecho: trecho.into(),
        }
    }

    /// [F24-R04] a vaga da empresa que cita equipamento vira evidência ligada ao tema; a de outra empresa, não.
    #[test]
    fn f24_r04_vaga_com_equipamento_da_empresa() {
        let nome = "Laticínios Exemplo";
        let l = ler(
            &[
                r(
                    "Vaga de Operador de Caldeira - Laticínios Exemplo",
                    "A Laticínios Exemplo contrata operador de caldeira",
                ),
                r(
                    "Operador de caldeira - Outra Empresa",
                    "Vaga de operador de caldeira",
                ), // não é a empresa
                r("Laticínios Exemplo - notícias", "Nova caldeira instalada"), // não é vaga
                r(
                    "Laticínios Exemplo contrata",
                    "Vaga: técnico de refrigeração industrial",
                ),
                r(
                    "Laticínios Exemplo: vaga",
                    "operador de caldeira, turno da noite",
                ), // termo repetido
            ],
            nome,
        );
        assert_eq!(l.len(), 2, "{l:?}");
        assert_eq!(
            (l[0].tema.as_deref(), l[1].tema.as_deref()),
            (Some("vasos_pressao"), Some("climatizacao"))
        );
        assert!(l[0].fato.starts_with("Vaga que cita \"caldeira\""));
        assert_eq!(l[0].forca, "media");
    }

    /// [F24-R04] cada termo de equipamento aponta para um tema que existe no catálogo.
    #[test]
    fn f24_r04_temas_existem_no_catalogo() {
        for (_, tema) in TERMOS {
            assert!(
                eng_crm::catalogo::temas::TEMAS
                    .iter()
                    .any(|t| t.codigo == tema),
                "tema {tema} fora do catálogo"
            );
        }
    }
}
