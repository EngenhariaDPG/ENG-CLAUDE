//! Checklist de início (ADR 0034): depois do aceite, o que falta para começar o serviço — sinal, ART,
//! dados para a nota fiscal, data de início. Nasce no aceite com os passos padrão; a agenda lembra
//! enquanto houver passo aberto. Não controla a execução (ADR 0025): é a passagem da venda.

use super::modelo::{parcelas_em_valores, Proposta, PropostaCompleta, StatusProposta};
use super::repositorio::Propostas;
use super::{proposta_tx, ver};
use eng_plataforma::dinheiro::reais as moeda;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{auditar, Db};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um passo do checklist de início.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
pub struct PassoInicio {
    /// O que fazer.
    pub item: String,
    /// Feito.
    #[serde(default)]
    pub feito: bool,
    /// Observação (nº da ART, data combinada…).
    #[serde(default)]
    pub obs: Option<String>,
    /// Como pedir ao cliente (vazio: o passo é só seu, como a ART).
    #[serde(default)]
    pub para_cliente: Option<String>,
}

/// Os passos padrão para começar: o sinal (se houver parcelas), os dados da nota, a ART, a data de
/// início e, sem comprovante do aceite, guardar o aceite por escrito.
pub fn passos_padrao(p: &Proposta, valor: Decimal) -> Vec<PassoInicio> {
    let passo = |item: String, cliente: Option<String>| PassoInicio {
        item,
        feito: false,
        obs: None,
        para_cliente: cliente,
    };
    let mut l = Vec::new();
    if let Some((desc, v, quando)) = parcelas_em_valores(&p.parcelas.0, valor).into_iter().next() {
        let desc = desc.to_lowercase();
        let quando = quando.map(|q| format!(", {q}")).unwrap_or_default();
        l.push(passo(
            format!("Receber {desc} ({}{quando})", moeda(v)),
            Some(format!("o pagamento de {desc} ({}{quando})", moeda(v))),
        ));
    }
    l.push(passo(
        "Pegar os dados para a nota fiscal (razão social, CNPJ, endereço e e-mail da nota)".into(),
        Some("os dados para a nota fiscal (razão social, CNPJ, endereço e e-mail da nota)".into()),
    ));
    l.push(passo("Registrar a ART no CREA".into(), None));
    l.push(passo(
        "Combinar a data de início e quem recebe a equipe no local".into(),
        Some("a melhor data para começarmos e quem nos recebe no local".into()),
    ));
    if p.aceite_arquivo_id.is_none()
        && !matches!(p.aceite_canal.as_deref(), Some("email" | "whatsapp"))
    {
        l.push(passo(
            "Guardar o aceite por escrito (proposta assinada, e-mail ou WhatsApp)".into(),
            Some("o aceite por escrito (a proposta assinada ou um \"de acordo\" por e-mail ou WhatsApp)".into()),
        ));
    }
    l
}

/// De 1 a 20 passos, cada um com texto (até 200 caracteres; observação até 300).
pub fn validar_passos(l: &[PassoInicio]) -> Resultado<Vec<PassoInicio>> {
    if l.is_empty() || l.len() > 20 {
        return Err(Erro::validacao("passos", "De 1 a 20 passos"));
    }
    l.iter()
        .map(|x| {
            let item: String = x.item.trim().chars().take(200).collect();
            if item.is_empty() {
                return Err(Erro::validacao("passos", "Passo sem texto"));
            }
            Ok(PassoInicio {
                item,
                feito: x.feito,
                obs: curto(x.obs.as_deref()),
                para_cliente: curto(x.para_cliente.as_deref()),
            })
        })
        .collect()
}

fn curto(t: Option<&str>) -> Option<String> {
    t.map(str::trim)
        .filter(|o| !o.is_empty())
        .map(|o| o.chars().take(300).collect())
}

/// O que ainda falta pedir ao cliente, para a mensagem (um por linha).
pub fn pendencias(l: &[PassoInicio]) -> String {
    l.iter()
        .filter(|x| !x.feito)
        .filter_map(|x| x.para_cliente.as_deref())
        .map(|x| format!("• {x}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Grava o checklist da proposta aceita.
pub async fn salvar(db: &Db, id: i64, passos: Vec<PassoInicio>) -> Resultado<PropostaCompleta> {
    let passos = validar_passos(&passos)?;
    let mut tx = db.begin().await?;
    let p = proposta_tx(&mut tx, id).await?;
    if p.status != StatusProposta::Aceita.as_str() {
        return Err(Erro::Regra(
            "O checklist de início é da proposta aceita".into(),
        ));
    }
    Propostas::gravar_inicio(&mut tx, id, &passos).await?;
    auditar(
        &mut tx,
        "proposta",
        id,
        "inicio",
        p.inicio.as_ref().map(|j| &j.0),
        Some(&passos),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn passos_validos_e_pendencias() {
        assert!(validar_passos(&[]).is_err());
        assert!(validar_passos(&[PassoInicio::default()]).is_err());
        let l = validar_passos(&[
            PassoInicio {
                item: " Registrar a ART ".into(),
                feito: true,
                obs: Some("  ".into()),
                para_cliente: None,
            },
            PassoInicio {
                item: "Receber o sinal".into(),
                para_cliente: Some("o pagamento do sinal".into()),
                ..Default::default()
            },
            PassoInicio {
                item: "Conferir a NR".into(),
                ..Default::default()
            },
        ])
        .unwrap();
        assert_eq!(l[0].item, "Registrar a ART");
        assert_eq!(l[0].obs, None);
        assert_eq!(pendencias(&l), "• o pagamento do sinal");
    }
}
