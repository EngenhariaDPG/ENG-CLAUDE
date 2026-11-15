//! As leituras da varredura diária: o que cada módulo tem que pode virar tarefa, e as tarefas
//! automáticas já resolvidas (só leitura; quem grava as tarefas é a agenda).

use crate::db::{Db, Tx};
use crate::erro::Resultado;
use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;

/// Propostas enviadas (id, código, enviada em, oportunidade, empresa, nome, total).
pub type PropostasEnviadas = (i64, String, NaiveDateTime, i64, i64, String, Decimal);

/// Propostas expiradas nos últimos 30 dias com oportunidade aberta (id, código, oportunidade, empresa, nome, validade).
pub type PropostasExpiradas = (i64, String, i64, i64, String, Option<NaiveDate>);

/// Oportunidades abertas com próxima atividade até `ate` (id, código, título, empresa, data).
pub type ProximasAtividades = (i64, String, String, i64, NaiveDate);

/// Clientes que procuraram nos últimos 2 dias e seguem em prospecção (id, código, título, empresa).
pub type ProcurasRecentes = (i64, String, String, i64);

/// Campanhas com leads aprovados esperando o primeiro contato (id, código, nome, quantos).
pub type CampanhasComAprovados = (i64, String, String, i64);

/// Leads contatados nos últimos 100 dias que não responderam, de campanha ativa (id, nome,
/// campanha, contatado em, cadência da campanha).
pub type LeadsSemResposta = (
    i64,
    String,
    Option<String>,
    NaiveDateTime,
    sqlx::types::Json<Vec<eng_prospeccao::campanha::cadencia::PassoCadencia>>,
);

/// Campanhas piloto ativas cujo prazo chegou (id, código, nome).
pub type PilotosNoPrazo = (i64, String, String);

/// Itens da carteira entregues que vencem até a data (id, descrição, vence em, venda, empresa,
/// nome, valor).
pub type ItensVencendo = (i64, String, NaiveDate, i64, i64, String, Decimal);

/// Itens entregues até a data sem avaliação nem pedido de indicação (id, descrição, entregue em,
/// venda, empresa, nome).
pub type EntreguesSemPosVenda = (i64, String, NaiveDate, i64, i64, String);

/// Serviços relacionados ao que o cliente comprou e ainda não tem (empresa, nome, serviço,
/// nome do serviço, o que comprou).
pub type OfertasDaCarteira = (i64, String, i64, String, String);

/// Vendas indicadas por parceiros e ganhas nos últimos 30 dias (oportunidade, código, empresa,
/// parceiro, nome do parceiro, valor).
pub type IndicacoesGanhas = (i64, String, i64, i64, String, Decimal);

/// Propostas aceitas com o checklist de início aberto (proposta, código, oportunidade, empresa,
/// nome, aceite, passos abertos, o que pedir ao cliente).
pub type InicioPendente = (
    i64,
    String,
    i64,
    i64,
    String,
    NaiveDate,
    String,
    Option<String>,
);

/// Quando cada tipo de tarefa automática já foi resolvido: condição SQL sobre a tarefa `t`.
pub const REGRAS_RESOLVIDAS: &[(&str, &str)] = &[
    (
        "inicio_venda",
        "NOT EXISTS (SELECT 1 FROM proposta p WHERE p.id=t.origem_id AND p.status='aceita' AND p.inicio IS NOT NULL \
         AND EXISTS (SELECT 1 FROM jsonb_array_elements(p.inicio) j WHERE NOT COALESCE((j->>'feito')::boolean, FALSE)))",
    ),
    (
        "followup_proposta",
        "NOT EXISTS (SELECT 1 FROM proposta p WHERE p.id=t.origem_id AND p.status='enviada')",
    ),
    (
        "proposta_vencida",
        "NOT EXISTS (SELECT 1 FROM proposta p JOIN oportunidade o ON o.id=p.oportunidade_id WHERE p.id=t.origem_id \
         AND p.status='expirada' AND o.estagio NOT IN ('ganha','perdida'))",
    ),
    (
        "primeiro_contato",
        "NOT EXISTS (SELECT 1 FROM campanha_lead l WHERE l.campanha_id=t.origem_id AND l.etapa='aprovado')",
    ),
    (
        "proxima_atividade",
        "NOT EXISTS (SELECT 1 FROM oportunidade o WHERE o.id=t.origem_id AND o.estagio NOT IN ('ganha','perdida') \
         AND o.proxima_atividade_em = CAST(t.contexto->>'data' AS DATE))",
    ),
    (
        "responder_procura",
        "EXISTS (SELECT 1 FROM oportunidade o WHERE o.id=t.origem_id AND (o.estagio<>'prospeccao' \
         OR EXISTS (SELECT 1 FROM atividade a WHERE a.oportunidade_id=o.id AND a.tipo<>'nota' AND a.tipo<>'tarefa')))",
    ),
    (
        "decidir_piloto",
        "NOT EXISTS (SELECT 1 FROM campanha c WHERE c.id=t.origem_id AND c.status='ativa')",
    ),
    (
        "followup_lead",
        "EXISTS (SELECT 1 FROM campanha_lead l WHERE l.id=t.lead_id AND (l.respondeu OR l.etapa<>'contatado')) \
         OR EXISTS (SELECT 1 FROM tarefa n WHERE n.lead_id=t.lead_id AND n.tipo IN ('followup_lead','ligar_lead') AND n.id > t.id)",
    ),
    (
        "ligar_lead",
        "EXISTS (SELECT 1 FROM campanha_lead l WHERE l.id=t.lead_id AND (l.respondeu OR l.etapa<>'contatado')) \
         OR EXISTS (SELECT 1 FROM tarefa n WHERE n.lead_id=t.lead_id AND n.tipo IN ('followup_lead','ligar_lead') AND n.id > t.id)",
    ),
    (
        "responder_entrada",
        "NOT EXISTS (SELECT 1 FROM entrada n WHERE n.id=t.origem_id AND n.situacao='nova' AND n.arquivado_em IS NULL)",
    ),
    (
        "renovacao",
        "t.origem_tipo='carteira' AND NOT EXISTS (SELECT 1 FROM carteira_item c WHERE c.id=t.origem_id \
         AND c.situacao='entregue' AND c.arquivado_em IS NULL)",
    ),
    (
        "pedir_indicacao",
        "t.origem_tipo='carteira' AND NOT EXISTS (SELECT 1 FROM carteira_item c WHERE c.id=t.origem_id \
         AND c.avaliada_em IS NULL AND c.indicacao_pedida_em IS NULL AND c.arquivado_em IS NULL)",
    ),
    (
        "proximo_servico",
        "t.origem_tipo='servico' AND EXISTS (SELECT 1 FROM oportunidade o WHERE o.empresa_id=t.empresa_id \
         AND o.servico_id=t.origem_id AND o.arquivado_em IS NULL AND o.criado_em >= t.criado_em)",
    ),
    // rotina da semana: a da semana nova substitui a que ficou para trás (não acumulam)
    (
        "revisao_comercial",
        "EXISTS (SELECT 1 FROM tarefa n WHERE n.tipo='revisao_comercial' AND n.id > t.id)",
    ),
    (
        "questionario_uso",
        "EXISTS (SELECT 1 FROM tarefa n WHERE n.tipo='questionario_uso' AND n.id > t.id)",
    ),
    (
        "lead_interessado",
        "EXISTS (SELECT 1 FROM campanha_lead l WHERE l.id=t.lead_id AND l.etapa IN ('convertido','descartado'))",
    ),
];

/// As leituras da varredura.
pub struct LeiturasDaVarredura;

impl LeiturasDaVarredura {
    /// Propostas aceitas nos últimos 60 dias com passo do checklist de início ainda aberto.
    pub async fn inicios_pendentes(tx: &mut Tx<'_>) -> Resultado<Vec<InicioPendente>> {
        Ok(sqlx::query_as(
            "SELECT p.id, p.codigo, o.id, o.empresa_id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social), \
             COALESCE(p.aceite_em, CURRENT_DATE), string_agg(j.v->>'item', E'\\n' ORDER BY j.n), \
             string_agg('• ' || (j.v->>'para_cliente'), E'\\n' ORDER BY j.n) \
             FROM proposta p JOIN oportunidade o ON o.id=p.oportunidade_id JOIN empresa e ON e.id=o.empresa_id \
             CROSS JOIN LATERAL jsonb_array_elements(p.inicio) WITH ORDINALITY AS j(v, n) \
             WHERE p.status='aceita' AND p.arquivado_em IS NULL AND p.inicio IS NOT NULL \
             AND COALESCE(p.aceite_em, CURRENT_DATE) >= CURRENT_DATE - 60 AND NOT COALESCE((j.v->>'feito')::boolean, FALSE) \
             GROUP BY p.id, p.codigo, o.id, o.empresa_id, e.nome_fantasia, e.razao_social, p.aceite_em",
        )
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Vendas indicadas por parceiros e ganhas nos últimos 30 dias.
    pub async fn indicacoes_ganhas(tx: &mut Tx<'_>) -> Resultado<Vec<IndicacoesGanhas>> {
        Ok(sqlx::query_as(
            "SELECT o.id, o.codigo, o.empresa_id, p.id, p.nome, o.valor_estimado FROM oportunidade o \
             JOIN parceiro p ON p.id=o.parceiro_id WHERE o.estagio='ganha' AND o.arquivado_em IS NULL \
             AND o.fechada_em >= CURRENT_DATE - 30",
        )
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Itens da carteira entregues, sem renovação aberta, que vencem até `ate`.
    pub async fn itens_vencendo(tx: &mut Tx<'_>, ate: NaiveDate) -> Resultado<Vec<ItensVencendo>> {
        Ok(sqlx::query_as(
            "SELECT c.id, c.descricao, c.vence_em, c.oportunidade_id, c.empresa_id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social), \
             c.valor FROM carteira_item c JOIN empresa e ON e.id=c.empresa_id WHERE c.situacao='entregue' AND c.arquivado_em IS NULL \
             AND c.vence_em IS NOT NULL AND c.vence_em <= $1 AND c.vence_em >= CURRENT_DATE - 90",
        )
        .bind(ate)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Itens entregues até `ate` (nos últimos 6 meses) sem avaliação nem pedido de indicação.
    pub async fn entregues_sem_pos_venda(
        tx: &mut Tx<'_>,
        ate: NaiveDate,
    ) -> Resultado<Vec<EntreguesSemPosVenda>> {
        Ok(sqlx::query_as(
            "SELECT c.id, c.descricao, c.entregue_em, c.oportunidade_id, c.empresa_id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social) \
             FROM carteira_item c JOIN empresa e ON e.id=c.empresa_id WHERE c.situacao<>'a_entregar' AND c.arquivado_em IS NULL \
             AND c.entregue_em <= $1 AND c.entregue_em >= CURRENT_DATE - 180 AND c.avaliada_em IS NULL AND c.indicacao_pedida_em IS NULL",
        )
        .bind(ate)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Serviços relacionados ao que foi entregue até `ate` (nos últimos 6 meses) e que o cliente
    /// ainda não tem, nem em oportunidade aberta.
    pub async fn ofertas_da_carteira(
        tx: &mut Tx<'_>,
        ate: NaiveDate,
    ) -> Resultado<Vec<OfertasDaCarteira>> {
        Ok(sqlx::query_as(
            "SELECT DISTINCT ON (c.empresa_id, r.relacionado_id) c.empresa_id, COALESCE(NULLIF(e.nome_fantasia,''), e.razao_social), \
             r.relacionado_id, s2.nome, s1.nome FROM carteira_item c JOIN servico_relacionado r ON r.servico_id=c.servico_id \
             JOIN servico_catalogo s1 ON s1.id=c.servico_id JOIN servico_catalogo s2 ON s2.id=r.relacionado_id \
             JOIN empresa e ON e.id=c.empresa_id WHERE c.arquivado_em IS NULL AND c.situacao<>'a_entregar' \
             AND c.entregue_em <= $1 AND c.entregue_em >= CURRENT_DATE - 180 AND s2.arquivado_em IS NULL \
             AND NOT EXISTS (SELECT 1 FROM carteira_item x WHERE x.empresa_id=c.empresa_id AND x.servico_id=r.relacionado_id \
                 AND x.arquivado_em IS NULL) \
             AND NOT EXISTS (SELECT 1 FROM oportunidade o WHERE o.empresa_id=c.empresa_id AND o.servico_id=r.relacionado_id \
                 AND o.arquivado_em IS NULL AND o.estagio NOT IN ('ganha','perdida')) \
             ORDER BY c.empresa_id, r.relacionado_id, c.entregue_em DESC",
        )
        .bind(ate)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Propostas enviadas (id, código, enviada em, oportunidade, empresa, nome, total).
    pub async fn propostas_enviadas(tx: &mut Tx<'_>) -> Resultado<Vec<PropostasEnviadas>> {
        Ok(sqlx::query_as(
            "SELECT p.id, p.codigo, p.enviada_em, o.id, o.empresa_id, COALESCE(e.nome_fantasia, e.razao_social), p.total \
         FROM proposta p JOIN oportunidade o ON o.id=p.oportunidade_id JOIN empresa e ON e.id=o.empresa_id \
         WHERE p.status='enviada' AND p.enviada_em IS NOT NULL AND p.arquivado_em IS NULL",
        )
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Propostas expiradas nos últimos 30 dias com oportunidade aberta (id, código, oportunidade, empresa, nome, validade).
    pub async fn propostas_expiradas(tx: &mut Tx<'_>) -> Resultado<Vec<PropostasExpiradas>> {
        Ok(sqlx::query_as(
            "SELECT p.id, p.codigo, o.id, o.empresa_id, COALESCE(e.nome_fantasia, e.razao_social), p.validade \
         FROM proposta p JOIN oportunidade o ON o.id=p.oportunidade_id JOIN empresa e ON e.id=o.empresa_id \
         WHERE p.status='expirada' AND p.arquivado_em IS NULL AND o.estagio NOT IN ('ganha','perdida') \
         AND p.atualizado_em >= CURRENT_DATE - INTERVAL '30 day'",
        )
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Oportunidades abertas com próxima atividade até `ate` (id, código, título, empresa, data).
    pub async fn proximas_atividades(
        tx: &mut Tx<'_>,
        ate: NaiveDate,
    ) -> Resultado<Vec<ProximasAtividades>> {
        Ok(sqlx::query_as(
            "SELECT o.id, o.codigo, o.titulo, o.empresa_id, o.proxima_atividade_em FROM oportunidade o \
         WHERE o.estagio NOT IN ('ganha','perdida') AND o.arquivado_em IS NULL AND o.proxima_atividade_em IS NOT NULL \
         AND o.proxima_atividade_em <= $1",
        )
        .bind(ate)
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Clientes que procuraram nos últimos 2 dias e seguem em prospecção (id, código, título, empresa).
    pub async fn procuras_recentes(tx: &mut Tx<'_>) -> Resultado<Vec<ProcurasRecentes>> {
        Ok(sqlx::query_as(
            "SELECT o.id, o.codigo, o.titulo, o.empresa_id FROM oportunidade o WHERE o.origem_comercial='procura' \
         AND o.estagio='prospeccao' AND o.arquivado_em IS NULL AND o.criado_em >= CURRENT_DATE - INTERVAL '2 day'",
        )
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Campanhas com leads aprovados esperando o primeiro contato (id, código, nome, quantos).
    pub async fn campanhas_com_aprovados(tx: &mut Tx<'_>) -> Resultado<Vec<CampanhasComAprovados>> {
        Ok(sqlx::query_as(
            "SELECT c.id, c.codigo, c.nome, COUNT(*) FROM campanha_lead l JOIN campanha c ON c.id=l.campanha_id \
         WHERE l.etapa='aprovado' AND c.arquivado_em IS NULL GROUP BY c.id, c.codigo, c.nome",
        )
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Leads contatados há `dias` dias (até 60) que não responderam (id, nome, campanha, contatado em).
    pub async fn leads_sem_resposta(tx: &mut Tx<'_>) -> Resultado<Vec<LeadsSemResposta>> {
        Ok(sqlx::query_as(
            "SELECT l.id, COALESCE(NULLIF(l.nome_fantasia,''), l.razao_social), c.codigo, l.contatado_em, c.cadencia FROM campanha_lead l \
         JOIN campanha c ON c.id=l.campanha_id WHERE l.etapa='contatado' AND NOT l.respondeu AND l.contatado_em IS NOT NULL \
         AND c.arquivado_em IS NULL AND c.status='ativa' AND l.contatado_em >= LOCALTIMESTAMP - INTERVAL '100 day'",
        )
        .fetch_all(&mut **tx)
        .await?)
    }

    /// Campanhas piloto ativas cujo prazo chegou (id, código, nome).
    pub async fn pilotos_no_prazo(tx: &mut Tx<'_>) -> Resultado<Vec<PilotosNoPrazo>> {
        Ok(sqlx::query_as(
            "SELECT id, codigo, nome FROM campanha WHERE piloto AND status='ativa' AND arquivado_em IS NULL AND prazo IS NOT NULL AND prazo <= CURRENT_DATE",
        )
        .fetch_all(&mut **tx)
        .await?)
    }

    /// As tarefas pendentes do tipo que a condição dá como resolvidas.
    pub async fn tarefas_resolvidas(db: &Db, tipo: &str, condicao: &str) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(&format!(
            "SELECT t.id FROM tarefa t WHERE t.estado='pendente' AND t.tipo=$1 AND ({condicao})"
        ))
        .bind(tipo)
        .fetch_all(db)
        .await?)
    }

    /// As tarefas do questionário de uso da semana já respondido.
    pub async fn questionarios_respondidos(db: &Db) -> Resultado<Vec<i64>> {
        Ok(sqlx::query_scalar(
            "SELECT t.id FROM tarefa t WHERE t.estado='pendente' AND t.tipo='questionario_uso' AND EXISTS (SELECT 1 FROM pesquisa_uso p \
             WHERE t.chave_unica = 'questionario:' || to_char(p.data, 'IYYY-\"W\"IW') OR to_char(p.data, 'IYYY-IW')=to_char(t.data, 'IYYY-IW'))",
        )
        .fetch_all(db)
        .await?)
    }
}
