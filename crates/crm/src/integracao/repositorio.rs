//! Repositório da integração com o Eng ERP: todo o SQL (a fila de avisos lida da auditoria, as
//! fotos do que o ERP pede e os avisos que o ERP manda, em `erp_aviso`).

use super::contrato::{
    ClienteV1, ContatoV1, ContratoLegadoV1, ItemVendaV1, PerdaV1, ServicoV1, TituloLegadoV1,
};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::{Db, Tx};
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::FromRow;

/// O que interessa ao ERP na auditoria.
pub const ENTIDADES: [&str; 4] = ["empresa", "contato", "servico_catalogo", "oportunidade"];

/// Uma linha da auditoria que pode virar aviso.
#[derive(Debug, Clone, FromRow)]
pub struct LinhaAuditoria {
    /// id (o `seq` do aviso)
    pub id: i64,
    /// tabela
    pub entidade: String,
    /// registro
    pub entidade_id: i64,
    /// ação
    pub acao: String,
    /// valores novos
    pub valor_novo: Option<Value>,
    /// quando
    pub criado_em: NaiveDateTime,
}

/// A oportunidade a orçar no ERP (aviso `orcar`, 2.38).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LinhaOrcar {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// Empresa.
    pub empresa_id: i64,
    /// Serviço do catálogo.
    pub servico_id: Option<i64>,
    /// Nome do serviço.
    pub servico_nome: Option<String>,
    /// Valor estimado.
    pub valor_estimado: rust_decimal::Decimal,
}

/// A venda (oportunidade e proposta aceita) para montar o aviso.
#[derive(Debug, Clone, FromRow)]
pub struct LinhaVenda {
    /// oportunidade
    pub id: i64,
    /// código
    pub codigo: String,
    /// título
    pub titulo: String,
    /// cliente
    pub empresa_id: i64,
    /// valor
    pub valor_estimado: Decimal,
    /// estágio
    pub estagio: String,
    /// fechada em
    pub fechada_em: Option<NaiveDateTime>,
    /// proposta aceita
    pub proposta_id: Option<i64>,
    /// código da proposta
    pub proposta_codigo: Option<String>,
    /// revisão
    pub revisao: Option<i32>,
    /// condições
    pub condicoes_pagamento: Option<String>,
    /// prazo
    pub prazo_execucao: Option<String>,
    /// observações
    pub observacoes: Option<String>,
    /// opção escolhida
    pub aceite_opcao: Option<i16>,
    /// aceite
    pub aceite_em: Option<NaiveDate>,
    /// quem aceitou
    pub aceite_por: Option<String>,
    /// canal do aceite
    pub aceite_canal: Option<String>,
    /// referência
    pub aceite_referencia: Option<String>,
    /// observações do aceite
    pub aceite_obs: Option<String>,
}

/// Um aviso recebido do ERP.
#[derive(Debug, Clone, FromRow, serde::Serialize, ts_rs::TS)]
pub struct AvisoRecebido {
    /// Identificador.
    pub id: i64,
    /// Id do aviso no ERP.
    pub aviso_id: String,
    /// Tipo.
    pub tipo: String,
    /// Quando aconteceu no ERP.
    pub ocorrido_em: Option<NaiveDateTime>,
    /// Os dados como vieram.
    #[ts(type = "unknown")]
    pub dados: Value,
    /// Quando chegou.
    pub recebido_em: NaiveDateTime,
    /// Quando o Comercial aplicou.
    pub processado_em: Option<NaiveDateTime>,
    /// O que fez.
    pub resultado: Option<String>,
    /// O erro, se não conseguiu.
    pub erro: Option<String>,
    /// Cliente.
    pub empresa_id: Option<i64>,
    /// Nome do cliente.
    pub empresa_nome: Option<String>,
}

/// Todo o SQL da integração.
pub struct Integracao;

const SELECT_CLIENTE: &str = "SELECT e.id AS id_eng, e.codigo, e.cnpj, e.razao_social, e.nome_fantasia, e.endereco, e.bairro, \
    e.cidade, e.uf, e.cep, e.municipio_ibge, e.telefone, e.email, e.cliente, e.fornecedor, (e.arquivado_em IS NOT NULL) AS arquivado \
    FROM empresa e";
const SELECT_SERVICO: &str = "SELECT s.id AS id_eng, s.nome, s.unidade, s.preco_base, s.exige_art, s.recorrente, s.validade_meses, \
    s.descricao_padrao AS descricao, s.checklist_padrao AS checklist, s.docs_obrigatorios AS documentos, \
    (s.arquivado_em IS NOT NULL) AS arquivado FROM servico_catalogo s";
const SELECT_AVISO: &str = "SELECT a.id, a.aviso_id, a.tipo, a.ocorrido_em, a.dados, a.recebido_em, a.processado_em, a.resultado, \
    a.erro, a.empresa_id, e.razao_social AS empresa_nome FROM erp_aviso a LEFT JOIN empresa e ON e.id=a.empresa_id";

impl Integracao {
    /// As linhas da auditoria depois de `depois` que interessam ao ERP, com uma folga de 3 s (uma
    /// transação ainda aberta não pula a fila).
    pub async fn auditoria(db: &Db, depois: i64, limite: i64) -> Resultado<Vec<LinhaAuditoria>> {
        Ok(sqlx::query_as(
            "SELECT id, entidade, entidade_id, acao, valor_novo, criado_em FROM auditoria \
             WHERE id > $1 AND entidade = ANY($2) AND criado_em < LOCALTIMESTAMP(3) - INTERVAL '3 seconds' \
             ORDER BY id LIMIT $3",
        )
        .bind(depois)
        .bind(&ENTIDADES[..])
        .bind(limite)
        .fetch_all(db)
        .await?)
    }

    /// O maior id da auditoria fora da folga de 3 s.
    pub async fn ultimo_seq(db: &Db) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(MAX(id), 0) FROM auditoria WHERE criado_em < LOCALTIMESTAMP(3) - INTERVAL '3 seconds'",
        )
        .fetch_one(db)
        .await?)
    }

    /// A empresa do contato.
    pub async fn empresa_do_contato(db: &Db, contato_id: i64) -> Resultado<Option<i64>> {
        Ok(
            sqlx::query_scalar("SELECT empresa_id FROM contato WHERE id=$1")
                .bind(contato_id)
                .fetch_optional(db)
                .await?,
        )
    }

    /// O cliente com os contatos ativos.
    pub async fn cliente(db: &Db, id: i64) -> Resultado<Option<ClienteV1>> {
        let c: Option<ClienteV1> = sqlx::query_as(&format!("{SELECT_CLIENTE} WHERE e.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?;
        let Some(mut c) = c else { return Ok(None) };
        c.contatos = Self::contatos(db, id).await?;
        Ok(Some(c))
    }

    async fn contatos(db: &Db, empresa: i64) -> Resultado<Vec<ContatoV1>> {
        Ok(sqlx::query_as(
            "SELECT id AS id_eng, nome, cargo, telefone, whatsapp, email, principal FROM contato \
             WHERE empresa_id=$1 AND arquivado_em IS NULL ORDER BY principal DESC, nome",
        )
        .bind(empresa)
        .fetch_all(db)
        .await?)
    }

    /// Clientes em páginas por id (carga inicial do ERP): só os marcados como cliente ou com
    /// oportunidade, ativos.
    pub async fn clientes(db: &Db, depois_id: i64, limite: i64) -> Resultado<Vec<ClienteV1>> {
        let mut l: Vec<ClienteV1> = sqlx::query_as(&format!(
            "{SELECT_CLIENTE} WHERE e.id > $1 AND e.arquivado_em IS NULL AND (e.cliente OR e.fornecedor \
             OR EXISTS (SELECT 1 FROM oportunidade o WHERE o.empresa_id=e.id AND o.arquivado_em IS NULL)) \
             ORDER BY e.id LIMIT $2"
        ))
        .bind(depois_id)
        .bind(limite)
        .fetch_all(db)
        .await?;
        for c in &mut l {
            c.contatos = Self::contatos(db, c.id_eng).await?;
        }
        Ok(l)
    }

    /// O serviço do catálogo.
    pub async fn servico(db: &Db, id: i64) -> Resultado<Option<ServicoV1>> {
        Ok(sqlx::query_as(&format!("{SELECT_SERVICO} WHERE s.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?)
    }

    /// O catálogo ativo do próprio CRM (a cópia do catálogo do ERP, 2.44, não volta para lá).
    pub async fn servicos(db: &Db) -> Resultado<Vec<ServicoV1>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_SERVICO} WHERE s.arquivado_em IS NULL AND s.id_erp IS NULL ORDER BY s.nome"
        ))
        .fetch_all(db)
        .await?)
    }

    /// A oportunidade com a proposta aceita mais recente, se houver.
    pub async fn venda(db: &Db, oportunidade: i64) -> Resultado<Option<LinhaVenda>> {
        Ok(sqlx::query_as(
            "SELECT o.id, o.codigo, o.titulo, o.empresa_id, o.valor_estimado, o.estagio, o.fechada_em, \
             p.id AS proposta_id, p.codigo AS proposta_codigo, p.revisao, p.condicoes_pagamento, p.prazo_execucao, \
             p.observacoes, p.aceite_opcao, p.aceite_em, p.aceite_por, p.aceite_canal, p.aceite_referencia, p.aceite_obs \
             FROM oportunidade o LEFT JOIN LATERAL (SELECT * FROM proposta x WHERE x.oportunidade_id=o.id \
             AND x.status='aceita' AND x.arquivado_em IS NULL ORDER BY x.revisao DESC, x.id DESC LIMIT 1) p ON TRUE \
             WHERE o.id=$1",
        )
        .bind(oportunidade)
        .fetch_optional(db)
        .await?)
    }

    /// Os itens vendidos da proposta (da opção escolhida, se havia opções).
    pub async fn itens(db: &Db, proposta: i64, opcao: Option<i16>) -> Resultado<Vec<ItemVendaV1>> {
        Ok(sqlx::query_as(
            "SELECT i.servico_id AS servico_id_eng, s.nome AS servico_nome, i.descricao, i.qtd AS quantidade, \
             i.valor_unitario, i.subtotal, COALESCE(s.recorrente, FALSE) AS recorrente, s.validade_meses \
             FROM proposta_item i LEFT JOIN servico_catalogo s ON s.id=i.servico_id \
             WHERE i.proposta_id=$1 AND i.arquivado_em IS NULL AND ($2::smallint IS NULL OR i.opcao IS NULL OR i.opcao=$2) \
             ORDER BY i.ordem, i.id",
        )
        .bind(proposta)
        .bind(opcao)
        .fetch_all(db)
        .await?)
    }

    /// As vendas fechadas desde a data (carga inicial do ERP).
    pub async fn vendas_desde(db: &Db, desde: NaiveDate) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM oportunidade WHERE estagio='ganha' AND arquivado_em IS NULL \
             AND COALESCE(fechada_em, atualizado_em)::date >= $1 ORDER BY fechada_em, id",
        )
        .bind(desde)
        .fetch_all(db)
        .await?)
    }

    /// A oportunidade perdida.
    pub async fn perda(db: &Db, oportunidade: i64) -> Resultado<Option<PerdaV1>> {
        Ok(sqlx::query_as(
            "SELECT id AS oportunidade_id_eng, codigo AS oportunidade_codigo, empresa_id AS cliente_id_eng, \
             motivo_perda AS motivo FROM oportunidade WHERE id=$1",
        )
        .bind(oportunidade)
        .fetch_optional(db)
        .await?)
    }

    /// Guarda o aviso do ERP; `false` se já tinha (mesmo id).
    pub async fn guardar_aviso(
        db: &Db,
        aviso_id: &str,
        tipo: &str,
        ocorrido_em: Option<NaiveDateTime>,
        dados: &Value,
    ) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "INSERT INTO erp_aviso (aviso_id, tipo, ocorrido_em, dados) VALUES ($1,$2,$3,$4) \
             ON CONFLICT (aviso_id) DO NOTHING RETURNING id",
        )
        .bind(aviso_id)
        .bind(tipo)
        .bind(ocorrido_em)
        .bind(dados)
        .fetch_optional(db)
        .await?)
    }

    /// Anota o resultado do aviso (aplicado, ou o erro).
    pub async fn anotar(
        db: &Db,
        id: i64,
        empresa: Option<i64>,
        resultado: Result<&str, &str>,
    ) -> Resultado<()> {
        let (ok, erro) = match resultado {
            Ok(r) => (Some(r), None),
            Err(e) => (None, Some(e)),
        };
        sqlx::query(
            "UPDATE erp_aviso SET empresa_id=COALESCE($2, empresa_id), resultado=$3, erro=$4, \
             processado_em=CASE WHEN $4::text IS NULL THEN LOCALTIMESTAMP(3) ELSE NULL END WHERE id=$1",
        )
        .bind(id)
        .bind(empresa)
        .bind(ok.map(|s| s.chars().take(300).collect::<String>()))
        .bind(erro.map(|s| s.chars().take(300).collect::<String>()))
        .execute(db)
        .await?;
        Ok(())
    }

    /// Um aviso recebido.
    pub async fn aviso(db: &Db, id: i64) -> Resultado<Option<AvisoRecebido>> {
        Ok(sqlx::query_as(&format!("{SELECT_AVISO} WHERE a.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?)
    }

    /// Os avisos recebidos (os com erro primeiro, depois os mais recentes).
    pub async fn avisos(db: &Db, limite: i64) -> Resultado<Vec<AvisoRecebido>> {
        Ok(sqlx::query_as(&format!(
            "{SELECT_AVISO} WHERE a.arquivado_em IS NULL ORDER BY (a.erro IS NULL), a.recebido_em DESC LIMIT $1"
        ))
        .bind(limite)
        .fetch_all(db)
        .await?)
    }

    /// Quantos avisos recebidos ficaram com erro.
    pub async fn com_erro(db: &Db) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM erp_aviso WHERE erro IS NOT NULL AND arquivado_em IS NULL",
        )
        .fetch_one(db)
        .await?)
    }

    /// Os itens da carteira da venda: os não entregues (`so_pendentes`) ou os recorrentes.
    pub async fn itens_da_carteira(
        db: &Db,
        oportunidade: i64,
        so_pendentes: bool,
    ) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM carteira_item WHERE oportunidade_id=$1 AND arquivado_em IS NULL \
             AND (($2 AND entregue_em IS NULL) OR (NOT $2 AND recorrente)) ORDER BY id",
        )
        .bind(oportunidade)
        .bind(so_pendentes)
        .fetch_all(db)
        .await?)
    }

    /// A oportunidade é deste cliente?
    pub async fn oportunidade_do_cliente(
        db: &Db,
        oportunidade: i64,
        empresa: i64,
    ) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM oportunidade WHERE id=$1 AND empresa_id=$2)",
        )
        .bind(oportunidade)
        .bind(empresa)
        .fetch_one(db)
        .await?)
    }

    /// Quantas mudanças que interessam ao ERP existem depois de `depois` (o que falta o ERP buscar).
    pub async fn pendentes(db: &Db, depois: i64) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COUNT(*) FROM auditoria WHERE id > $1 AND entidade = ANY($2)",
        )
        .bind(depois)
        .bind(&ENTIDADES[..])
        .fetch_one(db)
        .await?)
    }

    /// O aviso (id da linha) que marcou a fatura como atrasada, para fechar a cobrança quando ela
    /// for paga.
    pub async fn aviso_da_fatura_atrasada(db: &Db, id_erp: &str) -> Resultado<Option<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT id FROM erp_aviso WHERE tipo='fatura' AND dados->>'id_erp'=$1 AND dados->>'status'='atrasada' \
             AND processado_em IS NOT NULL ORDER BY id LIMIT 1",
        )
        .bind(id_erp)
        .fetch_optional(db)
        .await?)
    }

    /// Existe a empresa?
    pub async fn existe_empresa(db: &Db, id: i64) -> Resultado<bool> {
        Ok(
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM empresa WHERE id=$1)")
                .bind(id)
                .fetch_one(db)
                .await?,
        )
    }

    /// A oportunidade para o aviso `orcar` (2.38): (id, código, título, empresa, serviço, nome do
    /// serviço, valor estimado).
    pub async fn oportunidade_para_orcar(db: &Db, id: i64) -> Resultado<Option<LinhaOrcar>> {
        Ok(sqlx::query_as(
            "SELECT o.id, o.codigo, o.titulo, o.empresa_id, o.servico_id, s.nome AS servico_nome, o.valor_estimado \
             FROM oportunidade o LEFT JOIN servico_catalogo s ON s.id = o.servico_id \
             WHERE o.id=$1 AND o.arquivado_em IS NULL",
        )
        .bind(id)
        .fetch_optional(db)
        .await?)
    }

    /// As últimas notas da oportunidade (o que o cliente pediu), da mais nova à mais velha.
    pub async fn notas_da_oportunidade(db: &Db, id: i64) -> Resultado<Vec<String>> {
        Ok(sqlx::query_scalar(
            "SELECT descricao FROM atividade WHERE oportunidade_id=$1 AND tipo='nota' AND arquivado_em IS NULL \
             AND descricao NOT LIKE 'Eng ERP:%' ORDER BY data DESC, id DESC LIMIT 5",
        )
        .bind(id)
        .fetch_all(db)
        .await?)
    }

    /// Os contratos do antigo Eng Gestão (ADR 0043: só leitura, para o ERP importar).
    pub async fn legado_contratos(db: &Db) -> Resultado<Vec<ContratoLegadoV1>> {
        Ok(sqlx::query_as(
            "SELECT c.id AS id_eng, c.codigo, c.empresa_id AS cliente_id_eng, s.nome AS servico_nome, c.objeto, \
             c.valor_mensal, c.dia_vencimento, c.inicio, c.fim, c.status, c.reajuste_indice, c.observacoes \
             FROM financeiro.contrato c LEFT JOIN servico_catalogo s ON s.id = c.servico_id \
             WHERE c.arquivado_em IS NULL ORDER BY c.id",
        )
        .fetch_all(db)
        .await?)
    }

    /// As contas do antigo Eng Gestão (ADR 0043: só leitura).
    pub async fn legado_titulos(db: &Db) -> Resultado<Vec<TituloLegadoV1>> {
        Ok(sqlx::query_as(
            "SELECT id AS id_eng, codigo, tipo, descricao, contraparte, empresa_id AS cliente_id_eng, competencia, valor, \
             vencimento, pago_em, valor_pago, status, nota_numero FROM financeiro.titulo \
             WHERE arquivado_em IS NULL ORDER BY vencimento, id",
        )
        .fetch_all(db)
        .await?)
    }

    /// A oportunidade existe, não está arquivada e está aberta (nem ganha nem perdida)?
    pub async fn oportunidade_aberta(tx: &mut Tx<'_>, id: i64) -> Resultado<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM oportunidade WHERE id=$1 AND arquivado_em IS NULL \
             AND estagio NOT IN ('ganha', 'perdida'))",
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await?)
    }
}
