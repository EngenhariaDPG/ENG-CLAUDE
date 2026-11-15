//! O serviço fiscal: as tabelas (listar, gravar, arquivar, cada gravação auditada), a apuração de um
//! mês com os números do banco, o lançamento dos impostos apurados como contas a pagar e o cálculo
//! das retenções de uma nota.

use super::apuracao::{self, Apuracao, Historico};
use super::modelo::{
    self as fm, vigente, BaseApuracao, DadosFaixa, DadosReceitaAnterior, DadosRegime,
    DadosRetencao, DadosTributo, RegimeTributario,
};
use super::retencoes::{self, Retencoes};
use crate::modelo::{self, DadosTitulo, TipoTitulo};
use crate::repositorio::fiscal::{Faixa, Fiscal, ReceitaAnterior, Regime, Retencao, Tributo};
use crate::repositorio::titulos::Titulos;
use chrono::{Months, NaiveDate};
use eng_plataforma::banco::{auditar, proximo_codigo, Db};
use eng_plataforma::erro::Resultado;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Todas as tabelas fiscais, para a tela.
#[derive(Debug, Clone, Serialize, TS)]
pub struct TabelasFiscais {
    /// O regime, do mais novo ao mais velho.
    pub regimes: Vec<Regime>,
    /// As faixas do Simples.
    pub faixas: Vec<Faixa>,
    /// Os tributos sobre a receita.
    pub tributos: Vec<Tributo>,
    /// As retenções.
    pub retencoes: Vec<Retencao>,
    /// A receita de antes do programa.
    pub receitas_anteriores: Vec<ReceitaAnterior>,
}

/// O que o lançamento dos impostos fez.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ImpostosLancados {
    /// A apuração usada.
    pub apuracao: Apuracao,
    /// Contas a pagar novas.
    pub criados: usize,
    /// Contas a pagar acertadas (o valor ou o vencimento mudou e ainda não foram pagas).
    pub atualizados: usize,
}

/// As tabelas.
pub async fn tabelas(db: &Db) -> Resultado<TabelasFiscais> {
    Ok(TabelasFiscais {
        regimes: Fiscal::regimes(db).await?,
        faixas: Fiscal::faixas(db).await?,
        tributos: Fiscal::tributos(db).await?,
        retencoes: Fiscal::retencoes(db).await?,
        receitas_anteriores: Fiscal::receitas_anteriores(db).await?,
    })
}

/// Grava o regime a partir de um mês (sem `id`, uma linha nova).
pub async fn salvar_regime(db: &Db, id: Option<i64>, d: DadosRegime) -> Resultado<TabelasFiscais> {
    let d = fm::conferir_regime(d)?;
    let mut tx = db.begin().await?;
    let id = Fiscal::salvar_regime(&mut tx, id, &d).await?;
    auditar::<(), _>(&mut tx, "regime", id, "salvar", None, Some(&d)).await?;
    tx.commit().await?;
    tabelas(db).await
}

/// Grava uma faixa do Simples.
pub async fn salvar_faixa(db: &Db, id: Option<i64>, d: DadosFaixa) -> Resultado<TabelasFiscais> {
    let d = fm::conferir_faixa(d)?;
    let mut tx = db.begin().await?;
    let id = Fiscal::salvar_faixa(&mut tx, id, &d).await?;
    auditar::<(), _>(&mut tx, "faixa_simples", id, "salvar", None, Some(&d)).await?;
    tx.commit().await?;
    tabelas(db).await
}

/// Grava um tributo.
pub async fn salvar_tributo(
    db: &Db,
    id: Option<i64>,
    d: DadosTributo,
) -> Resultado<TabelasFiscais> {
    let d = fm::conferir_tributo(d)?;
    let mut tx = db.begin().await?;
    let id = Fiscal::salvar_tributo(&mut tx, id, &d).await?;
    auditar::<(), _>(&mut tx, "tributo", id, "salvar", None, Some(&d)).await?;
    tx.commit().await?;
    tabelas(db).await
}

/// Grava uma retenção.
pub async fn salvar_retencao(
    db: &Db,
    id: Option<i64>,
    d: DadosRetencao,
) -> Resultado<TabelasFiscais> {
    let d = fm::conferir_retencao(d)?;
    let mut tx = db.begin().await?;
    let id = Fiscal::salvar_retencao(&mut tx, id, &d).await?;
    auditar::<(), _>(&mut tx, "retencao", id, "salvar", None, Some(&d)).await?;
    tx.commit().await?;
    tabelas(db).await
}

/// Grava a receita (e a folha) de um mês de antes do programa.
pub async fn salvar_receita_anterior(
    db: &Db,
    d: DadosReceitaAnterior,
) -> Resultado<TabelasFiscais> {
    let d = fm::conferir_receita_anterior(d)?;
    let mut tx = db.begin().await?;
    let antes = Fiscal::salvar_receita_anterior(&mut tx, &d).await?;
    // a tabela não tem id: a auditoria usa o mês como número (202610)
    let id = d
        .mes
        .map(|m| m.format("%Y%m").to_string().parse().unwrap_or(0))
        .unwrap_or(0);
    auditar(
        &mut tx,
        "receita_anterior",
        id,
        "salvar",
        antes.as_ref(),
        Some(&d),
    )
    .await?;
    tx.commit().await?;
    tabelas(db).await
}

/// Soma a receita anterior cadastrada a um mapa mês → valor.
fn somar(
    mapa: &mut std::collections::BTreeMap<NaiveDate, Decimal>,
    linhas: impl Iterator<Item = (NaiveDate, Decimal)>,
) {
    for (m, v) in linhas {
        *mapa.entry(modelo::mes(m)).or_default() += v;
    }
}

/// A receita e a folha dos 15 meses até `comp` (o programa pela base do regime, mais a anterior).
async fn historico(db: &Db, comp: NaiveDate, base: BaseApuracao) -> Resultado<Historico> {
    let de = comp - Months::new(15);
    let mut h = Historico::default();
    let receita = match base {
        BaseApuracao::Competencia => Fiscal::receita_competencia(db, de, comp).await?,
        BaseApuracao::Caixa => Fiscal::receita_caixa(db, de, comp).await?,
    };
    somar(&mut h.receita, receita.into_iter());
    somar(&mut h.folha, Fiscal::folha(db, de, comp).await?.into_iter());
    let anteriores = Fiscal::receitas_anteriores(db).await?;
    somar(
        &mut h.receita,
        anteriores.iter().map(|r| (r.mes, r.receita)),
    );
    somar(&mut h.folha, anteriores.iter().map(|r| (r.mes, r.folha)));
    Ok(h)
}

/// Apura os impostos do mês `comp` (ver [`apuracao::apurar`]) e soma o que os clientes retiveram.
pub async fn apurar(db: &Db, comp: NaiveDate) -> Resultado<Apuracao> {
    let comp = modelo::mes(comp);
    let regimes = Fiscal::regimes(db).await?;
    let base = vigente(&regimes, comp)
        .first()
        .and_then(|r| BaseApuracao::de_texto(&r.apuracao).ok())
        .unwrap_or_default();
    let h = historico(db, comp, base).await?;
    let mut a = apuracao::apurar(
        comp,
        &regimes,
        &Fiscal::faixas(db).await?,
        &Fiscal::tributos(db).await?,
        &h,
    );
    for (total, detalhe) in Fiscal::retidos(db, comp).await? {
        a.retido += total;
        match detalhe {
            Some(det) => {
                for (k, v) in det.0 {
                    *a.retido_detalhe.entry(k).or_default() += v;
                }
            }
            None => *a.retido_detalhe.entry("outras".into()).or_default() += total,
        }
    }
    a.retido = modelo::dinheiro(a.retido);
    Ok(a)
}

/// Quem recebe o imposto (para o título a pagar).
fn credor(codigo: &str) -> &'static str {
    match codigo {
        "simples" => "Receita Federal (DAS do Simples)",
        "iss" => "Prefeitura (ISS)",
        _ => "Receita Federal",
    }
}

/// Lança os impostos apurados do mês como contas a pagar (uma por imposto, pela chave
/// `imposto:<código>:<AAAA-MM>`). Rodar de novo acerta o que mudou e ainda não foi pago; o que já
/// tem baixa fica como está.
pub async fn lancar(db: &Db, comp: NaiveDate) -> Resultado<ImpostosLancados> {
    let a = apurar(db, comp).await?;
    let mut r = ImpostosLancados {
        apuracao: a.clone(),
        criados: 0,
        atualizados: 0,
    };
    let mut tx = db.begin().await?;
    let categoria = Fiscal::categoria_impostos(&mut tx).await?;
    for imp in a.impostos.iter().filter(|i| i.valor > Decimal::ZERO) {
        let origem = format!("imposto:{}:{}", imp.codigo, a.competencia.format("%Y-%m"));
        let d = modelo::conferir_titulo(DadosTitulo {
            tipo: TipoTitulo::Pagar,
            pessoa: credor(&imp.codigo).into(),
            descricao: format!("{} — {}", imp.nome, a.competencia.format("%m/%Y")),
            categoria_id: categoria,
            competencia: Some(a.competencia),
            vencimento: Some(imp.vencimento),
            valor: imp.valor,
            observacoes: Some(imp.memoria.clone()),
            ..Default::default()
        })?;
        match Titulos::da_origem(&mut tx, &origem).await? {
            None => {
                let codigo = proximo_codigo(&mut tx, "PAG").await?;
                let id = Titulos::criar(&mut tx, &codigo, Some((&origem, None)), &d).await?;
                auditar::<(), _>(&mut tx, "titulo", id, "criar", None, Some(&d)).await?;
                r.criados += 1;
            }
            Some(t)
                if t.status == "aberto"
                    && (t.valor != d.valor || t.vencimento != imp.vencimento) =>
            {
                let antes = t.dados()?;
                let d = DadosTitulo {
                    categoria_id: t.categoria_id,
                    ..d
                };
                Titulos::atualizar(&mut tx, t.id, &d).await?;
                auditar(&mut tx, "titulo", t.id, "reapurar", Some(&antes), Some(&d)).await?;
                r.atualizados += 1;
            }
            Some(_) => {}
        }
    }
    tx.commit().await?;
    Ok(r)
}

/// As retenções `quais` de uma nota de `valor` com competência `comp`, pelas regras e pelo regime
/// daquele mês.
pub async fn calcular_retencoes(
    db: &Db,
    valor: Decimal,
    comp: NaiveDate,
    quais: &[String],
) -> Resultado<Retencoes> {
    let regimes = Fiscal::regimes(db).await?;
    let simples = vigente(&regimes, comp)
        .first()
        .is_some_and(|r| r.regime == RegimeTributario::Simples.as_str());
    Ok(retencoes::calcular(
        valor,
        &Fiscal::retencoes(db).await?,
        comp,
        quais,
        simples,
    ))
}
