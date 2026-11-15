//! A cobrança dos atrasados: os títulos a receber vencidos juntos por cliente, com o total, o maior
//! atraso, o próximo contato combinado e a mensagem pronta para mandar (o WhatsApp e o e-mail abrem
//! pelo link, sem automação). Quem nunca foi cobrado, ou cujo contato combinado já chegou, entra em
//! "cobrar hoje". Sem banco.

use crate::repositorio::relatorios::Atrasado;
use chrono::NaiveDate;
use eng_plataforma::dinheiro::reais;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Um cliente com títulos atrasados.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Devedor {
    /// O cliente.
    pub pessoa: String,
    /// CNPJ ou CPF.
    pub documento: Option<String>,
    /// A soma dos saldos.
    #[ts(type = "string")]
    pub total: Decimal,
    /// O maior atraso, em dias.
    pub dias: i64,
    /// O próximo contato combinado mais cedo (vazio = nunca foi cobrado ou nada combinado).
    pub proximo_contato: Option<NaiveDate>,
    /// Cobrar hoje: nunca foi cobrado, ou o contato combinado já chegou.
    pub cobrar_hoje: bool,
    /// A mensagem pronta.
    pub mensagem: String,
    /// Os títulos, do mais antigo ao mais novo.
    pub titulos: Vec<Atrasado>,
}

/// O título já precisa de contato hoje?
pub fn precisa_hoje(a: &Atrasado, hoje: NaiveDate) -> bool {
    a.ultimo_em.is_none() || a.proximo_contato.is_some_and(|p| p <= hoje)
}

/// A mensagem de cobrança de um cliente.
pub fn mensagem(pessoa: &str, titulos: &[Atrasado], total: Decimal) -> String {
    let mut m = format!("Olá, {pessoa}! Tudo bem?\n\nConsta em aberto:\n");
    for t in titulos {
        let nota = t
            .documento_fiscal
            .as_deref()
            .map(|n| format!(" (NF {n})"))
            .unwrap_or_default();
        m.push_str(&format!(
            "• {}{nota} — vencimento {} — {}\n",
            t.descricao,
            t.vencimento.format("%d/%m/%Y"),
            reais(t.saldo)
        ));
    }
    if titulos.len() > 1 {
        m.push_str(&format!("Total: {}\n", reais(total)));
    }
    m.push_str("\nSe já pagou, por favor desconsidere e me envie o comprovante. Obrigado!");
    m
}

/// Junta os atrasados por cliente; quem precisa de contato hoje primeiro, depois o maior atraso.
pub fn devedores(atrasados: Vec<Atrasado>, hoje: NaiveDate) -> Vec<Devedor> {
    let mut l: Vec<Devedor> = Vec::new();
    for a in atrasados {
        let chave = (a.pessoa.clone(), a.pessoa_documento.clone());
        let i = match l
            .iter()
            .position(|d| (d.pessoa.clone(), d.documento.clone()) == chave)
        {
            Some(i) => i,
            None => {
                l.push(Devedor {
                    pessoa: chave.0,
                    documento: chave.1,
                    total: Decimal::ZERO,
                    dias: 0,
                    proximo_contato: None,
                    cobrar_hoje: false,
                    mensagem: String::new(),
                    titulos: Vec::new(),
                });
                l.len() - 1
            }
        };
        let d = &mut l[i];
        d.total += a.saldo;
        d.dias = d.dias.max((hoje - a.vencimento).num_days());
        d.cobrar_hoje |= precisa_hoje(&a, hoje);
        d.proximo_contato = match (d.proximo_contato, a.proximo_contato) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        };
        d.titulos.push(a);
    }
    for d in &mut l {
        d.titulos.sort_by_key(|t| t.vencimento);
        d.mensagem = mensagem(&d.pessoa, &d.titulos, d.total);
    }
    l.sort_by_key(|d| (!d.cobrar_hoje, -d.dias));
    l
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(dia: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, dia).unwrap()
    }

    fn a(id: i64, pessoa: &str, venc: u32, saldo: Decimal, proximo: Option<u32>) -> Atrasado {
        Atrasado {
            id,
            codigo: format!("REC-{id}"),
            pessoa: pessoa.into(),
            pessoa_documento: None,
            descricao: format!("Parcela {id}"),
            referencia: None,
            documento_fiscal: (id == 1).then(|| "123".into()),
            vencimento: d(venc),
            saldo,
            ultimo_canal: proximo.map(|_| "whatsapp".into()),
            ultimo_em: proximo.map(|_| d(1).and_hms_opt(9, 0, 0).unwrap()),
            ultimo_obs: None,
            proximo_contato: proximo.map(d),
        }
    }

    #[test]
    fn junta_por_cliente_e_diz_quem_cobrar_hoje() {
        let l = devedores(
            vec![
                a(1, "Condomínio Exemplo", 5, dec!(900), None),
                a(2, "Condomínio Exemplo", 10, dec!(445), None),
                a(3, "Indústria Exemplo", 1, dec!(1800), Some(20)),
            ],
            d(14),
        );
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].pessoa, "Condomínio Exemplo", "nunca cobrado vem antes");
        assert_eq!((l[0].total, l[0].dias), (dec!(1345), 9));
        assert!(!l[1].cobrar_hoje, "o contato combinado é no dia 20");
        assert!(l[0].mensagem.contains("(NF 123)") && l[0].mensagem.contains("Total: R$ 1.345,00"));
    }
}
