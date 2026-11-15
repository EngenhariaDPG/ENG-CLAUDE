//! O que o ERP avisa ao Eng CRM, só dos clientes ligados aos dois programas:
//!
//! | Aviso | Quando |
//! | --- | --- |
//! | `proposta` | o orçamento de uma oportunidade do Eng CRM foi enviado, aceito ou recusado |
//! | `contrato` | o contrato ficou ativo, encerrado ou cancelado |
//! | `os` | a OS foi concluída ou cancelada |
//! | `fatura` | a parcela venceu sem pagamento (atrasada) ou, depois de atrasar, foi paga |
//!
//! Cada mudança vira um aviso com um id que não se repete (`os-OS-2026-0003-concluida`): olhar de
//! novo não duplica, e o Eng CRM ignora o repetido. A fila guarda o que não foi entregue (o Eng CRM
//! fechado, a rede fora) e manda na próxima conversa.

use crate::cliente::ClienteCrm;
use crate::repositorio::Integracao;
use chrono::NaiveDate;
use eng_erp_complemento::origem::{chave_parcela, SituacaoOrigem};
use eng_erp_contrato::repositorio::{Contratos, Parcelas};
use eng_erp_orcamento::modelo::StatusOrcamento;
use eng_erp_os::repositorio::Ordens;
use eng_plataforma::erro::Resultado;
use eng_protocolo::integracao_v1::{
    AvisoErpV1, ContratoErpV1, FaturaErpV1, OrigemErpV1, OsErpV1, PropostaErpV1,
};
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use std::collections::HashMap;

/// Quem é quem nos dois programas.
struct Mapa {
    /// parceiro → cliente no Eng CRM.
    clientes: HashMap<i64, i64>,
    /// orçamento (qualquer revisão) → oportunidade.
    orcamentos: HashMap<i64, i64>,
    /// contrato → oportunidade.
    contratos: HashMap<i64, i64>,
    /// OS → oportunidade.
    os: HashMap<i64, i64>,
}

impl Mapa {
    /// A origem do aviso: o cliente e, se houver, a oportunidade.
    fn origem(&self, parceiro: i64, op: Option<i64>) -> Option<OrigemErpV1> {
        Some(OrigemErpV1 {
            cliente_id_eng: Some(*self.clientes.get(&parceiro)?),
            cliente_cnpj: None,
            oportunidade_id_eng: op,
        })
    }
}

/// Os vínculos de um tipo como mapa id no ERP → id no Eng CRM.
async fn mapa(db: &Db, tipo: &str) -> Resultado<HashMap<i64, i64>> {
    Ok(Integracao::vinculos(db, tipo)
        .await?
        .into_iter()
        .map(|(eng, erp)| (erp, eng))
        .collect())
}

/// Guarda o aviso (se novo). Devolve 1 se é novo.
async fn avisar<T: serde::Serialize>(
    db: &Db,
    id: &str,
    tipo: &str,
    referencia: &str,
    dados: &T,
) -> Resultado<usize> {
    let v = serde_json::to_value(dados).unwrap_or_default();
    Ok(Integracao::avisar(db, id, tipo, referencia, &v).await? as usize)
}

/// Os avisos de proposta; preenche o mapa de orçamentos (todas as revisões de cada um).
async fn propostas(db: &Db, m: &mut Mapa) -> Resultado<usize> {
    let mut novos = 0;
    for (op, primeiro) in Integracao::vinculos(db, "oportunidade_orcamento").await? {
        let mut o = eng_erp_orcamento::servico::ver(db, primeiro).await?;
        m.orcamentos.insert(o.id, op);
        while let Some(prox) = o.substituido_por {
            o = eng_erp_orcamento::servico::ver(db, prox).await?;
            m.orcamentos.insert(o.id, op);
        }
        let (status, opcao) = match o.status {
            StatusOrcamento::Enviado => (
                "enviada",
                o.dados
                    .opcoes
                    .iter()
                    .position(|x| x.recomendada)
                    .unwrap_or(0),
            ),
            StatusOrcamento::Aceito => ("aceita", o.aceite.as_ref().map(|a| a.opcao).unwrap_or(0)),
            StatusOrcamento::Recusado => ("recusada", 0),
            _ => continue,
        };
        let Some(origem) = m.origem(o.dados.parceiro_id, Some(op)) else {
            continue;
        };
        let valor = (status != "recusada")
            .then(|| o.totais.get(opcao).map(|t| t.preco))
            .flatten();
        let motivo = o.recusa.as_ref().map(|r| {
            let obs = r
                .obs
                .as_deref()
                .map(|x| format!(": {x}"))
                .unwrap_or_default();
            format!("{}{obs}", r.motivo.as_str().replace('_', " "))
        });
        let p = PropostaErpV1 {
            id_erp: o.id.to_string(),
            numero: format!("{} rev. {}", o.codigo, o.revisao),
            origem,
            status: status.into(),
            valor,
            motivo,
            descricao: Some(o.dados.titulo.clone()),
        };
        let id = format!("proposta-{}-r{}-{status}", o.codigo, o.revisao);
        novos += avisar(db, &id, "proposta", &o.codigo, &p).await?;
    }
    Ok(novos)
}

/// Os avisos de contrato. Devolve (novos, contratos ligados: id → código).
async fn contratos(
    db: &Db,
    m: &Mapa,
    parceiros: &[i64],
) -> Resultado<(usize, HashMap<i64, String>)> {
    let mut novos = 0;
    let mut ligados = HashMap::new();
    for c in Contratos::para_integracao(db, parceiros).await? {
        let op = m
            .contratos
            .get(&c.id)
            .copied()
            .or_else(|| c.orcamento_id.and_then(|o| m.orcamentos.get(&o).copied()));
        let Some(origem) = m.origem(c.parceiro_id, op) else {
            continue;
        };
        ligados.insert(c.id, c.codigo.clone());
        let mensal = c
            .valor_periodo
            .filter(|_| c.periodicidade_meses > 0)
            .map(|v| (v / Decimal::from(c.periodicidade_meses)).round_dp(2));
        let d = ContratoErpV1 {
            id_erp: c.id.to_string(),
            numero: c.codigo.clone(),
            origem,
            status: c.status.clone(),
            inicio: c.inicio,
            fim: c.fim,
            valor_mensal: mensal,
            valor_total: None,
            descricao: Some(c.titulo.clone()),
        };
        novos += avisar(
            db,
            &format!("contrato-{}-{}", c.codigo, c.status),
            "contrato",
            &c.codigo,
            &d,
        )
        .await?;
    }
    Ok((novos, ligados))
}

/// Os avisos de OS concluída ou cancelada.
async fn ordens(db: &Db, m: &Mapa, parceiros: &[i64]) -> Resultado<usize> {
    let mut novos = 0;
    for o in Ordens::para_integracao(db, parceiros).await? {
        let op =
            m.os.get(&o.id)
                .or_else(|| o.contrato_id.and_then(|c| m.contratos.get(&c)))
                .or_else(|| o.orcamento_id.and_then(|x| m.orcamentos.get(&x)))
                .copied();
        let Some(origem) = m.origem(o.parceiro_id, op) else {
            continue;
        };
        let d = OsErpV1 {
            id_erp: o.id.to_string(),
            numero: o.codigo.clone(),
            origem,
            status: o.status.clone(),
            concluida_em: o.concluida_em.map(|x| x.date()),
            descricao: Some(o.titulo.clone()),
        };
        novos += avisar(
            db,
            &format!("os-{}-{}", o.codigo, o.status),
            "os",
            &o.codigo,
            &d,
        )
        .await?;
    }
    Ok(novos)
}

/// As chaves das parcelas dos contratos dos clientes ligados (para perguntar ao Financeiro).
pub async fn chaves_de_fatura(db: &Db) -> Resultado<Vec<String>> {
    let parceiros: Vec<i64> = mapa(db, "cliente").await?.into_keys().collect();
    let contratos: Vec<i64> = Contratos::para_integracao(db, &parceiros)
        .await?
        .iter()
        .map(|c| c.id)
        .collect();
    Ok(Parcelas::para_integracao(db, &contratos)
        .await?
        .iter()
        .map(|p| chave_parcela(p.id))
        .collect())
}

/// Os avisos de fatura: atrasada (venceu sem pagar) e paga (só a que atrasou antes).
async fn faturas(
    db: &Db,
    m: &Mapa,
    ligados: &HashMap<i64, String>,
    situacoes: &[SituacaoOrigem],
    hoje: NaiveDate,
) -> Resultado<usize> {
    let por_chave: HashMap<&str, &SituacaoOrigem> =
        situacoes.iter().map(|s| (s.chave.as_str(), s)).collect();
    let contratos: Vec<i64> = ligados.keys().copied().collect();
    let parceiro_de: HashMap<i64, i64> =
        Contratos::para_integracao(db, &m.clientes.keys().copied().collect::<Vec<_>>())
            .await?
            .iter()
            .map(|c| (c.id, c.parceiro_id))
            .collect();
    let mut novos = 0;
    for p in Parcelas::para_integracao(db, &contratos).await? {
        let chave = chave_parcela(p.id);
        let Some(s) = por_chave.get(chave.as_str()) else {
            continue;
        };
        let atrasou = format!("fatura-{chave}-atrasada");
        let status = match s.status.as_str() {
            "pago" if Integracao::ja_avisado(db, &atrasou).await? => "paga",
            "aberto" | "parcial" if p.vencimento.is_some_and(|v| v < hoje) => "atrasada",
            _ => continue,
        };
        let parceiro = parceiro_de.get(&p.contrato_id).copied().unwrap_or_default();
        let Some(origem) = m.origem(parceiro, m.contratos.get(&p.contrato_id).copied()) else {
            continue;
        };
        let numero = format!(
            "{} — {}",
            ligados.get(&p.contrato_id).cloned().unwrap_or_default(),
            p.descricao
        );
        let d = FaturaErpV1 {
            id_erp: chave.clone(),
            numero: numero.chars().take(80).collect(),
            origem,
            status: status.into(),
            valor: p.valor,
            vencimento: p.vencimento,
            pago_em: s.recebido_em,
        };
        novos += avisar(
            db,
            &format!("fatura-{chave}-{status}"),
            "fatura",
            &chave,
            &d,
        )
        .await?;
    }
    Ok(novos)
}

/// Olha o que mudou e põe os avisos novos na fila. `situacoes`: a situação das parcelas no
/// Financeiro (vazio sem o complemento: sem avisos de fatura). Devolve quantos avisos novos.
pub async fn gerar(db: &Db, situacoes: &[SituacaoOrigem], hoje: NaiveDate) -> Resultado<usize> {
    let mut m = Mapa {
        clientes: mapa(db, "cliente").await?,
        orcamentos: HashMap::new(),
        contratos: mapa(db, "oportunidade_contrato").await?,
        os: mapa(db, "oportunidade_os").await?,
    };
    if m.clientes.is_empty() {
        return Ok(0);
    }
    let parceiros: Vec<i64> = m.clientes.keys().copied().collect();
    let mut novos = propostas(db, &mut m).await?;
    let (n, ligados) = contratos(db, &m, &parceiros).await?;
    novos += n + ordens(db, &m, &parceiros).await?;
    novos += faturas(db, &m, &ligados, situacoes, hoje).await?;
    Ok(novos)
}

/// Manda ao Eng CRM o que está na fila e anota a resposta de cada aviso. Devolve quantos foram.
pub async fn enviar(db: &Db, cli: &ClienteCrm) -> Resultado<usize> {
    let fila = Integracao::a_enviar(db).await?;
    if fila.is_empty() {
        return Ok(0);
    }
    let avisos: Vec<AvisoErpV1> = fila
        .iter()
        .map(|s| AvisoErpV1 {
            id: s.id.clone(),
            tipo: s.tipo.clone(),
            ocorrido_em: Some(s.criado_em),
            dados: s.dados.0.clone(),
        })
        .collect();
    let respostas = cli.avisos(&avisos).await?;
    for r in &respostas {
        Integracao::entregue(db, &r.id, &r.situacao, &r.texto).await?;
    }
    Ok(respostas.len())
}
