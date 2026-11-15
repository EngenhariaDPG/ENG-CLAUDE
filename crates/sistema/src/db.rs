//! Conexão com o PostgreSQL e migrações. Fica no núcleo porque depende do registro de módulos
//! (`modulos.rs`) e da pasta `migrations/`; o resto do acesso a banco comum (auditoria, códigos,
//! transação) está na `eng-plataforma`.
//!
//! Cada produto tem o seu [`Esquema`] (as migrações e as áreas do banco): o Eng Comercial usa
//! [`conectar`]; o Eng ERP chama [`conectar_com`] com o dele (ADR 0040).

use crate::config::ConfigConexao;
use eng_plataforma::erro::{Erro, Resultado};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{ConnectOptions, Executor};
use std::str::FromStr;
use std::time::Duration;

pub use eng_plataforma::banco::{Db, Tx};

/// Migrações do banco (pasta `migrations/`, embutidas no executável)
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// O banco de um produto: as migrações (embutidas no executável) e as áreas (schemas) dos módulos,
/// na ordem do `search_path`.
pub struct Esquema {
    /// As migrações do produto.
    pub migrador: &'static sqlx::migrate::Migrator,
    /// As áreas dos módulos (sem `public`, que entra sozinho no fim do caminho).
    pub areas: fn() -> Vec<&'static str>,
}

/// O esquema do Eng Comercial: `migrations/` e os módulos de `modulos.rs`.
pub const ESQUEMA_COMERCIAL: Esquema = Esquema {
    migrador: &MIGRATOR,
    areas: crate::modulos::schemas,
};

/// Conecta ao banco do Eng Comercial (ver [`conectar_com`]).
pub async fn conectar(cfg: &ConfigConexao) -> Resultado<Db> {
    conectar_com(cfg, &ESQUEMA_COMERCIAL).await
}

/// Conecta ao servidor, cria o banco se não existir e aplica as migrações pendentes do `esquema`.
/// Toda conexão do pool já vem no fuso local e com as áreas do produto no `search_path`.
pub async fn conectar_com(cfg: &ConfigConexao, esquema: &Esquema) -> Resultado<Db> {
    validar_nome_banco(&cfg.banco)?;
    // 1) banco de manutenção: cria o banco do Eng se preciso
    let opts = PgConnectOptions::from_str(&cfg.url_manutencao())
        .map_err(|e| Erro::Parametros(e.to_string()))?
        .disable_statement_logging();
    let mut conn = tokio::time::timeout(Duration::from_secs(8), opts.connect())
        .await
        .map_err(|_| Erro::Regra("Tempo esgotado ao conectar no PostgreSQL".into()))?
        .map_err(Erro::Banco)?;
    if !eng_plataforma::banco::banco_existe(&mut conn, &cfg.banco).await? {
        criar_banco(&mut conn, &cfg.banco).await?;
    }
    drop(conn);

    // 2) pool no banco
    let opts = PgConnectOptions::from_str(&cfg.url())
        .map_err(|e| Erro::Parametros(e.to_string()))?
        .application_name(eng_protocolo::identidade::atual().banco)
        .disable_statement_logging();
    // sessão no fuso local: CURRENT_DATE/LOCALTIMESTAMP batem com o relógio do app
    let fuso = eng_plataforma::tempo::fuso_local();
    let opts_migracao = opts.clone();
    let areas_do_produto = (esquema.areas)();
    let areas_migracao = areas_do_produto.clone();
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .acquire_timeout(Duration::from_secs(8))
        .after_connect(move |conn, _| {
            let areas_do_produto = areas_do_produto.clone();
            let fuso = format!("SET TIME ZONE INTERVAL '{fuso}' HOUR TO MINUTE");
            // cada módulo tem a sua área (schema); as consultas usam o nome da tabela sem schema
            let areas = format!("SET search_path = {}, public", areas_do_produto.join(", "));
            Box::pin(async move {
                conn.execute(fuso.as_str()).await?;
                conn.execute(areas.as_str()).await?;
                Ok(())
            })
        })
        .connect_with(opts)
        .await
        .map_err(Erro::Banco)?;
    migrar(&opts_migracao, esquema.migrador, &areas_migracao).await?;
    Ok(pool)
}

/// Aplica as migrações numa conexão própria. A tabela de controle (`_sqlx_migrations`) fica
/// em `public`, então essa conexão procura primeiro lá; as áreas dos módulos vêm depois, para as
/// migrações acharem as tabelas existentes pelo nome. (Com as áreas na frente, o sqlx criaria
/// outra tabela de controle vazia na primeira área e tentaria refazer tudo.)
async fn migrar(
    opts: &PgConnectOptions,
    migrador: &sqlx::migrate::Migrator,
    areas: &[&str],
) -> Resultado<()> {
    // sem espaços: o sqlx passa isso em `-c search_path=...` e um espaço cortaria a lista
    let areas = areas.join(",");
    // pool de uma conexão (não conexão solta): o futuro do pool é Send, o servidor precisa disso
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(30))
        .connect_with(
            opts.clone()
                .options([("search_path", format!("public,{areas}"))]),
        )
        .await
        .map_err(Erro::Banco)?;
    let r = migrador.run(&pool).await;
    pool.close().await;
    r?;
    Ok(())
}

/// Cria o banco com ordenação em português (ICU pt-BR: "Árvore" vem antes de "Bola").
/// Se o servidor não tiver ICU, cai para a ordenação padrão dele.
async fn criar_banco(conn: &mut sqlx::PgConnection, banco: &str) -> Resultado<()> {
    let icu = format!(
        "CREATE DATABASE \"{banco}\" TEMPLATE template0 ENCODING 'UTF8' \
         LOCALE_PROVIDER icu ICU_LOCALE 'pt-BR' LOCALE 'C'"
    );
    if conn.execute(icu.as_str()).await.is_err() {
        conn.execute(
            format!("CREATE DATABASE \"{banco}\" TEMPLATE template0 ENCODING 'UTF8'").as_str(),
        )
        .await?;
    }
    Ok(())
}

fn validar_nome_banco(nome: &str) -> Resultado<()> {
    if nome.is_empty()
        || nome.len() > 64
        || !nome.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(Erro::validacao(
            "banco",
            "Nome do banco deve ter só letras, números e _",
        ));
    }
    Ok(())
}

// Utilidades comuns que moravam aqui e passaram para a `eng-plataforma` (ADR 0022). Reexportadas
// para os caminhos `crate::db::…` continuarem valendo enquanto os módulos migram.
pub use eng_plataforma::banco::{
    arquivar, auditar, auditar_acao, com_origem, proximo_codigo, ORIGEM,
};
pub use eng_plataforma::campos::{
    limites, normalizar_cnpj, obrigatorio, opcional, parece_cnpj, validar_cnpj, validar_email,
    validar_uf,
};
pub use eng_plataforma::tempo::{agora, hoje};
pub use eng_plataforma::texto::{normalizar, padrao_like, so_digitos};
