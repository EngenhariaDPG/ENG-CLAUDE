//! Todo o SQL da integração com o Eng CRM (schema `integracao`): a conexão, os vínculos entre os
//! dois programas, a caixa de entrada e os avisos de saída.

use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::{auditar, Db};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// A conexão com o Eng CRM.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct Conexao {
    /// O endereço.
    pub endereco: String,
    /// A chave (a tela mostra só se há uma).
    #[serde(skip)]
    #[ts(skip)]
    pub chave: String,
    /// Conversando.
    pub ligada: bool,
    /// Até onde os avisos foram lidos.
    pub ultimo_seq: i64,
    /// Quando a carga inicial (clientes e catálogo) foi feita.
    pub carga_feita_em: Option<NaiveDateTime>,
    /// Quando o antigo Eng Gestão foi importado.
    pub legado_importado_em: Option<NaiveDateTime>,
    /// A última conversa que deu certo.
    pub ultima_conversa_em: Option<NaiveDateTime>,
    /// O último erro (vazio se a última conversa deu certo).
    pub ultimo_erro: Option<String>,
    /// O nome do escritório no Eng CRM.
    pub escritorio: Option<String>,
    /// A versão do Eng CRM.
    pub versao_crm: Option<String>,
}

/// Um pedido da caixa de entrada.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct Entrada {
    /// Id.
    pub id: i64,
    /// `venda`, `perda` ou `orcar`.
    pub tipo: String,
    /// A oportunidade no Eng CRM.
    pub oportunidade_id_eng: i64,
    /// O código da oportunidade.
    pub oportunidade_codigo: String,
    /// O título.
    pub titulo: String,
    /// O cliente.
    pub cliente: String,
    /// O valor.
    #[ts(type = "string | null")]
    pub valor: Option<Decimal>,
    /// O que veio (`VendaV1`, `PerdaV1` ou `OportunidadeV1`).
    #[ts(type = "unknown")]
    pub dados: sqlx::types::Json<Value>,
    /// Quando chegou (ou mudou).
    pub recebido_em: NaiveDateTime,
    /// Quando foi resolvido.
    pub resolvido_em: Option<NaiveDateTime>,
    /// O que virou (`contrato:12`, `os:5`, `orcamento:3`, `descartado`, `ja_orcado`).
    pub resolucao: Option<String>,
    /// O texto da resolução.
    pub resolucao_texto: Option<String>,
}

/// Um aviso para o Eng CRM.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct Saida {
    /// O id do aviso (contrato v1).
    pub id: String,
    /// `proposta`, `contrato`, `os` ou `fatura`.
    pub tipo: String,
    /// O código no ERP.
    pub referencia: String,
    /// Os dados.
    #[ts(type = "unknown")]
    pub dados: sqlx::types::Json<Value>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
    /// Quando o Eng CRM recebeu.
    pub enviado_em: Option<NaiveDateTime>,
    /// `recebido`, `repetido` ou `erro`.
    pub situacao: Option<String>,
    /// O texto do Eng CRM.
    pub texto: Option<String>,
}

const CONEXAO: &str = "SELECT endereco, chave, ligada, ultimo_seq, carga_feita_em, legado_importado_em, ultima_conversa_em, \
    ultimo_erro, escritorio, versao_crm FROM integracao.conexao WHERE id = 1";
const ENTRADA: &str = "SELECT id, tipo, oportunidade_id_eng, oportunidade_codigo, titulo, cliente, valor, dados, recebido_em, \
    resolvido_em, resolucao, resolucao_texto FROM integracao.entrada";

/// O SQL da integração.
pub struct Integracao;

impl Integracao {
    /// A conexão.
    pub async fn conexao(db: &Db) -> Resultado<Conexao> {
        Ok(sqlx::query_as(CONEXAO).fetch_one(db).await?)
    }

    /// Grava endereço, chave e se está ligada (trocar de endereço recomeça a leitura).
    pub async fn gravar_conexao(
        tx: &mut Tx<'_>,
        endereco: &str,
        chave: &str,
        ligada: bool,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE integracao.conexao SET ultimo_seq = CASE WHEN endereco <> $1 THEN 0 ELSE ultimo_seq END, \
             carga_feita_em = CASE WHEN endereco <> $1 THEN NULL ELSE carga_feita_em END, \
             endereco=$1, chave=$2, ligada=$3, ultimo_erro=NULL, atualizado_em=LOCALTIMESTAMP(3) WHERE id = 1",
        )
        .bind(endereco)
        .bind(chave)
        .bind(ligada)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Anota a conversa: deu certo (escritório e versão) ou o erro.
    pub async fn anotar(db: &Db, ok: Result<(&str, &str), &str>) -> Resultado<()> {
        let q = match ok {
            Ok((esc, versao)) => sqlx::query(
                "UPDATE integracao.conexao SET ultima_conversa_em=LOCALTIMESTAMP(3), ultimo_erro=NULL, escritorio=$1, \
                 versao_crm=$2 WHERE id = 1",
            )
            .bind(esc)
            .bind(versao),
            Err(e) => sqlx::query("UPDATE integracao.conexao SET ultimo_erro=$1 WHERE id = 1").bind(e),
        };
        q.execute(db).await?;
        Ok(())
    }

    /// Marca a carga inicial feita e guarda até onde ler os avisos.
    pub async fn carga_feita(db: &Db, seq: i64) -> Resultado<()> {
        sqlx::query("UPDATE integracao.conexao SET carga_feita_em=LOCALTIMESTAMP(3), ultimo_seq=GREATEST(ultimo_seq, $1) WHERE id = 1")
            .bind(seq)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Guarda até onde os avisos foram lidos.
    pub async fn lido_ate(db: &Db, seq: i64) -> Resultado<()> {
        sqlx::query(
            "UPDATE integracao.conexao SET ultimo_seq=GREATEST(ultimo_seq, $1) WHERE id = 1",
        )
        .bind(seq)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Marca o antigo Eng Gestão importado.
    pub async fn legado_importado(db: &Db) -> Resultado<()> {
        sqlx::query(
            "UPDATE integracao.conexao SET legado_importado_em=LOCALTIMESTAMP(3) WHERE id = 1",
        )
        .execute(db)
        .await?;
        Ok(())
    }

    /// O id no ERP do que tem `id_eng` no Eng CRM.
    pub async fn vinculo(db: &Db, tipo: &str, id_eng: i64) -> Resultado<Option<i64>> {
        Ok(
            sqlx::query_scalar("SELECT id_erp FROM integracao.vinculo WHERE tipo=$1 AND id_eng=$2")
                .bind(tipo)
                .bind(id_eng)
                .fetch_optional(db)
                .await?,
        )
    }

    /// O id no Eng CRM do que tem `id_erp` aqui.
    pub async fn vinculo_erp(db: &Db, tipo: &str, id_erp: i64) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id_eng FROM integracao.vinculo WHERE tipo=$1 AND id_erp=$2 ORDER BY id LIMIT 1",
        )
        .bind(tipo)
        .bind(id_erp)
        .fetch_optional(db)
        .await?)
    }

    /// Todos os vínculos de um tipo: (id no Eng CRM, id no ERP).
    pub async fn vinculos(db: &Db, tipo: &str) -> Resultado<Vec<(i64, i64)>> {
        Ok(sqlx::query_as(
            "SELECT id_eng, id_erp FROM integracao.vinculo WHERE tipo=$1 ORDER BY id",
        )
        .bind(tipo)
        .fetch_all(db)
        .await?)
    }

    /// Liga `id_eng` a `id_erp` (o mesmo `id_eng` de novo aponta para o novo `id_erp`). Auditado
    /// (`vinculo_integracao`, `vincular`) na mesma transação.
    pub async fn vincular(db: &Db, tipo: &str, id_eng: i64, id_erp: i64) -> Resultado<()> {
        let mut tx = db.begin().await?;
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO integracao.vinculo (tipo, id_eng, id_erp) VALUES ($1,$2,$3) \
             ON CONFLICT (tipo, id_eng) DO UPDATE SET id_erp=EXCLUDED.id_erp RETURNING id",
        )
        .bind(tipo)
        .bind(id_eng)
        .bind(id_erp)
        .fetch_one(&mut *tx)
        .await?;
        let novo = serde_json::json!({ "tipo": tipo, "id_eng": id_eng, "id_erp": id_erp });
        auditar::<(), _>(
            &mut tx,
            "vinculo_integracao",
            id,
            "vincular",
            None,
            Some(&novo),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Guarda o pedido da caixa de entrada (o mesmo de novo grava os dados por cima; o resolvido
    /// continua resolvido). Devolve o id. Auditado (`entrada_integracao`, `receber`) na mesma transação.
    pub async fn receber(db: &Db, e: &NovaEntrada<'_>) -> Resultado<i64> {
        let mut tx = db.begin().await?;
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO integracao.entrada (tipo, oportunidade_id_eng, oportunidade_codigo, titulo, cliente, valor, dados) \
             VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT (tipo, oportunidade_id_eng) DO UPDATE SET \
             oportunidade_codigo=EXCLUDED.oportunidade_codigo, titulo=EXCLUDED.titulo, cliente=EXCLUDED.cliente, \
             valor=EXCLUDED.valor, dados=EXCLUDED.dados, recebido_em=LOCALTIMESTAMP(3) RETURNING id",
        )
        .bind(e.tipo)
        .bind(e.oportunidade_id_eng)
        .bind(e.oportunidade_codigo)
        .bind(e.titulo)
        .bind(e.cliente)
        .bind(e.valor)
        .bind(sqlx::types::Json(e.dados))
        .fetch_one(&mut *tx)
        .await?;
        let novo = serde_json::json!({ "tipo": e.tipo, "oportunidade": e.oportunidade_codigo, "valor": e.valor });
        auditar::<(), _>(
            &mut tx,
            "entrada_integracao",
            id,
            "receber",
            None,
            Some(&novo),
        )
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    /// A caixa de entrada: os pendentes e os últimos 50 resolvidos.
    pub async fn entradas(db: &Db) -> Resultado<Vec<Entrada>> {
        Ok(sqlx::query_as(&format!(
            "({ENTRADA} WHERE resolvido_em IS NULL ORDER BY recebido_em) UNION ALL \
             ({ENTRADA} WHERE resolvido_em IS NOT NULL ORDER BY resolvido_em DESC LIMIT 50)"
        ))
        .fetch_all(db)
        .await?)
    }

    /// O pedido `id`, travado.
    pub async fn travar_entrada(tx: &mut Tx<'_>, id: i64) -> Resultado<Entrada> {
        sqlx::query_as(&format!("{ENTRADA} WHERE id=$1 FOR UPDATE"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Pedido do Eng CRM".into()))
    }

    /// Resolve o pedido.
    pub async fn resolver(tx: &mut Tx<'_>, id: i64, resolucao: &str, texto: &str) -> Resultado<()> {
        sqlx::query(
            "UPDATE integracao.entrada SET resolvido_em=LOCALTIMESTAMP(3), resolucao=$2, resolucao_texto=$3 WHERE id=$1",
        )
        .bind(id)
        .bind(resolucao)
        .bind(texto)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Guarda o aviso de saída, se ainda não existe. Verdadeiro se é novo.
    pub async fn avisar(
        db: &Db,
        id: &str,
        tipo: &str,
        referencia: &str,
        dados: &Value,
    ) -> Resultado<bool> {
        let r = sqlx::query(
            "INSERT INTO integracao.saida (id, tipo, referencia, dados) VALUES ($1,$2,$3,$4) ON CONFLICT (id) DO NOTHING",
        )
        .bind(id)
        .bind(tipo)
        .bind(referencia)
        .bind(sqlx::types::Json(dados))
        .execute(db)
        .await?;
        Ok(r.rows_affected() == 1)
    }

    /// Já existe aviso com este id?
    pub async fn ja_avisado(db: &Db, id: &str) -> Resultado<bool> {
        Ok(
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM integracao.saida WHERE id=$1)")
                .bind(id)
                .fetch_one(db)
                .await?,
        )
    }

    /// Os avisos ainda não entregues (até 500), os mais velhos primeiro.
    pub async fn a_enviar(db: &Db) -> Resultado<Vec<Saida>> {
        Ok(sqlx::query_as(
            "SELECT id, tipo, referencia, dados, criado_em, enviado_em, situacao, texto FROM integracao.saida \
             WHERE enviado_em IS NULL ORDER BY criado_em, id LIMIT 500",
        )
        .fetch_all(db)
        .await?)
    }

    /// Os últimos 100 avisos (para a tela).
    pub async fn saidas(db: &Db) -> Resultado<Vec<Saida>> {
        Ok(sqlx::query_as(
            "SELECT id, tipo, referencia, dados, criado_em, enviado_em, situacao, texto FROM integracao.saida \
             ORDER BY criado_em DESC, id DESC LIMIT 100",
        )
        .fetch_all(db)
        .await?)
    }

    /// Anota o que o Eng CRM disse do aviso.
    pub async fn entregue(db: &Db, id: &str, situacao: &str, texto: &str) -> Resultado<()> {
        sqlx::query(
            "UPDATE integracao.saida SET enviado_em=LOCALTIMESTAMP(3), situacao=$2, texto=$3, tentativas=tentativas+1 WHERE id=$1",
        )
        .bind(id)
        .bind(situacao)
        .bind(texto)
        .execute(db)
        .await?;
        Ok(())
    }

    /// Volta o aviso para a fila (mandar de novo). Auditado (`saida_integracao`, `reenviar`; o id
    /// do aviso é texto, então vai nos dados e a entidade fica 0) na mesma transação.
    pub async fn reenviar(db: &Db, id: &str) -> Resultado<()> {
        let mut tx = db.begin().await?;
        sqlx::query("UPDATE integracao.saida SET enviado_em=NULL, situacao=NULL WHERE id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        let novo = serde_json::json!({ "aviso": id });
        auditar::<(), _>(
            &mut tx,
            "saida_integracao",
            0,
            "reenviar",
            None,
            Some(&novo),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
}

/// Um pedido novo para a caixa de entrada.
pub struct NovaEntrada<'a> {
    /// `venda`, `perda` ou `orcar`.
    pub tipo: &'a str,
    /// A oportunidade.
    pub oportunidade_id_eng: i64,
    /// O código.
    pub oportunidade_codigo: &'a str,
    /// O título.
    pub titulo: &'a str,
    /// O cliente.
    pub cliente: &'a str,
    /// O valor.
    pub valor: Option<Decimal>,
    /// Os dados.
    pub dados: &'a Value,
}
