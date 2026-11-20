//! Banco de dados: o tipo da conexão, a transação, a auditoria e os códigos legíveis.
//!
//! Toda gravação de qualquer módulo segue três regras (ADR 0001):
//! 1. acontece dentro de uma transação ([`Tx`]);
//! 2. escreve uma linha em `auditoria` **na mesma transação** ([`auditar`]);
//! 3. registro novo de documento recebe um código legível sem repetir ([`proximo_codigo`]).
//!
//! A conexão e as migrações ficam no núcleo, porque dependem do registro de módulos. O SQL das
//! tabelas da plataforma (`sequencia`, `auditoria`) fica em [`repositorio`].

pub mod repositorio;

use crate::erro::{Erro, Resultado};
use crate::tempo::hoje;
use repositorio::{Auditoria, Sequencias};
use serde::Serialize;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};

/// Conjunto de conexões com o PostgreSQL do Eng.
pub type Db = PgPool;

/// Transação aberta; toda gravação passa por uma.
pub type Tx<'a> = Transaction<'a, Postgres>;

/// Gera o próximo código legível do tipo (`PR-2026-0001`).
///
/// Usa `SELECT ... FOR UPDATE` dentro da transação recebida: dois cadastros ao mesmo tempo nunca
/// repetem número. A numeração recomeça a cada ano.
pub async fn proximo_codigo(tx: &mut Tx<'_>, tipo: &str) -> Resultado<String> {
    let ano: i32 = chrono::Datelike::year(&hoje());
    let n = Sequencias::proximo(tx, tipo, ano).await?;
    Ok(format!("{tipo}-{ano}-{n:04}"))
}

tokio::task_local! {
    /// Quem está gravando quando não é o engenheiro (ex.: `fluxo:FLX-2026-0001`). Vai para a coluna
    /// `auditoria.origem`; o Eng Fluxos ignora os eventos gravados por fluxos (evita laço).
    pub static ORIGEM: String;
}

/// Roda `f` marcando as gravações dela com a origem (`fluxo:…`), sem mudar a assinatura de nenhuma
/// função do caminho.
pub async fn com_origem<F: std::future::Future>(origem: String, f: F) -> F::Output {
    ORIGEM.scope(origem, f).await
}

/// Grava uma linha de auditoria na mesma transação da alteração.
///
/// `antigo` e `novo` viram JSON; passe `None` quando não fizer sentido (criação, ação sem dados).
pub async fn auditar<A: Serialize, N: Serialize>(
    tx: &mut Tx<'_>,
    entidade: &str,
    entidade_id: i64,
    acao: &str,
    antigo: Option<&A>,
    novo: Option<&N>,
) -> Resultado<()> {
    let antigo = antigo.map(|v| serde_json::to_value(v).unwrap_or_default());
    let novo = novo.map(|v| serde_json::to_value(v).unwrap_or_default());
    let origem = ORIGEM.try_with(|o| o.clone()).ok();
    Auditoria::inserir(tx, entidade, entidade_id, acao, (antigo, novo), origem).await
}

/// Uma linha do histórico de uma coisa: quando, a ação gravada e de onde veio (`None` = a tela).
#[derive(Debug, Clone)]
pub struct Mudanca {
    /// Quando foi gravada (hora local do banco).
    pub quando: chrono::NaiveDateTime,
    /// A ação como foi auditada (`criar`, `salvar`, `arquivar`, `revisao_2`…).
    pub acao: String,
    /// De onde veio a gravação quando não foi a tela (`integracao:comercial`, `financeiro`…).
    pub origem: Option<String>,
}

/// O histórico de uma coisa: as últimas `limite` linhas da auditoria, a mais nova primeiro
/// (F3-R03, a coluna "Histórico" das fichas).
pub async fn historico(db: &Db, entidade: &str, id: i64, limite: i64) -> Resultado<Vec<Mudanca>> {
    Ok(Auditoria::ultimas(db, entidade, id, limite)
        .await?
        .into_iter()
        .map(|(quando, acao, origem)| Mudanca { quando, acao, origem })
        .collect())
}

/// Atalho para auditar só a ação, sem dados (ex.: `arquivar`).
pub async fn auditar_acao(tx: &mut Tx<'_>, entidade: &str, id: i64, acao: &str) -> Resultado<()> {
    auditar::<(), ()>(tx, entidade, id, acao, None, None).await
}

/// Arquiva o registro `id` da `tabela` (nada é apagado: marca `arquivado_em`) e audita, numa
/// transação própria. Para tabelas sem regra extra no arquivamento.
pub async fn arquivar(db: &Db, tabela: &'static str, id: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    if !repositorio::marcar_arquivado(&mut tx, tabela, id).await? {
        return Err(Erro::NaoEncontrado(tabela.into()));
    }
    auditar_acao(&mut tx, tabela, id, "arquivar").await?;
    tx.commit().await?;
    Ok(())
}

/// O banco responde? (para o supervisor do Eng Servidor)
pub async fn responde(db: &Db) -> Resultado<()> {
    repositorio::responde(db).await
}

/// O banco `nome` existe no servidor? (na conexão de manutenção, antes de criar)
pub async fn banco_existe(conn: &mut PgConnection, nome: &str) -> Resultado<bool> {
    repositorio::banco_existe(conn, nome).await
}
