//! Repositório do contrato: todo o SQL de `contrato.contrato`, `contrato.parcela` e
//! `contrato.alteracao`.

use crate::alteracao::{Encerramento, TipoAlteracao};
use crate::modelo::{
    DadosContrato, IndiceReajuste, ItemContrato, ParcelaPlano, Retencoes, StatusContrato,
    TipoContrato,
};
use crate::parcelas::{NovaParcela, Parcela};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::Value;
use sqlx::types::Json;
use ts_rs::TS;

/// Um contrato como está no banco.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Linha {
    /// Id.
    pub id: i64,
    /// Código (CTR-2026-0001).
    pub codigo: String,
    status: String,
    parceiro_id: i64,
    contato_id: Option<i64>,
    orcamento_id: Option<i64>,
    titulo: String,
    tipo: String,
    inicio: NaiveDate,
    fim: Option<NaiveDate>,
    valor_periodo: Option<Decimal>,
    periodicidade_meses: i16,
    dia_vencimento: i16,
    vence_mes_seguinte: bool,
    parcelas_avulsas: Json<Vec<ParcelaPlano>>,
    itens: Json<Vec<ItemContrato>>,
    custo_previsto: Option<Decimal>,
    indice_reajuste: String,
    proximo_reajuste: Option<NaiveDate>,
    aviso_dias: i16,
    retencoes: Json<Retencoes>,
    condicoes: Option<String>,
    observacoes: Option<String>,
    /// Quando foi ativado.
    pub ativado_em: Option<NaiveDateTime>,
    encerramento: Option<Json<Encerramento>>,
    /// Nome do cliente (para a lista).
    pub parceiro_nome: String,
    /// Código do orçamento de origem (para mostrar).
    pub orcamento_codigo: Option<String>,
}

impl Linha {
    /// O status.
    pub fn status(&self) -> Resultado<StatusContrato> {
        StatusContrato::de_texto(&self.status)
    }

    /// Os dados editáveis.
    pub fn dados(&self) -> Resultado<DadosContrato> {
        Ok(DadosContrato {
            parceiro_id: self.parceiro_id,
            contato_id: self.contato_id,
            orcamento_id: self.orcamento_id,
            titulo: self.titulo.clone(),
            tipo: TipoContrato::de_texto(&self.tipo)?,
            inicio: Some(self.inicio),
            fim: self.fim,
            valor_periodo: self.valor_periodo,
            periodicidade_meses: self.periodicidade_meses,
            dia_vencimento: self.dia_vencimento,
            vence_mes_seguinte: self.vence_mes_seguinte,
            parcelas_avulsas: self.parcelas_avulsas.0.clone(),
            itens: self.itens.0.clone(),
            custo_previsto: self.custo_previsto,
            indice_reajuste: IndiceReajuste::de_texto(&self.indice_reajuste)?,
            proximo_reajuste: self.proximo_reajuste,
            aviso_dias: self.aviso_dias,
            retencoes: self.retencoes.0.clone(),
            condicoes: self.condicoes.clone(),
            observacoes: self.observacoes.clone(),
        })
    }

    /// Como terminou.
    pub fn encerramento(&self) -> Option<Encerramento> {
        self.encerramento.as_ref().map(|e| e.0.clone())
    }
}

/// Uma alteração registrada (aditivo, reajuste, renovação).
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct AlteracaoGravada {
    /// Id.
    pub id: i64,
    /// `aditivo`, `reajuste` ou `renovacao`.
    pub tipo: String,
    /// Número dentro do tipo (Aditivo nº 2).
    pub numero: i16,
    /// Quando foi combinado.
    pub data: NaiveDate,
    /// A partir de quando vale.
    pub a_partir_de: NaiveDate,
    /// O que mudou e por quê.
    pub descricao: String,
    /// O pedido como foi feito.
    #[ts(type = "unknown")]
    pub dados: Value,
    /// O contrato antes.
    #[ts(type = "unknown")]
    pub antes: Value,
    /// O contrato depois.
    #[ts(type = "unknown")]
    pub depois: Value,
}

const SELECT: &str = "SELECT c.id, c.codigo, c.status, c.parceiro_id, c.contato_id, c.orcamento_id, c.titulo, \
    c.tipo, c.inicio, c.fim, c.valor_periodo, c.periodicidade_meses, c.dia_vencimento, c.vence_mes_seguinte, \
    c.parcelas_avulsas, c.itens, c.custo_previsto, c.indice_reajuste, c.proximo_reajuste, c.aviso_dias, \
    c.retencoes, c.condicoes, c.observacoes, c.ativado_em, c.encerramento, \
    coalesce(p.nome_fantasia, p.nome) AS parceiro_nome, o.codigo AS orcamento_codigo \
    FROM contrato c JOIN parceiro p ON p.id = c.parceiro_id LEFT JOIN orcamento o ON o.id = c.orcamento_id";

/// Um contrato para o aviso ao Eng CRM (ERP 0.7, `eng-erp-integracao`).
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct ContratoIntegracao {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// Situação.
    pub status: String,
    /// O cliente.
    pub parceiro_id: i64,
    /// O orçamento de onde veio.
    pub orcamento_id: Option<i64>,
    /// Hoje.
    pub inicio: Option<NaiveDate>,
    /// Fim.
    pub fim: Option<NaiveDate>,
    /// Valor por período.
    pub valor_periodo: Option<Decimal>,
    /// Meses por período.
    pub periodicidade_meses: i16,
}

/// Um contrato ativo para a carteira do Eng CRM (ERP 1.6, fase 5): o contrato e o CNPJ ou CPF do
/// cliente (para o CRM achar a empresa quando o cliente não veio de lá).
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct ContratoAtivoIntegracao {
    /// O contrato.
    #[sqlx(flatten)]
    pub contrato: ContratoIntegracao,
    /// CNPJ ou CPF do cliente (só números).
    pub documento: Option<String>,
}

/// Uma parcela prevista para o aviso de fatura ao Eng CRM (ERP 0.7).
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct ParcelaIntegracao {
    /// Id.
    pub id: i64,
    /// O contrato.
    pub contrato_id: i64,
    /// Descrição.
    pub descricao: String,
    /// Vencimento.
    pub vencimento: Option<NaiveDate>,
    /// Valor.
    pub valor: Decimal,
}

/// Todo o SQL do contrato em si.
pub struct Contratos;

impl Contratos {
    /// Os contratos que já saíram do rascunho dos clientes `parceiros` (aviso ao Eng CRM, 0.7).
    pub async fn para_integracao(db: &Db, parceiros: &[i64]) -> Resultado<Vec<ContratoIntegracao>> {
        Ok(sqlx::query_as(
            "SELECT id, codigo, titulo, status, parceiro_id, orcamento_id, inicio, fim, valor_periodo, periodicidade_meses \
             FROM contrato.contrato WHERE parceiro_id = ANY($1) AND status <> 'rascunho' AND arquivado_em IS NULL ORDER BY id",
        )
        .bind(parceiros)
        .fetch_all(db)
        .await?)
    }

    /// Todos os contratos ativos, com o documento do cliente (a carteira do Eng CRM, ERP 1.6).
    pub async fn ativos_para_integracao(db: &Db) -> Resultado<Vec<ContratoAtivoIntegracao>> {
        Ok(sqlx::query_as(
            "SELECT c.id, c.codigo, c.titulo, c.status, c.parceiro_id, c.orcamento_id, c.inicio, c.fim, c.valor_periodo,              c.periodicidade_meses, p.documento FROM contrato.contrato c JOIN cadastro.parceiro p ON p.id=c.parceiro_id              WHERE c.status = 'ativo' AND c.arquivado_em IS NULL ORDER BY c.id",
        )
        .fetch_all(db)
        .await?)
    }

    /// Os contratos (até 500, os mais novos primeiro), sem os descartados. Filtra por status, pelo
    /// orçamento de origem e busca no código, título e cliente.
    pub async fn listar(
        db: &Db,
        busca: Option<&str>,
        status: Option<&str>,
        orcamento_id: Option<i64>,
    ) -> Resultado<Vec<Linha>> {
        let busca = busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE c.arquivado_em IS NULL AND ($1::text IS NULL OR c.status = $1) \
               AND ($3::bigint IS NULL OR c.orcamento_id = $3) \
               AND ($2::text IS NULL OR eng_norm(c.titulo) LIKE '%' || eng_norm($2) || '%' \
                    OR upper(c.codigo) LIKE '%' || upper($2) || '%' \
                    OR eng_norm(coalesce(p.nome_fantasia, p.nome)) LIKE '%' || eng_norm($2) || '%') \
             ORDER BY c.inicio DESC, c.id DESC LIMIT 500"
        ))
        .bind(status)
        .bind(busca)
        .bind(orcamento_id)
        .fetch_all(db)
        .await?)
    }

    /// O contrato `id` travado até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<Linha> {
        sqlx::query_as(&format!("{SELECT} WHERE c.id=$1 FOR UPDATE OF c"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Contrato".into()))
    }

    /// O contrato valendo (não cancelado nem descartado) feito do orçamento: (id, código).
    pub async fn do_orcamento(db: &Db, orcamento_id: i64) -> Resultado<Option<(i64, String)>> {
        Ok(sqlx::query_as(
            "SELECT id, codigo FROM contrato WHERE orcamento_id=$1 AND arquivado_em IS NULL \
             AND status <> 'cancelado'",
        )
        .bind(orcamento_id)
        .fetch_optional(db)
        .await?)
    }

    /// Cria o rascunho. Devolve o id.
    pub async fn criar(tx: &mut Tx<'_>, codigo: &str, d: &DadosContrato) -> Resultado<i64> {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO contrato (codigo, parceiro_id, titulo, tipo, inicio) VALUES ($1,$2,$3,$4,$5) RETURNING id",
        )
        .bind(codigo)
        .bind(d.parceiro_id)
        .bind(&d.titulo)
        .bind(d.tipo.as_str())
        .bind(d.inicio)
        .fetch_one(&mut **tx)
        .await?;
        Self::atualizar(tx, id, d).await?;
        Ok(id)
    }

    /// Grava os dados editáveis.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosContrato) -> Resultado<()> {
        sqlx::query(
            "UPDATE contrato SET parceiro_id=$2, contato_id=$3, orcamento_id=$4, titulo=$5, tipo=$6, inicio=$7, \
             fim=$8, valor_periodo=$9, periodicidade_meses=$10, dia_vencimento=$11, vence_mes_seguinte=$12, \
             parcelas_avulsas=$13, itens=$14, custo_previsto=$15, indice_reajuste=$16, proximo_reajuste=$17, \
             aviso_dias=$18, retencoes=$19, condicoes=$20, observacoes=$21 WHERE id=$1",
        )
        .bind(id)
        .bind(d.parceiro_id)
        .bind(d.contato_id)
        .bind(d.orcamento_id)
        .bind(&d.titulo)
        .bind(d.tipo.as_str())
        .bind(d.inicio)
        .bind(d.fim)
        .bind(d.valor_periodo)
        .bind(d.periodicidade_meses)
        .bind(d.dia_vencimento)
        .bind(d.vence_mes_seguinte)
        .bind(Json(&d.parcelas_avulsas))
        .bind(Json(&d.itens))
        .bind(d.custo_previsto)
        .bind(d.indice_reajuste.as_str())
        .bind(d.proximo_reajuste)
        .bind(d.aviso_dias)
        .bind(Json(&d.retencoes))
        .bind(&d.condicoes)
        .bind(&d.observacoes)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Marca como ativo.
    pub async fn ativar(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE contrato SET status='ativo', ativado_em=LOCALTIMESTAMP(3) WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Marca como encerrado ou cancelado, com o motivo.
    pub async fn terminar(tx: &mut Tx<'_>, id: i64, e: &Encerramento) -> Resultado<()> {
        sqlx::query("UPDATE contrato SET status=$2, encerramento=$3 WHERE id=$1")
            .bind(id)
            .bind(e.status.as_str())
            .bind(Json(e))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Descarta o rascunho (arquivado: nada é apagado).
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE contrato SET arquivado_em=LOCALTIMESTAMP(3) WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}

/// Uma parcela com o contrato e o cliente, para o complemento Financeiro (ADR 0041).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ParcelaCobranca {
    /// Id da parcela.
    pub id: i64,
    /// `prevista` ou `cancelada`.
    pub status: String,
    /// O que é.
    pub descricao: String,
    /// O mês do serviço (dia 1), se houver.
    pub competencia: Option<NaiveDate>,
    /// Vencimento (vazio = sem data ainda).
    pub vencimento: Option<NaiveDate>,
    /// Valor.
    pub valor: Decimal,
    /// O código do contrato.
    pub contrato_codigo: String,
    /// As retenções do contrato.
    pub retencoes: Json<Retencoes>,
    /// O cliente (id).
    pub parceiro_id: i64,
    /// O nome do cliente (fantasia, se tiver).
    pub cliente: String,
    /// CNPJ ou CPF do cliente.
    pub documento: Option<String>,
}

/// O SQL das parcelas.
pub struct Parcelas;

const SELECT_PARCELA: &str =
    "SELECT id, descricao, competencia, vencimento, valor, status, origem FROM parcela";

impl Parcelas {
    /// As parcelas previstas dos contratos `contratos` (aviso de fatura ao Eng CRM, 0.7).
    pub async fn para_integracao(db: &Db, contratos: &[i64]) -> Resultado<Vec<ParcelaIntegracao>> {
        Ok(sqlx::query_as(
            "SELECT id, contrato_id, descricao, vencimento, valor FROM contrato.parcela \
             WHERE contrato_id = ANY($1) AND status = 'prevista' ORDER BY vencimento, id",
        )
        .bind(contratos)
        .fetch_all(db)
        .await?)
    }

    /// As parcelas do contrato: as sem data no fim, depois por vencimento.
    pub async fn listar(db: &Db, contrato_id: i64) -> Resultado<Vec<Parcela>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_PARCELA} WHERE contrato_id=$1 ORDER BY vencimento NULLS LAST, competencia, id"
        ))
        .bind(contrato_id)
        .fetch_all(db)
        .await?)
    }

    /// As parcelas do contrato dentro da transação (para as alterações).
    pub async fn listar_tx(tx: &mut Tx<'_>, contrato_id: i64) -> Resultado<Vec<Parcela>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_PARCELA} WHERE contrato_id=$1 ORDER BY vencimento NULLS LAST, competencia, id"
        ))
        .bind(contrato_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// As previstas de todos os contratos ativos que vencem até `ate` (as sem data ficam de fora):
    /// (código do contrato, cliente, parcela).
    pub async fn a_vencer(
        db: &Db,
        ate: NaiveDate,
    ) -> Resultado<Vec<(String, String, Decimal, NaiveDate)>> {
        Ok(sqlx::query_as(
            "SELECT c.codigo, coalesce(p.nome_fantasia, p.nome), x.valor, x.vencimento FROM parcela x \
             JOIN contrato c ON c.id = x.contrato_id JOIN parceiro p ON p.id = c.parceiro_id \
             WHERE x.status='prevista' AND c.status='ativo' AND x.vencimento <= $1 ORDER BY x.vencimento",
        )
        .bind(ate)
        .fetch_all(db)
        .await?)
    }

    /// As parcelas dos contratos que já foram ativados (ativos, encerrados e cancelados), para o
    /// Financeiro cobrar as previstas e cancelar as canceladas.
    pub async fn para_cobrar(db: &Db) -> Resultado<Vec<ParcelaCobranca>> {
        Ok(sqlx::query_as(
            "SELECT x.id, x.status, x.descricao, x.competencia, x.vencimento, x.valor, c.codigo AS contrato_codigo, c.retencoes, \
             c.parceiro_id, coalesce(p.nome_fantasia, p.nome) AS cliente, p.documento FROM parcela x \
             JOIN contrato c ON c.id = x.contrato_id JOIN parceiro p ON p.id = c.parceiro_id \
             WHERE c.status <> 'rascunho' AND c.arquivado_em IS NULL ORDER BY x.id",
        )
        .fetch_all(db)
        .await?)
    }

    /// Grava uma parcela prevista nova.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        contrato_id: i64,
        p: &NovaParcela,
        origem: &str,
        alteracao_id: Option<i64>,
    ) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO parcela (contrato_id, descricao, competencia, vencimento, valor, origem, alteracao_id) \
             VALUES ($1,$2,$3,$4,$5,$6,$7)",
        )
        .bind(contrato_id)
        .bind(&p.descricao)
        .bind(p.competencia)
        .bind(p.vencimento)
        .bind(p.valor)
        .bind(origem)
        .bind(alteracao_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Muda o valor de uma parcela prevista.
    pub async fn mudar_valor(tx: &mut Tx<'_>, id: i64, valor: Decimal) -> Resultado<()> {
        sqlx::query("UPDATE parcela SET valor=$2 WHERE id=$1 AND status='prevista'")
            .bind(id)
            .bind(valor)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Cancela uma parcela prevista (nada é apagado).
    pub async fn cancelar(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query(
            "UPDATE parcela SET status='cancelada', cancelada_em=LOCALTIMESTAMP(3) WHERE id=$1 AND status='prevista'",
        )
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Dá vencimento a uma parcela prevista sem data.
    pub async fn vencer(tx: &mut Tx<'_>, id: i64, data: NaiveDate) -> Resultado<()> {
        sqlx::query("UPDATE parcela SET vencimento=$2 WHERE id=$1 AND status='prevista'")
            .bind(id)
            .bind(data)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}

/// Uma alteração a gravar.
pub struct NovaAlteracao<'a> {
    /// Tipo.
    pub tipo: TipoAlteracao,
    /// Quando foi combinado.
    pub data: NaiveDate,
    /// A partir de quando vale.
    pub a_partir_de: NaiveDate,
    /// O que mudou e por quê.
    pub descricao: &'a str,
    /// O pedido.
    pub dados: Value,
    /// O contrato antes.
    pub antes: &'a DadosContrato,
    /// O contrato depois.
    pub depois: &'a DadosContrato,
}

/// O SQL do histórico de alterações.
pub struct Alteracoes;

impl Alteracoes {
    /// O histórico do contrato, do mais velho para o mais novo.
    pub async fn listar(db: &Db, contrato_id: i64) -> Resultado<Vec<AlteracaoGravada>> {
        Ok(sqlx::query_as(
            "SELECT id, tipo, numero, data, a_partir_de, descricao, dados, antes, depois FROM alteracao \
             WHERE contrato_id=$1 ORDER BY id",
        )
        .bind(contrato_id)
        .fetch_all(db)
        .await?)
    }

    /// Grava a alteração com o próximo número do tipo. Devolve (id, número).
    pub async fn inserir(
        tx: &mut Tx<'_>,
        contrato_id: i64,
        a: NovaAlteracao<'_>,
    ) -> Resultado<(i64, i16)> {
        let numero: i16 = sqlx::query_scalar(
            "SELECT (coalesce(max(numero), 0) + 1)::smallint FROM alteracao WHERE contrato_id=$1 AND tipo=$2",
        )
        .bind(contrato_id)
        .bind(a.tipo.as_str())
        .fetch_one(&mut **tx)
        .await?;
        let id = sqlx::query_scalar(
            "INSERT INTO alteracao (contrato_id, tipo, numero, data, a_partir_de, descricao, dados, antes, depois) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id",
        )
        .bind(contrato_id)
        .bind(a.tipo.as_str())
        .bind(numero)
        .bind(a.data)
        .bind(a.a_partir_de)
        .bind(a.descricao)
        .bind(a.dados)
        .bind(Json(a.antes))
        .bind(Json(a.depois))
        .fetch_one(&mut **tx)
        .await?;
        Ok((id, numero))
    }
}
