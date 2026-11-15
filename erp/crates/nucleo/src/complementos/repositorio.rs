//! O SQL do núcleo para os complementos: o usuário próprio de cada complemento no PostgreSQL, dono
//! do schema dele e sem acesso aos schemas do ERP (ADR 0041, item 4).

use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use sqlx::Executor;

/// Nome seguro para usar como identificador no SQL (só a-z, 0-9 e `_`, até 63).
pub fn nome_seguro(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Cria (ou acerta) o usuário `usuario` com a `senha`, dono do schema `schema`, com acesso ao banco
/// `banco`. Precisa de um usuário do banco que possa criar usuários (o embutido pode).
pub async fn preparar_usuario(
    db: &Db,
    usuario: &str,
    senha: &str,
    schema: &str,
    banco: &str,
) -> Resultado<()> {
    for n in [usuario, senha, schema] {
        if !nome_seguro(n) {
            return Err(Erro::Parametros(format!("nome inválido: {n}")));
        }
    }
    // o banco pode ter maiúsculas e hífen nos testes: vai entre aspas, sem aspas dentro
    if banco.contains('"') {
        return Err(Erro::Parametros("nome do banco inválido".into()));
    }
    let mut tx = db.begin().await?;
    let sql = format!(
        "DO $$ BEGIN IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = '{usuario}') THEN \
         CREATE ROLE \"{usuario}\" LOGIN; END IF; END $$; \
         ALTER ROLE \"{usuario}\" LOGIN PASSWORD '{senha}'; \
         CREATE SCHEMA IF NOT EXISTS \"{schema}\" AUTHORIZATION \"{usuario}\"; \
         ALTER SCHEMA \"{schema}\" OWNER TO \"{usuario}\"; \
         GRANT CONNECT ON DATABASE \"{banco}\" TO \"{usuario}\";"
    );
    // vários comandos de uma vez: vai pelo protocolo simples do PostgreSQL (sem parâmetros)
    (&mut *tx).execute(sql.as_str()).await?;
    tx.commit().await?;
    Ok(())
}
