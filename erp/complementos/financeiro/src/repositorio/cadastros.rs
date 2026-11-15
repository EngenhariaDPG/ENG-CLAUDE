//! O SQL das contas, das categorias e das despesas fixas.

use crate::modelo::{DadosCategoria, DadosConta, DadosRecorrencia};
use chrono::NaiveDate;
use eng_plataforma::banco::{Db, Tx};
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Uma conta, com o saldo de hoje (o de partida mais as baixas que valem desde o dia dele).
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct Conta {
    /// Id.
    pub id: i64,
    /// Nome.
    pub nome: String,
    /// `banco` ou `caixa`.
    pub tipo: String,
    /// Banco.
    pub banco: Option<String>,
    /// Agência.
    pub agencia: Option<String>,
    /// Número.
    pub numero: Option<String>,
    /// O saldo de partida.
    #[ts(type = "string")]
    pub saldo_inicial: Decimal,
    /// O dia do saldo de partida.
    pub saldo_em: NaiveDate,
    /// A que vem escolhida na baixa.
    pub padrao: bool,
    /// O saldo agora.
    #[ts(type = "string")]
    pub saldo: Decimal,
}

/// Uma categoria do plano de contas.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct Categoria {
    /// Id.
    pub id: i64,
    /// Nome.
    pub nome: String,
    /// `receita` ou `despesa`.
    pub tipo: String,
    /// A linha do DRE.
    pub grupo: String,
    /// Entra na folha do fator R.
    pub folha: bool,
}

/// Uma despesa fixa.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct Recorrencia {
    /// Id.
    pub id: i64,
    /// O que é.
    pub descricao: String,
    /// A quem se paga.
    pub pessoa: Option<String>,
    /// A categoria.
    pub categoria_id: Option<i64>,
    /// O valor do mês.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// O dia do vencimento.
    pub dia_vencimento: i16,
    /// O primeiro mês.
    pub inicio: NaiveDate,
    /// O último.
    pub fim: Option<NaiveDate>,
}

/// O SQL das contas, categorias e despesas fixas.
pub struct Cadastros;

impl Cadastros {
    /// As contas ativas, com o saldo de agora.
    pub async fn contas(db: &Db) -> Resultado<Vec<Conta>> {
        Ok(sqlx::query_as(
            "SELECT c.id, c.nome, c.tipo, c.banco, c.agencia, c.numero, c.saldo_inicial, c.saldo_em, c.padrao, \
             (c.saldo_inicial + coalesce((SELECT sum(CASE WHEN t.tipo = 'receber' THEN 1 ELSE -1 END \
                 * (b.valor + b.juros + b.multa)) FROM baixa b JOIN titulo t ON t.id = b.titulo_id \
                 WHERE b.conta_id = c.id AND b.estornada_em IS NULL AND b.data >= c.saldo_em), 0))::numeric(14,2) AS saldo \
             FROM conta c WHERE c.arquivado_em IS NULL ORDER BY c.padrao DESC, c.nome",
        )
        .fetch_all(db)
        .await?)
    }

    /// Cria (sem `id`) ou grava a conta; a padrão nova tira a marca da antiga. Devolve o id.
    pub async fn salvar_conta(tx: &mut Tx<'_>, id: Option<i64>, d: &DadosConta) -> Resultado<i64> {
        if d.padrao {
            sqlx::query("UPDATE conta SET padrao=FALSE WHERE padrao AND id IS DISTINCT FROM $1")
                .bind(id)
                .execute(&mut **tx)
                .await?;
        }
        let sql = match id {
            Some(_) => "UPDATE conta SET nome=$2, tipo=$3, banco=$4, agencia=$5, numero=$6, saldo_inicial=$7, \
                        saldo_em=$8, padrao=$9 WHERE id=$1 AND arquivado_em IS NULL RETURNING id",
            None => "INSERT INTO conta (nome, tipo, banco, agencia, numero, saldo_inicial, saldo_em, padrao) \
                     SELECT $2,$3,$4,$5,$6,$7,$8,$9 WHERE $1::bigint IS NULL RETURNING id",
        };
        sqlx::query_scalar(sql)
            .bind(id)
            .bind(&d.nome)
            .bind(&d.tipo)
            .bind(&d.banco)
            .bind(&d.agencia)
            .bind(&d.numero)
            .bind(d.saldo_inicial)
            .bind(d.saldo_em)
            .bind(d.padrao)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Conta".into()))
    }

    /// A conta padrão (ou a primeira ativa).
    pub async fn conta_padrao(tx: &mut Tx<'_>) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM conta WHERE arquivado_em IS NULL ORDER BY padrao DESC, id LIMIT 1",
        )
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// A conta existe e está ativa.
    pub async fn conta_ativa(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM conta WHERE id=$1 AND arquivado_em IS NULL)",
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Arquiva um cadastro (`conta`, `categoria` ou `recorrencia`): nada é apagado.
    pub async fn arquivar(tx: &mut Tx<'_>, tabela: &'static str, id: i64) -> Resultado<()> {
        let r = sqlx::query(&format!(
            "UPDATE {tabela} SET arquivado_em=LOCALTIMESTAMP(3) WHERE id=$1 AND arquivado_em IS NULL"
        ))
        .bind(id)
        .execute(&mut **tx)
        .await?;
        if r.rows_affected() == 0 {
            return Err(Erro::NaoEncontrado("Cadastro".into()));
        }
        Ok(())
    }

    /// As categorias ativas, receitas primeiro.
    pub async fn categorias(db: &Db) -> Resultado<Vec<Categoria>> {
        Ok(sqlx::query_as(
            "SELECT id, nome, tipo, grupo, folha FROM categoria WHERE arquivado_em IS NULL ORDER BY tipo DESC, grupo, nome",
        )
        .fetch_all(db)
        .await?)
    }

    /// Cria (sem `id`) ou grava a categoria. Devolve o id.
    pub async fn salvar_categoria(
        tx: &mut Tx<'_>,
        id: Option<i64>,
        d: &DadosCategoria,
    ) -> Resultado<i64> {
        let sql = match id {
            Some(_) => "UPDATE categoria SET nome=$2, tipo=$3, grupo=$4, folha=$5 WHERE id=$1 AND arquivado_em IS NULL RETURNING id",
            None => "INSERT INTO categoria (nome, tipo, grupo, folha) SELECT $2,$3,$4,$5 WHERE $1::bigint IS NULL RETURNING id",
        };
        sqlx::query_scalar(sql)
            .bind(id)
            .bind(&d.nome)
            .bind(&d.tipo)
            .bind(&d.grupo)
            .bind(d.folha)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Categoria".into()))
    }

    /// A categoria de receita de serviços (a dos títulos que vêm do ERP).
    pub async fn categoria_servicos(tx: &mut Tx<'_>) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM categoria WHERE grupo='receita_servicos' AND arquivado_em IS NULL ORDER BY id LIMIT 1",
        )
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// As despesas fixas ativas.
    pub async fn recorrencias(db: &Db) -> Resultado<Vec<Recorrencia>> {
        Ok(sqlx::query_as(
            "SELECT id, descricao, pessoa, categoria_id, valor, dia_vencimento, inicio, fim FROM recorrencia \
             WHERE arquivado_em IS NULL ORDER BY descricao",
        )
        .fetch_all(db)
        .await?)
    }

    /// Cria (sem `id`) ou grava a despesa fixa. Devolve o id.
    pub async fn salvar_recorrencia(
        tx: &mut Tx<'_>,
        id: Option<i64>,
        d: &DadosRecorrencia,
    ) -> Resultado<i64> {
        let sql = match id {
            Some(_) => "UPDATE recorrencia SET descricao=$2, pessoa=$3, categoria_id=$4, valor=$5, dia_vencimento=$6, \
                        inicio=$7, fim=$8 WHERE id=$1 AND arquivado_em IS NULL RETURNING id",
            None => "INSERT INTO recorrencia (descricao, pessoa, categoria_id, valor, dia_vencimento, inicio, fim) \
                     SELECT $2,$3,$4,$5,$6,$7,$8 WHERE $1::bigint IS NULL RETURNING id",
        };
        sqlx::query_scalar(sql)
            .bind(id)
            .bind(&d.descricao)
            .bind(&d.pessoa)
            .bind(d.categoria_id)
            .bind(d.valor)
            .bind(d.dia_vencimento)
            .bind(d.inicio)
            .bind(d.fim)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Despesa fixa".into()))
    }
}
