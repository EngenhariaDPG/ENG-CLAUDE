//! Repositório dos projetos: todo o SQL de `projeto.projeto`, `projeto.ligacao` e da vista
//! `projeto.membro`. Os orçamentos, contratos e OS do projeto só são lidos (código, título, situação,
//! datas), para a tela do projeto.

use crate::cronograma::Etapa;
use crate::modelo::DadosProjeto;
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::types::Json;
use ts_rs::TS;

/// O projeto como está no banco.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Linha {
    /// Id.
    pub id: i64,
    /// Código (PRJ-2026-0001).
    pub codigo: String,
    /// O cliente.
    pub parceiro_id: i64,
    /// O nome do cliente.
    pub parceiro_nome: String,
    /// Situação.
    pub status: String,
    titulo: String,
    descricao: Option<String>,
    responsavel: Option<String>,
    local: Option<String>,
    inicio: Option<NaiveDate>,
    entrega_prevista: Option<NaiveDate>,
    /// Entregue em.
    pub entregue_em: Option<NaiveDate>,
    valor_previsto: Option<Decimal>,
    calendario: String,
    /// As etapas.
    pub cronograma: Json<Vec<Etapa>>,
    /// Por que parou, terminou ou foi cancelado.
    pub situacao_motivo: Option<Json<serde_json::Value>>,
    observacoes: Option<String>,
    /// Arquivado em.
    pub arquivado_em: Option<NaiveDateTime>,
    /// Atualizado em.
    pub atualizado_em: NaiveDateTime,
}

impl Linha {
    /// A ficha.
    pub fn dados(&self) -> Resultado<DadosProjeto> {
        Ok(DadosProjeto {
            parceiro_id: self.parceiro_id,
            titulo: self.titulo.clone(),
            descricao: self.descricao.clone(),
            responsavel: self.responsavel.clone(),
            local: self.local.clone(),
            inicio: self.inicio,
            entrega_prevista: self.entrega_prevista,
            valor_previsto: self.valor_previsto,
            calendario: crate::cronograma::Calendario::de_texto(&self.calendario)?,
            observacoes: self.observacoes.clone(),
        })
    }
}

/// Um orçamento, contrato ou OS do projeto (para a tela).
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
pub struct ItemProjeto {
    /// `orcamento`, `contrato` ou `os`.
    pub tipo: String,
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// Situação no módulo dele (rascunho, ativo, concluida…).
    pub status: String,
    /// A data principal: do orçamento, começo do contrato, a prevista da OS.
    pub data: Option<NaiveDate>,
    /// O fim do contrato ou a conclusão da OS.
    pub fim: Option<NaiveDate>,
    /// Ligado à mão (dá para desligar); senão veio de outro item ligado.
    pub ligado: bool,
}

/// Os filtros da lista.
#[derive(Debug, Clone, Default)]
pub struct Filtro<'a> {
    /// Parte do título, do código, do cliente ou do local.
    pub busca: Option<&'a str>,
    /// Uma situação.
    pub status: Option<&'a str>,
    /// Um cliente.
    pub parceiro_id: Option<i64>,
    /// Só os arquivados.
    pub arquivados: bool,
}

const SELECT: &str = "SELECT p.id, p.codigo, p.parceiro_id, coalesce(c.nome_fantasia, c.nome) AS parceiro_nome, \
    p.status, p.titulo, p.descricao, p.responsavel, p.local, p.inicio, p.entrega_prevista, p.entregue_em, \
    p.valor_previsto, p.calendario, p.cronograma, p.situacao_motivo, p.observacoes, p.arquivado_em, p.atualizado_em \
    FROM projeto.projeto p JOIN cadastro.parceiro c ON c.id = p.parceiro_id";

/// Um projeto com o endereço do cliente (para o mapa, 1.4).
#[derive(Debug, sqlx::FromRow)]
pub struct ProjetoNoMapa {
    /// Id do projeto.
    pub id: i64,
    /// Código (PRJ-2026-0001).
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// Situação (`planejado`, `em_andamento`…), que vira a cor no mapa.
    pub status: String,
    /// O nome do cliente.
    pub cliente: String,
    /// Rua e número do cliente.
    pub endereco: Option<String>,
    /// Bairro do cliente.
    pub bairro: Option<String>,
    /// Cidade do cliente.
    pub cidade: Option<String>,
    /// UF do cliente.
    pub uf: Option<String>,
    /// CEP do cliente.
    pub cep: Option<String>,
}

/// Todo o SQL dos projetos.
pub struct Projetos;

impl Projetos {
    /// Os projetos não arquivados com o endereço do cliente: os abertos (planejado, em andamento,
    /// pausado) ou, com `todos`, também os concluídos e cancelados.
    pub async fn com_endereco(db: &Db, todos: bool) -> Resultado<Vec<ProjetoNoMapa>> {
        Ok(sqlx::query_as(
            "SELECT p.id, p.codigo, p.titulo, p.status, coalesce(nullif(c.nome_fantasia, ''), c.nome) AS cliente, \
             c.endereco, c.bairro, c.cidade, c.uf, c.cep \
             FROM projeto.projeto p JOIN cadastro.parceiro c ON c.id = p.parceiro_id \
             WHERE p.arquivado_em IS NULL AND ($1 OR p.status IN ('planejado', 'em_andamento', 'pausado')) \
             ORDER BY p.codigo",
        )
        .bind(todos)
        .fetch_all(db)
        .await?)
    }

    /// Os projetos (até 1000): os em andamento e os com entrega mais perto primeiro.
    pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<Linha>> {
        let busca = f.busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "{SELECT} WHERE (p.arquivado_em IS NOT NULL) = $1 AND ($2::text IS NULL OR p.status = $2) \
               AND ($3::bigint IS NULL OR p.parceiro_id = $3) \
               AND ($4::text IS NULL OR eng_norm(p.titulo) LIKE '%' || eng_norm($4) || '%' \
                    OR upper(p.codigo) LIKE '%' || upper($4) || '%' \
                    OR eng_norm(coalesce(c.nome_fantasia, '') || ' ' || c.nome) LIKE '%' || eng_norm($4) || '%' \
                    OR eng_norm(coalesce(p.local, '')) LIKE '%' || eng_norm($4) || '%') \
             ORDER BY array_position(ARRAY['em_andamento','pausado','planejado','concluido','cancelado'], p.status), \
               p.entrega_prevista NULLS LAST, p.id DESC LIMIT 1000"
        ))
        .bind(f.arquivados)
        .bind(f.status)
        .bind(f.parceiro_id)
        .bind(busca)
        .fetch_all(db)
        .await?)
    }

    /// O projeto `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<Linha> {
        sqlx::query_as(&format!("{SELECT} WHERE p.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Projeto".into()))
    }

    /// O projeto `id` travado até o fim da transação.
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<Linha> {
        sqlx::query_as(&format!("{SELECT} WHERE p.id=$1 FOR UPDATE OF p"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Projeto".into()))
    }

    /// O cliente existe.
    pub async fn cliente_existe(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        Ok(
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM cadastro.parceiro WHERE id=$1)")
                .bind(id)
                .fetch_one(&mut **tx)
                .await?,
        )
    }

    /// Grava o projeto novo; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, codigo: &str, d: &DadosProjeto) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO projeto.projeto (codigo, parceiro_id, titulo, descricao, responsavel, local, inicio, \
             entrega_prevista, valor_previsto, calendario, observacoes) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) RETURNING id",
        )
        .bind(codigo)
        .bind(d.parceiro_id)
        .bind(&d.titulo)
        .bind(&d.descricao)
        .bind(&d.responsavel)
        .bind(&d.local)
        .bind(d.inicio)
        .bind(d.entrega_prevista)
        .bind(d.valor_previsto)
        .bind(d.calendario.as_str())
        .bind(&d.observacoes)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Regrava a ficha.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosProjeto) -> Resultado<()> {
        sqlx::query(
            "UPDATE projeto.projeto SET parceiro_id=$2, titulo=$3, descricao=$4, responsavel=$5, local=$6, \
             inicio=$7, entrega_prevista=$8, valor_previsto=$9, calendario=$10, observacoes=$11, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(d.parceiro_id)
        .bind(&d.titulo)
        .bind(&d.descricao)
        .bind(&d.responsavel)
        .bind(&d.local)
        .bind(d.inicio)
        .bind(d.entrega_prevista)
        .bind(d.valor_previsto)
        .bind(d.calendario.as_str())
        .bind(&d.observacoes)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Muda a situação (com o motivo e, ao concluir, a data da entrega).
    pub async fn mudar_status(
        tx: &mut Tx<'_>,
        id: i64,
        status: &str,
        motivo: &serde_json::Value,
        entregue_em: Option<NaiveDate>,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE projeto.projeto SET status=$2, situacao_motivo=$3, entregue_em=$4, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(status)
        .bind(Json(motivo))
        .bind(entregue_em)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Regrava o cronograma.
    pub async fn gravar_cronograma(tx: &mut Tx<'_>, id: i64, etapas: &[Etapa]) -> Resultado<()> {
        sqlx::query(
            "UPDATE projeto.projeto SET cronograma=$2, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(Json(etapas))
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Arquiva (`true`) ou desarquiva; devolve se mudou.
    pub async fn marcar_arquivado(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE projeto.projeto SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1 AND (arquivado_em IS NULL) = $2",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }
}

/// As ligações e o que pertence a cada projeto.
pub struct Ligacoes;

impl Ligacoes {
    /// O projeto a que o orçamento, o contrato ou a OS pertence (ligado ou pelo que veio dele).
    pub async fn projeto_de(db: &Db, tipo: &str, id: i64) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT projeto_id FROM projeto.membro WHERE tipo=$1 AND id=$2 ORDER BY projeto_id LIMIT 1",
        )
        .bind(tipo)
        .bind(id)
        .fetch_optional(db)
        .await?)
    }

    /// O mesmo, dentro da transação (para conferir antes de ligar).
    pub async fn projeto_de_tx(tx: &mut Tx<'_>, tipo: &str, id: i64) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT projeto_id FROM projeto.membro WHERE tipo=$1 AND id=$2 ORDER BY projeto_id LIMIT 1",
        )
        .bind(tipo)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// O item existe (orçamento, contrato ou OS) e é do cliente: devolve o cliente dele.
    pub async fn cliente_do_item(tx: &mut Tx<'_>, tipo: &str, id: i64) -> Resultado<Option<i64>> {
        let tabela = match tipo {
            "orcamento" => "orcamento.orcamento",
            "contrato" => "contrato.contrato",
            "os" => "os.ordem",
            _ => {
                return Err(Erro::validacao(
                    "tipo",
                    "Ligue um orçamento, um contrato ou uma OS",
                ))
            }
        };
        Ok(
            sqlx::query_scalar(&format!("SELECT parceiro_id FROM {tabela} WHERE id=$1"))
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?,
        )
    }

    /// Liga o item ao projeto.
    pub async fn ligar(tx: &mut Tx<'_>, projeto_id: i64, tipo: &str, id: i64) -> Resultado<()> {
        sqlx::query("INSERT INTO projeto.ligacao (projeto_id, tipo, alvo_id) VALUES ($1,$2,$3)")
            .bind(projeto_id)
            .bind(tipo)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Desfaz a ligação feita à mão; devolve se havia.
    pub async fn desligar(
        tx: &mut Tx<'_>,
        projeto_id: i64,
        tipo: &str,
        id: i64,
    ) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE projeto.ligacao SET desfeito_em=LOCALTIMESTAMP(3) \
             WHERE projeto_id=$1 AND tipo=$2 AND alvo_id=$3 AND desfeito_em IS NULL",
        )
        .bind(projeto_id)
        .bind(tipo)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Os orçamentos (a revisão que vale), contratos e OS do projeto.
    pub async fn itens(db: &Db, projeto_id: i64) -> Resultado<Vec<ItemProjeto>> {
        Ok(sqlx::query_as(
            "WITH m AS (SELECT tipo, id FROM projeto.membro WHERE projeto_id=$1), \
             l AS (SELECT tipo, alvo_id FROM projeto.ligacao WHERE projeto_id=$1 AND desfeito_em IS NULL) \
             SELECT 'orcamento' AS tipo, o.id, o.codigo, o.titulo, o.status, o.data, NULL::date AS fim, \
               EXISTS (SELECT 1 FROM l JOIN orcamento.orcamento x ON l.tipo='orcamento' AND x.id=l.alvo_id \
                       WHERE x.codigo=o.codigo) AS ligado \
             FROM orcamento.orcamento o JOIN m ON m.tipo='orcamento' AND m.id=o.id WHERE o.substituido_por IS NULL \
             UNION ALL \
             SELECT 'contrato', c.id, c.codigo, c.titulo, c.status, c.inicio, c.fim, \
               EXISTS (SELECT 1 FROM l WHERE l.tipo='contrato' AND l.alvo_id=c.id) \
             FROM contrato.contrato c JOIN m ON m.tipo='contrato' AND m.id=c.id \
             UNION ALL \
             SELECT 'os', o.id, o.codigo, o.titulo, o.status, o.data_prevista, o.concluida_em::date, \
               EXISTS (SELECT 1 FROM l WHERE l.tipo='os' AND l.alvo_id=o.id) \
             FROM os.ordem o JOIN m ON m.tipo='os' AND m.id=o.id \
             ORDER BY 1, 6 NULLS LAST, 2",
        )
        .bind(projeto_id)
        .fetch_all(db)
        .await?)
    }

    /// Os ids de tudo o que pertence ao projeto, por tipo: (orçamentos, contratos, OS).
    pub async fn ids(db: &Db, projeto_id: i64) -> Resultado<(Vec<i64>, Vec<i64>, Vec<i64>)> {
        let l: Vec<(String, i64)> =
            sqlx::query_as("SELECT tipo, id FROM projeto.membro WHERE projeto_id=$1")
                .bind(projeto_id)
                .fetch_all(db)
                .await?;
        let de = |t: &str| {
            l.iter()
                .filter(|x| x.0 == t)
                .map(|x| x.1)
                .collect::<Vec<_>>()
        };
        Ok((de("orcamento"), de("contrato"), de("os")))
    }
}
