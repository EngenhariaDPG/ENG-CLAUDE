//! O SQL das obras do CNO no Eng CRM (fase 9, migração 0029). As regras ficam em `mod.rs`.

use super::{FiltroObrasCno, ObraNaLista};
use eng_cno::ObraCno;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use sqlx::types::Json;
use sqlx::Postgres;

/// As colunas da lista, com o contato da base da Receita (CNPJ) e a empresa já cadastrada no Eng CRM.
const SELECT: &str = "SELECT o.cno, o.nome, o.situacao, o.situacao_data, o.inicio, o.cnpj_responsavel, o.qualificacao, \
    o.nome_empresarial, o.municipio, o.uf, o.cep, o.endereco, o.area::float8 AS area, o.unidade, o.cnaes, o.marcacao, \
    o.oportunidade_id, o.motivo, o.encontrada_em, o.fora_do_arquivo, \
    e.telefone1, e.telefone2, e.email, emp.id AS empresa_id \
    FROM crm.obra_cno o \
    LEFT JOIN receita_estabelecimento e ON e.cnpj = o.cnpj_responsavel \
    LEFT JOIN LATERAL (SELECT id FROM empresa x WHERE x.cnpj = o.cnpj_responsavel ORDER BY id LIMIT 1) emp ON true";

/// Todo o SQL das obras do CNO.
pub struct ObrasCno;

impl ObrasCno {
    /// Guarda as obras lidas (as novas entram como "nova"; as que já estavam só têm os dados trocados e voltam
    /// a "vistas"). Devolve quantas são novas. Uma transação por lote.
    pub async fn gravar(db: &Db, obras: &[(ObraCno, Vec<String>)]) -> Resultado<u64> {
        let mut novas = 0u64;
        let mut tx = db.begin().await?;
        for (o, cnaes) in obras {
            let nova: bool = sqlx::query_scalar::<Postgres, bool>(
                "INSERT INTO crm.obra_cno (cno, nome, situacao, situacao_data, inicio, registro, cnpj_responsavel, \
                   qualificacao, nome_empresarial, municipio, uf, cep, endereco, area, unidade, cnaes) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14::float8::numeric(14,2),$15,$16) \
                 ON CONFLICT (cno) DO UPDATE SET nome=EXCLUDED.nome, situacao=EXCLUDED.situacao, \
                   situacao_data=EXCLUDED.situacao_data, inicio=EXCLUDED.inicio, registro=EXCLUDED.registro, \
                   cnpj_responsavel=EXCLUDED.cnpj_responsavel, qualificacao=EXCLUDED.qualificacao, \
                   nome_empresarial=EXCLUDED.nome_empresarial, municipio=EXCLUDED.municipio, uf=EXCLUDED.uf, \
                   cep=EXCLUDED.cep, endereco=EXCLUDED.endereco, area=EXCLUDED.area, unidade=EXCLUDED.unidade, \
                   cnaes=EXCLUDED.cnaes, vista_em=LOCALTIMESTAMP(3), fora_do_arquivo=false \
                 RETURNING (xmax = 0)",
            )
            .bind(&o.cno)
            .bind(o.nome.as_deref().map(|n| n.chars().take(200).collect::<String>()))
            .bind(super::situacao_texto(o.situacao))
            .bind(o.data_situacao)
            .bind(o.data_inicio)
            .bind(o.data_registro)
            .bind(&o.cnpj_responsavel)
            .bind(&o.qualificacao)
            .bind(o.nome_empresarial.as_deref().map(|n| n.chars().take(200).collect::<String>()))
            .bind(&o.municipio)
            .bind(&o.uf)
            .bind(&o.cep)
            .bind(o.endereco.as_deref().map(|n| n.chars().take(400).collect::<String>()))
            .bind(o.area.filter(|a| *a < 1e12))
            .bind(&o.unidade)
            .bind(Json(cnaes))
            .fetch_one(&mut *tx)
            .await?;
            novas += u64::from(nova);
        }
        tx.commit().await?;
        Ok(novas)
    }

    /// Marca as obras das cidades lidas que a atualização não viu (sumiram do arquivo da Receita).
    pub async fn marcar_sumidas(
        db: &Db,
        cidades: &[(String, String)],
        desde: chrono::NaiveDateTime,
    ) -> Resultado<u64> {
        let (ufs, nomes): (Vec<String>, Vec<String>) = cidades.iter().cloned().unzip();
        Ok(sqlx::query(
            "UPDATE crm.obra_cno o SET fora_do_arquivo = true FROM unnest($1::text[], $2::text[]) c(uf, nome) \
             WHERE o.uf = c.uf AND eng_norm(o.municipio) = c.nome AND o.vista_em < $3 AND NOT o.fora_do_arquivo",
        )
        .bind(&ufs)
        .bind(&nomes)
        .bind(desde)
        .execute(db)
        .await?
        .rows_affected())
    }

    /// O WHERE da lista: a marcação ($1), o texto ($2: nome, responsável, endereço, cidade, número), a área ($3 e
    /// $4) e a pessoa (texto fixo de `faixas::condicao_pessoa`).
    fn onde(f: &FiltroObrasCno) -> String {
        // [F25-R01] a área vai como parâmetro; a pessoa, como texto fixo
        format!(
            " WHERE ($1::text IS NULL OR o.marcacao = $1) AND ($2::text IS NULL OR \
               eng_norm(coalesce(o.nome,'') || ' ' || coalesce(o.nome_empresarial,'') || ' ' || coalesce(o.endereco,'') \
               || ' ' || coalesce(o.municipio,'') || ' ' || o.cno) LIKE '%' || eng_norm($2) || '%') \
               AND ($3::float8 IS NULL OR o.area > $3) AND ($4::float8 IS NULL OR o.area <= $4){}",
            super::faixas::condicao_pessoa(f.pessoa.as_deref())
        )
    }

    /// [F30-R02] Uma página da lista (`limite` obras a partir de `deslocamento`), na ordem escolhida.
    pub async fn listar(
        db: &Db,
        f: &FiltroObrasCno,
        limite: i64,
        deslocamento: i64,
    ) -> Resultado<Vec<ObraNaLista>> {
        let texto = f.texto.as_deref().map(str::trim).filter(|t| !t.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT}{} ORDER BY {} LIMIT $5 OFFSET $6",
            Self::onde(f),
            super::faixas::ordenacao(f.ordem.as_deref())
        ))
        .bind(f.marcacao.as_deref())
        .bind(texto)
        .bind(f.acima_de.filter(|x| x.is_finite()))
        .bind(f.ate.filter(|x| x.is_finite()))
        .bind(limite)
        .bind(deslocamento)
        .fetch_all(db)
        .await?)
    }

    /// [F30-R02] Quantas obras o filtro acha (todas as páginas).
    pub async fn contar(db: &Db, f: &FiltroObrasCno) -> Resultado<i64> {
        let texto = f.texto.as_deref().map(str::trim).filter(|t| !t.is_empty());
        Ok(
            sqlx::query_scalar(&format!("SELECT count(*) FROM crm.obra_cno o{}", Self::onde(f)))
                .bind(f.marcacao.as_deref())
                .bind(texto)
                .bind(f.acima_de.filter(|x| x.is_finite()))
                .bind(f.ate.filter(|x| x.is_finite()))
                .fetch_one(db)
                .await?,
        )
    }

    /// Uma obra.
    pub async fn buscar(db: &Db, cno: &str) -> Resultado<Option<ObraNaLista>> {
        Ok(sqlx::query_as(&format!("{SELECT} WHERE o.cno = $1"))
            .bind(cno)
            .fetch_optional(db)
            .await?)
    }

    /// Quantas em cada marcação (as abas).
    pub async fn contagem(db: &Db) -> Resultado<Vec<(String, i64)>> {
        Ok(
            sqlx::query_as("SELECT marcacao, count(*) FROM crm.obra_cno GROUP BY marcacao")
                .fetch_all(db)
                .await?,
        )
    }

    /// Quantas novas chegaram depois de `desde` (o Hoje).
    pub async fn novas_desde(db: &Db, desde: Option<chrono::NaiveDateTime>) -> Resultado<i64> {
        Ok(sqlx::query_scalar("SELECT count(*) FROM crm.obra_cno WHERE marcacao = 'nova' AND ($1::timestamp IS NULL OR encontrada_em > $1)")
            .bind(desde)
            .fetch_one(db)
            .await?)
    }

    /// Troca a marcação `de` → `para` (com a oportunidade ou o motivo). Devolve `false` se a obra não existe ou
    /// não está em `de` (o que o Denys decidiu não é trocado por engano).
    pub async fn marcar(
        tx: &mut eng_plataforma::Tx<'_>,
        cno: &str,
        (de, para): (&str, &str),
        oportunidade_id: Option<i64>,
        motivo: Option<&str>,
    ) -> Resultado<bool> {
        Ok(sqlx::query(
            "UPDATE crm.obra_cno SET marcacao=$2, oportunidade_id=coalesce($3, oportunidade_id), motivo=$4 \
             WHERE cno=$1 AND marcacao=$5",
        )
            .bind(cno)
            .bind(para)
            .bind(oportunidade_id)
            .bind(motivo)
            .bind(de)
            .execute(&mut **tx)
            .await?
            .rows_affected()
            > 0)
    }

    /// [F10-R08] As obras em que a empresa é a responsável (pela raiz do CNPJ), as ativas e as mais novas primeiro.
    pub async fn do_responsavel(db: &Db, cnpj: &str) -> Resultado<Vec<ObraNaLista>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE left(o.cnpj_responsavel, 8) = left($1, 8) \
             ORDER BY (o.situacao = 'ativa') DESC, o.inicio DESC NULLS LAST LIMIT 50"
        ))
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}
