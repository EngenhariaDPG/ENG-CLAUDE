//! A consulta da busca global (só leitura): empresas, contatos, oportunidades e propostas.

use super::ResultadoBusca;
use crate::db::Db;
use crate::erro::Resultado;

/// Os resultados para o padrão (já normalizado) e o padrão do CNPJ, até 5 por tipo.
pub async fn buscar(db: &Db, p: &str, cnpj: &str) -> Resultado<Vec<ResultadoBusca>> {
    let sql = "\
        (SELECT 'empresa' AS tipo, id, COALESCE(nome_fantasia, razao_social) AS titulo, \
            CONCAT_WS(' · ', codigo, cidade, cnpj) AS subtitulo \
         FROM empresa WHERE arquivado_em IS NULL AND (eng_norm(razao_social) LIKE $1 OR eng_norm(nome_fantasia) LIKE $2 OR eng_norm(codigo) LIKE $3 OR cnpj LIKE $4) LIMIT 8) \
        UNION ALL \
        (SELECT 'contato', c.empresa_id, c.nome, CONCAT_WS(' · ', c.cargo, COALESCE(e.nome_fantasia, e.razao_social), c.telefone) \
         FROM contato c JOIN empresa e ON e.id=c.empresa_id WHERE c.arquivado_em IS NULL AND (eng_norm(c.nome) LIKE $5 OR eng_norm(c.email) LIKE $6) LIMIT 5) \
        UNION ALL \
        (SELECT 'oportunidade', o.id, o.titulo, CONCAT_WS(' · ', o.codigo, COALESCE(e.nome_fantasia, e.razao_social), o.estagio) \
         FROM oportunidade o JOIN empresa e ON e.id=o.empresa_id WHERE o.arquivado_em IS NULL AND (eng_norm(o.titulo) LIKE $7 OR eng_norm(o.codigo) LIKE $8) LIMIT 5) \
        UNION ALL \
        (SELECT 'proposta', p.id, CONCAT(p.codigo, ' Rev.', p.revisao), CONCAT_WS(' · ', o.titulo, p.status) \
         FROM proposta p JOIN oportunidade o ON o.id=p.oportunidade_id WHERE p.arquivado_em IS NULL AND p.status<>'substituida' AND (eng_norm(p.codigo) LIKE $9 OR eng_norm(o.titulo) LIKE $10) LIMIT 5)";
    let mut q = sqlx::query_as::<_, ResultadoBusca>(sql)
        .bind(p)
        .bind(p)
        .bind(p)
        .bind(cnpj);
    for _ in 0..2 {
        q = q.bind(p); // contato
    }
    for _ in 0..2 {
        q = q.bind(p); // oportunidade
    }
    for _ in 0..2 {
        q = q.bind(p); // proposta
    }
    Ok(q.fetch_all(db).await?)
}
