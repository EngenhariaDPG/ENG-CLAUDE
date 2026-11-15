//! Repositório do custo da hora: todo o SQL de `cadastro.custo_hora`.

use super::modelo::{DadosCustoHora, TipoCustoHora};
use super::CustoHora;
use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use rust_decimal::Decimal;

#[derive(sqlx::FromRow)]
struct Linha {
    id: i64,
    nome: String,
    tipo: String,
    custo_mensal: Option<Decimal>,
    horas_mes: Option<Decimal>,
    valor_hora: Decimal,
    padrao: bool,
    observacao: Option<String>,
    arquivado_em: Option<NaiveDateTime>,
}

impl Linha {
    fn custo(self) -> Resultado<CustoHora> {
        Ok(CustoHora {
            id: self.id,
            valor_hora: self.valor_hora,
            arquivado_em: self.arquivado_em,
            dados: DadosCustoHora {
                nome: self.nome,
                tipo: TipoCustoHora::de_texto(&self.tipo)?,
                custo_mensal: self.custo_mensal,
                horas_mes: self.horas_mes,
                valor_hora: Some(self.valor_hora),
                padrao: self.padrao,
                observacao: self.observacao,
            },
        })
    }
}

const SELECT: &str =
    "SELECT id, nome, tipo, custo_mensal, horas_mes, valor_hora, padrao, observacao, \
    arquivado_em FROM custo_hora";

/// Todo o SQL do custo da hora.
pub struct CustosHora;

impl CustosHora {
    /// Todos (os ativos primeiro, o padrão no topo; com `arquivados`, também os arquivados).
    pub async fn listar(db: &Db, arquivados: bool) -> Resultado<Vec<CustoHora>> {
        let l: Vec<Linha> = sqlx::query_as(&format!(
            "{SELECT} WHERE $1 OR arquivado_em IS NULL \
             ORDER BY arquivado_em IS NOT NULL, padrao DESC, eng_norm(nome)"
        ))
        .bind(arquivados)
        .fetch_all(db)
        .await?;
        l.into_iter().map(Linha::custo).collect()
    }

    /// O custo `id` travado até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<CustoHora> {
        let l: Linha = sqlx::query_as(&format!("{SELECT} WHERE id=$1 FOR UPDATE"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Custo da hora".into()))?;
        l.custo()
    }

    /// Tira a marca de padrão de todos os outros (antes de marcar um novo padrão).
    pub async fn tirar_padrao(tx: &mut Tx<'_>, menos: Option<i64>) -> Resultado<()> {
        sqlx::query("UPDATE custo_hora SET padrao=FALSE WHERE padrao AND id IS DISTINCT FROM $1")
            .bind(menos)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava os dados conferidos (cria quando `id` é vazio). Devolve o id.
    pub async fn gravar(tx: &mut Tx<'_>, id: Option<i64>, d: &DadosCustoHora) -> Resultado<i64> {
        let sql = match id {
            None => "INSERT INTO custo_hora (nome, tipo, custo_mensal, horas_mes, valor_hora, padrao, observacao) \
                     VALUES ($2,$3,$4,$5,$6,$7,$8) RETURNING id",
            Some(_) => "UPDATE custo_hora SET nome=$2, tipo=$3, custo_mensal=$4, horas_mes=$5, valor_hora=$6, \
                        padrao=$7, observacao=$8 WHERE id=$1 RETURNING id",
        };
        Ok(sqlx::query_scalar(sql)
            .bind(id.unwrap_or(0))
            .bind(&d.nome)
            .bind(d.tipo.as_str())
            .bind(d.custo_mensal)
            .bind(d.horas_mes)
            .bind(d.valor_hora.unwrap_or_default())
            .bind(d.padrao)
            .bind(&d.observacao)
            .fetch_one(&mut **tx)
            .await?)
    }

    /// Arquiva (`true`, e deixa de ser o padrão) ou volta a ativar (`false`).
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        let r = sqlx::query(
            "UPDATE custo_hora SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END, \
                    padrao = padrao AND NOT $2 \
              WHERE id=$1 AND (arquivado_em IS NULL) = $2",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        if r.rows_affected() == 0 {
            return Err(Erro::Regra("Esse custo da hora já está assim".into()));
        }
        Ok(())
    }
}
