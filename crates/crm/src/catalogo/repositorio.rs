//! Repositório do catálogo: todo o SQL de `servico_catalogo`, `servico_pacote`,
//! `servico_relacionado`, `servico_motivo` e `exigencia_cnae` (a tabela de obrigações).

use super::exigencias::{DadosExigencia, Exigencia};
use super::modelo::{DadosPacote, Pacote, Servico};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{opcional, Db};
use rust_decimal::Decimal;
use sqlx::types::Json;

/// Todo o SQL dos serviços do catálogo.
pub struct Servicos;

impl Repositorio for Servicos {
    type Entidade = Servico;
    const TABELA: &'static str = "servico_catalogo";
    const NOME: &'static str = "Serviço";
    const APELIDO: &'static str = "s";
    const SELECT: &'static str =
        "SELECT s.id, s.nome, s.unidade, s.preco_base, s.exige_art, s.recorrente, s.checklist_padrao, \
        s.docs_obrigatorios, s.descricao_padrao, s.validade_meses, s.arquivado_em, s.temas, s.id_erp, s.codigo_erp, \
        s.substituido_por FROM servico_catalogo s";
}

/// Os dados do serviço já conferidos, para gravar.
pub struct ServicoConferido<'a> {
    /// Nome do serviço.
    pub nome: &'a str,
    /// Unidade de venda.
    pub unidade: &'a str,
    /// Preço base.
    pub preco: Decimal,
    /// Exige ART.
    pub exige_art: bool,
    /// É recorrente.
    pub recorrente: bool,
    /// Itens do checklist.
    pub checklist: &'a [String],
    /// Documentos obrigatórios.
    pub docs: &'a [String],
    /// Texto padrão na proposta.
    pub descricao: Option<String>,
    /// Validade em meses.
    pub validade_meses: Option<i32>,
}

impl Servicos {
    /// Os serviços por nome (os arquivados também, se pedido), sem pacotes e relacionados.
    pub async fn listar(db: &Db, incluir_arquivados: bool) -> Resultado<Vec<Servico>> {
        let filtro = if incluir_arquivados {
            ""
        } else {
            " WHERE s.arquivado_em IS NULL"
        };
        Ok(
            sqlx::query_as(&format!("{}{filtro} ORDER BY s.nome", Self::SELECT))
                .fetch_all(db)
                .await?,
        )
    }

    /// Os pacotes ativos de todos os serviços.
    pub async fn pacotes(db: &Db) -> Resultado<Vec<Pacote>> {
        Ok(sqlx::query_as(
            "SELECT id, servico_id, nome, escopo, prazo_dias, preco, ordem FROM servico_pacote \
             WHERE arquivado_em IS NULL ORDER BY servico_id, ordem, id",
        )
        .fetch_all(db)
        .await?)
    }

    /// As ligações serviço → relacionado.
    pub async fn relacionados(db: &Db) -> Resultado<Vec<(i64, i64)>> {
        Ok(
            sqlx::query_as("SELECT servico_id, relacionado_id FROM servico_relacionado")
                .fetch_all(db)
                .await?,
        )
    }

    /// As ligações serviço → motivo de compra (só motivos ativos).
    pub async fn motivos(db: &Db) -> Resultado<Vec<(i64, i64)>> {
        Ok(sqlx::query_as(
            "SELECT sm.servico_id, sm.motivo_id FROM servico_motivo sm JOIN motivo_compra m ON m.id=sm.motivo_id WHERE m.arquivado_em IS NULL",
        )
        .fetch_all(db)
        .await?)
    }

    /// Grava um serviço novo; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, s: &ServicoConferido<'_>) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO servico_catalogo (nome, unidade, preco_base, exige_art, recorrente, checklist_padrao, docs_obrigatorios, \
             descricao_padrao, validade_meses) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id",
        )
        .bind(s.nome)
        .bind(s.unidade)
        .bind(s.preco)
        .bind(s.exige_art)
        .bind(s.recorrente)
        .bind(Json(s.checklist))
        .bind(Json(s.docs))
        .bind(&s.descricao)
        .bind(s.validade_meses)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados do serviço.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, s: &ServicoConferido<'_>) -> Resultado<()> {
        sqlx::query(
            "UPDATE servico_catalogo SET nome=$1, unidade=$2, preco_base=$3, exige_art=$4, recorrente=$5, checklist_padrao=$6, \
             docs_obrigatorios=$7, descricao_padrao=$8, validade_meses=$9 WHERE id=$10",
        )
        .bind(s.nome)
        .bind(s.unidade)
        .bind(s.preco)
        .bind(s.exige_art)
        .bind(s.recorrente)
        .bind(Json(s.checklist))
        .bind(Json(s.docs))
        .bind(&s.descricao)
        .bind(s.validade_meses)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Os temas do Raio-X que o serviço atende passam a ser estes (já conferidos).
    pub async fn trocar_temas(tx: &mut Tx<'_>, id: i64, temas: &[String]) -> Resultado<()> {
        sqlx::query("UPDATE servico_catalogo SET temas=$1 WHERE id=$2")
            .bind(temas)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Os pacotes do serviço passam a ser estes (os antigos são arquivados; a ordem é a da lista).
    pub async fn trocar_pacotes(
        tx: &mut Tx<'_>,
        id: i64,
        pacotes: &[DadosPacote],
    ) -> Resultado<()> {
        sqlx::query("UPDATE servico_pacote SET arquivado_em=LOCALTIMESTAMP(3) WHERE servico_id=$1 AND arquivado_em IS NULL")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        for (i, p) in pacotes.iter().enumerate() {
            sqlx::query(
                "INSERT INTO servico_pacote (servico_id, nome, escopo, prazo_dias, preco, ordem) VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(id)
            .bind(p.nome.trim())
            .bind(opcional(&p.escopo))
            .bind(p.prazo_dias)
            .bind(p.preco)
            .bind(i as i32)
            .execute(&mut **tx)
            .await?;
        }
        Ok(())
    }

    /// Os relacionados do serviço passam a ser estes (sem ele mesmo).
    pub async fn trocar_relacionados(
        tx: &mut Tx<'_>,
        id: i64,
        relacionados: &[i64],
    ) -> Resultado<()> {
        sqlx::query("DELETE FROM servico_relacionado WHERE servico_id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        for r in relacionados.iter().filter(|r| **r != id) {
            sqlx::query(
                "INSERT INTO servico_relacionado (servico_id, relacionado_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            )
            .bind(id)
            .bind(r)
            .execute(&mut **tx)
            .await?;
        }
        Ok(())
    }

    /// Os serviços ligados ao motivo de compra passam a ser estes (lado do motivo).
    pub async fn trocar_servicos_do_motivo(
        tx: &mut Tx<'_>,
        motivo_id: i64,
        servicos: &[i64],
    ) -> Resultado<()> {
        sqlx::query("DELETE FROM servico_motivo WHERE motivo_id=$1")
            .bind(motivo_id)
            .execute(&mut **tx)
            .await?;
        for s in servicos {
            sqlx::query("INSERT INTO servico_motivo (servico_id, motivo_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
                .bind(s)
                .bind(motivo_id)
                .execute(&mut **tx)
                .await?;
        }
        Ok(())
    }

    /// Liga o motivo ao serviço (se ainda não está).
    pub async fn ligar_motivo(tx: &mut Tx<'_>, servico_id: i64, motivo_id: i64) -> Resultado<()> {
        sqlx::query("INSERT INTO servico_motivo (servico_id, motivo_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(servico_id)
            .bind(motivo_id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Os motivos de compra do serviço passam a ser estes.
    pub async fn trocar_motivos(tx: &mut Tx<'_>, id: i64, motivos: &[i64]) -> Resultado<()> {
        sqlx::query("DELETE FROM servico_motivo WHERE servico_id=$1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        for m in motivos {
            sqlx::query("INSERT INTO servico_motivo (servico_id, motivo_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
                .bind(id)
                .bind(m)
                .execute(&mut **tx)
                .await?;
        }
        Ok(())
    }
}

/// O SQL da tabela de obrigações.
pub struct Exigencias;

impl Repositorio for Exigencias {
    type Entidade = Exigencia;
    const TABELA: &'static str = "exigencia_cnae";
    const NOME: &'static str = "Regra";
    const APELIDO: &'static str = "x";
    const SELECT: &'static str =
        "SELECT x.id, x.cnae_prefixo, x.tema, x.exigencia, x.norma, x.arquivado_em, x.servico_codigo_erp FROM exigencia_cnae x";
}

impl Exigencias {
    /// Grava uma regra nova (dados já conferidos); devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, d: &DadosExigencia) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO exigencia_cnae (cnae_prefixo, tema, exigencia, norma, servico_codigo_erp) VALUES ($1,$2,$3,$4,$5) RETURNING id",
        )
        .bind(&d.cnae_prefixo)
        .bind(&d.tema)
        .bind(&d.exigencia)
        .bind(&d.norma)
        .bind(&d.servico_codigo_erp)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados da regra (dados já conferidos).
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosExigencia) -> Resultado<()> {
        sqlx::query(
            "UPDATE exigencia_cnae SET cnae_prefixo=$2, tema=$3, exigencia=$4, norma=$5, servico_codigo_erp=$6 WHERE id=$1",
        )
        .bind(id)
        .bind(&d.cnae_prefixo)
        .bind(&d.tema)
        .bind(&d.exigencia)
        .bind(&d.norma)
        .bind(&d.servico_codigo_erp)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// As regras (as arquivadas também, se pedido), pelo CNAE.
    pub async fn listar(db: &Db, incluir_arquivadas: bool) -> Resultado<Vec<Exigencia>> {
        let filtro = if incluir_arquivadas {
            ""
        } else {
            " WHERE x.arquivado_em IS NULL"
        };
        Ok(sqlx::query_as(&format!(
            "{}{filtro} ORDER BY x.cnae_prefixo, x.tema, x.id",
            Self::SELECT
        ))
        .fetch_all(db)
        .await?)
    }
}
