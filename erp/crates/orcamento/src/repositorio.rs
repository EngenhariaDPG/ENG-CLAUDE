//! Repositório do orçamento: todo o SQL de `orcamento.orcamento`.

use crate::aceite::{Aceite, Recusa};
use crate::modelo::{DadosOrcamento, OpcaoOrcamento, StatusOrcamento};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use sqlx::types::Json;

/// Um orçamento como está no banco.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Linha {
    /// Id.
    pub id: i64,
    /// Código (ORC-2026-0001).
    pub codigo: String,
    /// Revisão.
    pub revisao: i16,
    status: String,
    parceiro_id: i64,
    contato_id: Option<i64>,
    titulo: String,
    data: NaiveDate,
    validade_dias: i16,
    impostos_percentual: Decimal,
    margem_percentual: Decimal,
    apresentacao: Option<String>,
    condicoes_pagamento: Option<String>,
    prazo_execucao: Option<String>,
    observacoes: Option<String>,
    opcoes: Json<Vec<OpcaoOrcamento>>,
    /// Quando foi marcado como enviado.
    pub enviado_em: Option<NaiveDateTime>,
    aceite: Option<Json<Aceite>>,
    recusa: Option<Json<Recusa>>,
    /// A revisão que substituiu esta.
    pub substituido_por: Option<i64>,
    /// Nome do cliente (para a lista).
    pub parceiro_nome: String,
    /// Quando foi descartado.
    pub arquivado_em: Option<NaiveDateTime>,
}

impl Linha {
    /// O status.
    pub fn status(&self) -> Resultado<StatusOrcamento> {
        StatusOrcamento::de_texto(&self.status)
    }

    /// Os dados editáveis.
    pub fn dados(&self) -> DadosOrcamento {
        DadosOrcamento {
            parceiro_id: self.parceiro_id,
            contato_id: self.contato_id,
            titulo: self.titulo.clone(),
            data: Some(self.data),
            validade_dias: self.validade_dias,
            impostos_percentual: self.impostos_percentual,
            margem_percentual: self.margem_percentual,
            apresentacao: self.apresentacao.clone(),
            condicoes_pagamento: self.condicoes_pagamento.clone(),
            prazo_execucao: self.prazo_execucao.clone(),
            observacoes: self.observacoes.clone(),
            opcoes: self.opcoes.0.clone(),
        }
    }

    /// Data do orçamento.
    pub fn data(&self) -> NaiveDate {
        self.data
    }

    /// O aceite gravado.
    pub fn aceite(&self) -> Option<Aceite> {
        self.aceite.as_ref().map(|a| a.0.clone())
    }

    /// A recusa gravada.
    pub fn recusa(&self) -> Option<Recusa> {
        self.recusa.as_ref().map(|r| r.0.clone())
    }
}

const SELECT: &str = "SELECT o.id, o.codigo, o.revisao, o.status, o.parceiro_id, o.contato_id, o.titulo, o.data, \
    o.validade_dias, o.impostos_percentual, o.margem_percentual, o.apresentacao, o.condicoes_pagamento, \
    o.prazo_execucao, o.observacoes, o.opcoes, o.enviado_em, o.aceite, o.recusa, o.substituido_por, \
    coalesce(p.nome_fantasia, p.nome) AS parceiro_nome, o.arquivado_em \
    FROM orcamento o JOIN parceiro p ON p.id = o.parceiro_id";

/// Todo o SQL do orçamento.
pub struct Orcamentos;

impl Orcamentos {
    /// Os orçamentos (até 500, os mais novos primeiro): sem os substituídos e os descartados, a não
    /// ser que o status pedido seja `substituido`. Busca no código, título e cliente.
    pub async fn listar(
        db: &Db,
        busca: Option<&str>,
        status: Option<&str>,
    ) -> Resultado<Vec<Linha>> {
        let busca = busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE o.arquivado_em IS NULL \
               AND (($1::text IS NULL AND o.status <> 'substituido') OR o.status = $1) \
               AND ($2::text IS NULL OR eng_norm(o.titulo) LIKE '%' || eng_norm($2) || '%' \
                    OR upper(o.codigo) LIKE '%' || upper($2) || '%' \
                    OR eng_norm(coalesce(p.nome_fantasia, p.nome)) LIKE '%' || eng_norm($2) || '%') \
             ORDER BY o.data DESC, o.id DESC LIMIT 500"
        ))
        .bind(status)
        .bind(busca)
        .fetch_all(db)
        .await?)
    }

    /// O orçamento `id` travado até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<Linha> {
        sqlx::query_as(&format!("{SELECT} WHERE o.id=$1 FOR UPDATE OF o"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Orçamento".into()))
    }

    /// As revisões do mesmo código: (id, revisão, status), da mais nova para a mais velha.
    pub async fn revisoes(db: &Db, codigo: &str) -> Resultado<Vec<(i64, i16, String)>> {
        Ok(sqlx::query_as(
            "SELECT id, revisao, status FROM orcamento WHERE codigo=$1 ORDER BY revisao DESC",
        )
        .bind(codigo)
        .fetch_all(db)
        .await?)
    }

    /// Cria o orçamento (rascunho) com o código e a revisão dados. Devolve o id.
    pub async fn criar(
        tx: &mut Tx<'_>,
        codigo: &str,
        revisao: i16,
        d: &DadosOrcamento,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO orcamento (codigo, revisao, parceiro_id, contato_id, titulo, data, validade_dias, \
             impostos_percentual, margem_percentual, apresentacao, condicoes_pagamento, prazo_execucao, \
             observacoes, opcoes) VALUES ($1,$2,$3,$4,$5,coalesce($6, CURRENT_DATE),$7,$8,$9,$10,$11,$12,$13,$14) \
             RETURNING id",
        )
        .bind(codigo)
        .bind(revisao)
        .bind(d.parceiro_id)
        .bind(d.contato_id)
        .bind(&d.titulo)
        .bind(d.data)
        .bind(d.validade_dias)
        .bind(d.impostos_percentual)
        .bind(d.margem_percentual)
        .bind(&d.apresentacao)
        .bind(&d.condicoes_pagamento)
        .bind(&d.prazo_execucao)
        .bind(&d.observacoes)
        .bind(Json(&d.opcoes))
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava os dados editáveis.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosOrcamento) -> Resultado<()> {
        sqlx::query(
            "UPDATE orcamento SET parceiro_id=$2, contato_id=$3, titulo=$4, data=coalesce($5, data), validade_dias=$6, \
             impostos_percentual=$7, margem_percentual=$8, apresentacao=$9, condicoes_pagamento=$10, \
             prazo_execucao=$11, observacoes=$12, opcoes=$13 WHERE id=$1",
        )
        .bind(id)
        .bind(d.parceiro_id)
        .bind(d.contato_id)
        .bind(&d.titulo)
        .bind(d.data)
        .bind(d.validade_dias)
        .bind(d.impostos_percentual)
        .bind(d.margem_percentual)
        .bind(&d.apresentacao)
        .bind(&d.condicoes_pagamento)
        .bind(&d.prazo_execucao)
        .bind(&d.observacoes)
        .bind(Json(&d.opcoes))
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Marca como enviado (a primeira data de envio fica).
    pub async fn enviar(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE orcamento SET status='enviado', enviado_em=coalesce(enviado_em, LOCALTIMESTAMP(3)) WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava o aceite (status aceito).
    pub async fn aceitar(tx: &mut Tx<'_>, id: i64, a: &Aceite) -> Resultado<()> {
        sqlx::query("UPDATE orcamento SET status='aceito', aceite=$2 WHERE id=$1")
            .bind(id)
            .bind(Json(a))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava a recusa (status recusado).
    pub async fn recusar(tx: &mut Tx<'_>, id: i64, r: &Recusa) -> Resultado<()> {
        sqlx::query("UPDATE orcamento SET status='recusado', recusa=$2 WHERE id=$1")
            .bind(id)
            .bind(Json(r))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Marca `id` como substituído pela revisão `nova`.
    pub async fn substituir(tx: &mut Tx<'_>, id: i64, nova: i64) -> Resultado<()> {
        sqlx::query("UPDATE orcamento SET status='substituido', substituido_por=$2 WHERE id=$1")
            .bind(id)
            .bind(nova)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Descarta o rascunho (arquivado: nada é apagado).
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query("UPDATE orcamento SET arquivado_em=LOCALTIMESTAMP(3) WHERE id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}
