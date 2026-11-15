//! Repositório do dossiê: todo o SQL de `cnes_estabelecimento` (cópia local do CNES por município).

use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use sqlx::FromRow;

/// Um estabelecimento de saúde do CNES.
#[derive(Debug, Clone, Default, PartialEq, FromRow)]
pub struct EstabelecimentoCnes {
    /// Código CNES.
    pub codigo_cnes: i64,
    /// CNPJ do estabelecimento (ou da mantenedora).
    pub cnpj: Option<String>,
    /// Município (código IBGE de 6 dígitos, como o CNES usa).
    pub municipio_ibge: i32,
    /// Razão social.
    pub razao_social: Option<String>,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// Tipo de unidade do CNES.
    pub tipo_unidade: Option<i32>,
    /// Tem centro cirúrgico.
    pub centro_cirurgico: bool,
    /// Tem centro obstétrico.
    pub centro_obstetrico: bool,
    /// Tem centro neonatal.
    pub centro_neonatal: bool,
    /// Faz atendimento hospitalar (internação).
    pub atendimento_hospitalar: bool,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
}

/// O SQL da cópia local do CNES.
pub struct Cnes;

impl Cnes {
    /// Quando o município foi baixado pela última vez (`None` = nunca).
    pub async fn baixado_em(db: &Db, municipio: i32) -> Resultado<Option<NaiveDateTime>> {
        Ok(sqlx::query_scalar(
            "SELECT MAX(atualizado_em) FROM cnes_estabelecimento WHERE municipio_ibge=$1",
        )
        .bind(municipio)
        .fetch_one(db)
        .await?)
    }

    /// Grava (ou atualiza) os estabelecimentos baixados, numa transação.
    pub async fn gravar(db: &Db, lista: &[EstabelecimentoCnes]) -> Resultado<()> {
        let mut tx = db.begin().await?;
        for e in lista {
            sqlx::query(
                "INSERT INTO cnes_estabelecimento (codigo_cnes, cnpj, municipio_ibge, razao_social, nome_fantasia, \
                 tipo_unidade, centro_cirurgico, centro_obstetrico, centro_neonatal, atendimento_hospitalar, telefone, \
                 email, atualizado_em) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,LOCALTIMESTAMP(3)) \
                 ON CONFLICT (codigo_cnes) DO UPDATE SET cnpj=EXCLUDED.cnpj, municipio_ibge=EXCLUDED.municipio_ibge, \
                 razao_social=EXCLUDED.razao_social, nome_fantasia=EXCLUDED.nome_fantasia, \
                 tipo_unidade=EXCLUDED.tipo_unidade, centro_cirurgico=EXCLUDED.centro_cirurgico, \
                 centro_obstetrico=EXCLUDED.centro_obstetrico, centro_neonatal=EXCLUDED.centro_neonatal, \
                 atendimento_hospitalar=EXCLUDED.atendimento_hospitalar, telefone=EXCLUDED.telefone, \
                 email=EXCLUDED.email, atualizado_em=LOCALTIMESTAMP(3)",
            )
            .bind(e.codigo_cnes)
            .bind(&e.cnpj)
            .bind(e.municipio_ibge)
            .bind(&e.razao_social)
            .bind(&e.nome_fantasia)
            .bind(e.tipo_unidade)
            .bind(e.centro_cirurgico)
            .bind(e.centro_obstetrico)
            .bind(e.centro_neonatal)
            .bind(e.atendimento_hospitalar)
            .bind(&e.telefone)
            .bind(&e.email)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Os estabelecimentos com este CNPJ (o próprio ou o da mantenedora).
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<EstabelecimentoCnes>> {
        Ok(sqlx::query_as(
            "SELECT codigo_cnes, cnpj, municipio_ibge, razao_social, nome_fantasia, tipo_unidade, centro_cirurgico, \
             centro_obstetrico, centro_neonatal, atendimento_hospitalar, telefone, email \
             FROM cnes_estabelecimento WHERE cnpj=$1 ORDER BY codigo_cnes",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}
