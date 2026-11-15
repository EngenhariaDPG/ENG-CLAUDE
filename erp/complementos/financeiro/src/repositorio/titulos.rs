//! O SQL dos títulos e das baixas.

use crate::modelo::{DadosTitulo, Motivo, NovaBaixa, StatusTitulo, TipoTitulo};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::banco::{Db, Tx};
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::types::Json;
use std::collections::BTreeMap;
use ts_rs::TS;

/// Um título como está no banco, com o quitado pelas baixas que valem.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct Titulo {
    /// Id.
    pub id: i64,
    /// REC-2026-0001 / PAG-2026-0001.
    pub codigo: String,
    /// `receber` ou `pagar`.
    pub tipo: String,
    /// `aberto`, `parcial`, `pago` ou `cancelado`.
    pub status: String,
    /// A chave do que gerou o título (vazia = lançado à mão).
    pub origem: Option<String>,
    /// O código no ERP.
    pub referencia: Option<String>,
    /// O cliente ou o fornecedor.
    pub pessoa: String,
    /// CNPJ ou CPF.
    pub pessoa_documento: Option<String>,
    /// O que é.
    pub descricao: String,
    /// A categoria.
    pub categoria_id: Option<i64>,
    /// Nome da categoria.
    pub categoria_nome: Option<String>,
    /// O mês a que se refere.
    pub competencia: NaiveDate,
    /// O vencimento.
    pub vencimento: NaiveDate,
    /// O valor.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// O que o cliente retém.
    #[ts(type = "string")]
    pub retencoes: Decimal,
    /// O detalhe das retenções, quando calculadas aqui.
    #[ts(type = "Record<string, string> | null")]
    pub retencoes_detalhe: Option<Json<BTreeMap<String, Decimal>>>,
    /// O que já foi quitado (baixas + descontos).
    #[ts(type = "string")]
    pub quitado: Decimal,
    /// A última baixa.
    pub ultima_baixa: Option<NaiveDate>,
    /// A nota fiscal.
    pub documento_fiscal: Option<String>,
    /// Observações.
    pub observacoes: Option<String>,
    /// Por que foi cancelado.
    #[ts(type = "{ motivo: string, em: string | null } | null")]
    pub cancelamento: Option<Json<Motivo>>,
    /// O projeto do ERP (1.3).
    pub projeto_id: Option<i64>,
    /// O nome do projeto para mostrar.
    pub projeto: Option<String>,
}

impl Titulo {
    /// Os dados editáveis.
    pub fn dados(&self) -> Resultado<DadosTitulo> {
        Ok(DadosTitulo {
            tipo: TipoTitulo::de_texto(&self.tipo)?,
            pessoa: self.pessoa.clone(),
            pessoa_documento: self.pessoa_documento.clone(),
            descricao: self.descricao.clone(),
            categoria_id: self.categoria_id,
            competencia: Some(self.competencia),
            vencimento: Some(self.vencimento),
            valor: self.valor,
            retencoes: self.retencoes,
            retencoes_detalhe: self.retencoes_detalhe.as_ref().map(|j| j.0.clone()),
            documento_fiscal: self.documento_fiscal.clone(),
            observacoes: self.observacoes.clone(),
            projeto_id: self.projeto_id,
            projeto: self.projeto.clone(),
        })
    }
}

/// Uma baixa como está no banco.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow)]
pub struct Baixa {
    /// Id.
    pub id: i64,
    /// A conta.
    pub conta_id: i64,
    /// Nome da conta.
    pub conta_nome: String,
    /// O dia.
    pub data: NaiveDate,
    /// O que abateu.
    #[ts(type = "string")]
    pub valor: Decimal,
    /// Juros.
    #[ts(type = "string")]
    pub juros: Decimal,
    /// Multa.
    #[ts(type = "string")]
    pub multa: Decimal,
    /// Desconto.
    #[ts(type = "string")]
    pub desconto: Decimal,
    /// Como.
    pub forma: String,
    /// Observação.
    pub obs: Option<String>,
    /// Quando foi estornada (vazia = vale).
    pub estornada_em: Option<NaiveDateTime>,
    /// Por quê.
    pub estorno_motivo: Option<String>,
}

const SELECT: &str = "SELECT t.id, t.codigo, t.tipo, t.status, t.origem, t.referencia, t.pessoa, t.pessoa_documento, \
    t.descricao, t.categoria_id, c.nome AS categoria_nome, t.competencia, t.vencimento, t.valor, t.retencoes, t.retencoes_detalhe, \
    coalesce((SELECT sum(b.valor + b.desconto) FROM baixa b WHERE b.titulo_id = t.id AND b.estornada_em IS NULL), 0)::numeric(12,2) AS quitado, \
    (SELECT max(b.data) FROM baixa b WHERE b.titulo_id = t.id AND b.estornada_em IS NULL) AS ultima_baixa, \
    t.documento_fiscal, t.observacoes, t.cancelamento, t.projeto_id, t.projeto \
    FROM titulo t LEFT JOIN categoria c ON c.id = t.categoria_id";

/// Os filtros da lista de títulos.
#[derive(Debug, Clone, Default)]
pub struct Filtro<'a> {
    /// `receber` ou `pagar`.
    pub tipo: Option<&'a str>,
    /// Um status, `abertos` (aberto e parcial) ou `vencidos` (abertos com vencimento antes de `hoje`).
    pub status: Option<&'a str>,
    /// Parte do código, da pessoa, da descrição ou da referência.
    pub busca: Option<&'a str>,
    /// Vencimento a partir de.
    pub de: Option<NaiveDate>,
    /// Vencimento até.
    pub ate: Option<NaiveDate>,
    /// Hoje (para os vencidos).
    pub hoje: Option<NaiveDate>,
}

/// O SQL dos títulos.
pub struct Titulos;

impl Titulos {
    /// Os títulos pelo vencimento (até 1.000).
    pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<Titulo>> {
        let busca = f.busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE ($1::text IS NULL OR t.tipo = $1) \
               AND ($2::text IS NULL OR t.status = $2 \
                    OR ($2 IN ('abertos', 'vencidos') AND t.status IN ('aberto', 'parcial') \
                        AND ($2 = 'abertos' OR t.vencimento < $6))) \
               AND ($3::text IS NULL OR fin_norm(t.pessoa) LIKE '%' || fin_norm($3) || '%' \
                    OR fin_norm(t.descricao) LIKE '%' || fin_norm($3) || '%' \
                    OR upper(t.codigo) LIKE '%' || upper($3) || '%' OR upper(t.referencia) LIKE '%' || upper($3) || '%') \
               AND ($4::date IS NULL OR t.vencimento >= $4) AND ($5::date IS NULL OR t.vencimento <= $5) \
             ORDER BY t.vencimento, t.id LIMIT 1000"
        ))
        .bind(f.tipo)
        .bind(f.status)
        .bind(busca)
        .bind(f.de)
        .bind(f.ate)
        .bind(f.hoje)
        .fetch_all(db)
        .await?)
    }

    /// Os títulos de uma competência (todos os status), a receber primeiro, pelo código.
    pub async fn da_competencia(db: &Db, comp: NaiveDate) -> Resultado<Vec<Titulo>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE t.competencia=$1 ORDER BY t.tipo DESC, t.codigo"
        ))
        .bind(comp)
        .fetch_all(db)
        .await?)
    }

    /// O título `id` travado até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<Titulo> {
        sqlx::query_as(&format!("{SELECT} WHERE t.id=$1 FOR UPDATE OF t"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Título".into()))
    }

    /// O título de uma origem (travado), se existir.
    pub async fn da_origem(tx: &mut Tx<'_>, origem: &str) -> Resultado<Option<Titulo>> {
        Ok(
            sqlx::query_as(&format!("{SELECT} WHERE t.origem=$1 FOR UPDATE OF t"))
                .bind(origem)
                .fetch_optional(&mut **tx)
                .await?,
        )
    }

    /// Cria o título. Devolve o id.
    pub async fn criar(
        tx: &mut Tx<'_>,
        codigo: &str,
        origem: Option<(&str, Option<&str>)>,
        d: &DadosTitulo,
    ) -> Resultado<i64> {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO titulo (codigo, tipo, origem, referencia, pessoa, descricao, competencia, vencimento, valor) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id",
        )
        .bind(codigo)
        .bind(d.tipo.as_str())
        .bind(origem.map(|o| o.0))
        .bind(origem.and_then(|o| o.1))
        .bind(&d.pessoa)
        .bind(&d.descricao)
        .bind(d.competencia)
        .bind(d.vencimento)
        .bind(d.valor)
        .fetch_one(&mut **tx)
        .await?;
        Self::atualizar(tx, id, d).await?;
        Ok(id)
    }

    /// Grava os dados editáveis.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosTitulo) -> Resultado<()> {
        sqlx::query(
            "UPDATE titulo SET pessoa=$2, pessoa_documento=$3, descricao=$4, categoria_id=$5, competencia=$6, \
             vencimento=$7, valor=$8, retencoes=$9, documento_fiscal=$10, observacoes=$11, retencoes_detalhe=$12, \
             projeto_id=$13, projeto=$14 WHERE id=$1",
        )
        .bind(id)
        .bind(&d.pessoa)
        .bind(&d.pessoa_documento)
        .bind(&d.descricao)
        .bind(d.categoria_id)
        .bind(d.competencia)
        .bind(d.vencimento)
        .bind(d.valor)
        .bind(d.retencoes)
        .bind(&d.documento_fiscal)
        .bind(&d.observacoes)
        .bind(d.retencoes_detalhe.as_ref().map(Json))
        .bind(d.projeto_id)
        .bind(d.projeto.as_deref().map(|p| p.chars().take(240).collect::<String>()))
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Muda o status (as baixas decidem; quem chama calcula).
    pub async fn mudar_status(tx: &mut Tx<'_>, id: i64, status: StatusTitulo) -> Resultado<()> {
        sqlx::query("UPDATE titulo SET status=$2 WHERE id=$1")
            .bind(id)
            .bind(status.as_str())
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Cancela com o motivo.
    pub async fn cancelar(tx: &mut Tx<'_>, id: i64, m: &Motivo) -> Resultado<()> {
        sqlx::query("UPDATE titulo SET status='cancelado', cancelamento=$2 WHERE id=$1")
            .bind(id)
            .bind(Json(m))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// A situação das origens pedidas: (origem, status, quitado, última baixa).
    pub async fn situacao_origens(
        db: &Db,
        chaves: &[String],
    ) -> Resultado<Vec<(String, String, Decimal, Option<NaiveDate>)>> {
        Ok(sqlx::query_as(&format!(
            "SELECT x.origem, x.status, x.quitado, x.ultima_baixa FROM ({SELECT} WHERE t.origem = ANY($1)) x"
        ))
        .bind(chaves)
        .fetch_all(db)
        .await?)
    }

    /// Os títulos de um projeto (1.3): os lançados nele e os que vieram das origens dele (as parcelas
    /// dos contratos e as OS do projeto), sem os cancelados.
    pub async fn do_projeto(db: &Db, projeto_id: i64, chaves: &[String]) -> Resultado<Vec<Titulo>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE t.status <> 'cancelado' AND (t.projeto_id = $1 OR t.origem = ANY($2)) \
             ORDER BY t.vencimento, t.id"
        ))
        .bind(projeto_id)
        .bind(chaves)
        .fetch_all(db)
        .await?)
    }

    /// Os títulos em aberto para o fluxo e o painel: (tipo, vencimento, saldo).
    pub async fn em_aberto(db: &Db) -> Resultado<Vec<(String, NaiveDate, Decimal)>> {
        Ok(sqlx::query_as(&format!(
            "SELECT x.tipo, x.vencimento, (x.valor - x.retencoes - x.quitado)::numeric(12,2) \
             FROM ({SELECT} WHERE t.status IN ('aberto', 'parcial')) x"
        ))
        .fetch_all(db)
        .await?)
    }
}

/// O SQL das baixas.
pub struct Baixas;

impl Baixas {
    /// As baixas do título (as estornadas também), da mais velha para a mais nova.
    pub async fn listar(db: &Db, titulo_id: i64) -> Resultado<Vec<Baixa>> {
        Ok(sqlx::query_as(
            "SELECT b.id, b.conta_id, c.nome AS conta_nome, b.data, b.valor, b.juros, b.multa, b.desconto, b.forma, \
             b.obs, b.estornada_em, b.estorno_motivo FROM baixa b JOIN conta c ON c.id = b.conta_id \
             WHERE b.titulo_id=$1 ORDER BY b.data, b.id",
        )
        .bind(titulo_id)
        .fetch_all(db)
        .await?)
    }

    /// As que valem do título: (valor, desconto).
    pub async fn ativas(tx: &mut Tx<'_>, titulo_id: i64) -> Resultado<Vec<(Decimal, Decimal)>> {
        Ok(sqlx::query_as(
            "SELECT valor, desconto FROM baixa WHERE titulo_id=$1 AND estornada_em IS NULL",
        )
        .bind(titulo_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Grava a baixa (já conferida). Devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        titulo_id: i64,
        conta_id: i64,
        b: &NovaBaixa,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO baixa (titulo_id, conta_id, data, valor, juros, multa, desconto, forma, obs) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id",
        )
        .bind(titulo_id)
        .bind(conta_id)
        .bind(b.data)
        .bind(b.valor)
        .bind(b.juros)
        .bind(b.multa)
        .bind(b.desconto)
        .bind(b.forma.as_str())
        .bind(&b.obs)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// A baixa `id`: (título, já estornada).
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<(i64, bool)> {
        sqlx::query_as(
            "SELECT titulo_id, estornada_em IS NOT NULL FROM baixa WHERE id=$1 FOR UPDATE",
        )
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Baixa".into()))
    }

    /// Estorna (a baixa fica, marcada).
    pub async fn estornar(tx: &mut Tx<'_>, id: i64, motivo: &str) -> Resultado<()> {
        sqlx::query(
            "UPDATE baixa SET estornada_em=LOCALTIMESTAMP(3), estorno_motivo=$2 WHERE id=$1",
        )
        .bind(id)
        .bind(motivo)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// O que entrou e saiu de verdade (as baixas que valem, depois do dia do saldo de partida de
    /// cada conta): (tipo do título, dia, valor + juros + multa).
    pub async fn realizadas(db: &Db) -> Resultado<Vec<(String, NaiveDate, Decimal)>> {
        Ok(sqlx::query_as(
            "SELECT t.tipo, b.data, (b.valor + b.juros + b.multa)::numeric(12,2) FROM baixa b \
             JOIN titulo t ON t.id = b.titulo_id JOIN conta c ON c.id = b.conta_id \
             WHERE b.estornada_em IS NULL AND b.data >= c.saldo_em",
        )
        .fetch_all(db)
        .await?)
    }
}
