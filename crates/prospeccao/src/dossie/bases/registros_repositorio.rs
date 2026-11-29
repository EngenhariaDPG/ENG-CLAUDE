//! O SQL das bases públicas da fase 10 (migração 0030): as sanções do CEIS e do CNEP (F10-R01), as transportadoras
//! do RNTRC (F10-R02), os meios de hospedagem do Cadastur (F10-R03) e os equipamentos do CNES (F10-R04). São cópias
//! de dado aberto refeitas a cada importação (apaga e grava de novo numa transação, sem auditoria, como a Receita).
//! A busca é pela raiz do CNPJ (os 8 primeiros algarismos): a sanção e o registro valem para a empresa toda.

use super::repositorio::Bases;
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use sqlx::{FromRow, QueryBuilder};

/// Linhas por `INSERT`.
const LOTE: usize = 1000;

/// Uma sanção do CEIS ou do CNEP.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Sancao {
    /// CEIS ou CNEP.
    pub cadastro: String,
    /// O CNPJ sancionado.
    pub cnpj: String,
    /// A razão social.
    pub nome: Option<String>,
    /// A categoria ("Impedimento/proibição de contratar…").
    pub categoria: Option<String>,
    /// O órgão que puniu.
    pub orgao: Option<String>,
    /// A UF do órgão.
    pub uf_orgao: Option<String>,
    /// O início.
    pub inicio: Option<NaiveDate>,
    /// O fim (vazio: sem prazo).
    pub fim: Option<NaiveDate>,
    /// A publicação.
    pub publicacao: Option<NaiveDate>,
    /// O processo.
    pub processo: Option<String>,
    /// A lei.
    pub fundamentacao: Option<String>,
}

/// Uma transportadora de carga do RNTRC.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Transportador {
    /// O CNPJ.
    pub cnpj: String,
    /// O número do RNTRC.
    pub numero: Option<String>,
    /// O nome.
    pub nome: Option<String>,
    /// A categoria (ETC empresa, CTC cooperativa).
    pub categoria: Option<String>,
    /// A situação do registro.
    pub situacao: Option<String>,
    /// O município.
    pub municipio: Option<String>,
    /// A UF.
    pub uf: Option<String>,
    /// O primeiro cadastro.
    pub cadastro: Option<NaiveDate>,
}

/// Um meio de hospedagem do Cadastur.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Hospedagem {
    /// O CNPJ.
    pub cnpj: String,
    /// O nome (fantasia ou razão social).
    pub nome: Option<String>,
    /// O tipo (hotel, pousada, albergue…).
    pub tipo: Option<String>,
    /// A situação do cadastro.
    pub situacao: Option<String>,
    /// O município.
    pub municipio: Option<String>,
    /// A UF.
    pub uf: Option<String>,
    /// O telefone.
    pub telefone: Option<String>,
    /// O e-mail.
    pub email: Option<String>,
    /// O site.
    pub site: Option<String>,
}

/// Um equipamento de engenharia de um estabelecimento de saúde (CNES).
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct EquipamentoSaude {
    /// O código CNES do estabelecimento.
    pub cnes: String,
    /// O CNPJ do estabelecimento.
    pub cnpj: Option<String>,
    /// O CNPJ da mantenedora (o hospital de uma fundação, a unidade de uma rede).
    pub cnpj_mantenedora: Option<String>,
    /// O nome do estabelecimento.
    pub nome: Option<String>,
    /// A UF.
    pub uf: Option<String>,
    /// O equipamento, como o CNES escreve.
    pub equipamento: String,
    /// climatizacao, eletricidade ou vasos_pressao (o tema do Raio-X).
    pub grupo: String,
    /// Quantos existem.
    pub existentes: Option<i32>,
    /// Quantos estão em uso.
    pub em_uso: Option<i32>,
}

/// O SQL das sanções.
pub struct Sancoes;

impl Sancoes {
    /// Troca toda a cópia pela nova.
    pub async fn substituir(db: &Db, l: &[Sancao], referencia: &str) -> Resultado<()> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM sancao").execute(&mut *tx).await?;
        for lote in l.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO sancao (cadastro, cnpj, nome, categoria, orgao, uf_orgao, inicio, fim, publicacao, \
                 processo, fundamentacao) ",
            );
            q.push_values(lote, |mut b, s| {
                b.push_bind(&s.cadastro)
                    .push_bind(&s.cnpj)
                    .push_bind(&s.nome)
                    .push_bind(&s.categoria)
                    .push_bind(&s.orgao)
                    .push_bind(&s.uf_orgao)
                    .push_bind(s.inicio)
                    .push_bind(s.fim)
                    .push_bind(s.publicacao)
                    .push_bind(&s.processo)
                    .push_bind(&s.fundamentacao);
            });
            q.build().execute(&mut *tx).await?;
        }
        Bases::anotar(&mut tx, "sancoes", referencia, l.len() as i64).await?;
        tx.commit().await?;
        Ok(())
    }

    /// As sanções da empresa (pela raiz do CNPJ), a mais nova primeiro.
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<Sancao>> {
        Ok(sqlx::query_as(
            "SELECT cadastro, cnpj, nome, categoria, orgao, uf_orgao, inicio, fim, publicacao, processo, fundamentacao \
             FROM sancao WHERE left(cnpj, 8) = left($1, 8) ORDER BY inicio DESC NULLS LAST",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}

/// O SQL das transportadoras.
pub struct Transportadores;

impl Transportadores {
    /// Troca toda a cópia pela nova (o CNPJ repetido entra uma vez).
    pub async fn substituir(db: &Db, l: &[Transportador], referencia: &str) -> Resultado<u64> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM rntrc_transportador")
            .execute(&mut *tx)
            .await?;
        let mut n = 0;
        for lote in l.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO rntrc_transportador (cnpj, numero, nome, categoria, situacao, municipio, uf, cadastro) ",
            );
            q.push_values(lote, |mut b, t| {
                b.push_bind(&t.cnpj)
                    .push_bind(&t.numero)
                    .push_bind(&t.nome)
                    .push_bind(&t.categoria)
                    .push_bind(&t.situacao)
                    .push_bind(&t.municipio)
                    .push_bind(&t.uf)
                    .push_bind(t.cadastro);
            });
            q.push(" ON CONFLICT DO NOTHING");
            n += q.build().execute(&mut *tx).await?.rows_affected();
        }
        Bases::anotar(&mut tx, "rntrc", referencia, n as i64).await?;
        tx.commit().await?;
        Ok(n)
    }

    /// Os registros da empresa (pela raiz do CNPJ).
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<Transportador>> {
        Ok(sqlx::query_as(
            "SELECT cnpj, numero, nome, categoria, situacao, municipio, uf, cadastro FROM rntrc_transportador \
             WHERE left(cnpj, 8) = left($1, 8) ORDER BY (cnpj = $1) DESC, cnpj",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}

/// O SQL dos meios de hospedagem.
pub struct Hospedagens;

impl Hospedagens {
    /// Troca toda a cópia pela nova (o CNPJ repetido entra uma vez).
    pub async fn substituir(db: &Db, l: &[Hospedagem], referencia: &str) -> Resultado<u64> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM cadastur_hospedagem")
            .execute(&mut *tx)
            .await?;
        let mut n = 0;
        for lote in l.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO cadastur_hospedagem (cnpj, nome, tipo, situacao, municipio, uf, telefone, email, site) ",
            );
            q.push_values(lote, |mut b, h| {
                b.push_bind(&h.cnpj)
                    .push_bind(&h.nome)
                    .push_bind(&h.tipo)
                    .push_bind(&h.situacao)
                    .push_bind(&h.municipio)
                    .push_bind(&h.uf)
                    .push_bind(&h.telefone)
                    .push_bind(&h.email)
                    .push_bind(&h.site);
            });
            q.push(" ON CONFLICT DO NOTHING");
            n += q.build().execute(&mut *tx).await?.rows_affected();
        }
        Bases::anotar(&mut tx, "cadastur", referencia, n as i64).await?;
        tx.commit().await?;
        Ok(n)
    }

    /// Os cadastros da empresa (o mesmo CNPJ primeiro, depois as outras unidades).
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<Hospedagem>> {
        Ok(sqlx::query_as(
            "SELECT cnpj, nome, tipo, situacao, municipio, uf, telefone, email, site FROM cadastur_hospedagem \
             WHERE left(cnpj, 8) = left($1, 8) ORDER BY (cnpj = $1) DESC, cnpj",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}

/// O SQL dos equipamentos de saúde.
pub struct EquipamentosSaude;

impl EquipamentosSaude {
    /// Troca toda a cópia pela nova.
    pub async fn substituir(db: &Db, l: &[EquipamentoSaude], referencia: &str) -> Resultado<u64> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM cnes_equipamento")
            .execute(&mut *tx)
            .await?;
        let mut n = 0;
        for lote in l.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO cnes_equipamento (cnes, cnpj, cnpj_mantenedora, nome, uf, equipamento, grupo, existentes, \
                 em_uso) ",
            );
            q.push_values(lote, |mut b, e| {
                b.push_bind(&e.cnes)
                    .push_bind(&e.cnpj)
                    .push_bind(&e.cnpj_mantenedora)
                    .push_bind(&e.nome)
                    .push_bind(&e.uf)
                    .push_bind(&e.equipamento)
                    .push_bind(&e.grupo)
                    .push_bind(e.existentes)
                    .push_bind(e.em_uso);
            });
            q.push(" ON CONFLICT DO NOTHING");
            n += q.build().execute(&mut *tx).await?.rows_affected();
        }
        Bases::anotar(&mut tx, "cnes_equip", referencia, n as i64).await?;
        tx.commit().await?;
        Ok(n)
    }

    /// Os equipamentos dos estabelecimentos do CNPJ ou da mantenedora (pela raiz).
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<EquipamentoSaude>> {
        Ok(sqlx::query_as(
            "SELECT cnes, cnpj, cnpj_mantenedora, nome, uf, equipamento, grupo, existentes, em_uso FROM cnes_equipamento \
             WHERE left(cnpj, 8) = left($1, 8) OR left(cnpj_mantenedora, 8) = left($1, 8) \
             ORDER BY (cnpj = $1) DESC, cnes, grupo, equipamento",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}
