//! O financeiro do projeto (ERP 1.2, ADR 0047): o contratado (as parcelas dos contratos do projeto e
//! o valor a faturar das OS avulsas), o que já venceu, o custo das OS (horas e materiais) e, com o
//! Financeiro 1.3 ligado, o recebido, as despesas lançadas no projeto e as receitas avulsas dele.
//! Junta o projeto, os contratos, as OS e o complemento — por isso mora no núcleo. Só leitura.

use crate::app::App;
use chrono::NaiveDate;
use eng_erp_complemento::origem::{chave_os, chave_parcela, FinanceiroProjeto};
use eng_plataforma::comando::Comando;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::{hoje, Db};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O resultado do projeto até hoje.
#[derive(Debug, Clone, Serialize, TS, PartialEq, Default)]
pub struct ResultadoProjeto {
    /// O valor previsto na ficha do projeto.
    #[ts(type = "string | null")]
    pub valor_previsto: Option<Decimal>,
    /// Contratado: todas as parcelas dos contratos + o valor a faturar das OS fora de contrato +
    /// as receitas lançadas no projeto (com o Financeiro).
    #[ts(type = "string")]
    pub contratado: Decimal,
    /// O que já venceu disso até hoje.
    #[ts(type = "string")]
    pub faturado: Decimal,
    /// Recebido (vazio sem o Financeiro ligado).
    #[ts(type = "string | null")]
    pub recebido: Option<Decimal>,
    /// Custo das OS não canceladas (horas pelo custo da hora e materiais).
    #[ts(type = "string")]
    pub custo_os: Decimal,
    /// Horas apontadas.
    #[ts(type = "string")]
    pub horas: Decimal,
    /// OS concluídas.
    pub os_concluidas: usize,
    /// OS não canceladas.
    pub os_total: usize,
    /// Despesas lançadas no projeto (vazio sem o Financeiro).
    #[ts(type = "string | null")]
    pub despesas: Option<Decimal>,
    /// Delas, já pagas.
    #[ts(type = "string | null")]
    pub despesas_pagas: Option<Decimal>,
    /// Contratado − custo das OS − despesas.
    #[ts(type = "string")]
    pub resultado: Decimal,
    /// Resultado ÷ contratado, em %.
    #[ts(type = "string | null")]
    pub margem: Option<Decimal>,
    /// Os títulos do projeto no Financeiro (vazio sem ele).
    pub financeiro: Option<FinanceiroProjeto>,
}

/// O que sai do ERP para a conta: parcelas (chave, vencimento, valor) e OS (chave, custo, horas,
/// concluída, valor a faturar fora de contrato, data).
pub struct Entradas {
    /// As parcelas dos contratos.
    pub parcelas: Vec<(String, Option<NaiveDate>, Decimal)>,
    /// As OS não canceladas.
    pub os: Vec<(String, Decimal, Decimal, bool, Decimal, Option<NaiveDate>)>,
}

/// A conta (sem banco): o que entra, o que custa e a margem.
pub fn calcular(
    previsto: Option<Decimal>,
    e: &Entradas,
    fin: Option<FinanceiroProjeto>,
    hoje: NaiveDate,
) -> ResultadoProjeto {
    let venceu = |d: Option<NaiveDate>| d.is_some_and(|d| d <= hoje);
    let parcelas: Decimal = e.parcelas.iter().map(|p| p.2).sum();
    let avulsas: Decimal = e.os.iter().map(|o| o.4).sum();
    // receitas lançadas à mão no projeto (as que vieram das origens já estão nas parcelas e OS)
    let extra: Decimal = fin.as_ref().map_or(Decimal::ZERO, |f| {
        f.titulos
            .iter()
            .filter(|t| t.tipo == "receber" && t.origem.is_none())
            .map(|t| t.valor)
            .sum()
    });
    let contratado = parcelas + avulsas + extra;
    let faturado = e
        .parcelas
        .iter()
        .filter(|p| venceu(p.1))
        .map(|p| p.2)
        .sum::<Decimal>()
        + e.os.iter().filter(|o| o.3).map(|o| o.4).sum::<Decimal>()
        + extra;
    let custo_os: Decimal = e.os.iter().map(|o| o.1).sum();
    let despesas = fin.as_ref().map(|f| f.pagar);
    let resultado = contratado - custo_os - despesas.unwrap_or_default();
    ResultadoProjeto {
        valor_previsto: previsto,
        contratado,
        faturado,
        recebido: fin.as_ref().map(|f| f.recebido),
        custo_os,
        horas: e.os.iter().map(|o| o.2).sum(),
        os_concluidas: e.os.iter().filter(|o| o.3).count(),
        os_total: e.os.len(),
        despesas,
        despesas_pagas: fin.as_ref().map(|f| f.pago),
        resultado,
        margem: (!contratado.is_zero())
            .then(|| (resultado / contratado * Decimal::ONE_HUNDRED).round_dp(1)),
        financeiro: fin,
    }
}

/// Junta as parcelas dos contratos e as OS do projeto.
async fn entradas(db: &Db, contratos: &[i64], ordens: &[i64]) -> Resultado<Entradas> {
    let mut parcelas = Vec::new();
    for c in contratos {
        // o contrato em rascunho ainda não foi fechado: não tem parcelas (elas nascem ao ativar)
        let c = eng_erp_contrato::servico::ver(db, *c).await?;
        if c.status.as_str() == "cancelado" {
            continue;
        }
        parcelas.extend(
            c.parcelas
                .iter()
                .map(|p| (chave_parcela(p.id), p.vencimento, p.valor)),
        );
    }
    let mut os = Vec::new();
    for id in ordens {
        let o = eng_erp_os::servico::ver(db, *id).await?;
        if o.status.as_str() == "cancelada" {
            continue;
        }
        // o valor a faturar só conta na OS fora de contrato (a do contrato é paga pelas parcelas)
        let avulsa = if o.dados.contrato_id.is_none() {
            o.dados.valor_a_faturar.unwrap_or_default()
        } else {
            Decimal::ZERO
        };
        os.push((
            chave_os(o.id),
            o.custo,
            o.horas,
            o.status.as_str() == "concluida",
            avulsa,
            o.dados.data_prevista,
        ));
    }
    Ok(Entradas { parcelas, os })
}

/// O financeiro do projeto até hoje.
#[derive(Debug, Deserialize, TS)]
pub struct ProjetoResultado {
    /// O projeto.
    pub id: i64,
}

impl Comando<App> for ProjetoResultado {
    const NOME: &'static str = "resultado_projeto";
    type Saida = ResultadoProjeto;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let p = eng_erp_projetos::servico::ver(&db, self.id).await?;
        let (_, contratos, ordens) =
            eng_erp_projetos::repositorio::Ligacoes::ids(&db, self.id).await?;
        let e = entradas(&db, &contratos, &ordens).await?;
        // com o Financeiro ligado: o que entrou, as despesas e as receitas lançadas no projeto
        let fin = if app.complementos().situacao().await.ligado {
            let chaves: Vec<&String> = e
                .parcelas
                .iter()
                .map(|p| &p.0)
                .chain(e.os.iter().map(|o| &o.0))
                .collect();
            app.complementos()
                .chamar(
                    "fin_projeto",
                    serde_json::json!({ "projeto_id": self.id, "chaves": chaves }),
                )
                .await
                .ok()
                .and_then(|v| serde_json::from_value::<FinanceiroProjeto>(v).ok())
        } else {
            None
        };
        Ok(calcular(p.resumo.dados.valor_previsto, &e, fin, hoje()))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use eng_erp_complemento::origem::TituloDoProjeto;
    use rust_decimal_macros::dec;

    #[test]
    fn contratado_menos_custos_e_despesas() {
        let d = |m, dia| NaiveDate::from_ymd_opt(2026, m, dia);
        let e = Entradas {
            parcelas: vec![
                ("parcela:1".into(), d(11, 10), dec!(1000)),
                ("parcela:2".into(), d(12, 10), dec!(1000)),
            ],
            os: vec![
                ("os:1".into(), dec!(300), dec!(3), true, dec!(0), d(11, 5)),
                ("os:2".into(), dec!(100), dec!(1), true, dec!(500), d(11, 6)),
            ],
        };
        let hoje = d(11, 15).unwrap();
        let sem = calcular(Some(dec!(2400)), &e, None, hoje);
        assert_eq!(
            (sem.contratado, sem.faturado, sem.custo_os),
            (dec!(2500), dec!(1500), dec!(400))
        );
        assert_eq!(
            (sem.resultado, sem.margem, sem.recebido, sem.despesas),
            (dec!(2100), Some(dec!(84.0)), None, None)
        );
        let t = |tipo: &str, valor, quitado, origem: Option<&str>| TituloDoProjeto {
            id: 1,
            codigo: "X".into(),
            tipo: tipo.into(),
            status: "aberto".into(),
            descricao: "x".into(),
            pessoa: "x".into(),
            vencimento: hoje,
            valor,
            quitado,
            origem: origem.map(String::from),
        };
        let fin = FinanceiroProjeto::de(vec![
            t("receber", dec!(1000), dec!(1000), Some("parcela:1")),
            t("receber", dec!(200), dec!(0), None),
            t("pagar", dec!(350), dec!(350), None),
        ]);
        let com = calcular(None, &e, Some(fin), hoje);
        assert_eq!(
            (
                com.contratado,
                com.recebido,
                com.despesas,
                com.despesas_pagas
            ),
            (
                dec!(2700),
                Some(dec!(1000)),
                Some(dec!(350)),
                Some(dec!(350))
            )
        );
        assert_eq!(com.resultado, dec!(1950));
    }
}
