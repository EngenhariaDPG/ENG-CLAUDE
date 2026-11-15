//! Repositório das propostas: todo o SQL de `proposta`, `proposta_item` e `modelo_proposta`
//! (oportunidade, cliente e catálogo entram só como leitura de apoio).

use super::inicio::PassoInicio;
use super::modelo::{
    FiltroProposta, ItemConferido, ItemProposta, ModeloConferido, ModeloProposta, Proposta,
    PropostaConferida, RevisaoResumo, ServicoDoItem, StatusProposta, CONDICOES_PADRAO,
};
use super::opcoes::{OpcaoProposta, PacoteParaOpcao};
use crate::precificacao::Composicao;
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{limites, opcional, padrao_like, Db};
use rust_decimal::Decimal;
use sqlx::types::Json;
use sqlx::{Postgres, QueryBuilder};

/// Todo o SQL das propostas.
pub struct Propostas;

impl Repositorio for Propostas {
    type Entidade = Proposta;
    const TABELA: &'static str = "proposta";
    const NOME: &'static str = "Proposta";
    const APELIDO: &'static str = "p";
    const SELECT: &'static str = "SELECT p.id, p.codigo, p.revisao, p.oportunidade_id, o.codigo AS oportunidade_codigo, \
        o.titulo, o.empresa_id, COALESCE(e.nome_fantasia, e.razao_social) AS empresa_nome, p.status, p.validade, \
        p.condicoes_pagamento, p.prazo_execucao, p.observacoes, p.total, p.enviada_em, p.respondida_em, p.criado_em, \
        p.secoes, p.parcelas, p.mostrar_itens, p.desconto, p.composicao, p.motivo_revisao, p.nota_revisao, \
        p.demanda_canal, p.demanda_data, p.demanda_resumo, p.aceite_canal, p.aceite_em, p.aceite_por, p.aceite_referencia, \
        p.aceite_valor, p.aceite_obs, p.aceite_arquivo_id, p.opcoes, p.aceite_opcao, p.inicio \
        FROM proposta p JOIN oportunidade o ON o.id=p.oportunidade_id JOIN empresa e ON e.id=o.empresa_id";
}

/// O aceite já conferido, para gravar na proposta.
pub struct AceiteGravado {
    /// Como o cliente aceitou.
    pub canal: Option<String>,
    /// Data do aceite.
    pub em: NaiveDate,
    /// Quem aceitou.
    pub por: Option<String>,
    /// Referência do aceite.
    pub referencia: Option<String>,
    /// Valor aceito.
    pub valor: Decimal,
    /// Observação.
    pub obs: Option<String>,
    /// Arquivo do cofre (id).
    pub arquivo_id: Option<i64>,
    /// A opção que o cliente escolheu (proposta com opções).
    pub opcao: Option<i16>,
}

impl Propostas {
    /// Grava a Rev.0 (rascunho) da oportunidade; devolve o id.
    pub async fn inserir(
        tx: &mut Tx<'_>,
        codigo: &str,
        oportunidade_id: i64,
        validade: NaiveDate,
    ) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO proposta (codigo, revisao, oportunidade_id, status, validade, condicoes_pagamento) VALUES ($1,0,$2,$3,$4,$5) RETURNING id",
        )
        .bind(codigo)
        .bind(oportunidade_id)
        .bind(StatusProposta::Rascunho.as_str())
        .bind(validade)
        .bind(CONDICOES_PADRAO)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Copia a proposta como nova revisão (rascunho), com o motivo; devolve o id.
    pub async fn copiar_como_revisao(
        tx: &mut Tx<'_>,
        id: i64,
        codigo: &str,
        validade: NaiveDate,
        motivo: Option<String>,
        nota: Option<String>,
    ) -> Resultado<i64> {
        let max_rev: i32 = sqlx::query_scalar("SELECT MAX(revisao) FROM proposta WHERE codigo=$1")
            .bind(codigo)
            .fetch_one(&mut **tx)
            .await?;
        Ok(sqlx::query_scalar(
            "INSERT INTO proposta (codigo, revisao, oportunidade_id, status, validade, condicoes_pagamento, prazo_execucao, observacoes, total, \
             secoes, parcelas, mostrar_itens, desconto, composicao, motivo_revisao, nota_revisao, demanda_canal, demanda_data, demanda_resumo, opcoes) \
             SELECT codigo, $2, oportunidade_id, $3, $4, condicoes_pagamento, prazo_execucao, observacoes, total, \
             secoes, parcelas, mostrar_itens, desconto, composicao, $5, $6, demanda_canal, demanda_data, demanda_resumo, opcoes \
             FROM proposta WHERE id=$1 RETURNING id",
        )
        .bind(id)
        .bind(max_rev + 1)
        .bind(StatusProposta::Rascunho.as_str())
        .bind(validade)
        .bind(motivo)
        .bind(nota)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados do rascunho (os ausentes ficam como estão).
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: PropostaConferida) -> Resultado<()> {
        sqlx::query(
            "UPDATE proposta SET validade=$1, condicoes_pagamento=$2, prazo_execucao=$3, observacoes=$4, \
             secoes=COALESCE($5, secoes), parcelas=COALESCE($6, parcelas), mostrar_itens=COALESCE($7, mostrar_itens), \
             desconto=COALESCE($8, desconto), opcoes=COALESCE($10, opcoes) WHERE id=$9",
        )
        .bind(d.validade)
        .bind(d.condicoes_pagamento)
        .bind(d.prazo_execucao)
        .bind(d.observacoes)
        .bind(d.secoes.map(Json))
        .bind(d.parcelas.map(Json))
        .bind(d.mostrar_itens)
        .bind(d.desconto)
        .bind(id)
        .bind(d.opcoes.map(Json))
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava a situação; anota quando foi enviada e quando foi respondida.
    pub async fn gravar_status(tx: &mut Tx<'_>, id: i64, para: StatusProposta) -> Resultado<()> {
        let respondida = matches!(para, StatusProposta::Aceita | StatusProposta::Recusada);
        sqlx::query(
            "UPDATE proposta SET status=$1, \
             enviada_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) ELSE enviada_em END, \
             respondida_em = CASE WHEN $3 THEN LOCALTIMESTAMP(3) ELSE respondida_em END WHERE id=$4",
        )
        .bind(para.as_str())
        .bind(para == StatusProposta::Enviada)
        .bind(respondida)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Total = soma dos itens ativos menos o desconto (nunca negativo). Com opções, só os itens
    /// comuns e os da opção recomendada (ADR 0034).
    pub async fn recalcular(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query(
            "UPDATE proposta p SET total = GREATEST(0, (SELECT COALESCE(SUM(i.subtotal),0) FROM proposta_item i \
             WHERE i.proposta_id=p.id AND i.arquivado_em IS NULL AND (i.opcao IS NULL OR i.opcao = \
             (SELECT COALESCE(MIN(o.n), 1) FROM jsonb_array_elements(p.opcoes) WITH ORDINALITY o(v, n) \
             WHERE (o.v->>'recomendada')::boolean))) - p.desconto) WHERE p.id=$1",
        )
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava como o cliente aceitou.
    pub async fn gravar_aceite(tx: &mut Tx<'_>, id: i64, a: &AceiteGravado) -> Resultado<()> {
        sqlx::query(
            "UPDATE proposta SET aceite_canal=$1, aceite_em=$2, aceite_por=$3, aceite_referencia=$4, aceite_valor=$5, \
             aceite_obs=$6, aceite_arquivo_id=$7, aceite_opcao=$9 WHERE id=$8",
        )
        .bind(&a.canal)
        .bind(a.em)
        .bind(&a.por)
        .bind(&a.referencia)
        .bind(a.valor)
        .bind(&a.obs)
        .bind(a.arquivo_id)
        .bind(id)
        .bind(a.opcao)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava as opções (montadas pelos pacotes).
    pub async fn gravar_opcoes(tx: &mut Tx<'_>, id: i64, l: &[OpcaoProposta]) -> Resultado<()> {
        sqlx::query("UPDATE proposta SET opcoes=$1 WHERE id=$2")
            .bind(Json(l))
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava o checklist de início (depois do aceite).
    pub async fn gravar_inicio(tx: &mut Tx<'_>, id: i64, l: &[PassoInicio]) -> Resultado<()> {
        sqlx::query("UPDATE proposta SET inicio=$1 WHERE id=$2")
            .bind(Json(l))
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// De onde veio o pedido: vale para todas as revisões do código.
    pub async fn gravar_demanda(
        tx: &mut Tx<'_>,
        codigo: &str,
        canal: Option<String>,
        data: Option<NaiveDate>,
        resumo: Option<String>,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE proposta SET demanda_canal=$1, demanda_data=$2, demanda_resumo=$3 WHERE codigo=$4",
        )
        .bind(canal)
        .bind(data)
        .bind(resumo)
        .bind(codigo)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Grava (ou limpa) a composição interna do preço.
    pub async fn gravar_composicao(
        tx: &mut Tx<'_>,
        id: i64,
        c: Option<Composicao>,
    ) -> Resultado<()> {
        sqlx::query("UPDATE proposta SET composicao=$1 WHERE id=$2")
            .bind(c.map(Json))
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Troca seções e parcelas pelas do modelo; condições, prazo e observações só se o modelo tiver.
    pub async fn aplicar_modelo(tx: &mut Tx<'_>, id: i64, m: &ModeloProposta) -> Resultado<()> {
        sqlx::query(
            "UPDATE proposta SET secoes=$1, parcelas=$2, condicoes_pagamento=COALESCE($3, condicoes_pagamento), \
             prazo_execucao=COALESCE($4, prazo_execucao), observacoes=COALESCE($5, observacoes) WHERE id=$6",
        )
        .bind(&m.secoes)
        .bind(&m.parcelas)
        .bind(&m.condicoes_pagamento)
        .bind(&m.prazo_execucao)
        .bind(&m.observacoes)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// As propostas enviadas com validade vencida.
    pub async fn enviadas_vencidas(db: &Db) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM proposta WHERE status='enviada' AND validade IS NOT NULL AND validade < CURRENT_DATE AND arquivado_em IS NULL",
        )
        .fetch_all(db)
        .await?)
    }

    /// As revisões do código, da mais nova para a mais velha.
    pub async fn revisoes(db: &Db, codigo: &str) -> Resultado<Vec<RevisaoResumo>> {
        Ok(sqlx::query_as(
            "SELECT id, revisao, status, total, motivo_revisao, nota_revisao, enviada_em FROM proposta WHERE codigo=$1 ORDER BY revisao DESC",
        )
        .bind(codigo)
        .fetch_all(db)
        .await?)
    }

    /// Lista com filtro (sem arquivadas; sem substituídas, a menos que pedidas), mais novas antes.
    pub async fn listar(db: &Db, f: &FiltroProposta) -> Resultado<Vec<Proposta>> {
        let (lim, _) = limites(f.limite.or(Some(300)), None);
        let mut q: QueryBuilder<Postgres> =
            QueryBuilder::new(format!("{} WHERE p.arquivado_em IS NULL", Self::SELECT));
        match f.status {
            Some(s) => {
                q.push(" AND p.status=").push_bind(s.as_str());
            }
            None => {
                q.push(" AND p.status<>'substituida'");
            }
        }
        if let Some(e) = f.empresa_id {
            q.push(" AND o.empresa_id=").push_bind(e);
        }
        if let Some(o) = f.oportunidade_id {
            q.push(" AND p.oportunidade_id=").push_bind(o);
        }
        if let Some(t) = opcional(&f.texto) {
            let p = padrao_like(&t);
            q.push(" AND (eng_norm(p.codigo) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(o.titulo) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(e.razao_social) LIKE ")
                .push_bind(p.clone())
                .push(" OR eng_norm(e.nome_fantasia) LIKE ")
                .push_bind(p)
                .push(")");
        }
        q.push(" ORDER BY p.criado_em DESC LIMIT ").push_bind(lim);
        Ok(q.build_query_as().fetch_all(db).await?)
    }
}

/// Todo o SQL dos itens da proposta.
pub struct Itens;

impl Repositorio for Itens {
    type Entidade = ItemProposta;
    const TABELA: &'static str = "proposta_item";
    const NOME: &'static str = "Item";
    const APELIDO: &'static str = "i";
    const SELECT: &'static str = "SELECT i.id, i.proposta_id, i.servico_id, s.nome AS servico_nome, i.descricao, i.qtd, \
        i.valor_unitario, i.subtotal, i.ordem, i.opcao FROM proposta_item i LEFT JOIN servico_catalogo s ON s.id=i.servico_id";
}

impl Itens {
    /// Os itens ativos da proposta, na ordem.
    pub async fn da_proposta(db: &Db, proposta_id: i64) -> Resultado<Vec<ItemProposta>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE i.proposta_id=$1 AND i.arquivado_em IS NULL ORDER BY i.ordem, i.id",
            Self::SELECT
        ))
        .bind(proposta_id)
        .fetch_all(db)
        .await?)
    }

    /// Quantos itens ativos e quanto somam.
    pub async fn contar_e_somar(tx: &mut Tx<'_>, proposta_id: i64) -> Resultado<(i64, Decimal)> {
        Ok(sqlx::query_as(
            "SELECT COUNT(*), COALESCE(SUM(subtotal),0) FROM proposta_item WHERE proposta_id=$1 AND arquivado_em IS NULL",
        )
        .bind(proposta_id)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Os itens ativos por opção: (opção, quantos, soma); a opção vazia são os comuns.
    pub async fn por_opcao(
        tx: &mut Tx<'_>,
        proposta_id: i64,
    ) -> Resultado<Vec<(Option<i16>, i64, Decimal)>> {
        Ok(sqlx::query_as(
            "SELECT opcao, COUNT(*), COALESCE(SUM(subtotal),0) FROM proposta_item WHERE proposta_id=$1 \
             AND arquivado_em IS NULL GROUP BY opcao ORDER BY opcao NULLS FIRST",
        )
        .bind(proposta_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// O total de uma opção: itens comuns e os dela, menos o desconto.
    pub async fn total_da_opcao(
        tx: &mut Tx<'_>,
        proposta_id: i64,
        opcao: i16,
    ) -> Resultado<Decimal> {
        Ok(sqlx::query_scalar(
            "SELECT GREATEST(0, COALESCE(SUM(i.subtotal),0) - MAX(p.desconto)) FROM proposta p \
             LEFT JOIN proposta_item i ON i.proposta_id=p.id AND i.arquivado_em IS NULL AND (i.opcao IS NULL OR i.opcao=$2) \
             WHERE p.id=$1",
        )
        .bind(proposta_id)
        .bind(opcao)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Itens de opções que deixaram de existir voltam a ser comuns.
    pub async fn soltar_opcoes_acima(tx: &mut Tx<'_>, proposta_id: i64, n: usize) -> Resultado<()> {
        sqlx::query("UPDATE proposta_item SET opcao=NULL WHERE proposta_id=$1 AND opcao > $2 AND arquivado_em IS NULL")
            .bind(proposta_id)
            .bind(n as i16)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Antes de montar opções pelos pacotes: arquiva os itens do serviço comuns a todas e os itens
    /// das opções antigas.
    pub async fn arquivar_para_opcoes(
        tx: &mut Tx<'_>,
        proposta_id: i64,
        servico_id: i64,
    ) -> Resultado<()> {
        sqlx::query(
            "UPDATE proposta_item SET arquivado_em=LOCALTIMESTAMP(3) WHERE proposta_id=$1 AND arquivado_em IS NULL \
             AND (opcao IS NOT NULL OR servico_id=$2)",
        )
        .bind(proposta_id)
        .bind(servico_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Os pacotes ativos do serviço, na ordem (leitura de apoio do catálogo).
    pub async fn pacotes_do_servico(
        tx: &mut Tx<'_>,
        servico_id: i64,
    ) -> Resultado<Vec<PacoteParaOpcao>> {
        Ok(sqlx::query_as(
            "SELECT nome, escopo, prazo_dias, preco FROM servico_pacote WHERE servico_id=$1 AND arquivado_em IS NULL \
             ORDER BY ordem, id",
        )
        .bind(servico_id)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// O serviço do item já gravado (para editar sem mandar o serviço de novo).
    pub async fn servico_do_item(
        tx: &mut Tx<'_>,
        proposta_id: i64,
        id: i64,
    ) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar::<_, Option<i64>>(
            "SELECT servico_id FROM proposta_item WHERE id=$1 AND proposta_id=$2",
        )
        .bind(id)
        .bind(proposta_id)
        .fetch_optional(&mut **tx)
        .await?
        .flatten())
    }

    /// Nome, descrição padrão e preço do serviço do catálogo (leitura de apoio; `ativo` = sem os
    /// arquivados).
    pub async fn servico(
        tx: &mut Tx<'_>,
        servico_id: i64,
        ativo: bool,
    ) -> Resultado<Option<ServicoDoItem>> {
        let filtro = if ativo {
            " AND arquivado_em IS NULL"
        } else {
            ""
        };
        let s: Option<(String, Option<String>, Decimal)> = sqlx::query_as(&format!(
            "SELECT nome, descricao_padrao, preco_base FROM servico_catalogo WHERE id=$1{filtro}"
        ))
        .bind(servico_id)
        .fetch_optional(&mut **tx)
        .await?;
        Ok(s.map(|(nome, descricao_padrao, preco_base)| ServicoDoItem {
            nome,
            descricao_padrao,
            preco_base,
        }))
    }

    /// Grava o item no fim da lista.
    pub async fn inserir(tx: &mut Tx<'_>, proposta_id: i64, i: &ItemConferido) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO proposta_item (proposta_id, servico_id, descricao, qtd, valor_unitario, subtotal, opcao, ordem) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,(SELECT COALESCE(MAX(ordem),-1)+1 FROM proposta_item WHERE proposta_id=$1))",
        )
        .bind(proposta_id)
        .bind(i.servico_id)
        .bind(&i.descricao)
        .bind(i.qtd)
        .bind(i.valor_unitario)
        .bind(i.subtotal)
        .bind(i.opcao)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Troca os dados do item ativo; `false` se não existe (ou está arquivado).
    pub async fn atualizar(
        tx: &mut Tx<'_>,
        proposta_id: i64,
        id: i64,
        i: &ItemConferido,
    ) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE proposta_item SET servico_id=$1, descricao=$2, qtd=$3, valor_unitario=$4, subtotal=$5, opcao=$8 \
             WHERE id=$6 AND proposta_id=$7 AND arquivado_em IS NULL",
        )
        .bind(i.servico_id)
        .bind(&i.descricao)
        .bind(i.qtd)
        .bind(i.valor_unitario)
        .bind(i.subtotal)
        .bind(id)
        .bind(proposta_id)
        .bind(i.opcao)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Arquiva o item ativo; `false` se não existe.
    pub async fn arquivar_da_proposta(
        tx: &mut Tx<'_>,
        proposta_id: i64,
        id: i64,
    ) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE proposta_item SET arquivado_em=LOCALTIMESTAMP(3) WHERE id=$1 AND proposta_id=$2 AND arquivado_em IS NULL",
        )
        .bind(id)
        .bind(proposta_id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Copia os itens ativos de uma proposta para outra (nova revisão).
    pub async fn copiar(tx: &mut Tx<'_>, de: i64, para: i64) -> Resultado<()> {
        sqlx::query(
            "INSERT INTO proposta_item (proposta_id, servico_id, descricao, qtd, valor_unitario, subtotal, ordem, opcao) \
             SELECT $1, servico_id, descricao, qtd, valor_unitario, subtotal, ordem, opcao FROM proposta_item \
             WHERE proposta_id=$2 AND arquivado_em IS NULL ORDER BY ordem",
        )
        .bind(para)
        .bind(de)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

/// Todo o SQL dos modelos de proposta.
pub struct ModelosDeProposta;

impl Repositorio for ModelosDeProposta {
    type Entidade = ModeloProposta;
    const TABELA: &'static str = "modelo_proposta";
    const NOME: &'static str = "Modelo de proposta";
    const APELIDO: &'static str = "m";
    const SELECT: &'static str =
        "SELECT m.id, m.nome, m.servico_id, s.nome AS servico_nome, m.secoes, m.parcelas, \
        m.condicoes_pagamento, m.prazo_execucao, m.observacoes, m.padrao \
        FROM modelo_proposta m LEFT JOIN servico_catalogo s ON s.id=m.servico_id";
}

impl ModelosDeProposta {
    /// Os modelos ativos, o padrão primeiro.
    pub async fn listar(db: &Db) -> Resultado<Vec<ModeloProposta>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE m.arquivado_em IS NULL ORDER BY m.padrao DESC, m.nome",
            Self::SELECT
        ))
        .fetch_all(db)
        .await?)
    }

    /// O modelo ativo `id`.
    pub async fn ativo(tx: &mut Tx<'_>, id: i64) -> Resultado<Option<ModeloProposta>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE m.id=$1 AND m.arquivado_em IS NULL",
            Self::SELECT
        ))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// O modelo do serviço (o mais recente) ou o padrão.
    pub async fn para_servico(
        tx: &mut Tx<'_>,
        servico_id: Option<i64>,
    ) -> Resultado<Option<ModeloProposta>> {
        Ok(sqlx::query_as(&format!(
            "{} WHERE m.arquivado_em IS NULL AND (m.servico_id=$1 OR m.padrao) \
             ORDER BY (m.servico_id IS NOT DISTINCT FROM $1) DESC, m.id DESC LIMIT 1",
            Self::SELECT
        ))
        .bind(servico_id)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Nenhum modelo fica como padrão.
    pub async fn tirar_padrao(tx: &mut Tx<'_>) -> Resultado<()> {
        sqlx::query("UPDATE modelo_proposta SET padrao=FALSE WHERE padrao")
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava um modelo novo; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, m: &ModeloConferido) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO modelo_proposta (nome, servico_id, secoes, parcelas, condicoes_pagamento, prazo_execucao, observacoes, padrao) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING id",
        )
        .bind(&m.nome)
        .bind(m.servico_id)
        .bind(Json(&m.secoes))
        .bind(Json(&m.parcelas))
        .bind(&m.condicoes_pagamento)
        .bind(&m.prazo_execucao)
        .bind(&m.observacoes)
        .bind(m.padrao)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Troca os dados do modelo ativo; `false` se não existe.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, m: &ModeloConferido) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE modelo_proposta SET nome=$1, servico_id=$2, secoes=$3, parcelas=$4, condicoes_pagamento=$5, \
             prazo_execucao=$6, observacoes=$7, padrao=$8 WHERE id=$9 AND arquivado_em IS NULL",
        )
        .bind(&m.nome)
        .bind(m.servico_id)
        .bind(Json(&m.secoes))
        .bind(Json(&m.parcelas))
        .bind(&m.condicoes_pagamento)
        .bind(&m.prazo_execucao)
        .bind(&m.observacoes)
        .bind(m.padrao)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Arquiva o modelo (e tira o padrão); `false` se não existe ou já estava arquivado.
    pub async fn marcar_arquivado(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        let r = sqlx::query("UPDATE modelo_proposta SET arquivado_em=LOCALTIMESTAMP(3), padrao=FALSE WHERE id=$1 AND arquivado_em IS NULL")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(r.rows_affected() > 0)
    }
}
