//! O banco do Eng ERP: as migrações de `erp/migrations` (embutidas no executável) e as áreas dos
//! módulos no `search_path`. A conexão em si é a mesma do Comercial ([`eng_sistema::db::conectar_com`]).

use eng_plataforma::erro::Resultado;
use eng_sistema::config::ConfigConexao;
use eng_sistema::db::{self, Db, Esquema};

/// As migrações do ERP.
pub static MIGRADOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

/// O esquema do ERP: as migrações e as áreas de [`crate::modulos`].
pub const ESQUEMA: Esquema = Esquema {
    migrador: &MIGRADOR,
    areas: crate::modulos::areas,
};

/// Conecta ao banco do ERP (cria o banco se faltar) e aplica as migrações pendentes.
pub async fn conectar(cfg: &ConfigConexao) -> Resultado<Db> {
    db::conectar_com(cfg, &ESQUEMA).await
}
