//! O que a empresa é obrigada a ter pela atividade (ADR 0028): o grau de risco oficial da NR-4
//! (Anexo I, pelo CNAE principal) com o SESMT do Anexo II, e as regras da tabela de obrigações
//! (`exigencia_cnae`) que casam com o CNAE principal e os secundários. Viram evidências como as das
//! fontes; o tema de cada uma leva aos serviços do catálogo.

use super::Evidencia;
use eng_crm::catalogo::exigencias::{self, Exigencia};
use eng_crm::catalogo::nr4;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use std::collections::HashMap;

const URL_NR4: &str = "https://www.gov.br/trabalho-e-emprego/pt-br/acesso-a-informacao/participacao-social/conselhos-e-orgaos-colegiados/comissao-tripartite-partitaria-permanente/normas-regulamentadora/normas-regulamentadoras-vigentes/norma-regulamentadora-no-4-nr-4";

/// A descrição do CNAE como frase ("COMÉRCIO VAREJISTA…" → "Comércio varejista…").
pub fn como_frase(s: &str) -> String {
    if s.chars().any(char::is_lowercase) {
        return s.to_string();
    }
    let minusculas = s.to_lowercase();
    let mut c = minusculas.chars();
    c.next()
        .map(|p| p.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// O CNAE no formato da Receita ("4120-4/00").
pub fn cnae_formatado(cnae: i32) -> String {
    let s = format!("{cnae:07}");
    format!("{}-{}/{}", &s[..4], &s[4..5], &s[5..])
}

/// As evidências da atividade: o grau de risco da NR-4 (do CNAE principal) e as regras da tabela.
/// `nomes`: a descrição de cada CNAE, quando a base tem.
pub fn evidencias(
    principal: Option<i32>,
    secundarios: &[i32],
    regras: &[Exigencia],
    nomes: &HashMap<i32, String>,
) -> Vec<Evidencia> {
    let mut v = Vec::new();
    if let Some(c) = principal {
        if let (Some(g), Some((tecnico, engenheiro))) = (
            nr4::grau_de_risco(c),
            nr4::grau_de_risco(c).and_then(nr4::sesmt),
        ) {
            v.push(Evidencia {
                fonte: "nr4".into(),
                fato: format!(
                    "Grau de risco {g} na NR-4 (classe {}): SESMT com técnico de segurança a partir de {tecnico} \
                     empregados no estabelecimento e engenheiro de segurança a partir de {engenheiro}",
                    nr4::classe_formatada(c)
                ),
                tema: (g >= 3).then(|| "seguranca_trabalho".to_string()),
                url: Some(URL_NR4.into()),
                forca: "forte".into(),
                ..Default::default()
            });
        }
    }
    for a in exigencias::aplicar(regras, principal, secundarios) {
        let atividade = nomes
            .get(&a.cnae)
            .map(|n| format!("{} (", como_frase(n)))
            .unwrap_or_else(|| "Atividade (".into());
        v.push(Evidencia {
            fonte: "obrigacoes".into(),
            fato: format!(
                "{atividade}CNAE {}{}): {}{}",
                cnae_formatado(a.cnae),
                if a.principal { "" } else { ", secundário" },
                a.regra.exigencia,
                a.regra
                    .norma
                    .as_ref()
                    .map(|n| format!(" — {n}"))
                    .unwrap_or_default()
            ),
            tema: Some(a.regra.tema.clone()),
            forca: if a.principal { "forte" } else { "media" }.into(),
            ..Default::default()
        });
    }
    v
}

/// Lê as regras e os nomes dos CNAEs e monta as evidências da atividade.
pub async fn da_atividade(
    db: &Db,
    principal: Option<i32>,
    secundarios: &[i32],
) -> Resultado<Vec<Evidencia>> {
    if principal.is_none() && secundarios.is_empty() {
        return Ok(vec![]);
    }
    let regras = exigencias::listar(db, false).await?;
    let codigos: Vec<i32> = principal
        .into_iter()
        .chain(secundarios.iter().copied())
        .collect();
    let nomes: HashMap<i32, String> = eng_base::cadastros::cnaes_por_codigo(db, &codigos)
        .await?
        .into_iter()
        .map(|c| (c.codigo, c.descricao))
        .collect();
    Ok(evidencias(principal, secundarios, &regras, &nomes))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grau_de_risco_e_regras_viram_evidencias() {
        let regras = vec![
            Exigencia {
                id: 1,
                cnae_prefixo: "4731".into(),
                tema: "inflamaveis".into(),
                exigencia: "Posto de combustível: prontuário da instalação".into(),
                norma: Some("NR-20".into()),
                arquivado_em: None,
                servico_codigo_erp: None,
            },
            Exigencia {
                id: 2,
                cnae_prefixo: "4322302".into(),
                tema: "climatizacao".into(),
                exigencia: "Clientes precisam de PMOC".into(),
                norma: None,
                arquivado_em: None,
                servico_codigo_erp: None,
            },
        ];
        let nomes = HashMap::from([(
            4731800,
            "Comércio varejista de combustíveis para veículos automotores".to_string(),
        )]);
        let ev = evidencias(Some(4731800), &[4322302], &regras, &nomes);
        assert_eq!(
            ev[0].fato,
            "Grau de risco 3 na NR-4 (classe 47.31-8): SESMT com técnico de segurança a partir de 101 empregados no estabelecimento e engenheiro de segurança a partir de 501"
        );
        assert_eq!(ev[0].tema.as_deref(), Some("seguranca_trabalho"));
        assert_eq!(
            ev[1].fato,
            "Comércio varejista de combustíveis para veículos automotores (CNAE 4731-8/00): Posto de combustível: prontuário da instalação — NR-20"
        );
        assert_eq!(
            (ev[1].forca.as_str(), ev[2].forca.as_str()),
            ("forte", "media")
        );
        assert_eq!(
            ev[2].fato,
            "Atividade (CNAE 4322-3/02, secundário): Clientes precisam de PMOC"
        );
        // grau 1 ou 2: a evidência fica, sem tema (não vira necessidade sozinha)
        let ev = evidencias(Some(7732201), &[], &[], &HashMap::new());
        assert_eq!(ev.len(), 1);
        assert!(ev[0].tema.is_none());
        assert_eq!(cnae_formatado(500301), "0500-3/01");
        assert_eq!(
            como_frase("COMÉRCIO VAREJISTA DE GLP"),
            "Comércio varejista de glp"
        );
        assert_eq!(como_frase("Já escrito"), "Já escrito");
    }
}
