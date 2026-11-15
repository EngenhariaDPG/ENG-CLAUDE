//! O resultado do contrato (ERP 1.0, pendência da 0.6): quanto o contrato faturou e recebeu e quanto
//! custaram as OS dele (horas pelo custo da hora congelado na OS e materiais). Junta dois módulos que
//! não se conhecem (contrato e OS) e, com o Financeiro ligado, o que já foi recebido — por isso mora
//! no núcleo. Só leitura: nada é gravado.

use crate::app::App;
use chrono::NaiveDate;
use eng_erp_complemento::origem::{chave_parcela, SituacaoOrigem};
use eng_plataforma::comando::Comando;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::hoje;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O resultado de um contrato até hoje.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ResultadoContrato {
    /// Parcelas com vencimento até hoje (o que já devia ter sido cobrado).
    #[ts(type = "string")]
    pub faturado: Decimal,
    /// Recebido dessas parcelas (vazio sem o Financeiro ligado).
    #[ts(type = "string | null")]
    pub recebido: Option<Decimal>,
    /// Custo das OS do contrato que não foram canceladas (horas e materiais).
    #[ts(type = "string")]
    pub custo_os: Decimal,
    /// Horas apontadas nessas OS.
    #[ts(type = "string")]
    pub horas: Decimal,
    /// OS concluídas / todas as não canceladas.
    pub os_concluidas: usize,
    /// OS não canceladas.
    pub os_total: usize,
    /// Faturado − custo das OS.
    #[ts(type = "string")]
    pub resultado: Decimal,
    /// Resultado ÷ faturado, em % (vazio sem faturamento).
    #[ts(type = "string | null")]
    pub margem: Option<Decimal>,
}

/// Uma OS para a conta: (custo, horas, concluída).
pub type CustoOs = (Decimal, Decimal, bool);

/// A conta: parcelas (id, vencimento, valor), custos das OS e a situação no Financeiro (se houver).
pub fn calcular(
    parcelas: &[(i64, Option<NaiveDate>, Decimal)],
    os: &[CustoOs],
    situacoes: Option<&[SituacaoOrigem]>,
    hoje: NaiveDate,
) -> ResultadoContrato {
    let vencidas: Vec<_> = parcelas
        .iter()
        .filter(|(_, v, _)| v.is_some_and(|v| v <= hoje))
        .collect();
    let faturado: Decimal = vencidas.iter().map(|(_, _, v)| *v).sum();
    let recebido = situacoes.map(|s| {
        vencidas
            .iter()
            .filter_map(|(id, _, _)| s.iter().find(|x| x.chave == chave_parcela(*id)))
            .map(|x| x.recebido)
            .sum()
    });
    let custo_os: Decimal = os.iter().map(|o| o.0).sum();
    let resultado = faturado - custo_os;
    ResultadoContrato {
        faturado,
        recebido,
        custo_os,
        horas: os.iter().map(|o| o.1).sum(),
        os_concluidas: os.iter().filter(|o| o.2).count(),
        os_total: os.len(),
        resultado,
        margem: (!faturado.is_zero())
            .then(|| (resultado / faturado * Decimal::ONE_HUNDRED).round_dp(1)),
    }
}

/// O resultado do contrato até hoje.
#[derive(Debug, Deserialize, TS)]
pub struct ContratoResultado {
    /// O contrato.
    pub id: i64,
}

impl Comando<App> for ContratoResultado {
    const NOME: &'static str = "resultado_contrato";
    type Saida = ResultadoContrato;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let c = eng_erp_contrato::servico::ver(&db, self.id).await?;
        let parcelas: Vec<_> = c
            .parcelas
            .iter()
            .map(|p| (p.id, p.vencimento, p.valor))
            .collect();
        let filtro = eng_erp_os::repositorio::Filtro {
            contrato_id: Some(self.id),
            ..Default::default()
        };
        let mut os = Vec::new();
        for r in eng_erp_os::servico::listar(&db, &filtro).await? {
            if r.status.as_str() == "cancelada" {
                continue;
            }
            let o = eng_erp_os::servico::ver(&db, r.id).await?;
            os.push((o.custo, o.horas, r.status.as_str() == "concluida"));
        }
        // a situação das parcelas no Financeiro (sem ele, o "recebido" fica vazio)
        let situacoes = if app.complementos().situacao().await.ligado {
            let chaves: Vec<String> = parcelas.iter().map(|p| chave_parcela(p.0)).collect();
            app.complementos()
                .chamar(
                    "fin_situacao_origens",
                    serde_json::json!({ "chaves": chaves }),
                )
                .await
                .ok()
                .and_then(|v| serde_json::from_value::<Vec<SituacaoOrigem>>(v).ok())
        } else {
            None
        };
        Ok(calcular(&parcelas, &os, situacoes.as_deref(), hoje()))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn faturado_menos_custo_das_os() {
        let d = |m, dia| NaiveDate::from_ymd_opt(2026, m, dia);
        let parcelas = [
            (1, d(10, 10), dec!(900)),
            (2, d(11, 10), dec!(900)),
            (3, d(12, 10), dec!(900)),
        ];
        let os = [(dec!(300), dec!(3), true), (dec!(250.50), dec!(2.5), false)];
        let hoje = d(11, 15).unwrap();
        let r = calcular(&parcelas, &os, None, hoje);
        assert_eq!(
            (r.faturado, r.custo_os, r.resultado),
            (dec!(1800), dec!(550.50), dec!(1249.50))
        );
        assert_eq!(
            (r.os_concluidas, r.os_total, r.horas, r.recebido),
            (1, 2, dec!(5.5), None)
        );
        assert_eq!(r.margem, Some(dec!(69.4)));
        let pago = SituacaoOrigem {
            chave: chave_parcela(1),
            status: "pago".into(),
            recebido: dec!(900),
            recebido_em: d(10, 9),
        };
        assert_eq!(
            calcular(&parcelas, &os, Some(&[pago]), hoje).recebido,
            Some(dec!(900))
        );
        assert_eq!(calcular(&[], &[], None, hoje).margem, None);
    }
}
