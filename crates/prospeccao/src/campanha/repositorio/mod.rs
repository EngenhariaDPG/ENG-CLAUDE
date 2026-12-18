//! Repositório das campanhas: todo o SQL de `campanha`, `campanha_lead`, `lead_evento`,
//! `lead_mensagem` e `nao_contatar`, e o público na base da Receita (só leitura).
//!
//! [`Leads`] é também a API de gravação do lead para os outros módulos da prospecção (fila,
//! validação, e-mail, Raio-X): o SQL do lead fica só aqui.

#![allow(clippy::type_complexity)]

mod da_fila;
mod do_lead;

pub use da_fila::PesquisaFeita;
pub use do_lead::{Leads, PesquisaManual, SQL_TIPO_DO_ERRO};

use super::filtros::Filtros;
use super::leads::{Evento, FiltroLead, FonteLead, Lead, LeadLista, Mensagem};
use super::modelo::{
    Campanha, Canal, EtapaLead, FiltroCampanha, ModeloMensagem, Numeros, StatusCampanha,
};
use eng_plataforma::erro::Resultado;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{self, Db};
use rust_decimal::Decimal;
use sqlx::types::Json;
use sqlx::{Postgres, QueryBuilder};
use std::collections::BTreeMap;

// ===================================================================== público na Receita

/// Provedores de e-mail gratuitos (domínio próprio = mais chance de ter site).
const EMAIL_GENERICO_SQL: &str = "'gmail.com','hotmail.com','outlook.com','yahoo.com','yahoo.com.br','bol.com.br','uol.com.br','terra.com.br','ig.com.br','live.com','icloud.com','msn.com','hotmail.com.br','outlook.com.br','globo.com'";

/// Prioridade 0–100 só com dados da Receita: quanto maior, mais chance de dar certo.
pub fn sql_prioridade() -> String {
    format!(
        "CAST(GREATEST(0, LEAST(100, \
         CASE WHEN e.email IS NOT NULL THEN 15 ELSE 0 END \
         + CASE WHEN e.email IS NOT NULL AND split_part(e.email, '@', 2) NOT IN ({EMAIL_GENERICO_SQL}) THEN 15 ELSE 0 END \
         + CASE WHEN e.telefone1 IS NOT NULL OR e.telefone2 IS NOT NULL THEN 10 ELSE 0 END \
         + CASE WHEN LENGTH(e.telefone1)=11 OR LENGTH(e.telefone2)=11 THEN 10 ELSE 0 END \
         + CASE m.porte WHEN '05' THEN 20 WHEN '03' THEN 15 WHEN '01' THEN 5 ELSE 0 END \
         + CASE WHEN m.capital_social >= 1000000 THEN 15 WHEN m.capital_social >= 100000 THEN 10 WHEN m.capital_social >= 20000 THEN 5 ELSE 0 END \
         + CASE WHEN e.data_inicio <= CURRENT_DATE - INTERVAL '10 year' THEN 10 WHEN e.data_inicio <= CURRENT_DATE - INTERVAL '3 year' THEN 7 ELSE 0 END \
         + CASE WHEN e.matriz THEN 5 ELSE 0 END \
         - CASE WHEN m.natureza_juridica = 2135 THEN 15 ELSE 0 END)) AS BIGINT)"
    )
}

/// O FROM da base da Receita (aliases `e` = estabelecimento, `m` = empresa).
const FROM_BASE: &str = " FROM receita_estabelecimento e \
    LEFT JOIN receita_empresa m ON m.cnpj_basico=e.cnpj_basico ";

fn cond_cnaes(q: &mut QueryBuilder<'_, Postgres>, cnaes: &[i32], secundarios: bool) {
    let lista: Vec<String> = cnaes.iter().map(|c| format!("{c:07}")).collect();
    q.push("(e.cnae_principal IN (");
    {
        let mut s = q.separated(", ");
        for c in cnaes {
            s.push_bind(*c);
        }
    }
    q.push(")");
    if secundarios {
        q.push(" OR e.cnaes_secundarios ~ ")
            .push_bind(format!("(^|,)({})(,|$)", lista.join("|")));
    }
    q.push(")");
}

/// WHERE dos filtros, para outras partes do Eng (contagem do setor).
pub fn onde_publico(q: &mut QueryBuilder<'_, Postgres>, f: &Filtros, campanha_id: i64) {
    onde(q, f, campanha_id)
}

/// Os setores: (CNAEs do setor OU palavras do setor no nome), setores juntos por OU.
fn onde_setores(q: &mut QueryBuilder<'_, Postgres>, f: &Filtros) {
    if f.grupos.is_empty() {
        return;
    }
    q.push(" AND (");
    for (i, g) in f.grupos.iter().enumerate() {
        if i > 0 {
            q.push(" OR ");
        }
        q.push("(");
        let mut algum = false;
        if !g.cnaes.is_empty() {
            cond_cnaes(q, &g.cnaes, g.secundarios);
            algum = true;
        }
        for p in &g.palavras {
            if algum {
                q.push(" OR ");
            }
            let like = db::padrao_like(p);
            q.push("eng_norm(m.razao_social) LIKE ")
                .push_bind(like.clone())
                .push(" OR eng_norm(e.nome_fantasia) LIKE ")
                .push_bind(like);
            algum = true;
        }
        if !algum {
            q.push("FALSE");
        }
        q.push(")");
    }
    q.push(")");
}

/// Acrescenta o WHERE dos filtros (aliases `e` = estabelecimento, `m` = empresa).
fn onde(q: &mut QueryBuilder<'_, Postgres>, f: &Filtros, campanha_id: i64) {
    q.push(" WHERE e.uf IN (");
    {
        let mut s = q.separated(", ");
        for u in &f.ufs {
            s.push_bind(u.clone());
        }
    }
    q.push(")");
    if !f.municipios.is_empty() {
        q.push(" AND e.municipio IN (");
        let mut s = q.separated(", ");
        for m in &f.municipios {
            s.push_bind(*m);
        }
        q.push(")");
    }
    onde_setores(q, f);
    if !f.cnaes.is_empty() {
        q.push(" AND ");
        cond_cnaes(q, &f.cnaes, f.incluir_secundarios);
    }
    if let Some(p) = &f.palavras {
        for palavra in p.split_whitespace().filter(|w| w.len() >= 2).take(5) {
            let like = db::padrao_like(palavra);
            q.push(" AND (eng_norm(m.razao_social) LIKE ")
                .push_bind(like.clone())
                .push(" OR eng_norm(e.nome_fantasia) LIKE ")
                .push_bind(like)
                .push(")");
        }
    }
    onde_empresa(q, f, campanha_id);
}

/// Porte, idade, capital, contato, matriz, MEI e as exclusões (clientes, outras campanhas e
/// "não contatar").
fn onde_empresa(q: &mut QueryBuilder<'_, Postgres>, f: &Filtros, campanha_id: i64) {
    onde_fase25(q, f);
    if !f.portes.is_empty() {
        q.push(" AND m.porte IN (");
        let mut s = q.separated(", ");
        for p in &f.portes {
            s.push_bind(p.clone());
        }
        q.push(")");
    }
    if let Some(a) = f.idade_min_anos.filter(|a| *a > 0) {
        q.push(" AND e.data_inicio <= CURRENT_DATE - (")
            .push_bind(a)
            .push(" * INTERVAL '1 year')");
    }
    if let Some(a) = f.idade_max_anos.filter(|a| *a > 0) {
        q.push(" AND e.data_inicio >= CURRENT_DATE - (")
            .push_bind(a)
            .push(" * INTERVAL '1 year')");
    }
    if let Some(c) = f.capital_min.filter(|c| *c > Decimal::ZERO) {
        q.push(" AND m.capital_social >= ").push_bind(c);
    }
    match f.contato.as_deref() {
        Some("telefone") => q.push(" AND (e.telefone1 IS NOT NULL OR e.telefone2 IS NOT NULL)"),
        Some("celular") => q.push(" AND (LENGTH(e.telefone1)=11 OR LENGTH(e.telefone2)=11)"),
        Some("email") => q.push(" AND e.email IS NOT NULL"),
        Some("qualquer") => q.push(
            " AND (e.email IS NOT NULL OR e.telefone1 IS NOT NULL OR e.telefone2 IS NOT NULL)",
        ),
        _ => q,
    };
    if f.so_matriz {
        q.push(" AND e.matriz");
    }
    if f.excluir_individual {
        q.push(" AND COALESCE(m.natureza_juridica, 0) <> 2135");
    }
    if f.so_condominios {
        q.push(" AND m.natureza_juridica = ")
            .push_bind(crate::campanha::filtros::CONDOMINIO_EDILICIO);
    }
    if f.excluir_clientes {
        q.push(" AND NOT EXISTS (SELECT 1 FROM empresa x WHERE x.cnpj=e.cnpj)");
    }
    if f.excluir_outras_campanhas {
        q.push(" AND NOT EXISTS (SELECT 1 FROM campanha_lead l WHERE l.cnpj=e.cnpj AND l.campanha_id<>")
            .push_bind(campanha_id)
            .push(")");
    }
    q.push(" AND NOT EXISTS (SELECT 1 FROM nao_contatar n WHERE n.cnpj=e.cnpj)");
    onde_bases(q, f);
}

/// [F25-R02] Capital máximo, estabelecimentos da empresa, naturezas jurídicas, bairros e o começo do CEP.
fn onde_fase25(q: &mut QueryBuilder<'_, Postgres>, f: &Filtros) {
    if let Some(c) = f.capital_max {
        q.push(" AND COALESCE(m.capital_social, 0) <= ")
            .push_bind(c);
    }
    let contar =
        " (SELECT count(*) FROM receita_estabelecimento x WHERE x.cnpj_basico = e.cnpj_basico)";
    if let Some(n) = f.estabelecimentos_min.filter(|n| *n > 1) {
        q.push(" AND")
            .push(contar)
            .push(" >= ")
            .push_bind(i64::from(n));
    }
    if let Some(n) = f.estabelecimentos_max.filter(|n| *n > 0) {
        q.push(" AND")
            .push(contar)
            .push(" <= ")
            .push_bind(i64::from(n));
    }
    let faixas: Vec<(i32, i32)> = crate::campanha::filtros::NATUREZAS
        .iter()
        .filter(|(c, _, _)| f.naturezas.iter().any(|n| n == c))
        .flat_map(|(_, _, f)| f.iter().copied())
        .collect();
    if !faixas.is_empty() {
        q.push(" AND (");
        for (i, (de, ate)) in faixas.iter().enumerate() {
            if i > 0 {
                q.push(" OR ");
            }
            q.push("m.natureza_juridica BETWEEN ")
                .push_bind(*de)
                .push(" AND ")
                .push_bind(*ate);
        }
        q.push(")");
    }
    if let Some(b) = &f.bairros {
        let lista: Vec<&str> = b
            .split(',')
            .map(str::trim)
            .filter(|x| x.len() >= 2)
            .take(10)
            .collect();
        if !lista.is_empty() {
            q.push(" AND (");
            for (i, bairro) in lista.iter().enumerate() {
                if i > 0 {
                    q.push(" OR ");
                }
                q.push("eng_norm(e.bairro) LIKE ")
                    .push_bind(db::padrao_like(bairro));
            }
            q.push(")");
        }
    }
    if let Some(cep) = &f.cep_prefixo {
        q.push(" AND e.cep LIKE ").push_bind(format!("{cep}%"));
    }
}

/// [F10-R05, F27-R06] A condição "a empresa aparece na base" (pela raiz do CNPJ; o Cadastur e o CNES, pelo
/// estabelecimento). Cada base tem o índice da raiz (migrações 0030, 0031 e 0032).
fn condicao_da_base(b: &str) -> Option<&'static str> {
    Some(match b {
        "sif" => "EXISTS (SELECT 1 FROM sif_estabelecimento x WHERE left(x.cnpj, 8) = left(e.cnpj, 8))",
        "rntrc" => "EXISTS (SELECT 1 FROM rntrc_transportador x WHERE left(x.cnpj, 8) = left(e.cnpj, 8))",
        "cadastur" => "EXISTS (SELECT 1 FROM cadastur_hospedagem x WHERE x.cnpj = e.cnpj)",
        "cnes_equip" => {
            "EXISTS (SELECT 1 FROM cnes_equipamento x WHERE x.cnpj = e.cnpj \
             OR left(x.cnpj_mantenedora, 8) = left(e.cnpj, 8))"
        }
        "cno" => {
            "EXISTS (SELECT 1 FROM obra_cno x WHERE x.situacao = 'ativa' \
             AND left(x.cnpj_responsavel, 8) = left(e.cnpj, 8))"
        }
        "pgfn" => "EXISTS (SELECT 1 FROM pgfn_divida x WHERE left(x.cnpj, 8) = left(e.cnpj, 8))",
        // a Semad guarda só o começo do CNPJ quando a camada arredonda o número: vale o que tem a raiz inteira
        "semad" => "EXISTS (SELECT 1 FROM semad_licenca x WHERE left(x.cnpj_prefixo, 8) = left(e.cnpj, 8) \
                    AND length(x.cnpj_prefixo) >= 8)",
        "ibama_ctf" => "EXISTS (SELECT 1 FROM ibama_ctf x WHERE left(x.cnpj, 8) = left(e.cnpj, 8))",
        "inep_escolas" => {
            "EXISTS (SELECT 1 FROM inep_escola x WHERE left(x.cnpj, 8) = left(e.cnpj, 8) \
             OR left(x.cnpj_mantenedora, 8) = left(e.cnpj, 8))"
        }
        _ => return None,
    })
}

/// [F10-R05] "Está na base" (em qualquer uma das escolhidas), [F27-R06] "não está na base" (em nenhuma) e as
/// empresas punidas fora.
fn onde_bases(q: &mut QueryBuilder<'_, Postgres>, f: &Filtros) {
    let condicoes: Vec<&str> = f.bases.iter().filter_map(|b| condicao_da_base(b)).collect();
    if !condicoes.is_empty() {
        q.push(" AND (").push(condicoes.join(" OR ")).push(")");
    }
    for c in f.fora_das_bases.iter().filter_map(|b| condicao_da_base(b)) {
        q.push(" AND NOT ").push(c);
    }
    if !f.manter_punidas {
        q.push(
            " AND NOT EXISTS (SELECT 1 FROM sancao s WHERE left(s.cnpj, 8) = left(e.cnpj, 8) \
             AND (s.inicio IS NULL OR s.inicio <= CURRENT_DATE) AND (s.fim IS NULL OR s.fim >= CURRENT_DATE))",
        );
    }
}

/// Uma empresa da amostra: CNPJ, razão social, fantasia, cidade, UF, CNAE e prioridade.
pub type LinhaDaAmostra = (
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    Option<String>,
    i64,
);

/// O público dos filtros na base da Receita (só leitura).
pub struct PublicoDaReceita;

impl PublicoDaReceita {
    /// Total, com telefone, com celular e com e-mail.
    pub async fn contar(db: &Db, f: &Filtros) -> Resultado<(i64, Decimal, Decimal, Decimal)> {
        let mut q = QueryBuilder::new(
            "SELECT COUNT(*), \
             COALESCE(SUM(CASE WHEN e.telefone1 IS NOT NULL OR e.telefone2 IS NOT NULL THEN 1 ELSE 0 END), 0)::numeric, \
             COALESCE(SUM(CASE WHEN LENGTH(e.telefone1)=11 OR LENGTH(e.telefone2)=11 THEN 1 ELSE 0 END), 0)::numeric, \
             COALESCE(SUM(CASE WHEN e.email IS NOT NULL THEN 1 ELSE 0 END), 0)::numeric",
        );
        q.push(FROM_BASE);
        onde(&mut q, f, 0);
        Ok(q.build_query_as().fetch_one(db).await?)
    }

    /// As 8 empresas de maior prioridade.
    pub async fn amostra(db: &Db, f: &Filtros) -> Resultado<Vec<LinhaDaAmostra>> {
        let mut q = QueryBuilder::new(format!(
            "SELECT e.cnpj, COALESCE(m.razao_social, ''), e.nome_fantasia, mu.nome, e.uf, c.descricao, {} AS p",
            sql_prioridade()
        ));
        q.push(FROM_BASE);
        q.push(" LEFT JOIN receita_municipio mu ON mu.codigo=e.municipio LEFT JOIN receita_cnae c ON c.codigo=e.cnae_principal ");
        onde(&mut q, f, 0);
        q.push(" ORDER BY p DESC LIMIT 8");
        Ok(q.build_query_as().fetch_all(db).await?)
    }

    /// [F25-R03] Uma página da lista da base (`ordem` é um texto fixo de `lista_base::ordenacao`).
    pub async fn pagina(
        db: &Db,
        f: &Filtros,
        ordem: &'static str,
        limite: i64,
        deslocamento: i64,
    ) -> Resultado<Vec<crate::campanha::lista_base::EmpresaDaBase>> {
        let mut q = QueryBuilder::new(format!(
            "SELECT e.cnpj, COALESCE(m.razao_social, '') AS razao_social, e.nome_fantasia, mu.nome AS cidade, e.uf, \
             e.bairro, c.descricao AS cnae, m.porte, m.capital_social::float8 AS capital, m.natureza_juridica, \
             e.data_inicio AS abertura, \
             (SELECT count(*) FROM receita_estabelecimento x WHERE x.cnpj_basico = e.cnpj_basico) AS estabelecimentos, \
             e.matriz, e.telefone1, e.telefone2, e.email, {} AS prioridade",
            sql_prioridade()
        ));
        q.push(FROM_BASE);
        q.push(" LEFT JOIN receita_municipio mu ON mu.codigo=e.municipio LEFT JOIN receita_cnae c ON c.codigo=e.cnae_principal ");
        onde(&mut q, f, 0);
        q.push(format!(" ORDER BY {ordem} LIMIT "))
            .push_bind(limite)
            .push(" OFFSET ")
            .push_bind(deslocamento);
        Ok(q.build_query_as().fetch_all(db).await?)
    }
}

// ===================================================================== campanhas

/// Todo o SQL das campanhas.
pub struct Campanhas;

impl Repositorio for Campanhas {
    type Entidade = Campanha;
    const TABELA: &'static str = "campanha";
    const NOME: &'static str = "Campanha";
    const APELIDO: &'static str = "c";
    const SELECT: &'static str = "SELECT c.id, c.codigo, c.nome, c.status, c.filtros, c.servico_id, s.nome AS servico_nome, \
        c.oferta, c.canais, c.tom, c.gancho, c.nota_minima, c.modelos, c.usar_ia_pesquisa, c.usar_ia_mensagens, c.piloto, \
        c.hipotese_id, h.codigo AS hipotese_codigo, c.segmento_id, c.amostra, c.meta_resposta_pct, c.meta_propostas, c.prazo, \
        c.concluida_em, c.criado_em, c.arquivado_em, c.cadencia, c.persona_id, pe.nome AS persona_nome \
        FROM campanha c LEFT JOIN servico_catalogo s ON s.id=c.servico_id LEFT JOIN hipotese h ON h.id=c.hipotese_id \
        LEFT JOIN persona pe ON pe.id=c.persona_id";
}

/// A campanha conferida, para gravar.
pub struct CampanhaNova<'a> {
    /// Nome.
    pub nome: &'a str,
    /// O público.
    pub filtros: &'a Filtros,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// O que está sendo oferecido.
    pub oferta: Option<String>,
    /// Canais.
    pub canais: &'a [Canal],
    /// Tom.
    pub tom: &'a str,
    /// Gancho.
    pub gancho: Option<String>,
    /// Nota mínima.
    pub nota_minima: Option<i32>,
    /// Modelos de mensagem por canal.
    pub modelos: Option<BTreeMap<String, ModeloMensagem>>,
    /// A IA lê a pesquisa.
    pub usar_ia_pesquisa: bool,
    /// A IA escreve as mensagens.
    pub usar_ia_mensagens: bool,
    /// É piloto.
    pub piloto: bool,
    /// Hipótese (id).
    pub hipotese_id: Option<i64>,
    /// Segmento (id).
    pub segmento_id: Option<i64>,
    /// Tamanho da amostra.
    pub amostra: Option<i32>,
    /// Meta de taxa de resposta (%)
    pub meta_resposta_pct: Option<i32>,
    /// Meta de propostas.
    pub meta_propostas: Option<i32>,
    /// Prazo do piloto.
    pub prazo: Option<chrono::NaiveDate>,
}

impl Campanhas {
    /// Grava a campanha nova (ativa); devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, codigo: &str, c: &CampanhaNova<'_>) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO campanha (codigo, nome, status, filtros, servico_id, oferta, canais, tom, gancho, nota_minima, \
             modelos, usar_ia_pesquisa, usar_ia_mensagens, piloto, hipotese_id, segmento_id, amostra, meta_resposta_pct, meta_propostas, prazo) \
             VALUES ($1, $2, 'ativa', $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19) RETURNING id",
        )
        .bind(codigo)
        .bind(c.nome)
        .bind(Json(c.filtros))
        .bind(c.servico_id)
        .bind(&c.oferta)
        .bind(Json(c.canais))
        .bind(c.tom)
        .bind(&c.gancho)
        .bind(c.nota_minima)
        .bind(c.modelos.as_ref().map(Json))
        .bind(c.usar_ia_pesquisa)
        .bind(c.usar_ia_mensagens)
        .bind(c.piloto)
        .bind(c.hipotese_id)
        .bind(c.segmento_id)
        .bind(c.amostra)
        .bind(c.meta_resposta_pct)
        .bind(c.meta_propostas)
        .bind(c.prazo)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava a cadência de toques.
    /// Troca a persona da campanha (vazio = sem persona).
    pub async fn gravar_persona(
        tx: &mut Tx<'_>,
        id: i64,
        persona_id: Option<i64>,
    ) -> Resultado<()> {
        sqlx::query("UPDATE campanha SET persona_id=$1 WHERE id=$2")
            .bind(persona_id)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Grava a cadência da campanha.
    pub async fn gravar_cadencia(
        tx: &mut Tx<'_>,
        id: i64,
        l: &[crate::campanha::cadencia::PassoCadencia],
    ) -> Resultado<()> {
        sqlx::query("UPDATE campanha SET cadencia=$1 WHERE id=$2")
            .bind(Json(l))
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Troca o que se edita (os filtros, o piloto e a amostra não mudam).
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, c: &CampanhaNova<'_>) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha SET nome=$1, servico_id=$2, oferta=$3, canais=$4, tom=$5, gancho=$6, nota_minima=$7, modelos=$8, \
             usar_ia_pesquisa=$9, usar_ia_mensagens=$10, meta_resposta_pct=COALESCE($11, meta_resposta_pct), \
             meta_propostas=COALESCE($12, meta_propostas), prazo=COALESCE($13, prazo) WHERE id=$14",
        )
        .bind(c.nome)
        .bind(c.servico_id)
        .bind(&c.oferta)
        .bind(Json(c.canais))
        .bind(c.tom)
        .bind(&c.gancho)
        .bind(c.nota_minima)
        .bind(c.modelos.as_ref().map(Json))
        .bind(c.usar_ia_pesquisa)
        .bind(c.usar_ia_mensagens)
        .bind(c.meta_resposta_pct)
        .bind(c.meta_propostas)
        .bind(c.prazo)
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Gera os leads da campanha pelos filtros (sorteia `amostra` no piloto); devolve quantos.
    pub async fn gerar_leads(
        tx: &mut Tx<'_>,
        campanha_id: i64,
        f: &Filtros,
        amostra: Option<i64>,
    ) -> Resultado<u64> {
        let mut q = QueryBuilder::new(
            "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, nome_fantasia, cnae, cnae_descricao, \
             endereco, bairro, cep, cidade, uf, porte, capital_social, data_abertura, matriz, telefone1, telefone2, email, \
             socios, prioridade, etapa) SELECT ",
        );
        q.push_bind(campanha_id);
        q.push(format!(
            ", e.cnpj, COALESCE(m.razao_social, e.nome_fantasia, e.cnpj), e.nome_fantasia, e.cnae_principal, COALESCE(c.descricao, co.descricao), \
             NULLIF(CONCAT_WS(', ', NULLIF(TRIM(CONCAT_WS(' ', e.tipo_logradouro, e.logradouro)), ''), e.numero, e.complemento), ''), \
             e.bairro, e.cep, mu.nome, e.uf, m.porte, m.capital_social, e.data_inicio, e.matriz, e.telefone1, e.telefone2, e.email, \
             (SELECT jsonb_agg(jsonb_build_object('nome', s.nome, 'qualificacao', s.qualificacao, 'tipo', s.tipo)) \
                FROM receita_socio s WHERE s.cnpj_basico=e.cnpj_basico), \
             {}, 'novo'",
            sql_prioridade()
        ));
        q.push(FROM_BASE);
        q.push(" LEFT JOIN receita_cnae c ON c.codigo=e.cnae_principal LEFT JOIN cnae co ON co.codigo=e.cnae_principal \
                LEFT JOIN receita_municipio mu ON mu.codigo=e.municipio ");
        onde(&mut q, f, campanha_id);
        if let Some(n) = amostra {
            q.push(" ORDER BY random() LIMIT ").push_bind(n);
        }
        q.push(" ON CONFLICT DO NOTHING");
        let r = q.build().execute(&mut **tx).await?;
        Ok(r.rows_affected())
    }

    /// Grava a situação (concluída ganha a data).
    pub async fn gravar_status(tx: &mut Tx<'_>, id: i64, status: StatusCampanha) -> Resultado<()> {
        sqlx::query("UPDATE campanha SET status=$1, concluida_em=CASE WHEN $2 THEN LOCALTIMESTAMP(3) ELSE NULL END WHERE id=$3")
            .bind(status.as_str())
            .bind(status == StatusCampanha::Concluida)
            .bind(id)
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// Arquiva (e conclui).
    pub async fn marcar_arquivada(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
        sqlx::query(
            "UPDATE campanha SET arquivado_em=LOCALTIMESTAMP(3), status='concluida' WHERE id=$1",
        )
        .bind(id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Os números dos leads da campanha (a nota mínima marca os que ficaram abaixo).
    pub async fn numeros(db: &Db, id: i64, nota_minima: i32) -> Resultado<Numeros> {
        Ok(sqlx::query_as(
            "SELECT COUNT(*) AS total, \
             CAST(COALESCE(SUM(CASE WHEN etapa='novo' THEN 1 ELSE 0 END),0) AS BIGINT) AS novo, \
             CAST(COALESCE(SUM(CASE WHEN etapa='pesquisando' THEN 1 ELSE 0 END),0) AS BIGINT) AS pesquisando, \
             CAST(COALESCE(SUM(CASE WHEN etapa='pesquisado' THEN 1 ELSE 0 END),0) AS BIGINT) AS pesquisado, \
             CAST(COALESCE(SUM(CASE WHEN etapa='mensagens' THEN 1 ELSE 0 END),0) AS BIGINT) AS mensagens, \
             CAST(COALESCE(SUM(CASE WHEN etapa='aprovado' THEN 1 ELSE 0 END),0) AS BIGINT) AS aprovado, \
             CAST(COALESCE(SUM(CASE WHEN etapa='contatado' THEN 1 ELSE 0 END),0) AS BIGINT) AS contatado, \
             CAST(COALESCE(SUM(CASE WHEN etapa='convertido' THEN 1 ELSE 0 END),0) AS BIGINT) AS convertido, \
             CAST(COALESCE(SUM(CASE WHEN etapa='descartado' THEN 1 ELSE 0 END),0) AS BIGINT) AS descartado, \
             CAST(COALESCE(SUM(CASE WHEN erro IS NOT NULL AND tentativas>=3 AND etapa IN ('novo','pesquisado') THEN 1 ELSE 0 END),0) AS BIGINT) AS com_erro, \
             CAST(COALESCE(SUM(CASE WHEN etapa='pesquisado' AND nota < $2 THEN 1 ELSE 0 END),0) AS BIGINT) AS abaixo_nota, \
             CAST(AVG(nota) AS DOUBLE PRECISION) AS nota_media, \
             CAST(COALESCE(SUM(CASE WHEN validado_em IS NOT NULL THEN 1 ELSE 0 END),0) AS BIGINT) AS validados, \
             CAST(COALESCE(SUM(CASE WHEN validacao='confirmado' THEN 1 ELSE 0 END),0) AS BIGINT) AS val_confirmado, \
             CAST(COALESCE(SUM(CASE WHEN validacao='divergente' THEN 1 ELSE 0 END),0) AS BIGINT) AS val_divergente, \
             CAST(COALESCE(SUM(CASE WHEN validacao='sem_confirmacao' THEN 1 ELSE 0 END),0) AS BIGINT) AS val_sem_confirmacao, \
             CAST(COALESCE(SUM(CASE WHEN validacao IN ('problema','fechada') THEN 1 ELSE 0 END),0) AS BIGINT) AS val_problema \
             FROM campanha_lead WHERE campanha_id=$1",
        )
        .bind(id)
        .bind(nota_minima)
        .fetch_one(db)
        .await?)
    }

    /// As campanhas com filtro (até 200), as ativas primeiro.
    pub async fn listar(db: &Db, f: &FiltroCampanha) -> Resultado<Vec<Campanha>> {
        let mut q = QueryBuilder::new(Self::SELECT);
        q.push(" WHERE 1=1");
        if !f.incluir_arquivadas {
            q.push(" AND c.arquivado_em IS NULL");
        }
        if let Some(s) = f.status {
            q.push(" AND c.status=").push_bind(s.as_str());
        }
        q.push(" ORDER BY c.status='ativa' DESC, c.id DESC LIMIT 200");
        Ok(q.build_query_as().fetch_all(db).await?)
    }
}
