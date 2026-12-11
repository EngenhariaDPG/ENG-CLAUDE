//! Repositório das inspeções e das pendências: o SQL das tabelas `equipamento.inspecao` e
//! `equipamento.pendencia` (migração 0011). As regras ficam em `inspecao.rs` e `inspecoes.rs`.

use crate::inspecao::{Assinatura, ItemRespondido, NovaInspecao, Passo, PassoPendencia, Pendencia};
use chrono::{NaiveDate, NaiveDateTime};
use eng_erp_inspecao_base::checklist::Responsavel;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use sqlx::types::Json;

// ------------------------------------------------------------------ inspeção

/// A inspeção como está no banco, com a obra.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaInspecao {
    /// Id.
    pub id: i64,
    /// Código (INS-2026-0001).
    pub codigo: String,
    /// O identificador do celular.
    pub uuid: String,
    /// O equipamento.
    pub equipamento_id: i64,
    /// A passagem pela obra.
    pub estadia_id: i64,
    /// A obra.
    pub obra_id: i64,
    /// O nome da obra.
    pub obra_nome: String,
    /// O dia.
    pub data: NaiveDate,
    /// Os itens respondidos.
    pub itens: Json<Vec<ItemRespondido>>,
    /// Observações gerais.
    pub observacoes: Option<String>,
    /// O RT no dia.
    pub rt_nome: Option<String>,
    /// O CREA do RT no dia.
    pub rt_crea: Option<String>,
    /// celular ou erp.
    pub origem: String,
    /// O documento com o PDF.
    pub documento_id: Option<i64>,
    /// O PDF no cofre.
    pub pdf_sha256: Option<String>,
    /// Arquivada em.
    pub arquivado_em: Option<NaiveDateTime>,
    /// O modelo que seguiu (F11-R02).
    pub modelo_id: Option<i64>,
    /// As assinaturas (F11-R05).
    pub assinaturas: Json<Vec<Assinatura>>,
}

const SELECT_INSPECAO: &str = "SELECT i.id, i.codigo, i.uuid, i.equipamento_id, i.estadia_id, s.obra_id, \
    o.nome AS obra_nome, i.data, i.itens, i.observacoes, i.rt_nome, i.rt_crea, i.origem, i.documento_id, \
    i.pdf_sha256, i.arquivado_em, i.modelo_id, i.assinaturas FROM equipamento.inspecao i \
    JOIN equipamento.estadia s ON s.id = i.estadia_id JOIN equipamento.obra o ON o.id = s.obra_id";

/// Quem fez e onde: o que a inspeção grava além do que veio do celular.
#[derive(Debug, Clone)]
pub struct Origem<'a> {
    /// A passagem pela obra na data da inspeção.
    pub estadia_id: i64,
    /// O RT (do cadastro da empresa).
    pub rt_nome: Option<&'a str>,
    /// O CREA do RT.
    pub rt_crea: Option<&'a str>,
    /// celular ou erp.
    pub origem: &'a str,
    /// O modelo que a inspeção seguiu (o que existe no ERP; o que sumiu fica vazio).
    pub modelo_id: Option<i64>,
}

/// O SQL das inspeções.
pub struct Inspecoes;

impl Inspecoes {
    /// A inspeção que já entrou com este `uuid` (a sincronia mandou de novo).
    pub async fn por_uuid(tx: &mut Tx<'_>, uuid: &str) -> Resultado<Option<i64>> {
        Ok(
            sqlx::query_scalar("SELECT id FROM equipamento.inspecao WHERE uuid=$1")
                .bind(uuid)
                .fetch_optional(&mut **tx)
                .await?,
        )
    }

    /// A passagem do equipamento pela obra que cobre a data (entrada ≤ data ≤ saída).
    pub async fn estadia_na_data(
        tx: &mut Tx<'_>,
        equipamento_id: i64,
        data: NaiveDate,
    ) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM equipamento.estadia WHERE equipamento_id=$1 AND entrada <= $2 \
             AND (saida IS NULL OR saida >= $2) ORDER BY entrada DESC, id DESC LIMIT 1",
        )
        .bind(equipamento_id)
        .bind(data)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Grava a inspeção; devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        codigo: &str,
        n: &NovaInspecao,
        o: &Origem<'_>,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.inspecao (codigo, uuid, equipamento_id, estadia_id, data, itens, observacoes, \
             rt_nome, rt_crea, origem, modelo_id, assinaturas) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) \
             RETURNING id",
        )
        .bind(codigo)
        .bind(&n.uuid)
        .bind(n.equipamento_id)
        .bind(o.estadia_id)
        .bind(n.data)
        .bind(Json(&n.itens))
        .bind(&n.observacoes)
        .bind(o.rt_nome)
        .bind(o.rt_crea)
        .bind(o.origem)
        .bind(o.modelo_id)
        .bind(Json(&n.assinaturas))
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca as respostas, as observações e as assinaturas da inspeção corrigida (fase 15, F15-R05).
    pub async fn corrigir(tx: &mut Tx<'_>, id: i64, n: &NovaInspecao) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.inspecao SET itens=$2, observacoes=$3, assinaturas=$4 WHERE id=$1",
        )
        .bind(id)
        .bind(Json(&n.itens))
        .bind(&n.observacoes)
        .bind(Json(&n.assinaturas))
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Liga o PDF (no cofre) e o documento do cliente à inspeção.
    pub async fn ligar_pdf(
        tx: &mut Tx<'_>,
        id: i64,
        documento_id: i64,
        pdf_sha256: &str,
    ) -> Resultado<()> {
        sqlx::query("UPDATE equipamento.inspecao SET documento_id=$2, pdf_sha256=$3 WHERE id=$1")
            .bind(id)
            .bind(documento_id)
            .bind(pdf_sha256)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// A inspeção `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<LinhaInspecao> {
        sqlx::query_as(&format!("{SELECT_INSPECAO} WHERE i.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Inspeção".into()))
    }

    /// A inspeção `id` travada até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaInspecao> {
        sqlx::query_as(&format!("{SELECT_INSPECAO} WHERE i.id=$1 FOR UPDATE OF i"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Inspeção".into()))
    }

    /// As inspeções do equipamento, da mais nova para a mais antiga (as arquivadas também, marcadas).
    pub async fn do_equipamento(db: &Db, equipamento_id: i64) -> Resultado<Vec<LinhaInspecao>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_INSPECAO} WHERE i.equipamento_id=$1 ORDER BY i.data DESC, i.id DESC"
        ))
        .bind(equipamento_id)
        .fetch_all(db)
        .await?)
    }

    /// As inspeções feitas no período (o calendário), sem as arquivadas.
    pub async fn no_periodo(
        db: &Db,
        de: NaiveDate,
        ate: NaiveDate,
    ) -> Resultado<Vec<LinhaInspecao>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_INSPECAO} WHERE i.data BETWEEN $1 AND $2 AND i.arquivado_em IS NULL ORDER BY i.data, i.id"
        ))
        .bind(de)
        .bind(ate)
        .fetch_all(db)
        .await?)
    }

    /// Arquiva ou desarquiva (a arquivada não conta para o prazo).
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query("UPDATE equipamento.inspecao SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END WHERE id=$1")
            .bind(id)
            .bind(arquivar)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}

// ------------------------------------------------------------------ pendência

/// A pendência como está no banco.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaPendencia {
    id: i64,
    equipamento_id: i64,
    inspecao_id: i64,
    item_id: String,
    texto: String,
    aberta_em: NaiveDate,
    status: String,
    corrigida_em: Option<NaiveDate>,
    historico: Json<Vec<PassoPendencia>>,
    responsavel: String,
}

impl LinhaPendencia {
    /// A pendência para a tela.
    pub fn pendencia(&self) -> Pendencia {
        Pendencia {
            id: self.id,
            equipamento_id: self.equipamento_id,
            inspecao_id: self.inspecao_id,
            item_id: self.item_id.clone(),
            texto: self.texto.clone(),
            aberta_em: self.aberta_em,
            aberta: self.status == "aberta",
            corrigida_em: self.corrigida_em,
            historico: self.historico.0.clone(),
            // o texto vem do banco (CHECK): o desconhecido vira o padrão, o dono do equipamento
            responsavel: Responsavel::de_texto(&self.responsavel).unwrap_or_default(),
        }
    }
}

const SELECT_PENDENCIA: &str =
    "SELECT id, equipamento_id, inspecao_id, item_id, texto, aberta_em, status, \
    corrigida_em, historico, responsavel FROM equipamento.pendencia";

/// O SQL das pendências.
pub struct Pendencias;

impl Pendencias {
    /// As abertas do equipamento, travadas até o fim da transação.
    pub async fn abertas_travadas(
        tx: &mut Tx<'_>,
        equipamento_id: i64,
    ) -> Resultado<Vec<LinhaPendencia>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_PENDENCIA} WHERE equipamento_id=$1 AND status='aberta' ORDER BY aberta_em, id FOR UPDATE"
        ))
        .bind(equipamento_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// As pendências do equipamento: as abertas primeiro (da mais antiga), depois as corrigidas.
    pub async fn do_equipamento(db: &Db, equipamento_id: i64) -> Resultado<Vec<LinhaPendencia>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_PENDENCIA} WHERE equipamento_id=$1 ORDER BY status, aberta_em, id"
        ))
        .bind(equipamento_id)
        .fetch_all(db)
        .await?)
    }

    /// As pendências que passaram pela inspeção (abriram, continuaram ou fecharam nela).
    pub async fn da_inspecao(db: &Db, inspecao_id: i64) -> Resultado<Vec<LinhaPendencia>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_PENDENCIA} WHERE historico @> jsonb_build_array(jsonb_build_object('inspecao_id', $1::bigint)) \
             ORDER BY aberta_em, id"
        ))
        .bind(inspecao_id)
        .fetch_all(db)
        .await?)
    }

    /// As que passaram pela inspeção, travadas até o fim da transação (a correção, fase 15).
    pub async fn da_inspecao_travadas(
        tx: &mut Tx<'_>,
        inspecao_id: i64,
    ) -> Resultado<Vec<LinhaPendencia>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_PENDENCIA} WHERE historico @> jsonb_build_array(jsonb_build_object('inspecao_id', $1::bigint)) \
             ORDER BY aberta_em, id FOR UPDATE"
        ))
        .bind(inspecao_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Abre a pendência com o primeiro passo do histórico e o responsável (F18-R01); devolve o id.
    pub async fn abrir(
        tx: &mut Tx<'_>,
        equipamento_id: i64,
        item_id: &str,
        texto: &str,
        responsavel: Responsavel,
        p: &PassoPendencia,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.pendencia (equipamento_id, inspecao_id, item_id, texto, aberta_em, historico, \
             responsavel) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id",
        )
        .bind(equipamento_id)
        .bind(p.inspecao_id)
        .bind(item_id)
        .bind(texto)
        .bind(p.data)
        .bind(Json(vec![p]))
        .bind(responsavel.as_str())
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca quem resolve a pendência (F18-R01).
    pub async fn trocar_responsavel(tx: &mut Tx<'_>, id: i64, r: Responsavel) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.pendencia SET responsavel=$2, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(r.as_str())
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Acrescenta um passo; "corrigida" fecha a pendência.
    pub async fn passo(tx: &mut Tx<'_>, id: i64, p: &PassoPendencia) -> Resultado<()> {
        let fecha = p.passo == Passo::Corrigida;
        sqlx::query(
            "UPDATE equipamento.pendencia SET historico = historico || $2, \
             status = CASE WHEN $3 THEN 'corrigida' ELSE status END, \
             corrigida_em = CASE WHEN $3 THEN $4 ELSE corrigida_em END, \
             corrigida_inspecao_id = CASE WHEN $3 THEN $5 ELSE corrigida_inspecao_id END, \
             atualizado_em = LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(Json(vec![p]))
        .bind(fecha)
        .bind(p.data)
        .bind(p.inspecao_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}
