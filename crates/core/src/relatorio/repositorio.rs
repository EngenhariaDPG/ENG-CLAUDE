//! Todo o SQL do relatório de funcionamento (fase 26). Só leitura: contagens, datas e cruzamentos medidos no banco.
//! Nenhuma consulta devolve dado de cliente (nome, CNPJ, telefone): só números e as mensagens de erro gravadas.
//!
//! As consultas que podem ser pesadas (os cruzamentos com a base da Receita) usam uma amostra (`AMOSTRA` linhas da
//! base de origem) e o índice da raiz do CNPJ (`ix_re_basico`).

use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use sqlx::FromRow;

/// Linhas da base de origem olhadas em cada cruzamento.
pub const AMOSTRA: i64 = 5000;

/// A importação da Receita de uma UF.
#[derive(Debug, Clone, FromRow)]
pub struct ReceitaUf {
    /// UF.
    pub uf: String,
    /// Mês do arquivo da Receita ("2026-11").
    pub mes: String,
    /// Estabelecimentos importados.
    pub estabelecimentos: i32,
    /// Quando.
    pub importado_em: NaiveDateTime,
}

/// As contagens das bases de apoio e das telas (uma consulta só, com subconsultas).
#[derive(Debug, Clone, Default, FromRow)]
pub struct Contagens {
    /// CNAEs na tabela de CNAE.
    pub cnae: i64,
    /// Municípios na tabela de municípios.
    pub municipios: i64,
    /// Municípios com o código da Receita.
    pub municipios_com_codigo_receita: i64,
    /// Setores ativos.
    pub setores: i64,
    /// Setores ativos sem nenhum CNAE.
    pub setores_sem_cnae: i64,
    /// CNAEs da tabela da Receita.
    pub receita_cnae: i64,
    /// Municípios da tabela da Receita.
    pub receita_municipio: i64,
    /// Endereços já procurados no mapa.
    pub enderecos: i64,
    /// Endereços achados.
    pub enderecos_achados: i64,
    /// Estabelecimentos de saúde guardados (CNES por município).
    pub cnes_estabelecimentos: i64,
    /// Editais guardados.
    pub editais: i64,
    /// O edital mais novo achado.
    pub edital_mais_novo: Option<NaiveDateTime>,
    /// Fontes de notícia ativas do radar.
    pub radar_fontes: i64,
    /// A notícia mais nova coletada.
    pub noticia_mais_nova: Option<NaiveDateTime>,
    /// Obras do CNO guardadas.
    pub obras: i64,
    /// Obras com o CNPJ do responsável.
    pub obras_com_cnpj: i64,
    /// A obra mais nova achada.
    pub obra_mais_nova: Option<NaiveDateTime>,
    /// Empresas do CRM (não arquivadas).
    pub empresas: i64,
    /// Empresas com CNPJ.
    pub empresas_com_cnpj: i64,
    /// Empresas com o município do IBGE.
    pub empresas_com_municipio: i64,
    /// Empresas com setor.
    pub empresas_com_setor: i64,
    /// Leads das campanhas.
    pub leads: i64,
    /// Raio-X gravados.
    pub raio_x: i64,
    /// Raio-X dos últimos 90 dias.
    pub raio_x_90_dias: i64,
}

/// Um cruzamento medido: quantas linhas da origem foram olhadas e quantas acharam par.
#[derive(Debug, Clone, Copy, Default, FromRow)]
pub struct Cruzamento {
    /// Linhas olhadas.
    pub olhados: i64,
    /// Linhas que acharam par.
    pub achados: i64,
}

/// Como as consultas de uma fonte terminaram.
#[derive(Debug, Clone, FromRow)]
pub struct UsoDaFonte {
    /// Fonte ("licitacoes", "maps").
    pub fonte: String,
    /// ok, nada, falhou, bloqueado, pulado.
    pub situacao: String,
    /// Quantas vezes.
    pub vezes: i64,
}

/// A mensagem de falha mais comum de uma fonte.
#[derive(Debug, Clone, FromRow)]
pub struct FalhaComum {
    /// Fonte.
    pub fonte: String,
    /// A mensagem gravada.
    pub detalhe: String,
    /// Quantas vezes.
    pub vezes: i64,
}

/// As consultas do relatório.
pub struct Relatorios;

impl Relatorios {
    /// [F26-R02] A versão do PostgreSQL e o tamanho do banco em bytes.
    pub async fn banco(db: &Db) -> Resultado<(String, i64)> {
        Ok(sqlx::query_as(
            "SELECT current_setting('server_version'), pg_database_size(current_database())",
        )
        .fetch_one(db)
        .await?)
    }

    /// [F26-R02] As maiores tabelas (nome e bytes, com os índices).
    pub async fn maiores_tabelas(db: &Db, quantas: i64) -> Resultado<Vec<(String, i64)>> {
        Ok(sqlx::query_as(
            "SELECT n.nspname || '.' || c.relname, pg_total_relation_size(c.oid) \
             FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
             WHERE c.relkind = 'r' AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
             ORDER BY 2 DESC LIMIT $1",
        )
        .bind(quantas)
        .fetch_all(db)
        .await?)
    }

    /// [F26-R03] A base da Receita importada, por UF.
    pub async fn receita_por_uf(db: &Db) -> Resultado<Vec<ReceitaUf>> {
        Ok(sqlx::query_as(
            "SELECT uf, mes, estabelecimentos, importado_em FROM receita_importacao ORDER BY uf",
        )
        .fetch_all(db)
        .await?)
    }

    /// [F26-R03] As contagens das bases de apoio, das telas e do CRM.
    pub async fn contagens(db: &Db) -> Resultado<Contagens> {
        Ok(sqlx::query_as(
            "SELECT \
               (SELECT count(*) FROM cnae) AS cnae, \
               (SELECT count(*) FROM municipio) AS municipios, \
               (SELECT count(*) FROM municipio WHERE codigo_receita IS NOT NULL) AS municipios_com_codigo_receita, \
               (SELECT count(*) FROM setor WHERE arquivado_em IS NULL) AS setores, \
               (SELECT count(*) FROM setor s WHERE s.arquivado_em IS NULL \
                  AND NOT EXISTS (SELECT 1 FROM setor_cnae c WHERE c.setor_id = s.id)) AS setores_sem_cnae, \
               (SELECT count(*) FROM receita_cnae) AS receita_cnae, \
               (SELECT count(*) FROM receita_municipio) AS receita_municipio, \
               (SELECT count(*) FROM local_endereco) AS enderecos, \
               (SELECT count(*) FROM local_endereco WHERE achado) AS enderecos_achados, \
               (SELECT count(*) FROM cnes_estabelecimento) AS cnes_estabelecimentos, \
               (SELECT count(*) FROM edital) AS editais, \
               (SELECT max(encontrado_em) FROM edital) AS edital_mais_novo, \
               (SELECT count(*) FROM radar_fonte WHERE ativo AND arquivado_em IS NULL) AS radar_fontes, \
               (SELECT max(coletada_em) FROM radar_noticia) AS noticia_mais_nova, \
               (SELECT count(*) FROM obra_cno) AS obras, \
               (SELECT count(*) FROM obra_cno WHERE cnpj_responsavel IS NOT NULL) AS obras_com_cnpj, \
               (SELECT max(encontrada_em) FROM obra_cno) AS obra_mais_nova, \
               (SELECT count(*) FROM empresa WHERE arquivado_em IS NULL) AS empresas, \
               (SELECT count(*) FROM empresa WHERE arquivado_em IS NULL AND cnpj IS NOT NULL AND cnpj <> '') AS empresas_com_cnpj, \
               (SELECT count(*) FROM empresa WHERE arquivado_em IS NULL AND municipio_ibge IS NOT NULL) AS empresas_com_municipio, \
               (SELECT count(*) FROM empresa WHERE arquivado_em IS NULL AND setor_id IS NOT NULL) AS empresas_com_setor, \
               (SELECT count(*) FROM campanha_lead) AS leads, \
               (SELECT count(*) FROM raio_x) AS raio_x, \
               (SELECT count(*) FROM raio_x WHERE gerado_em > now() - interval '90 days') AS raio_x_90_dias",
        )
        .fetch_one(db)
        .await?)
    }

    /// [F26-R04] Os municípios da base da Receita que têm o código do IBGE na tabela de municípios.
    pub async fn municipios_da_receita(db: &Db) -> Resultado<Cruzamento> {
        Ok(sqlx::query_as(
            "SELECT count(*) AS olhados, count(m.codigo_ibge) AS achados \
             FROM (SELECT DISTINCT municipio FROM receita_estabelecimento) e \
             LEFT JOIN municipio m ON m.codigo_receita = e.municipio",
        )
        .fetch_one(db)
        .await?)
    }

    /// [F26-R04] Os CNAEs principais da base da Receita que estão na tabela de CNAE.
    pub async fn cnaes_da_receita(db: &Db) -> Resultado<Cruzamento> {
        Ok(sqlx::query_as(
            "SELECT count(*) AS olhados, count(c.codigo) AS achados \
             FROM (SELECT DISTINCT cnae_principal FROM receita_estabelecimento WHERE cnae_principal IS NOT NULL) e \
             LEFT JOIN cnae c ON c.codigo = e.cnae_principal",
        )
        .fetch_one(db)
        .await?)
    }

    /// [F26-R04] As obras do CNO com CNPJ cuja raiz está na base da Receita (amostra).
    pub async fn obras_na_receita(db: &Db) -> Resultado<Cruzamento> {
        Self::raizes_na_receita(
            db,
            "SELECT cnpj_responsavel AS cnpj FROM obra_cno WHERE cnpj_responsavel IS NOT NULL",
        )
        .await
    }

    /// [F26-R04] As empresas do CRM com CNPJ cuja raiz está na base da Receita (amostra).
    pub async fn empresas_na_receita(db: &Db) -> Resultado<Cruzamento> {
        Self::raizes_na_receita(
            db,
            "SELECT regexp_replace(cnpj, '[^0-9]', '', 'g') AS cnpj FROM empresa \
             WHERE arquivado_em IS NULL AND cnpj IS NOT NULL AND cnpj <> ''",
        )
        .await
    }

    /// [F26-R04] As linhas de uma base pública cuja raiz do CNPJ está na base da Receita (amostra). `base` é o
    /// código da lista do relatório; só as UFs da Receita entram quando a base tem a coluna `uf`.
    pub async fn base_na_receita(db: &Db, base: &str) -> Resultado<Option<Cruzamento>> {
        let origem = match base {
            "pgfn" => "SELECT cnpj FROM pgfn_divida",
            "sif" => "SELECT cnpj FROM sif_estabelecimento WHERE uf IN (SELECT uf FROM receita_importacao)",
            // a Semad é só de MG: sem MG na Receita, não há o que cruzar
            "semad" => "SELECT cnpj_prefixo AS cnpj FROM semad_licenca \
                        WHERE EXISTS (SELECT 1 FROM receita_importacao WHERE uf = 'MG')",
            "sancoes" => "SELECT cnpj FROM sancao",
            "rntrc" => "SELECT cnpj FROM rntrc_transportador WHERE uf IN (SELECT uf FROM receita_importacao)",
            "cadastur" => "SELECT cnpj FROM cadastur_hospedagem WHERE uf IN (SELECT uf FROM receita_importacao)",
            "cnes_equip" => "SELECT cnpj FROM cnes_equipamento WHERE uf IN (SELECT uf FROM receita_importacao)",
            "ibama_ctf" => "SELECT cnpj FROM ibama_ctf WHERE uf IN (SELECT uf FROM receita_importacao)",
            "inep_escolas" => "SELECT coalesce(cnpj, cnpj_mantenedora) AS cnpj FROM inep_escola \
                               WHERE uf IN (SELECT uf FROM receita_importacao)",
            "cat" => "SELECT cnpj FROM cat_acidente",
            _ => return Ok(None),
        };
        Ok(Some(Self::raizes_na_receita(db, origem).await?))
    }

    /// Quantas linhas da consulta `origem` (com a coluna `cnpj`) têm a raiz do CNPJ na base da Receita. Olha no
    /// máximo `AMOSTRA` linhas com CNPJ válido (8 algarismos ou mais).
    async fn raizes_na_receita(db: &Db, origem: &str) -> Resultado<Cruzamento> {
        let sql = format!(
            "WITH o AS (SELECT left(cnpj, 8)::int AS raiz FROM ({origem}) b \
                        WHERE cnpj ~ '^[0-9]{{8}}' LIMIT {AMOSTRA}) \
             SELECT count(*) AS olhados, \
                    count(*) FILTER (WHERE EXISTS (SELECT 1 FROM receita_estabelecimento r \
                                                   WHERE r.cnpj_basico = o.raiz)) AS achados \
             FROM o"
        );
        Ok(sqlx::query_as(&sql).fetch_one(db).await?)
    }

    /// [F26-R04] Os municípios da RAIS/Caged e das CAT que estão na tabela de municípios (código de 6 algarismos).
    pub async fn municipios_do_emprego(db: &Db) -> Resultado<Cruzamento> {
        Ok(sqlx::query_as(
            "SELECT count(*) AS olhados, \
                    count(*) FILTER (WHERE EXISTS (SELECT 1 FROM municipio m WHERE m.codigo_ibge / 10 = e.municipio)) AS achados \
             FROM (SELECT municipio FROM setor_emprego UNION SELECT municipio FROM cat_acidente) e",
        )
        .fetch_one(db)
        .await?)
    }

    /// [F26-R05] Como as consultas de cada fonte terminaram nos Raio-X dos últimos `dias`.
    pub async fn uso_das_fontes(db: &Db, dias: i32) -> Resultado<Vec<UsoDaFonte>> {
        Ok(sqlx::query_as(
            "SELECT c->>'fonte' AS fonte, coalesce(c->>'situacao', '') AS situacao, count(*) AS vezes \
             FROM raio_x r, jsonb_array_elements(coalesce(r.dados->'consultas', '[]'::jsonb)) c \
             WHERE r.gerado_em > now() - make_interval(days => $1) AND c ? 'fonte' \
             GROUP BY 1, 2 ORDER BY 1, 2",
        )
        .bind(dias)
        .fetch_all(db)
        .await?)
    }

    /// [F26-R05] A mensagem mais comum das consultas que falharam ou foram bloqueadas, por fonte.
    pub async fn falhas_comuns(db: &Db, dias: i32) -> Resultado<Vec<FalhaComum>> {
        Ok(sqlx::query_as(
            "SELECT DISTINCT ON (fonte) fonte, detalhe, vezes FROM ( \
               SELECT c->>'fonte' AS fonte, coalesce(c->>'detalhe', '') AS detalhe, count(*) AS vezes \
               FROM raio_x r, jsonb_array_elements(coalesce(r.dados->'consultas', '[]'::jsonb)) c \
               WHERE r.gerado_em > now() - make_interval(days => $1) \
                 AND c->>'situacao' IN ('falhou', 'bloqueado') AND c ? 'fonte' \
               GROUP BY 1, 2) x \
             ORDER BY fonte, vezes DESC",
        )
        .bind(dias)
        .fetch_all(db)
        .await?)
    }

    /// [F26-R05] As páginas lidas pela busca na internet nos Raio-X dos últimos `dias`, por tipo (site, busca).
    pub async fn paginas_por_tipo(db: &Db, dias: i32) -> Resultado<Vec<(String, i64)>> {
        Ok(sqlx::query_as(
            "SELECT coalesce(f->>'tipo', '?'), count(*) \
             FROM raio_x r, jsonb_array_elements(CASE WHEN jsonb_typeof(r.fontes) = 'array' THEN r.fontes ELSE '[]'::jsonb END) f \
             WHERE r.gerado_em > now() - make_interval(days => $1) GROUP BY 1 ORDER BY 2 DESC",
        )
        .bind(dias)
        .fetch_all(db)
        .await?)
    }

    /// [F26-R05] Os leads pesquisados pela fila nos últimos `dias`, os que ficaram com erro e o erro mais comum.
    pub async fn erros_da_fila(db: &Db, dias: i32) -> Resultado<(i64, i64, Option<String>)> {
        Ok(sqlx::query_as(
            "SELECT count(*), count(*) FILTER (WHERE erro IS NOT NULL AND erro <> ''), \
                    (SELECT erro FROM campanha_lead WHERE erro IS NOT NULL AND erro <> '' \
                       AND pesquisado_em > now() - make_interval(days => $1) \
                     GROUP BY erro ORDER BY count(*) DESC LIMIT 1) \
             FROM campanha_lead WHERE pesquisado_em > now() - make_interval(days => $1)",
        )
        .bind(dias)
        .fetch_one(db)
        .await?)
    }

    /// [F26-R06] A empresa de teste na base da Receita: razão social, fantasia, cidade, UF, CNAE, endereço, bairro e
    /// CEP. `None` quando o CNPJ não está na base importada.
    pub async fn empresa_de_teste(db: &Db, cnpj: &str) -> Resultado<Option<EmpresaDeTeste>> {
        Ok(sqlx::query_as(
            "SELECT coalesce(re.razao_social, '') AS razao_social, e.nome_fantasia, m.nome AS cidade, e.uf, \
                    e.cnae_principal AS cnae, \
                    nullif(trim(concat_ws(' ', e.tipo_logradouro, e.logradouro, e.numero)), '') AS endereco, \
                    e.bairro, e.cep \
             FROM receita_estabelecimento e \
             LEFT JOIN receita_empresa re ON re.cnpj_basico = e.cnpj_basico \
             LEFT JOIN receita_municipio m ON m.codigo = e.municipio \
             WHERE e.cnpj = $1",
        )
        .bind(cnpj)
        .fetch_optional(db)
        .await?)
    }
}

/// A empresa de teste lida da base da Receita.
#[derive(Debug, Clone, FromRow)]
pub struct EmpresaDeTeste {
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// Cidade (nome da Receita).
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// CNAE principal.
    pub cnae: Option<i32>,
    /// Rua e número.
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// CEP.
    pub cep: Option<String>,
}
