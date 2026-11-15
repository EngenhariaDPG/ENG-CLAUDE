//! Repositório da OS: todo o SQL de `os.ordem`.

use crate::modelo::{
    Apontamento, Cancelamento, Conclusao, DadosOs, Foto, Material, NaoConformidade, OrigemOs,
    StatusOs, Verificacao,
};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use sqlx::types::Json;

/// Uma OS como está no banco.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Linha {
    /// Id.
    pub id: i64,
    /// Código (OS-2026-0001).
    pub codigo: String,
    origem: String,
    status: String,
    parceiro_id: i64,
    contato_id: Option<i64>,
    contrato_id: Option<i64>,
    orcamento_id: Option<i64>,
    /// O mês do período (só nas geradas pelo contrato).
    pub competencia: Option<NaiveDate>,
    titulo: String,
    data_prevista: Option<NaiveDate>,
    hora_prevista: Option<String>,
    local: Option<String>,
    responsavel: Option<String>,
    descricao: Option<String>,
    checklist: Json<Vec<Verificacao>>,
    horas: Json<Vec<Apontamento>>,
    materiais: Json<Vec<Material>>,
    fotos: Json<Vec<Foto>>,
    relato: Option<String>,
    nao_conformidades: Json<Vec<NaoConformidade>>,
    valor_a_faturar: Option<Decimal>,
    observacoes: Option<String>,
    /// Quando começou.
    pub iniciada_em: Option<NaiveDateTime>,
    conclusao: Option<Json<Conclusao>>,
    cancelamento: Option<Json<Cancelamento>>,
    /// Nome do cliente.
    pub parceiro_nome: String,
    /// Código do contrato.
    pub contrato_codigo: Option<String>,
    /// Código do orçamento.
    pub orcamento_codigo: Option<String>,
}

impl Linha {
    /// O status.
    pub fn status(&self) -> Resultado<StatusOs> {
        StatusOs::de_texto(&self.status)
    }

    /// A origem.
    pub fn origem(&self) -> Resultado<OrigemOs> {
        OrigemOs::de_texto(&self.origem)
    }

    /// Os dados editáveis.
    pub fn dados(&self) -> DadosOs {
        DadosOs {
            parceiro_id: self.parceiro_id,
            contato_id: self.contato_id,
            contrato_id: self.contrato_id,
            orcamento_id: self.orcamento_id,
            titulo: self.titulo.clone(),
            descricao: self.descricao.clone(),
            data_prevista: self.data_prevista,
            hora_prevista: self.hora_prevista.clone(),
            local: self.local.clone(),
            responsavel: self.responsavel.clone(),
            checklist: self.checklist.0.clone(),
            horas: self.horas.0.clone(),
            materiais: self.materiais.0.clone(),
            fotos: self.fotos.0.clone(),
            relato: self.relato.clone(),
            nao_conformidades: self.nao_conformidades.0.clone(),
            valor_a_faturar: self.valor_a_faturar,
            observacoes: self.observacoes.clone(),
        }
    }

    /// A conclusão.
    pub fn conclusao(&self) -> Option<Conclusao> {
        self.conclusao.as_ref().map(|c| c.0.clone())
    }

    /// O cancelamento.
    pub fn cancelamento(&self) -> Option<Cancelamento> {
        self.cancelamento.as_ref().map(|c| c.0.clone())
    }
}

const SELECT: &str = "SELECT o.id, o.codigo, o.origem, o.status, o.parceiro_id, o.contato_id, o.contrato_id, \
    o.orcamento_id, o.competencia, o.titulo, o.data_prevista, o.hora_prevista, o.local, o.responsavel, o.descricao, \
    o.checklist, o.horas, o.materiais, o.fotos, o.relato, o.nao_conformidades, o.valor_a_faturar, o.observacoes, \
    o.iniciada_em, o.conclusao, o.cancelamento, coalesce(p.nome_fantasia, p.nome) AS parceiro_nome, \
    c.codigo AS contrato_codigo, x.codigo AS orcamento_codigo \
    FROM ordem o JOIN parceiro p ON p.id = o.parceiro_id LEFT JOIN contrato c ON c.id = o.contrato_id \
    LEFT JOIN orcamento x ON x.id = o.orcamento_id";

/// Os filtros da lista de OS.
#[derive(Debug, Clone, Default)]
pub struct Filtro<'a> {
    /// Parte do código, do título ou do cliente.
    pub busca: Option<&'a str>,
    /// Um status, ou `pendentes` (aberta e em execução).
    pub status: Option<&'a str>,
    /// Só as do contrato.
    pub contrato_id: Option<i64>,
    /// Só as do orçamento.
    pub orcamento_id: Option<i64>,
    /// Só as previstas até este dia.
    pub ate: Option<NaiveDate>,
}

/// Uma OS concluída com valor a faturar, com o cliente, para o complemento Financeiro (ADR 0041).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OsAFaturar {
    /// Id.
    pub id: i64,
    /// Código (OS-2026-0001).
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// A conclusão (o dia da execução).
    pub conclusao: Option<Json<Conclusao>>,
    /// Quanto cobrar.
    pub valor_a_faturar: Decimal,
    /// O cliente (id).
    pub parceiro_id: i64,
    /// O nome do cliente.
    pub cliente: String,
    /// CNPJ ou CPF do cliente.
    pub documento: Option<String>,
}

/// Uma OS concluída ou cancelada para o aviso ao Eng CRM (ERP 0.7, `eng-erp-integracao`).
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct OsIntegracao {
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
    /// O contrato.
    pub contrato_id: Option<i64>,
    /// O orçamento.
    pub orcamento_id: Option<i64>,
    /// Quando foi concluída.
    pub concluida_em: Option<NaiveDateTime>,
}

/// Todo o SQL da OS.
pub struct Ordens;

impl Ordens {
    /// As OS concluídas ou canceladas dos clientes `parceiros` (aviso ao Eng CRM, 0.7).
    pub async fn para_integracao(db: &Db, parceiros: &[i64]) -> Resultado<Vec<OsIntegracao>> {
        Ok(sqlx::query_as(
            "SELECT id, codigo, titulo, status, parceiro_id, contrato_id, orcamento_id, concluida_em FROM os.ordem \
             WHERE parceiro_id = ANY($1) AND status IN ('concluida', 'cancelada') AND arquivado_em IS NULL ORDER BY id",
        )
        .bind(parceiros)
        .fetch_all(db)
        .await?)
    }

    /// As OS (até 500), pela data prevista (as sem data no fim), sem as descartadas.
    pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<Linha>> {
        let busca = f.busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE o.arquivado_em IS NULL \
               AND ($1::text IS NULL OR o.status = $1 \
                    OR ($1 = 'pendentes' AND o.status IN ('aberta', 'em_execucao'))) \
               AND ($2::bigint IS NULL OR o.contrato_id = $2) \
               AND ($3::bigint IS NULL OR o.orcamento_id = $3) \
               AND ($4::date IS NULL OR o.data_prevista <= $4) \
               AND ($5::text IS NULL OR eng_norm(o.titulo) LIKE '%' || eng_norm($5) || '%' \
                    OR upper(o.codigo) LIKE '%' || upper($5) || '%' \
                    OR eng_norm(coalesce(p.nome_fantasia, p.nome)) LIKE '%' || eng_norm($5) || '%') \
             ORDER BY o.data_prevista NULLS LAST, o.hora_prevista NULLS LAST, o.id LIMIT 500"
        ))
        .bind(f.status)
        .bind(f.contrato_id)
        .bind(f.orcamento_id)
        .bind(f.ate)
        .bind(busca)
        .fetch_all(db)
        .await?)
    }

    /// A OS `id` travada até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<Linha> {
        sqlx::query_as(&format!("{SELECT} WHERE o.id=$1 FOR UPDATE OF o"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Ordem de serviço".into()))
    }

    /// Já existe OS (de qualquer status) do contrato para o serviço e a competência.
    pub async fn existe_do_periodo(
        tx: &mut Tx<'_>,
        contrato_id: i64,
        chave: &str,
        competencia: NaiveDate,
    ) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM ordem WHERE contrato_id=$1 AND chave=$2 AND competencia=$3)",
        )
        .bind(contrato_id)
        .bind(chave)
        .bind(competencia)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Cria a OS. `periodo` = (chave, competência) nas geradas pelo contrato. Devolve o id.
    pub async fn criar(
        tx: &mut Tx<'_>,
        codigo: &str,
        origem: OrigemOs,
        periodo: Option<(&str, NaiveDate)>,
        d: &DadosOs,
    ) -> Resultado<i64> {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO ordem (codigo, origem, parceiro_id, titulo, chave, competencia) \
             VALUES ($1,$2,$3,$4,$5,$6) RETURNING id",
        )
        .bind(codigo)
        .bind(origem.as_str())
        .bind(d.parceiro_id)
        .bind(&d.titulo)
        .bind(periodo.map(|p| p.0))
        .bind(periodo.map(|p| p.1))
        .fetch_one(&mut **tx)
        .await?;
        Self::atualizar(tx, id, d).await?;
        Ok(id)
    }

    /// Grava os dados editáveis.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosOs) -> Resultado<()> {
        sqlx::query(
            "UPDATE ordem SET parceiro_id=$2, contato_id=$3, contrato_id=$4, orcamento_id=$5, titulo=$6, descricao=$7, \
             data_prevista=$8, hora_prevista=$9, local=$10, responsavel=$11, checklist=$12, horas=$13, materiais=$14, \
             fotos=$15, relato=$16, nao_conformidades=$17, valor_a_faturar=$18, observacoes=$19 WHERE id=$1",
        )
        .bind(id)
        .bind(d.parceiro_id)
        .bind(d.contato_id)
        .bind(d.contrato_id)
        .bind(d.orcamento_id)
        .bind(&d.titulo)
        .bind(&d.descricao)
        .bind(d.data_prevista)
        .bind(&d.hora_prevista)
        .bind(&d.local)
        .bind(&d.responsavel)
        .bind(Json(&d.checklist))
        .bind(Json(&d.horas))
        .bind(Json(&d.materiais))
        .bind(Json(&d.fotos))
        .bind(&d.relato)
        .bind(Json(&d.nao_conformidades))
        .bind(d.valor_a_faturar)
        .bind(&d.observacoes)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Muda o status (e as marcas de tempo de cada passo).
    pub async fn mudar_status(tx: &mut Tx<'_>, id: i64, status: StatusOs) -> Resultado<()> {
        sqlx::query(
            "UPDATE ordem SET status=$2, \
               iniciada_em = CASE WHEN $2 = 'em_execucao' THEN coalesce(iniciada_em, LOCALTIMESTAMP(3)) ELSE iniciada_em END, \
               concluida_em = CASE WHEN $2 = 'concluida' THEN LOCALTIMESTAMP(3) ELSE NULL END \
             WHERE id=$1",
        )
        .bind(id)
        .bind(status.as_str())
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava a conclusão (status concluída).
    pub async fn concluir(tx: &mut Tx<'_>, id: i64, c: &Conclusao) -> Resultado<()> {
        Self::mudar_status(tx, id, StatusOs::Concluida).await?;
        sqlx::query("UPDATE ordem SET conclusao=$2 WHERE id=$1")
            .bind(id)
            .bind(Json(c))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava o cancelamento (status cancelada).
    pub async fn cancelar(tx: &mut Tx<'_>, id: i64, c: &Cancelamento) -> Resultado<()> {
        Self::mudar_status(tx, id, StatusOs::Cancelada).await?;
        sqlx::query("UPDATE ordem SET cancelamento=$2 WHERE id=$1")
            .bind(id)
            .bind(Json(c))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// As OS abertas (nem começadas) do contrato com competência depois de `depois_de`.
    pub async fn abertas_do_contrato_depois(
        tx: &mut Tx<'_>,
        contrato_id: i64,
        depois_de: NaiveDate,
    ) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM ordem WHERE contrato_id=$1 AND status='aberta' AND competencia > $2",
        )
        .bind(contrato_id)
        .bind(depois_de)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// As OS concluídas com valor a faturar (para o Financeiro cobrar).
    pub async fn a_faturar(db: &Db) -> Resultado<Vec<OsAFaturar>> {
        Ok(sqlx::query_as(
            "SELECT o.id, o.codigo, o.titulo, o.conclusao, o.valor_a_faturar, o.parceiro_id, \
             coalesce(p.nome_fantasia, p.nome) AS cliente, p.documento FROM ordem o JOIN parceiro p ON p.id = o.parceiro_id \
             WHERE o.status = 'concluida' AND o.valor_a_faturar > 0 AND o.arquivado_em IS NULL ORDER BY o.id",
        )
        .fetch_all(db)
        .await?)
    }

    /// Para o Início: (de hoje, atrasadas, próximos 7 dias) entre as pendentes, e as concluídas com
    /// valor a faturar (quantas e quanto).
    pub async fn painel(db: &Db, hoje: NaiveDate) -> Resultado<(i64, i64, i64, i64, Decimal)> {
        Ok(sqlx::query_as(
            "SELECT count(*) FILTER (WHERE status IN ('aberta','em_execucao') AND data_prevista = $1), \
                    count(*) FILTER (WHERE status IN ('aberta','em_execucao') AND data_prevista < $1), \
                    count(*) FILTER (WHERE status IN ('aberta','em_execucao') AND data_prevista > $1 \
                                     AND data_prevista <= $1 + 7), \
                    count(*) FILTER (WHERE status = 'concluida' AND valor_a_faturar > 0), \
                    coalesce(sum(valor_a_faturar) FILTER (WHERE status = 'concluida'), 0)::numeric \
             FROM ordem WHERE arquivado_em IS NULL",
        )
        .bind(hoje)
        .fetch_one(db)
        .await?)
    }
}
