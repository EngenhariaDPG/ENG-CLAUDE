//! Repositório dos documentos: todo o SQL de `documento.documento` e `documento.revisao`. As outras
//! áreas (cliente, contrato, OS, orçamento) só são lidas, para mostrar de quem é o documento.

use crate::modelo::{AlvoDocumento, DadosDocumento};
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use serde::Serialize;
use ts_rs::TS;

/// Um documento como está no banco, com a revisão que vale e de quem é.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Linha {
    /// Id.
    pub id: i64,
    /// Código (DOC-2026-0001).
    pub codigo: String,
    tipo: String,
    titulo: String,
    numero: Option<String>,
    emitido_em: Option<NaiveDate>,
    /// Vale até.
    pub validade: Option<NaiveDate>,
    alvo: String,
    alvo_id: Option<i64>,
    observacoes: Option<String>,
    /// Arquivado em.
    pub arquivado_em: Option<NaiveDateTime>,
    /// Atualizado em.
    pub atualizado_em: NaiveDateTime,
    /// "CTR-2026-0003 · Condomínio Exemplo", "Condomínio Exemplo"… (vazio para a empresa).
    pub alvo_nome: Option<String>,
    /// O cliente dono (o próprio, ou o do contrato, da OS, do orçamento ou do projeto).
    pub parceiro_id: Option<i64>,
    /// O projeto (o próprio, ou o do contrato, da OS ou do orçamento que estão nele; 1.2).
    pub projeto_id: Option<i64>,
    /// Quantas revisões.
    pub revisoes: i64,
    /// O nome do arquivo da revisão que vale.
    pub arquivo: Option<String>,
    /// A extensão da revisão que vale.
    pub extensao: Option<String>,
}

impl Linha {
    /// A ficha.
    pub fn dados(&self) -> Resultado<DadosDocumento> {
        Ok(DadosDocumento {
            tipo: self.tipo.clone(),
            titulo: self.titulo.clone(),
            numero: self.numero.clone(),
            emitido_em: self.emitido_em,
            validade: self.validade,
            alvo: AlvoDocumento::de_texto(&self.alvo)?,
            alvo_id: self.alvo_id,
            observacoes: self.observacoes.clone(),
        })
    }
}

/// Uma revisão do arquivo.
#[derive(Debug, Clone, Serialize, TS, sqlx::FromRow, PartialEq)]
#[ts(rename = "RevisaoDocumento")]
pub struct Revisao {
    /// Id.
    pub id: i64,
    /// Número (1, 2, 3…; a maior é a que vale).
    pub revisao: i32,
    /// O SHA-256 do arquivo no cofre.
    pub sha256: String,
    /// A extensão.
    pub extensao: String,
    /// O nome original do arquivo.
    pub nome_arquivo: String,
    /// Tamanho em bytes.
    pub tamanho: i64,
    /// O que mudou nesta revisão.
    pub observacao: Option<String>,
    /// Quando foi anexada.
    pub criado_em: NaiveDateTime,
}

/// O que se grava de uma revisão nova.
#[derive(Debug, Clone, Serialize)]
pub struct NovaRevisao {
    /// O SHA-256 do arquivo no cofre.
    pub sha256: String,
    /// A extensão.
    pub extensao: String,
    /// O nome original.
    pub nome_arquivo: String,
    /// Tamanho em bytes.
    pub tamanho: i64,
    /// O que mudou.
    pub observacao: Option<String>,
}

/// Os filtros da lista.
#[derive(Debug, Clone, Default)]
pub struct Filtro<'a> {
    /// Parte do título, do número, do código ou de quem é.
    pub busca: Option<&'a str>,
    /// Um tipo.
    pub tipo: Option<&'a str>,
    /// De quem (com `alvo_id`).
    pub alvo: Option<&'a str>,
    /// O id de quem.
    pub alvo_id: Option<i64>,
    /// Tudo do cliente: os dele e os dos seus contratos, OS e orçamentos.
    pub parceiro_id: Option<i64>,
    /// Tudo do projeto: os dele e os dos seus contratos, OS e orçamentos (1.2).
    pub projeto_id: Option<i64>,
    /// Só os que vencem até este dia (vencidos e vencendo).
    pub vence_ate: Option<NaiveDate>,
    /// Mostrar os arquivados (só eles).
    pub arquivados: bool,
}

const SELECT: &str =
    "SELECT d.id, d.codigo, d.tipo, d.titulo, d.numero, d.emitido_em, d.validade, d.alvo, \
    d.alvo_id, d.observacoes, d.arquivado_em, d.atualizado_em, \
    CASE d.alvo WHEN 'parceiro' THEN coalesce(p.nome_fantasia, p.nome) \
      WHEN 'contrato' THEN c.codigo || ' · ' || coalesce(pc.nome_fantasia, pc.nome) \
      WHEN 'os' THEN o.codigo || ' · ' || o.titulo \
      WHEN 'orcamento' THEN x.codigo || ' · ' || x.titulo \
      WHEN 'projeto' THEN j.codigo || ' · ' || j.titulo \
      WHEN 'equipamento' THEN q.codigo || ' · ' || q.identificacao END AS alvo_nome, \
    coalesce(p.id, c.parceiro_id, o.parceiro_id, x.parceiro_id, j.parceiro_id, q.parceiro_id) AS parceiro_id, \
    coalesce(CASE WHEN d.alvo = 'projeto' THEN d.alvo_id END, \
      (SELECT m.projeto_id FROM projeto.membro m WHERE m.tipo = d.alvo AND m.id = d.alvo_id LIMIT 1)) AS projeto_id, \
    (SELECT count(*) FROM documento.revisao r WHERE r.documento_id = d.id) AS revisoes, \
    u.nome_arquivo AS arquivo, u.extensao \
    FROM documento.documento d \
    LEFT JOIN cadastro.parceiro p ON d.alvo = 'parceiro' AND p.id = d.alvo_id \
    LEFT JOIN contrato.contrato c ON d.alvo = 'contrato' AND c.id = d.alvo_id \
    LEFT JOIN cadastro.parceiro pc ON pc.id = c.parceiro_id \
    LEFT JOIN os.ordem o ON d.alvo = 'os' AND o.id = d.alvo_id \
    LEFT JOIN orcamento.orcamento x ON d.alvo = 'orcamento' AND x.id = d.alvo_id \
    LEFT JOIN projeto.projeto j ON d.alvo = 'projeto' AND j.id = d.alvo_id \
    LEFT JOIN equipamento.equipamento q ON d.alvo = 'equipamento' AND q.id = d.alvo_id \
    LEFT JOIN LATERAL (SELECT r.nome_arquivo, r.extensao FROM documento.revisao r \
      WHERE r.documento_id = d.id ORDER BY r.revisao DESC LIMIT 1) u ON true";

/// Todo o SQL dos documentos.
pub struct Documentos;

impl Documentos {
    /// Os documentos (até 1000): os que vencem primeiro no alto, os sem validade no fim.
    pub async fn listar(db: &Db, f: &Filtro<'_>) -> Resultado<Vec<Linha>> {
        let busca = f.busca.map(str::trim).filter(|b| !b.is_empty());
        Ok(sqlx::query_as(&format!(
            "SELECT * FROM ({SELECT}) d WHERE (d.arquivado_em IS NOT NULL) = $1 \
               AND ($2::text IS NULL OR d.tipo = $2) \
               AND ($3::text IS NULL OR d.alvo = $3) \
               AND ($4::bigint IS NULL OR d.alvo_id = $4) \
               AND ($5::bigint IS NULL OR d.parceiro_id = $5) \
               AND ($6::date IS NULL OR d.validade <= $6) \
               AND ($8::bigint IS NULL OR d.projeto_id = $8) \
               AND ($7::text IS NULL OR eng_norm(d.titulo) LIKE '%' || eng_norm($7) || '%' \
                    OR eng_norm(coalesce(d.numero, '')) LIKE '%' || eng_norm($7) || '%' \
                    OR upper(d.codigo) LIKE '%' || upper($7) || '%' \
                    OR eng_norm(coalesce(d.alvo_nome, '')) LIKE '%' || eng_norm($7) || '%' \
                    OR eng_norm(coalesce(d.arquivo, '')) LIKE '%' || eng_norm($7) || '%') \
             ORDER BY d.validade NULLS LAST, d.atualizado_em DESC LIMIT 1000"
        ))
        .bind(f.arquivados)
        .bind(f.tipo)
        .bind(f.alvo)
        .bind(f.alvo_id)
        .bind(f.parceiro_id)
        .bind(f.vence_ate)
        .bind(busca)
        .bind(f.projeto_id)
        .fetch_all(db)
        .await?)
    }

    /// O documento `id`.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<Linha> {
        sqlx::query_as(&format!("{SELECT} WHERE d.id=$1"))
            .bind(id)
            .fetch_optional(db)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Documento".into()))
    }

    /// O documento `id` travado até o fim da transação (só a ficha).
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<Linha> {
        sqlx::query_as(&format!("{SELECT} WHERE d.id=$1 FOR UPDATE OF d"))
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Erro::NaoEncontrado("Documento".into()))
    }

    /// O cliente, contrato, OS ou orçamento existe.
    pub async fn alvo_existe(tx: &mut Tx<'_>, alvo: AlvoDocumento, id: i64) -> Resultado<bool> {
        let tabela = match alvo {
            AlvoDocumento::Empresa => return Ok(true),
            AlvoDocumento::Parceiro => "cadastro.parceiro",
            AlvoDocumento::Contrato => "contrato.contrato",
            AlvoDocumento::Os => "os.ordem",
            AlvoDocumento::Orcamento => "orcamento.orcamento",
            AlvoDocumento::Projeto => "projeto.projeto",
            AlvoDocumento::Equipamento => "equipamento.equipamento",
        };
        Ok(sqlx::query_scalar::<_, bool>(&format!(
            "SELECT EXISTS (SELECT 1 FROM {tabela} WHERE id=$1)"
        ))
        .bind(id)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Grava a ficha nova; devolve o id.
    pub async fn inserir(tx: &mut Tx<'_>, codigo: &str, d: &DadosDocumento) -> Resultado<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO documento.documento (codigo, tipo, titulo, numero, emitido_em, validade, alvo, alvo_id, \
             observacoes) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id",
        )
        .bind(codigo)
        .bind(&d.tipo)
        .bind(&d.titulo)
        .bind(&d.numero)
        .bind(d.emitido_em)
        .bind(d.validade)
        .bind(d.alvo.as_str())
        .bind(d.alvo_id)
        .bind(&d.observacoes)
        .fetch_one(&mut **tx)
        .await?)
    }

    /// Regrava a ficha.
    pub async fn atualizar(tx: &mut Tx<'_>, id: i64, d: &DadosDocumento) -> Resultado<()> {
        sqlx::query(
            "UPDATE documento.documento SET tipo=$2, titulo=$3, numero=$4, emitido_em=$5, validade=$6, alvo=$7, \
             alvo_id=$8, observacoes=$9, atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1",
        )
        .bind(id)
        .bind(&d.tipo)
        .bind(&d.titulo)
        .bind(&d.numero)
        .bind(d.emitido_em)
        .bind(d.validade)
        .bind(d.alvo.as_str())
        .bind(d.alvo_id)
        .bind(&d.observacoes)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Arquiva (`true`) ou desarquiva; devolve se mudou.
    pub async fn marcar_arquivado(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<bool> {
        let r = sqlx::query(
            "UPDATE documento.documento SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END, \
             atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1 AND (arquivado_em IS NULL) = $2",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        Ok(r.rows_affected() > 0)
    }

    /// Acrescenta a revisão seguinte; devolve o número dela.
    pub async fn nova_revisao(
        tx: &mut Tx<'_>,
        documento_id: i64,
        r: &NovaRevisao,
    ) -> Resultado<i32> {
        let n: i32 = sqlx::query_scalar(
            "INSERT INTO documento.revisao (documento_id, revisao, sha256, extensao, nome_arquivo, tamanho, observacao) \
             SELECT $1, coalesce(max(revisao), 0) + 1, $2, $3, $4, $5, $6 FROM documento.revisao WHERE documento_id=$1 \
             RETURNING revisao",
        )
        .bind(documento_id)
        .bind(&r.sha256)
        .bind(&r.extensao)
        .bind(&r.nome_arquivo)
        .bind(r.tamanho)
        .bind(&r.observacao)
        .fetch_one(&mut **tx)
        .await?;
        sqlx::query("UPDATE documento.documento SET atualizado_em=LOCALTIMESTAMP(3) WHERE id=$1")
            .bind(documento_id)
            .execute(&mut **tx)
            .await?;
        Ok(n)
    }

    /// As revisões do documento, da mais nova para a mais velha.
    pub async fn revisoes(db: &Db, documento_id: i64) -> Resultado<Vec<Revisao>> {
        Ok(sqlx::query_as(
            "SELECT id, revisao, sha256, extensao, nome_arquivo, tamanho, observacao, criado_em \
             FROM documento.revisao WHERE documento_id=$1 ORDER BY revisao DESC",
        )
        .bind(documento_id)
        .fetch_all(db)
        .await?)
    }

    /// Uma revisão (para abrir ou baixar), conferindo de que documento é.
    pub async fn revisao(db: &Db, revisao_id: i64) -> Resultado<Revisao> {
        sqlx::query_as(
            "SELECT id, revisao, sha256, extensao, nome_arquivo, tamanho, observacao, criado_em \
             FROM documento.revisao WHERE id=$1",
        )
        .bind(revisao_id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Arquivo do documento".into()))
    }
}

impl Documentos {
    /// Os documentos (sem os arquivados) anexados aos contratos, às OS e aos orçamentos dados:
    /// id, tipo e título, para casar com o que os serviços pedem.
    pub async fn anexados(
        db: &Db,
        contratos: &[i64],
        ordens: &[i64],
        orcamentos: &[i64],
        projetos: &[i64],
    ) -> Resultado<Vec<(i64, String, String)>> {
        let l: Vec<(i64, String, String)> = sqlx::query_as(
            "SELECT id, tipo, titulo FROM documento.documento WHERE arquivado_em IS NULL AND ( \
               (alvo = 'contrato' AND alvo_id = ANY($1)) OR (alvo = 'os' AND alvo_id = ANY($2)) \
               OR (alvo = 'orcamento' AND alvo_id = ANY($3)) OR (alvo = 'projeto' AND alvo_id = ANY($4))) \
             ORDER BY id",
        )
        .bind(contratos)
        .bind(ordens)
        .bind(orcamentos)
        .bind(projetos)
        .fetch_all(db)
        .await?;
        Ok(l)
    }
}

impl Documentos {
    /// O que pertence ao projeto (1.2): (orçamentos, contratos, OS), pela vista `projeto.membro`.
    pub async fn do_projeto(db: &Db, projeto_id: i64) -> Resultado<(Vec<i64>, Vec<i64>, Vec<i64>)> {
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

impl Documentos {
    /// Os tipos escritos pela pessoa que já foram usados (fora os que vêm no ERP), pelo nome.
    pub async fn tipos_usados(db: &Db, do_erp: &[&str]) -> Resultado<Vec<String>> {
        Ok(sqlx::query_scalar(
            "SELECT DISTINCT tipo FROM documento.documento WHERE NOT (tipo = ANY($1)) ORDER BY tipo",
        )
        .bind(do_erp)
        .fetch_all(db)
        .await?)
    }
}
