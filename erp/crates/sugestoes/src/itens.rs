//! Os itens do orçamento a partir do pedido do cliente ("preciso do PMOC de 12 aparelhos e do laudo
//! da caldeira"). Primeiro as palavras escolhem os candidatos do catálogo (sem a IA, eles mesmos são a
//! sugestão); depois a IA escolhe entre os candidatos — só ids que existem — e a quantidade.

use crate::{perguntar, Sugestao};
use eng_erp_catalogo::servico::ResumoServico;
use eng_plataforma::texto::normalizar;
use eng_sistema::config::ConfigIa;
use eng_sistema::ia::{Esquema, Ia};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// Quantos candidatos do catálogo vão para a IA (modelo pequeno, contexto curto).
const CANDIDATOS: usize = 12;

/// Um item sugerido para o orçamento.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ItemSugerido {
    /// O serviço do catálogo.
    pub servico_id: i64,
    /// O nome do serviço.
    pub nome: String,
    /// A quantidade.
    #[ts(type = "string")]
    pub quantidade: Decimal,
    /// Por que (o trecho do pedido que levou a ele).
    pub motivo: Option<String>,
}

/// As palavras que contam (3 letras ou mais, sem as vazias, sem o plural).
fn palavras(t: &str) -> Vec<String> {
    const VAZIAS: &[&str] = &[
        "para",
        "com",
        "que",
        "dos",
        "das",
        "uma",
        "preciso",
        "precisa",
        "queremos",
        "quero",
        "fazer",
        "servico",
        "servicos",
        "orcamento",
        "nosso",
        "nossa",
        "empresa",
    ];
    sem_hifen(t)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| p.len() >= 3 && !VAZIAS.contains(p))
        .map(|p| p.trim_end_matches('s').to_string())
        .collect()
}

/// O texto normalizado com os códigos juntos ("NR-13" → "nr13"), para casar pedido e catálogo.
fn sem_hifen(t: &str) -> String {
    normalizar(t).replace('-', "")
}

/// Os serviços do catálogo com palavras do pedido, os de mais palavras primeiro.
pub fn candidatos<'a>(pedido: &str, catalogo: &'a [ResumoServico]) -> Vec<&'a ResumoServico> {
    let ps = palavras(pedido);
    let mut l: Vec<(usize, &ResumoServico)> = catalogo
        .iter()
        .filter(|s| s.arquivado_em.is_none())
        .map(|s| {
            let alvo = sem_hifen(&format!(
                "{} {} {}",
                s.nome,
                s.codigo.as_deref().unwrap_or(""),
                s.categoria.as_deref().unwrap_or("")
            ));
            (ps.iter().filter(|p| alvo.contains(p.as_str())).count(), s)
        })
        .filter(|(n, _)| *n > 0)
        .collect();
    l.sort_by_key(|(n, s)| (std::cmp::Reverse(*n), s.nome.clone()));
    l.into_iter().map(|(_, s)| s).take(CANDIDATOS).collect()
}

/// Uma quantidade escrita no pedido logo antes de uma palavra do serviço ("12 aparelhos").
fn um(s: &ResumoServico) -> ItemSugerido {
    ItemSugerido {
        servico_id: s.id,
        nome: s.nome.clone(),
        quantidade: Decimal::ONE,
        motivo: None,
    }
}

/// O que a IA escolheu, conferido: só ids dos candidatos, quantidade positiva, sem repetir.
pub fn conferir(resposta: &Value, cands: &[&ResumoServico]) -> Vec<ItemSugerido> {
    let mut l: Vec<ItemSugerido> = Vec::new();
    for x in resposta["itens"].as_array().into_iter().flatten() {
        let id = x["servico"]
            .as_str()
            .and_then(|t| t.trim().parse::<i64>().ok());
        let Some(s) = id.and_then(|id| cands.iter().find(|c| c.id == id)) else {
            continue;
        };
        if l.iter().any(|i| i.servico_id == s.id) {
            continue;
        }
        let q = x["quantidade"]
            .as_f64()
            .and_then(|q| Decimal::try_from(q).ok())
            .filter(|q| *q > Decimal::ZERO)
            .unwrap_or(Decimal::ONE)
            .round_dp(2);
        let motivo = x["motivo"]
            .as_str()
            .map(str::trim)
            .filter(|m| !m.is_empty())
            .map(String::from);
        l.push(ItemSugerido {
            quantidade: q,
            motivo,
            ..um(s)
        });
    }
    l
}

/// Sugere os itens do orçamento para o `pedido`, entre os serviços do `catalogo`.
pub async fn sugerir(
    ia_srv: &Ia,
    cfg: &ConfigIa,
    pedido: &str,
    catalogo: &[ResumoServico],
) -> Sugestao<Vec<ItemSugerido>> {
    let cands = candidatos(pedido, catalogo);
    let pelas_palavras = || cands.iter().take(3).map(|s| um(s)).collect::<Vec<_>>();
    if cands.is_empty() {
        return Sugestao::sem_ia(
            vec![],
            "Nenhum serviço do catálogo combina com o pedido: escolha os itens à mão",
        );
    }
    let lista = cands
        .iter()
        .map(|s| {
            format!(
                "- {}: {} (cobrado por {})",
                s.id,
                s.nome,
                s.unidade.as_str()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let sistema = "Você monta orçamentos de uma empresa de engenharia. Escolha, entre os serviços da lista, \
os que atendem o pedido do cliente e a quantidade de cada um (aparelhos, pontos, visitas, meses…). \
Use só serviços da lista, pelo número. Não invente serviço nem quantidade que o pedido não sugere (na dúvida, 1).";
    let usuario = format!("Pedido do cliente:\n{pedido}\n\nServiços do catálogo:\n{lista}");
    let ids: Vec<String> = cands.iter().map(|s| s.id.to_string()).collect();
    let esquema = Esquema::Objeto(vec![(
        "itens",
        Esquema::ListaObjeto {
            item: Box::new(Esquema::Objeto(vec![
                ("servico", Esquema::Escolha(ids)),
                ("quantidade", Esquema::Numero),
                ("motivo", Esquema::Mensagem),
            ])),
            max: 6,
        },
    )]);
    match perguntar(ia_srv, cfg, sistema, &usuario, &esquema, 400).await {
        Ok(r) => {
            let l = conferir(&r, &cands);
            if l.is_empty() {
                Sugestao::sem_ia(
                    pelas_palavras(),
                    "A IA não escolheu nenhum serviço; estes têm palavras do pedido",
                )
            } else {
                Sugestao::da_ia(l)
            }
        }
        Err(aviso) => Sugestao::sem_ia(pelas_palavras(), aviso),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use eng_erp_catalogo::servico::modelo::UnidadeServico;
    use serde_json::json;

    pub(crate) fn servico(id: i64, nome: &str) -> ResumoServico {
        ResumoServico {
            id,
            codigo: None,
            nome: nome.into(),
            categoria: None,
            unidade: UnidadeServico::Servico,
            preco_base: None,
            custo: Decimal::ZERO,
            margem_percentual: None,
            exige_art: false,
            recorrente: false,
            avisos: 0,
            arquivado_em: None,
        }
    }

    #[test]
    fn candidatos_pelas_palavras_e_resposta_conferida() {
        let cat = vec![
            servico(1, "PMOC"),
            servico(2, "Inspeção NR-13"),
            servico(3, "Laudo de caldeira NR-13"),
            servico(4, "Plano de rigging"),
        ];
        let c = candidatos("Preciso do laudo da caldeira (NR-13) e do PMOC", &cat);
        assert_eq!(c.iter().map(|s| s.id).collect::<Vec<_>>(), vec![3, 2, 1]);
        assert!(candidatos("bom dia", &cat).is_empty());
        let r = json!({ "itens": [
            { "servico": "3", "quantidade": 2.0, "motivo": "laudo da caldeira" },
            { "servico": "9", "quantidade": 1.0, "motivo": "inventado" },
            { "servico": "3", "quantidade": 1.0, "motivo": "repetido" },
            { "servico": "1", "quantidade": 0.0, "motivo": "" }
        ]});
        let l = conferir(&r, &c);
        assert_eq!(
            l.iter()
                .map(|i| (i.servico_id, i.quantidade))
                .collect::<Vec<_>>(),
            vec![(3, Decimal::TWO), (1, Decimal::ONE)]
        );
        assert_eq!(l[1].motivo, None);
    }
}
