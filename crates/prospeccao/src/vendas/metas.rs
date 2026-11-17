//! Meta, taxas, previsão de entrada, ritmo da semana e a revisão comercial.

use super::canais::repositorio::NumerosCanais;
use super::canais::{por_canal, repartir_meta, NumerosCanal};
use super::hipoteses::{mercado, ItemMercado};
use super::pilotos::{piloto, Piloto};
use super::repositorio::NumerosComerciais;
use chrono::{Datelike, Duration, NaiveDate};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::ConfigVendas;
use eng_sistema::db::{self, auditar, Db};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::json;
use sqlx::FromRow;
use ts_rs::TS;

/// "2026-10" da data.
fn mes_de(d: NaiveDate) -> String {
    format!("{:04}-{:02}", d.year(), d.month())
}

/// Primeiro e último dia do mês `AAAA-MM`.
fn validar_mes(m: &str) -> Resultado<(NaiveDate, NaiveDate)> {
    let inicio = NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d")
        .map_err(|_| Erro::validacao("mes", "Mês no formato AAAA-MM"))?;
    let fim = inicio
        .checked_add_months(chrono::Months::new(1))
        .unwrap_or(inicio)
        - Duration::days(1);
    Ok((inicio, fim))
}

/// Define a meta de vendas do mês.
pub async fn meta_definir(db: &Db, mes: &str, valor: Decimal) -> Resultado<()> {
    validar_mes(mes)?;
    if valor < Decimal::ZERO {
        return Err(Erro::validacao("valor", "Meta não pode ser negativa"));
    }
    let mut tx = db.begin().await?;
    NumerosComerciais::gravar_meta(&mut tx, mes, valor).await?;
    auditar(
        &mut tx,
        "meta_comercial",
        0,
        "definir",
        None::<&()>,
        Some(&json!({ "mes": mes, "valor": valor })),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// As taxas comerciais (históricas ou padrão).
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Taxas {
    /// Ganhas / (ganhas + perdidas), últimos 12 meses (%).
    pub fechamento_pct: f64,
    /// O fechamento vem do histórico (senão é o padrão)
    pub fechamento_historico: bool,
    /// Ganhas / propostas enviadas e decididas (%).
    pub proposta_para_venda_pct: f64,
    /// Ticket médio das vendas.
    #[ts(type = "string")]
    pub ticket_medio: Decimal,
    /// O ticket vem do histórico.
    pub ticket_historico: bool,
    /// Dias médios entre criar e ganhar a oportunidade.
    pub dias_para_fechar: i64,
    /// Respostas / abordagens nas campanhas (%).
    pub resposta_pct: f64,
}

/// Taxas históricas (com padrões quando ainda não há dados suficientes).
pub async fn taxas(db: &Db) -> Resultado<Taxas> {
    let (ganhas, perdidas, ticket, dias) = NumerosComerciais::fechamentos(db).await?;
    let g = ganhas.to_f64().unwrap_or(0.0);
    let p = perdidas.to_f64().unwrap_or(0.0);
    let historico = g + p >= 10.0;
    let fechamento = if historico { g * 100.0 / (g + p) } else { 30.0 };
    let (prop_ganhas, prop_total) = NumerosComerciais::propostas_decididas(db).await?;
    let pg = prop_ganhas.to_f64().unwrap_or(0.0);
    let pt = prop_total.to_f64().unwrap_or(0.0);
    let prop_venda = if pt >= 10.0 { pg * 100.0 / pt } else { 30.0 };
    let ticket_hist = ticket.filter(|_| g >= 3.0);
    let ticket_medio = match ticket_hist {
        Some(t) => t.round_dp(2),
        None => {
            let m = NumerosComerciais::preco_medio_do_catalogo(db).await?;
            m.unwrap_or(Decimal::from(3000)).round_dp(2)
        }
    };
    let (abord, resp) = NumerosComerciais::respostas(db).await?;
    let a = abord.to_f64().unwrap_or(0.0);
    let resposta = if a >= 20.0 {
        resp.to_f64().unwrap_or(0.0) * 100.0 / a
    } else {
        10.0
    };
    Ok(Taxas {
        fechamento_pct: (fechamento * 10.0).round() / 10.0,
        fechamento_historico: historico,
        proposta_para_venda_pct: (prop_venda * 10.0).round() / 10.0,
        ticket_medio,
        ticket_historico: ticket_hist.is_some(),
        dias_para_fechar: dias
            .and_then(|d| d.to_i64())
            .filter(|_| g >= 3.0)
            .unwrap_or(45),
        resposta_pct: (resposta * 10.0).round() / 10.0,
    })
}

/// A previsão de vendas numa janela de dias (desde a 2.22, ADR 0025, só o funil: contas a receber e
/// renovações eram do Gestão e do Técnico).
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct JanelaPrevisao {
    /// Tamanho da janela em dias.
    pub dias: i64,
    /// Oportunidades abertas × chance do estágio, pela data provável de fechamento (venda nova).
    #[ts(type = "string")]
    pub funil: Decimal,
    /// Renovações esperadas da carteira: o que vence na janela (ADR 0036), separado da venda nova.
    #[ts(type = "string")]
    pub renovacoes: Decimal,
}

/// Previsão de vendas do funil para 30, 60 e 90 dias.
pub async fn previsao(db: &Db) -> Resultado<Vec<JanelaPrevisao>> {
    let t = taxas(db).await?;
    let h = db::hoje();
    let ops = NumerosComerciais::abertas(db).await?;
    // chance de cada oportunidade (estágio + nota da qualificação), ajustada pela taxa histórica
    let ajuste = if t.fechamento_historico {
        t.fechamento_pct / 30.0
    } else {
        1.0
    };
    let mut out = vec![];
    for dias in [30i64, 60, 90] {
        let limite = h + Duration::days(dias);
        let mut funil = Decimal::ZERO;
        for (prob, valor, criado) in &ops {
            let fecha = (criado.date() + Duration::days(t.dias_para_fechar)).max(h);
            if fecha <= limite {
                // a probabilidade gravada: a do estágio, ajustada pela nota da qualificação
                let base = prob.to_f64().unwrap_or(0.0);
                let chance = (base * ajuste).clamp(0.0, 95.0) / 100.0;
                funil += *valor * Decimal::from_f64(chance).unwrap_or_default();
            }
        }
        out.push(JanelaPrevisao {
            dias,
            funil: funil.round_dp(2),
            renovacoes: NumerosCanais::renovacoes_ate(db, limite).await?,
        });
    }
    Ok(out)
}

/// A meta do mês, o vendido e a meta reversa.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct MetaMes {
    /// O mês (AAAA-MM)
    pub mes: String,
    /// Meta do mês.
    #[ts(type = "string | null")]
    pub meta: Option<Decimal>,
    /// Vendas fechadas (oportunidades ganhas) no mês.
    #[ts(type = "string")]
    pub vendido: Decimal,
    /// Do vendido, o que veio da carteira (renovação, cliente antigo, recorrente).
    #[ts(type = "string")]
    pub vendido_carteira: Decimal,
    /// Quanto falta para a meta.
    #[ts(type = "string")]
    pub falta: Decimal,
    /// Percentual da meta já vendido.
    pub pct: f64,
    /// Dias úteis até o fim do mês.
    pub dias_uteis_restantes: i64,
    /// Meta reversa: quanto precisa acontecer para fechar o que falta.
    pub negocios_necessarios: i64,
    /// Propostas a enviar para bater a meta.
    pub propostas_necessarias: i64,
    /// Conversas a ter.
    pub conversas_necessarias: i64,
    /// Abordagens a fazer.
    pub abordagens_necessarias: i64,
    /// Como a conta foi feita, passo a passo.
    pub explicacao: Vec<String>,
}

/// A meta do mês (padrão: o atual) com o que falta e o que precisa acontecer.
pub async fn meta_mes(db: &Db, mes: Option<String>) -> Resultado<MetaMes> {
    let h = db::hoje();
    let mes = mes.unwrap_or_else(|| mes_de(h));
    let (inicio, fim) = validar_mes(&mes)?;
    let meta = NumerosComerciais::meta(db, &mes).await?;
    let vendido = NumerosComerciais::vendido(db, inicio, fim)
        .await?
        .unwrap_or_default();
    let cal = eng_base::calendario::Calendario::carregar(db).await?;
    let mut d = h.max(inicio);
    let mut uteis = 0;
    while d <= fim {
        if cal.util(d) {
            uteis += 1;
        }
        d += Duration::days(1);
    }
    let mut m = MetaMes {
        mes,
        meta,
        vendido,
        vendido_carteira: NumerosCanais::vendido_carteira(db, inicio, fim).await?,
        dias_uteis_restantes: uteis,
        ..Default::default()
    };
    let Some(alvo) = meta else {
        m.explicacao
            .push("Defina a meta do mês para ver o que precisa acontecer.".into());
        return Ok(m);
    };
    m.falta = (alvo - vendido).max(Decimal::ZERO);
    m.pct = if alvo > Decimal::ZERO {
        ((vendido * Decimal::from(100) / alvo)
            .to_f64()
            .unwrap_or(0.0)
            * 10.0)
            .round()
            / 10.0
    } else {
        100.0
    };
    if m.falta.is_zero() {
        m.explicacao.push("Meta do mês batida.".into());
        return Ok(m);
    }
    let t = taxas(db).await?;
    let ticket = t.ticket_medio.max(Decimal::ONE);
    let falta = m.falta.to_f64().unwrap_or(0.0);
    let negocios = (falta / ticket.to_f64().unwrap_or(1.0)).ceil() as i64;
    let propostas = (negocios as f64 / (t.proposta_para_venda_pct / 100.0).max(0.01)).ceil() as i64;
    let conversas = (propostas as f64 / 0.5).ceil() as i64;
    let abordagens = (conversas as f64 / (t.resposta_pct / 100.0).max(0.01)).ceil() as i64;
    m.negocios_necessarios = negocios;
    m.propostas_necessarias = propostas;
    m.conversas_necessarias = conversas;
    m.abordagens_necessarias = abordagens;
    m.explicacao = vec![
        format!(
            "Faltam R$ {} ÷ ticket médio R$ {}{} = {negocios} negócio(s).",
            eng_plataforma::dinheiro::valor(m.falta),
            eng_plataforma::dinheiro::valor(ticket),
            if t.ticket_historico { "" } else { " (estimado pelo catálogo)" }
        ),
        format!(
            "{negocios} ÷ {}% de propostas que viram venda{} = {propostas} proposta(s).",
            t.proposta_para_venda_pct,
            if t.fechamento_historico { "" } else { " (padrão)" }
        ),
        format!("{propostas} proposta(s) ÷ 50% de conversas/visitas que viram proposta = {conversas} conversa(s)."),
        format!("{conversas} conversa(s) ÷ {}% de resposta = {abordagens} abordagem(ns).", t.resposta_pct),
    ];
    Ok(m)
}

/// O ritmo da semana × o necessário.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Ritmo {
    /// Segunda-feira da semana.
    pub semana_inicio: NaiveDate,
    /// Abordagens feitas.
    pub abordagens: i64,
    /// Conversas.
    pub conversas: i64,
    /// Propostas enviadas.
    pub propostas: i64,
    /// Vendas.
    pub vendas: i64,
    /// Abordagens necessárias na semana.
    pub abordagens_meta: i64,
    /// Propostas necessárias na semana.
    pub propostas_meta: i64,
    /// Tarefas comerciais concluídas.
    pub tarefas_concluidas: i64,
    /// Tarefas comerciais atrasadas.
    pub tarefas_atrasadas: i64,
}

/// O que foi feito nesta semana × o necessário para a meta.
pub async fn ritmo(db: &Db, meta: &MetaMes) -> Resultado<Ritmo> {
    let h = db::hoje();
    let seg = h - Duration::days(h.weekday().num_days_from_monday() as i64);
    let [abord, ativ, conv, prop, vend, feitas, atrasadas] =
        NumerosComerciais::semana(db, seg).await?;
    let semanas = ((meta.dias_uteis_restantes as f64) / 5.0).max(1.0);
    Ok(Ritmo {
        semana_inicio: seg,
        abordagens: abord + ativ,
        conversas: conv,
        propostas: prop,
        vendas: vend,
        abordagens_meta: (meta.abordagens_necessarias as f64 / semanas).ceil() as i64,
        propostas_meta: (meta.propostas_necessarias as f64 / semanas).ceil() as i64,
        tarefas_concluidas: feitas,
        tarefas_atrasadas: atrasadas,
    })
}

/// Uma contagem por origem (ou motivo), com o valor.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct ContagemOrigem {
    /// A origem (ou o motivo)
    pub chave: Option<String>,
    /// Quantas.
    pub quantidade: i64,
    /// Valor somado.
    #[ts(type = "string | null")]
    pub valor: Option<Decimal>,
}

/// A revisão comercial da semana.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Revisao {
    /// A meta do mês.
    pub meta: MetaMes,
    /// A previsão de entrada.
    pub previsao: Vec<JanelaPrevisao>,
    /// O ritmo da semana.
    pub ritmo: Ritmo,
    /// As taxas.
    pub taxas: Taxas,
    /// Vendas por origem comercial (90 dias).
    pub vendas_por_origem: Vec<ContagemOrigem>,
    /// Oportunidades abertas por origem.
    pub abertas_por_origem: Vec<ContagemOrigem>,
    /// Motivos de perda (90 dias).
    pub motivos_perda: Vec<ContagemOrigem>,
    /// Números por canal (90 dias), com a parte da meta que falta (ADR 0036).
    pub canais: Vec<NumerosCanal>,
    /// Receita recorrente por mês (contratos da carteira), separada da venda nova.
    #[ts(type = "string")]
    pub recorrente_mensal: Decimal,
    /// As hipóteses mais promissoras.
    pub hipoteses: Vec<ItemMercado>,
    /// Os pilotos em andamento.
    pub pilotos: Vec<Piloto>,
    /// Sugestões de ação em frases curtas.
    pub acoes: Vec<String>,
}

/// Revisão comercial da semana (segunda-feira): tudo numa tela.
pub async fn revisao(db: &Db, cfg: &ConfigVendas) -> Resultado<Revisao> {
    let meta = meta_mes(db, None).await?;
    let previsao = previsao(db).await?;
    let ritmo = ritmo(db, &meta).await?;
    let taxas = taxas(db).await?;
    let vendas_por_origem = NumerosComerciais::vendas_por_origem(db).await?;
    let abertas_por_origem = NumerosComerciais::abertas_por_origem(db).await?;
    let motivos_perda = NumerosComerciais::motivos_de_perda(db).await?;
    let mut canais = por_canal(db, 90).await?;
    repartir_meta(&mut canais, meta.falta);
    let hipoteses: Vec<ItemMercado> = mercado(db, cfg, false).await?.into_iter().take(5).collect();
    let mut pilotos = vec![];
    for id in NumerosComerciais::pilotos_ativos(db).await? {
        pilotos.push(piloto(db, cfg, id).await?);
    }
    let mut acoes = vec![];
    if meta.meta.is_none() {
        acoes.push("Defina a meta do mês.".to_string());
    } else if meta.falta > Decimal::ZERO && ritmo.abordagens < ritmo.abordagens_meta {
        acoes.push(format!(
            "Ritmo abaixo do necessário: {} abordagens nesta semana; precisa de {} por semana.",
            ritmo.abordagens, ritmo.abordagens_meta
        ));
    }
    for p in &pilotos {
        if p.sugestao != "em_andamento" {
            acoes.push(format!(
                "Decidir o piloto {} (sugestão: {}).",
                p.codigo, p.sugestao
            ));
        }
    }
    if pilotos.is_empty() {
        if let Some(h) = hipoteses
            .iter()
            .find(|h| h.h.situacao == "ideia" || h.h.situacao == "ajustar")
        {
            acoes.push(format!(
                "Nenhum piloto rodando: teste a hipótese {} ({}).",
                h.h.codigo, h.h.nome
            ));
        } else if hipoteses.is_empty() {
            acoes.push("Cadastre hipóteses em Resultados → Mercado (serviço × segmento).".into());
        }
    }
    if ritmo.tarefas_atrasadas > 0 {
        acoes.push(format!(
            "{} tarefa(s) atrasada(s) na agenda.",
            ritmo.tarefas_atrasadas
        ));
    }
    acoes.extend(acoes_dos_canais(&canais));
    if let Some(p) = motivos_perda.first() {
        if p.quantidade >= 3 {
            acoes.push(format!(
                "Motivo de perda mais comum: {} ({}x em 90 dias).",
                p.chave.clone().unwrap_or_default(),
                p.quantidade
            ));
        }
    }
    Ok(Revisao {
        meta,
        previsao,
        ritmo,
        taxas,
        vendas_por_origem,
        abertas_por_origem,
        motivos_perda,
        canais,
        recorrente_mensal: NumerosCanais::recorrente_mensal(db).await?,
        hipoteses,
        pilotos,
        acoes,
    })
}

/// O que os números por canal pedem: anúncio sem venda e o canal que mais vende.
pub fn acoes_dos_canais(canais: &[NumerosCanal]) -> Vec<String> {
    let mut acoes = Vec::new();
    if let Some(c) = canais
        .iter()
        .find(|c| c.canal == "inbound" && c.custo.is_some() && c.ganhas == 0)
    {
        acoes.push(format!(
            "Anúncios: R$ {} em 90 dias sem venda; confira o tempo de resposta em Entradas e o anúncio.",
            eng_plataforma::dinheiro::valor(c.custo.unwrap_or_default())
        ));
    }
    if let Some(c) = canais
        .iter()
        .filter(|c| c.ganhas > 0)
        .max_by(|a, b| a.valor.cmp(&b.valor))
    {
        acoes.push(format!(
            "{} trouxe {}% do vendido em 90 dias: mantenha o ritmo nele.",
            c.rotulo,
            c.participacao_pct.to_string().replace('.', ",")
        ));
    }
    acoes
}
