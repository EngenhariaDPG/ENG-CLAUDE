//! Os comandos fiscais do Financeiro 1.1: as tabelas com data de início (regime, faixas do Simples,
//! tributos, retenções, receita anterior), a apuração do mês, o lançamento dos impostos a pagar e o
//! cálculo das retenções de uma nota.

use super::Financeiro;
use crate::cadastros;
use crate::fiscal::apuracao::Apuracao;
use crate::fiscal::modelo::{
    DadosFaixa, DadosReceitaAnterior, DadosRegime, DadosRetencao, DadosTributo,
};
use crate::fiscal::retencoes::Retencoes;
use crate::fiscal::servico::{self, ImpostosLancados, TabelasFiscais};
use chrono::{Months, NaiveDate};
use eng_plataforma::comando::{Comando, Registro};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tempo::hoje;
use rust_decimal::Decimal;
use serde::Deserialize;
use ts_rs::TS;

/// Registra os comandos fiscais.
pub fn registrar(r: &mut Registro<Financeiro>) {
    let n = "fin";
    r.registrar::<FinFiscalTabelas>(n);
    r.registrar::<FinRegimeSalvar>(n);
    r.registrar::<FinFaixaSalvar>(n);
    r.registrar::<FinTributoSalvar>(n);
    r.registrar::<FinRetencaoSalvar>(n);
    r.registrar::<FinReceitaAnteriorSalvar>(n);
    r.registrar::<FinFiscalArquivar>(n);
    r.registrar::<FinApuracao>(n);
    r.registrar::<FinImpostosLancar>(n);
    r.registrar::<FinRetencoesCalcular>(n);
}

/// O mês passado (o que se apura por padrão).
fn mes_passado() -> NaiveDate {
    crate::modelo::mes(hoje()) - Months::new(1)
}

comando!(
    /// As tabelas fiscais.
    FinFiscalTabelas, "fin_fiscal_tabelas", TabelasFiscais, {}, |_s, db| servico::tabelas(db)
);
comando!(
    /// Grava o regime a partir de um mês (sem `id`, uma linha nova).
    FinRegimeSalvar, "fin_regime_salvar", TabelasFiscais, {
        /// Id; vazio = novo.
        #[ts(optional = nullable)] id: Option<i64>,
        /// Os dados.
        dados: DadosRegime,
    }, |s, db| servico::salvar_regime(db, s.id, s.dados)
);
comando!(
    /// Grava uma faixa do Simples.
    FinFaixaSalvar, "fin_faixa_salvar", TabelasFiscais, {
        /// Id; vazio = nova.
        #[ts(optional = nullable)] id: Option<i64>,
        /// Os dados.
        dados: DadosFaixa,
    }, |s, db| servico::salvar_faixa(db, s.id, s.dados)
);
comando!(
    /// Grava um tributo sobre a receita.
    FinTributoSalvar, "fin_tributo_salvar", TabelasFiscais, {
        /// Id; vazio = novo.
        #[ts(optional = nullable)] id: Option<i64>,
        /// Os dados.
        dados: DadosTributo,
    }, |s, db| servico::salvar_tributo(db, s.id, s.dados)
);
comando!(
    /// Grava uma retenção.
    FinRetencaoSalvar, "fin_retencao_salvar", TabelasFiscais, {
        /// Id; vazio = nova.
        #[ts(optional = nullable)] id: Option<i64>,
        /// Os dados.
        dados: DadosRetencao,
    }, |s, db| servico::salvar_retencao(db, s.id, s.dados)
);
comando!(
    /// Grava a receita e a folha de um mês de antes do programa.
    FinReceitaAnteriorSalvar, "fin_receita_anterior_salvar", TabelasFiscais, {
        /// Os dados.
        dados: DadosReceitaAnterior,
    }, |s, db| servico::salvar_receita_anterior(db, s.dados)
);
comando!(
    /// Arquiva uma linha de tabela fiscal (`regime`, `faixa_simples`, `tributo` ou `retencao`).
    FinFiscalArquivar, "fin_fiscal_arquivar", TabelasFiscais, {
        /// A tabela.
        tabela: String,
        /// Id.
        id: i64,
    },
    |s, db| async move {
        let tabela: &'static str = match s.tabela.as_str() {
            "regime" => "regime",
            "faixa_simples" => "faixa_simples",
            "tributo" => "tributo",
            "retencao" => "retencao",
            _ => return Err(Erro::validacao("tabela", "Tabela desconhecida")),
        };
        cadastros::arquivar(db, tabela, s.id).await?;
        servico::tabelas(db).await
    }
);
comando!(
    /// A apuração dos impostos de um mês (vazio = o mês passado).
    FinApuracao, "fin_apuracao", Apuracao, {
        /// O mês.
        #[ts(optional = nullable)] mes: Option<NaiveDate>,
    }, |s, db| servico::apurar(db, s.mes.unwrap_or_else(mes_passado))
);
comando!(
    /// Lança os impostos apurados do mês como contas a pagar.
    FinImpostosLancar, "fin_impostos_lancar", ImpostosLancados, {
        /// O mês.
        mes: NaiveDate,
    }, |s, db| servico::lancar(db, s.mes)
);
comando!(
    /// As retenções de uma nota pelas regras que valem na competência.
    FinRetencoesCalcular, "fin_retencoes_calcular", Retencoes, {
        /// O valor da nota.
        #[ts(type = "string")] valor: Decimal,
        /// A competência (vazio = este mês).
        #[ts(optional = nullable)] competencia: Option<NaiveDate>,
        /// Quais (`iss`, `inss`, `irrf`, `pcc`).
        quais: Vec<String>,
    }, |s, db| servico::calcular_retencoes(db, s.valor, s.competencia.unwrap_or_else(hoje), &s.quais)
);
