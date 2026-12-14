//! O SQL das bases públicas da fase 24 (migração 0031): as atividades do CTF do IBAMA (F24-R02), as escolas privadas
//! do Censo Escolar (F24-R03) e, para o painel dos setores da cidade (F24-R06), os empregos da RAIS e do Novo Caged e
//! os acidentes das CAT. São cópias de dado aberto refeitas a cada importação (apaga e grava de novo numa transação,
//! sem auditoria, como a Receita). O CTF e as escolas são achados pela raiz do CNPJ (os 8 primeiros algarismos).

use super::repositorio::Bases;
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use serde::Serialize;
use sqlx::{FromRow, QueryBuilder};
use ts_rs::TS;

/// Linhas por `INSERT`.
const LOTE: usize = 1000;

/// Uma atividade de uma empresa no Cadastro Técnico Federal do IBAMA.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct AtividadeCtf {
    /// O CNPJ.
    pub cnpj: String,
    /// A razão social.
    pub nome: Option<String>,
    /// A categoria (indústria química, transporte de produtos perigosos…).
    pub categoria: Option<String>,
    /// A atividade, como o IBAMA escreve.
    pub atividade: Option<String>,
    /// A situação da inscrição ou da atividade.
    pub situacao: Option<String>,
    /// O município.
    pub municipio: Option<String>,
    /// A UF.
    pub uf: Option<String>,
    /// O início da atividade.
    pub inicio: Option<NaiveDate>,
}

/// Uma escola privada em atividade no Censo Escolar.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Escola {
    /// O código da escola no INEP.
    pub codigo: String,
    /// O CNPJ da escola.
    pub cnpj: Option<String>,
    /// O CNPJ da mantenedora (a rede, a fundação).
    pub cnpj_mantenedora: Option<String>,
    /// O nome da escola.
    pub nome: Option<String>,
    /// O município.
    pub municipio: Option<String>,
    /// A UF.
    pub uf: Option<String>,
    /// O ano do censo.
    pub ano: i32,
    /// As matrículas da educação básica.
    pub matriculas: Option<i32>,
    /// As salas de aula com ar-condicionado.
    pub salas_climatizadas: Option<i32>,
    /// O que a escola tem e pede engenharia (piscina, elevador, gerador…), separado por vírgula.
    pub infraestrutura: Option<String>,
}

/// Os empregos de uma classe do CNAE num município.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct SetorEmprego {
    /// O código do IBGE do município, com 6 algarismos.
    pub municipio: i32,
    /// A classe do CNAE, com 4 algarismos.
    pub cnae: String,
    /// Os estabelecimentos com empregado (RAIS).
    pub estabelecimentos: i32,
    /// Os vínculos ativos no fim do ano (RAIS).
    pub vinculos: i32,
    /// Admissões menos desligamentos nos últimos 12 meses (Novo Caged).
    pub saldo_12_meses: i32,
}

/// Um acidente de trabalho comunicado ao INSS (só o que diz da empresa e do setor).
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct Acidente {
    /// O CNPJ do empregador (vazio quando a CAT veio pelo CEI).
    pub cnpj: Option<String>,
    /// A data do acidente.
    pub data: Option<NaiveDate>,
    /// O município do empregador (código do IBGE de 6 algarismos).
    pub municipio: i32,
    /// A classe do CNAE do empregador, com 4 algarismos.
    pub cnae: String,
    /// Típico, trajeto ou doença.
    pub tipo: Option<String>,
    /// O acidente matou.
    pub obito: bool,
}

/// Uma linha do painel dos setores da cidade (F24-R06).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct SetorDaCidade {
    /// A classe do CNAE, com 4 algarismos.
    pub cnae: String,
    /// O nome da classe.
    pub descricao: Option<String>,
    /// Os estabelecimentos com empregado (RAIS).
    pub estabelecimentos: i32,
    /// Os vínculos ativos (RAIS).
    pub vinculos: i32,
    /// O saldo de empregos dos últimos 12 meses (Novo Caged).
    pub saldo_12_meses: i32,
    /// Os acidentes comunicados (CAT).
    pub acidentes: i32,
    /// Os acidentes com morte.
    pub obitos: i32,
}

/// Uma cidade que tem dados no painel.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct CidadeDoPainel {
    /// O código do IBGE com 6 algarismos.
    pub codigo: i32,
    /// O nome.
    pub nome: String,
    /// A UF.
    pub uf: String,
}

/// O SQL do CTF do IBAMA.
pub struct AtividadesCtf;

impl AtividadesCtf {
    /// Troca toda a cópia pela nova.
    pub async fn substituir(db: &Db, l: &[AtividadeCtf], referencia: &str) -> Resultado<u64> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM ibama_ctf")
            .execute(&mut *tx)
            .await?;
        for lote in l.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO ibama_ctf (cnpj, nome, categoria, atividade, situacao, municipio, uf, inicio) ",
            );
            q.push_values(lote, |mut b, a| {
                b.push_bind(&a.cnpj)
                    .push_bind(&a.nome)
                    .push_bind(&a.categoria)
                    .push_bind(&a.atividade)
                    .push_bind(&a.situacao)
                    .push_bind(&a.municipio)
                    .push_bind(&a.uf)
                    .push_bind(a.inicio);
            });
            q.build().execute(&mut *tx).await?;
        }
        Bases::anotar(&mut tx, "ibama_ctf", referencia, l.len() as i64).await?;
        tx.commit().await?;
        Ok(l.len() as u64)
    }

    /// As atividades da empresa (o mesmo CNPJ primeiro, depois as outras unidades).
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<AtividadeCtf>> {
        Ok(sqlx::query_as(
            "SELECT cnpj, nome, categoria, atividade, situacao, municipio, uf, inicio FROM ibama_ctf \
             WHERE left(cnpj, 8) = left($1, 8) ORDER BY (cnpj = $1) DESC, cnpj, categoria, atividade",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}

/// O SQL das escolas do Censo Escolar.
pub struct Escolas;

impl Escolas {
    /// Troca toda a cópia pela nova (o código repetido entra uma vez).
    pub async fn substituir(db: &Db, l: &[Escola], referencia: &str) -> Resultado<u64> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM inep_escola")
            .execute(&mut *tx)
            .await?;
        let mut n = 0;
        for lote in l.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO inep_escola (codigo, cnpj, cnpj_mantenedora, nome, municipio, uf, ano, matriculas, \
                 salas_climatizadas, infraestrutura) ",
            );
            q.push_values(lote, |mut b, e| {
                b.push_bind(&e.codigo)
                    .push_bind(&e.cnpj)
                    .push_bind(&e.cnpj_mantenedora)
                    .push_bind(&e.nome)
                    .push_bind(&e.municipio)
                    .push_bind(&e.uf)
                    .push_bind(e.ano)
                    .push_bind(e.matriculas)
                    .push_bind(e.salas_climatizadas)
                    .push_bind(&e.infraestrutura);
            });
            q.push(" ON CONFLICT DO NOTHING");
            n += q.build().execute(&mut *tx).await?.rows_affected();
        }
        Bases::anotar(&mut tx, "inep_escolas", referencia, n as i64).await?;
        tx.commit().await?;
        Ok(n)
    }

    /// As escolas do CNPJ ou mantidas por ele (pela raiz), a do próprio CNPJ primeiro.
    pub async fn por_cnpj(db: &Db, cnpj: &str) -> Resultado<Vec<Escola>> {
        Ok(sqlx::query_as(
            "SELECT codigo, cnpj, cnpj_mantenedora, nome, municipio, uf, ano, matriculas, salas_climatizadas, \
             infraestrutura FROM inep_escola \
             WHERE left(cnpj, 8) = left($1, 8) OR left(cnpj_mantenedora, 8) = left($1, 8) \
             ORDER BY (cnpj = $1) DESC, matriculas DESC NULLS LAST, codigo",
        )
        .bind(cnpj)
        .fetch_all(db)
        .await?)
    }
}

/// O SQL dos setores da cidade: empregos (RAIS e Caged) e acidentes (CAT).
pub struct Setores;

impl Setores {
    /// Troca os empregos de todas as cidades (RAIS e Caged vêm juntos, numa importação só).
    pub async fn substituir_empregos(
        db: &Db,
        l: &[SetorEmprego],
        referencia: &str,
    ) -> Resultado<u64> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM setor_emprego")
            .execute(&mut *tx)
            .await?;
        for lote in l.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO setor_emprego (municipio, cnae, estabelecimentos, vinculos, saldo_12_meses) ",
            );
            q.push_values(lote, |mut b, s| {
                b.push_bind(s.municipio)
                    .push_bind(&s.cnae)
                    .push_bind(s.estabelecimentos)
                    .push_bind(s.vinculos)
                    .push_bind(s.saldo_12_meses);
            });
            q.build().execute(&mut *tx).await?;
        }
        Bases::anotar(&mut tx, "emprego", referencia, l.len() as i64).await?;
        tx.commit().await?;
        Ok(l.len() as u64)
    }

    /// Troca os acidentes de todas as cidades.
    pub async fn substituir_acidentes(db: &Db, l: &[Acidente], referencia: &str) -> Resultado<u64> {
        let mut tx = db.begin().await?;
        sqlx::query("DELETE FROM cat_acidente")
            .execute(&mut *tx)
            .await?;
        for lote in l.chunks(LOTE) {
            let mut q = QueryBuilder::new(
                "INSERT INTO cat_acidente (cnpj, data, municipio, cnae, tipo, obito) ",
            );
            q.push_values(lote, |mut b, a| {
                b.push_bind(&a.cnpj)
                    .push_bind(a.data)
                    .push_bind(a.municipio)
                    .push_bind(&a.cnae)
                    .push_bind(&a.tipo)
                    .push_bind(a.obito);
            });
            q.build().execute(&mut *tx).await?;
        }
        Bases::anotar(&mut tx, "cat", referencia, l.len() as i64).await?;
        tx.commit().await?;
        Ok(l.len() as u64)
    }

    /// As cidades que têm empregos ou acidentes guardados, por UF e nome.
    pub async fn cidades(db: &Db) -> Resultado<Vec<CidadeDoPainel>> {
        Ok(sqlx::query_as(
            "SELECT (m.codigo_ibge / 10)::int AS codigo, m.nome, m.uf FROM municipio m \
             WHERE (m.codigo_ibge / 10) IN (SELECT municipio FROM setor_emprego UNION SELECT municipio FROM cat_acidente) \
             ORDER BY m.uf, m.nome",
        )
        .fetch_all(db)
        .await?)
    }

    /// Os setores da cidade: empregos e acidentes por classe do CNAE, com o nome da classe.
    pub async fn da_cidade(db: &Db, municipio: i32) -> Resultado<Vec<SetorDaCidade>> {
        Ok(sqlx::query_as(
            "WITH e AS (SELECT cnae, estabelecimentos, vinculos, saldo_12_meses FROM setor_emprego WHERE municipio = $1), \
             a AS (SELECT cnae, COUNT(*)::int AS acidentes, (COUNT(*) FILTER (WHERE obito))::int AS obitos \
                   FROM cat_acidente WHERE municipio = $1 GROUP BY cnae), \
             d AS (SELECT left(classe, 4) AS cnae, MIN(classe_descricao) AS descricao FROM cnae GROUP BY left(classe, 4)) \
             SELECT COALESCE(e.cnae, a.cnae) AS cnae, d.descricao, \
                    COALESCE(e.estabelecimentos, 0) AS estabelecimentos, COALESCE(e.vinculos, 0) AS vinculos, \
                    COALESCE(e.saldo_12_meses, 0) AS saldo_12_meses, COALESCE(a.acidentes, 0) AS acidentes, \
                    COALESCE(a.obitos, 0) AS obitos \
             FROM e FULL JOIN a ON a.cnae = e.cnae LEFT JOIN d ON d.cnae = COALESCE(e.cnae, a.cnae) \
             ORDER BY 4 DESC, 6 DESC, 1",
        )
        .bind(municipio)
        .fetch_all(db)
        .await?)
    }
}
