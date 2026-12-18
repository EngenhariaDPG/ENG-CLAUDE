//! Todo o SQL das bases públicas em lote: `base_publica`, `pgfn_divida`, `sif_estabelecimento` e
//! `semad_licenca`. São cópias de dados abertos refeitas a cada importação: aqui se apaga de
//! verdade (sem auditoria nem arquivamento, como a base da Receita).

use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use sqlx::{FromRow, Postgres, QueryBuilder, Transaction};

/// Linhas por `INSERT`.
const LOTE: usize = 1000;

/// O que foi importado de uma base.
#[derive(Debug, Clone, FromRow)]
pub struct Importada {
    /// Código da base.
    pub fonte: String,
    /// Versão importada.
    pub referencia: Option<String>,
    /// Registros guardados.
    pub registros: i64,
    /// Quando.
    pub importado_em: NaiveDateTime,
}

/// Dívida de um CNPJ num sistema da PGFN.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Divida {
    /// CNPJ.
    pub cnpj: String,
    /// fgts, previdenciario ou nao_previdenciario.
    pub sistema: String,
    /// Inscrições em dívida ativa.
    pub inscricoes: i32,
    /// Valor consolidado somado.
    pub valor: Decimal,
    /// Inscrições ajuizadas (em cobrança na Justiça).
    pub ajuizadas: i32,
    /// Situação mais comum das inscrições.
    pub situacao: Option<String>,
    /// Data da inscrição mais antiga.
    pub primeira_inscricao: Option<NaiveDate>,
}

/// Estabelecimento com SIF.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct EstabelecimentoSif {
    /// Número do SIF.
    pub numero_sif: i32,
    /// CNPJ.
    pub cnpj: Option<String>,
    /// Razão social.
    pub razao_social: Option<String>,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// Município.
    pub municipio: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// Área (LEITE, CARNE, PESCADO…).
    pub area: Option<String>,
    /// Categoria e classe do estabelecimento.
    pub categoria: Option<String>,
    /// Situação (A = ativo).
    pub situacao: Option<String>,
}

/// Licença ambiental da Semad.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct LicencaSemad {
    /// Número da solicitação.
    pub solicitacao: String,
    /// CNPJ inteiro ou só os primeiros dígitos (a camada arredonda alguns).
    pub cnpj_prefixo: String,
    /// Nome do empreendedor.
    pub nome: Option<String>,
    /// Município.
    pub municipio: Option<String>,
    /// Código da atividade (DN Copam 217).
    pub codigo_atividade: Option<String>,
    /// Atividade.
    pub atividade: Option<String>,
    /// Classe (1 a 6).
    pub classe: Option<i32>,
    /// Modalidade (LAS, LAC1, LAT…).
    pub modalidade: Option<String>,
    /// Emissão.
    pub emissao: Option<NaiveDate>,
    /// Validade.
    pub validade: Option<NaiveDate>,
    /// Página da licença no SLA.
    pub link: Option<String>,
}

/// O registro de importação das bases.
pub struct Bases;

impl Bases {
    /// As bases já importadas.
    pub async fn listar(db: &Db) -> Resultado<Vec<Importada>> {
        Ok(sqlx::query_as(
            "SELECT fonte, referencia, registros, importado_em FROM base_publica ORDER BY fonte",
        )
        .fetch_all(db)
        .await?)
    }

    /// [F27-R05] A última importação que falhou, por base: fonte, erro e quando.
    pub async fn falhas(db: &Db) -> Resultado<Vec<(String, String, NaiveDateTime)>> {
        Ok(sqlx::query_as("SELECT fonte, erro, falhou_em FROM base_publica_falha ORDER BY fonte")
            .fetch_all(db)
            .await?)
    }

    /// [F27-R05] Anota a importação que falhou (troca a anterior da mesma base).
    pub async fn anotar_falha(db: &Db, fonte: &str, erro: &str) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO base_publica_falha (fonte, erro, falhou_em) VALUES ($1, $2, LOCALTIMESTAMP(3))              ON CONFLICT (fonte) DO UPDATE SET erro = EXCLUDED.erro, falhou_em = EXCLUDED.falhou_em",
        )
        .bind(fonte)
        .bind(erro)
        .execute(db)
        .await?;
        Ok(())
    }

    /// [F27-R05] A importação deu certo: a falha anterior da base sai.
    pub async fn apagar_falha(db: &Db, fonte: &str) -> Resultado<()> {
        sqlx::query("DELETE FROM base_publica_falha WHERE fonte = $1")
            .bind(fonte)
            .execute(db)
            .await?;
        Ok(())
    }

    /// A base foi importada?
    pub async fn importada(db: &Db, fonte: &str) -> Resultado<bool> {
        Ok(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM base_publica WHERE fonte=$1")
                .bind(fonte)
                .fetch_one(db)
                .await?
                > 0,
        )
    }

    /// Anota a importação (na mesma transação dos dados).
    pub async fn anotar(
        tx: &mut Transaction<'_, Postgres>,
        fonte: &str,
        referencia: &str,
        registros: i64,
    ) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO base_publica (fonte, referencia, registros, importado_em) \
             VALUES ($1,$2,$3,LOCALTIMESTAMP(3)) ON CONFLICT (fonte) DO UPDATE SET \
             referencia=EXCLUDED.referencia, registros=EXCLUDED.registros, importado_em=EXCLUDED.importado_em",
        )
        .bind(fonte)
        .bind(referencia)
        .bind(registros)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

/// O SQL da dívida ativa (PGFN).
pub struct Pgfn;

impl Pgfn {
    /// Troca toda a cópia pela nova (os sistemas importados agora), numa transação.
    pub async fn substituir(db: &Db, linhas: &[Divida], referencia: &str) -> Resultado<()> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM pgfn_divida")
            .execute(&mut *tx)
            .await?;
        for lote in linhas.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO pgfn_divida (cnpj, sistema, inscricoes, valor, ajuizadas, situacao, primeira_inscricao) ",
            );
            q.push_values(lote, |mut b, l| {
                b.push_bind(&l.cnpj)
                    .push_bind(&l.sistema)
                    .push_bind(l.inscricoes)
                    .push_bind(l.valor)
                    .push_bind(l.ajuizadas)
                    .push_bind(&l.situacao)
                    .push_bind(l.primeira_inscricao);
            });
            q.build().execute(&mut *tx).await?;
        }
        Bases::anotar(&mut tx, "pgfn", referencia, linhas.len() as i64).await?;
        tx.commit().await?;
        Ok(())
    }

    /// As dívidas do CNPJ.
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<Divida>> {
        Ok(sqlx::query_as(
            "SELECT cnpj, sistema, inscricoes, valor, ajuizadas, situacao, primeira_inscricao \
             FROM pgfn_divida WHERE cnpj=$1 ORDER BY valor DESC",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}

/// O SQL do SIF.
pub struct Sif;

impl Sif {
    /// Troca toda a cópia pela nova, numa transação.
    pub async fn substituir(
        db: &Db,
        linhas: &[EstabelecimentoSif],
        referencia: &str,
    ) -> Resultado<()> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM sif_estabelecimento")
            .execute(&mut *tx)
            .await?;
        for lote in linhas.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO sif_estabelecimento (numero_sif, cnpj, razao_social, nome_fantasia, municipio, uf, \
                 area, categoria, situacao) ",
            );
            q.push_values(lote, |mut b, l| {
                b.push_bind(l.numero_sif)
                    .push_bind(&l.cnpj)
                    .push_bind(&l.razao_social)
                    .push_bind(&l.nome_fantasia)
                    .push_bind(&l.municipio)
                    .push_bind(&l.uf)
                    .push_bind(&l.area)
                    .push_bind(&l.categoria)
                    .push_bind(&l.situacao);
            });
            q.build().execute(&mut *tx).await?;
        }
        Bases::anotar(&mut tx, "sif", referencia, linhas.len() as i64).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Os estabelecimentos com SIF do CNPJ ou de outra unidade da mesma empresa (raiz).
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<EstabelecimentoSif>> {
        Ok(sqlx::query_as(
            "SELECT numero_sif, cnpj, razao_social, nome_fantasia, municipio, uf, area, categoria, situacao \
             FROM sif_estabelecimento WHERE left(cnpj, 8)=left($1, 8) \
             ORDER BY (cnpj=$1) DESC, situacao, numero_sif",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}

/// O SQL das licenças da Semad.
pub struct Semad;

impl Semad {
    /// Troca toda a cópia pela nova, numa transação (licença repetida entra uma vez). Devolve
    /// quantas ficaram.
    pub async fn substituir(db: &Db, linhas: &[LicencaSemad], referencia: &str) -> Resultado<u64> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM semad_licenca")
            .execute(&mut *tx)
            .await?;
        let mut gravadas = 0u64;
        for lote in linhas.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO semad_licenca (solicitacao, cnpj_prefixo, nome, municipio, codigo_atividade, atividade, \
                 classe, modalidade, emissao, validade, link) ",
            );
            q.push_values(lote, |mut b, l| {
                b.push_bind(&l.solicitacao)
                    .push_bind(&l.cnpj_prefixo)
                    .push_bind(&l.nome)
                    .push_bind(&l.municipio)
                    .push_bind(&l.codigo_atividade)
                    .push_bind(&l.atividade)
                    .push_bind(l.classe)
                    .push_bind(&l.modalidade)
                    .push_bind(l.emissao)
                    .push_bind(l.validade)
                    .push_bind(&l.link);
            });
            q.push(" ON CONFLICT DO NOTHING");
            gravadas += q.build().execute(&mut *tx).await?.rows_affected();
        }
        Bases::anotar(&mut tx, "semad", referencia, gravadas as i64).await?;
        tx.commit().await?;
        Ok(gravadas)
    }

    /// As licenças cujo CNPJ (inteiro ou prefixo guardado) bate com o CNPJ dado. Quem chama
    /// confere o município quando o guardado é só prefixo.
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<LicencaSemad>> {
        Ok(sqlx::query_as(
            "SELECT solicitacao, cnpj_prefixo, nome, municipio, codigo_atividade, atividade, classe, modalidade, \
             emissao, validade, link FROM semad_licenca \
             WHERE cnpj_prefixo=left($1, length(cnpj_prefixo)) ORDER BY validade DESC NULLS LAST",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}
