//! Repositório dos modelos de checklist, da biblioteca de imagens do relatório e do logo do cliente (fase 11,
//! dos temas do Denys (migração 0016): só o SQL. As regras ficam em `inspecao-base::modelo_checklist` e em `modelos.rs`.

use chrono::NaiveDateTime;
use eng_erp_inspecao_base::modelo_checklist::DadosModelo;
use eng_erp_inspecao_base::pdf::layout::TemaRelatorio;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use sqlx::types::Json;

// ------------------------------------------------------------------ modelo

/// O modelo como está no banco, com quantos tipos em uso escolheram ele.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaModelo {
    /// Id.
    pub id: i64,
    /// A ficha inteira.
    pub dados: Json<DadosModelo>,
    /// O modelo pronto de onde veio (F11-R06).
    pub pronto: Option<String>,
    /// Arquivado em.
    pub arquivado_em: Option<NaiveDateTime>,
    /// Os tipos em uso com este modelo.
    pub tipos: i64,
}

const SELECT_MODELO: &str = "SELECT m.id, m.dados, m.pronto, m.arquivado_em, \
    (SELECT count(*) FROM equipamento.tipo t WHERE t.modelo_id = m.id AND t.arquivado_em IS NULL) AS tipos \
    FROM equipamento.modelo_checklist m";

/// O SQL dos modelos de checklist.
pub struct Modelos;

impl Modelos {
    /// Os modelos em uso (ou os arquivados), pelo nome.
    pub async fn listar(db: &Db, arquivados: bool) -> Resultado<Vec<LinhaModelo>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_MODELO} WHERE (m.arquivado_em IS NOT NULL) = $1 ORDER BY eng_norm(m.nome)"
        ))
        .bind(arquivados)
        .fetch_all(db)
        .await?)
    }

    /// Os modelos `ids` (a sincronia do celular leva só os que os tipos usam).
    pub async fn varios(db: &Db, ids: &[i64]) -> Resultado<Vec<LinhaModelo>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_MODELO} WHERE m.id = ANY($1) ORDER BY m.id"
        ))
        .bind(ids)
        .fetch_all(db)
        .await?)
    }

    /// O modelo `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<LinhaModelo> {
        sqlx::query_as(&format!("{SELECT_MODELO} WHERE m.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Modelo de checklist".into()))
    }

    /// O modelo `id` dentro da transação (sem travar: quem lê é a inspeção que chega).
    pub async fn ler(tx: &mut Tx<'_>, id: i64) -> Resultado<Option<LinhaModelo>> {
        Ok(sqlx::query_as(&format!("{SELECT_MODELO} WHERE m.id=$1"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?)
    }

    /// O modelo `id` travado até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaModelo> {
        sqlx::query_as(&format!("{SELECT_MODELO} WHERE m.id=$1 FOR UPDATE OF m"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Modelo de checklist".into()))
    }

    /// Outro modelo em uso já tem este nome.
    pub async fn nome_usado(tx: &mut Tx<'_>, nome: &str, fora: Option<i64>) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM equipamento.modelo_checklist WHERE eng_norm(nome) = eng_norm($1) \
             AND arquivado_em IS NULL AND ($2::bigint IS NULL OR id <> $2))",
        )
        .bind(nome)
        .bind(fora)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// O tipo em uso cujo modelo em uso veio deste modelo pronto (fase 13, F13-R03): o mais antigo, quando há vários.
    pub async fn tipo_do_pronto(tx: &mut Tx<'_>, chave: &str) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT t.id FROM equipamento.tipo t JOIN equipamento.modelo_checklist m ON m.id = t.modelo_id \
             WHERE m.pronto = $1 AND m.arquivado_em IS NULL AND t.arquivado_em IS NULL ORDER BY t.id LIMIT 1",
        )
        .bind(chave)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Grava o modelo novo (com o pronto de onde veio) ou a ficha do `id`; devolve o id.
    pub async fn gravar(
        tx: &mut Tx<'_>,
        id: Option<i64>,
        d: &DadosModelo,
        pronto: Option<&str>,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.modelo_checklist AS m (id, nome, dados, pronto) \
             VALUES (coalesce($1, nextval(pg_get_serial_sequence('equipamento.modelo_checklist', 'id'))), $2, $3, $4) \
             ON CONFLICT (id) DO UPDATE SET nome=EXCLUDED.nome, dados=EXCLUDED.dados, \
             atualizado_em=LOCALTIMESTAMP(3) RETURNING m.id",
        )
        .bind(id)
        .bind(&d.nome)
        .bind(Json(d))
        .bind(pronto)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Arquiva ou desarquiva.
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.modelo_checklist SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// O modelo existe e está em uso (o tipo só escolhe um modelo em uso).
    pub async fn em_uso(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM equipamento.modelo_checklist WHERE id=$1 AND arquivado_em IS NULL)",
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await?)
    }
}

// ------------------------------------------------------------------ imagens

/// Uma imagem da biblioteca.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaImagem {
    /// Id.
    pub id: i64,
    /// O nome ("Logo", "Selo do CREA").
    pub nome: String,
    /// O arquivo no cofre ("sha256.extensao").
    pub arquivo: String,
    /// Arquivada em.
    pub arquivado_em: Option<NaiveDateTime>,
}

const SELECT_IMAGEM: &str =
    "SELECT id, nome, arquivo, arquivado_em FROM equipamento.imagem_relatorio";

/// O SQL da biblioteca de imagens.
pub struct Imagens;

impl Imagens {
    /// As imagens em uso (ou as arquivadas), pela ordem de entrada.
    pub async fn listar(db: &Db, arquivadas: bool) -> Resultado<Vec<LinhaImagem>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_IMAGEM} WHERE (arquivado_em IS NOT NULL) = $1 ORDER BY id"
        ))
        .bind(arquivadas)
        .fetch_all(db)
        .await?)
    }

    /// As imagens `ids` (as arquivadas também: o relatório de um modelo antigo continua saindo inteiro).
    pub async fn varias(db: &Db, ids: &[i64]) -> Resultado<Vec<LinhaImagem>> {
        Ok(
            sqlx::query_as(&format!("{SELECT_IMAGEM} WHERE id = ANY($1) ORDER BY id"))
                .bind(ids)
                .fetch_all(db)
                .await?,
        )
    }

    /// O mesmo que [`Imagens::varias`], dentro da transação.
    pub async fn varias_na_transacao(tx: &mut Tx<'_>, ids: &[i64]) -> Resultado<Vec<LinhaImagem>> {
        Ok(
            sqlx::query_as(&format!("{SELECT_IMAGEM} WHERE id = ANY($1) ORDER BY id"))
                .bind(ids)
                .fetch_all(&mut **tx)
                .await?,
        )
    }

    /// A imagem `id` travada.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaImagem> {
        sqlx::query_as(&format!("{SELECT_IMAGEM} WHERE id=$1 FOR UPDATE"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Imagem".into()))
    }

    /// Guarda a imagem nova; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, nome: &str, arquivo: &str) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.imagem_relatorio (nome, arquivo) VALUES ($1, $2) RETURNING id",
        )
        .bind(nome)
        .bind(arquivo)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Arquiva ou desarquiva.
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.imagem_relatorio SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END \
             WHERE id=$1",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

// ------------------------------------------------------------------ logo do cliente

/// O SQL do logo de cada cliente.
pub struct LogosClientes;

impl LogosClientes {
    /// O logo do cliente ("sha256.extensao"); vazio = sem logo.
    pub async fn ver(db: &Db, parceiro_id: i64) -> Resultado<Option<String>> {
        Ok(sqlx::query_scalar::<_, Option<String>>(
            "SELECT arquivo FROM equipamento.logo_cliente WHERE parceiro_id=$1",
        )
        .bind(parceiro_id)
        .fetch_optional(db)
        .await?
        .flatten())
    }

    /// O mesmo que [`LogosClientes::ver`], dentro da transação.
    pub async fn ver_na_transacao(tx: &mut Tx<'_>, parceiro_id: i64) -> Resultado<Option<String>> {
        Ok(sqlx::query_scalar::<_, Option<String>>(
            "SELECT arquivo FROM equipamento.logo_cliente WHERE parceiro_id=$1",
        )
        .bind(parceiro_id)
        .fetch_optional(&mut **tx)
        .await?
        .flatten())
    }

    /// Todos os logos guardados: (cliente, arquivo).
    pub async fn todos(db: &Db) -> Resultado<Vec<(i64, String)>> {
        Ok(sqlx::query_as(
            "SELECT parceiro_id, arquivo FROM equipamento.logo_cliente WHERE arquivo IS NOT NULL ORDER BY parceiro_id",
        )
        .fetch_all(db)
        .await?)
    }

    /// Troca o logo do cliente (vazio = tira) e devolve o de antes (a auditoria guarda).
    pub async fn gravar(
        tx: &mut Tx<'_>,
        parceiro_id: i64,
        arquivo: Option<&str>,
    ) -> Resultado<Option<String>> {
        let antes = sqlx::query_scalar::<_, Option<String>>(
            "SELECT arquivo FROM equipamento.logo_cliente WHERE parceiro_id=$1 FOR UPDATE",
        )
        .bind(parceiro_id)
        .fetch_optional(&mut **tx)
        .await?
        .flatten();
        sqlx::query(
            "INSERT INTO equipamento.logo_cliente (parceiro_id, arquivo) VALUES ($1, $2) \
             ON CONFLICT (parceiro_id) DO UPDATE SET arquivo=EXCLUDED.arquivo, atualizado_em=LOCALTIMESTAMP(3)",
        )
        .bind(parceiro_id)
        .bind(arquivo)
        .execute(&mut **tx)
        .await?;
        Ok(antes)
    }
}

// ------------------------------------------------------------------ temas do Denys

/// Um tema guardado (F11-R07).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaTema {
    /// Id.
    pub id: i64,
    /// O nome.
    pub nome: String,
    /// A cor principal e a letra de cada parte.
    pub dados: Json<TemaRelatorio>,
    /// Arquivado em.
    pub arquivado_em: Option<NaiveDateTime>,
}

const SELECT_TEMA: &str = "SELECT id, nome, dados, arquivado_em FROM equipamento.tema_relatorio";

/// O SQL dos temas do Denys.
pub struct Temas;

impl Temas {
    /// Os temas em uso (ou os arquivados), pelo nome.
    pub async fn listar(db: &Db, arquivados: bool) -> Resultado<Vec<LinhaTema>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_TEMA} WHERE (arquivado_em IS NOT NULL) = $1 ORDER BY eng_norm(nome)"
        ))
        .bind(arquivados)
        .fetch_all(db)
        .await?)
    }

    /// O tema `id` travado.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<LinhaTema> {
        sqlx::query_as(&format!("{SELECT_TEMA} WHERE id=$1 FOR UPDATE"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Tema".into()))
    }

    /// Outro tema em uso já tem este nome.
    pub async fn nome_usado(tx: &mut Tx<'_>, nome: &str, fora: Option<i64>) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM equipamento.tema_relatorio WHERE eng_norm(nome) = eng_norm($1) \
             AND arquivado_em IS NULL AND ($2::bigint IS NULL OR id <> $2))",
        )
        .bind(nome)
        .bind(fora)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava o tema novo ou o `id`; devolve o id.
    pub async fn gravar(
        tx: &mut Tx<'_>,
        id: Option<i64>,
        nome: &str,
        d: &TemaRelatorio,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO equipamento.tema_relatorio AS t (id, nome, dados) \
             VALUES (coalesce($1, nextval(pg_get_serial_sequence('equipamento.tema_relatorio', 'id'))), $2, $3) \
             ON CONFLICT (id) DO UPDATE SET nome=EXCLUDED.nome, dados=EXCLUDED.dados, \
             atualizado_em=LOCALTIMESTAMP(3) RETURNING t.id",
        )
        .bind(id)
        .bind(nome)
        .bind(Json(d))
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Arquiva ou desarquiva.
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        sqlx::query(
            "UPDATE equipamento.tema_relatorio SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}
