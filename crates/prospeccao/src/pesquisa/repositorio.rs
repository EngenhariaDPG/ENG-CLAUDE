//! O SQL da pesquisa: o cache das fontes já lidas (tabela `lead_fonte`, da campanha: só leitura).

use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;

/// URL, título e texto do site lido nos últimos 30 dias (para qualquer lead).
pub async fn site_recente(
    db: &Db,
    url: &str,
) -> Resultado<Option<(String, Option<String>, Option<String>)>> {
    Ok(sqlx::query_as(
        "SELECT url, titulo, texto FROM lead_fonte WHERE url=$1 AND tipo='site' \
         AND coletado_em > (LOCALTIMESTAMP - INTERVAL '30 day') AND texto IS NOT NULL AND texto<>'' ORDER BY id DESC LIMIT 1",
    )
    .bind(url)
    .fetch_optional(db)
    .await?)
}
