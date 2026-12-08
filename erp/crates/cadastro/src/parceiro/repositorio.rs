//! Repositório de clientes e fornecedores: todo o SQL de `cadastro.parceiro` e `cadastro.contato`.

use super::modelo::{Contato, DadosParceiro, TipoPessoa};
use super::{Parceiro, ResumoParceiro};
use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::db::Db;

/// A linha de `parceiro` (os contatos vêm à parte).
#[derive(sqlx::FromRow)]
struct Linha {
    id: i64,
    tipo_pessoa: String,
    documento: Option<String>,
    nome: String,
    nome_fantasia: Option<String>,
    cliente: bool,
    fornecedor: bool,
    telefone: Option<String>,
    email: Option<String>,
    endereco: Option<String>,
    bairro: Option<String>,
    cidade: Option<String>,
    uf: Option<String>,
    cep: Option<String>,
    observacoes: Option<String>,
    situacao_receita: Option<String>,
    arquivado_em: Option<NaiveDateTime>,
    criado_em: NaiveDateTime,
}

impl Linha {
    fn parceiro(self, contatos: Vec<Contato>) -> Resultado<Parceiro> {
        Ok(Parceiro {
            id: self.id,
            arquivado_em: self.arquivado_em,
            criado_em: self.criado_em,
            dados: DadosParceiro {
                tipo_pessoa: TipoPessoa::de_texto(&self.tipo_pessoa)?,
                documento: self.documento,
                nome: self.nome,
                nome_fantasia: self.nome_fantasia,
                cliente: self.cliente,
                fornecedor: self.fornecedor,
                telefone: self.telefone,
                email: self.email,
                endereco: self.endereco,
                bairro: self.bairro,
                cidade: self.cidade,
                uf: self.uf,
                cep: self.cep,
                observacoes: self.observacoes,
                situacao_receita: self.situacao_receita,
                contatos,
            },
        })
    }
}

/// Filtro da lista de clientes e fornecedores.
pub struct FiltroParceiros<'a> {
    /// Parte do nome, do nome fantasia ou do documento.
    pub busca: Option<&'a str>,
    /// `cliente`, `fornecedor` ou nada (os dois).
    pub papel: Option<&'a str>,
    /// Mostrar os arquivados (no lugar dos ativos).
    pub arquivados: bool,
}

/// Todo o SQL de clientes, fornecedores e contatos.
pub struct Parceiros;

const COLUNAS: &str = "id, tipo_pessoa, documento, nome, nome_fantasia, cliente, fornecedor, \
    telefone, email, endereco, bairro, cidade, uf, cep, observacoes, situacao_receita, arquivado_em, criado_em";

impl Parceiros {
    /// A lista (até 500, por nome), com o contato principal de cada um.
    pub async fn listar(db: &Db, f: &FiltroParceiros<'_>) -> Resultado<Vec<ResumoParceiro>> {
        let busca = f.busca.map(str::trim).filter(|b| !b.is_empty());
        let l = sqlx::query_as::<_, ResumoParceiro>(
            "SELECT p.id, p.tipo_pessoa, p.documento, p.nome, p.nome_fantasia, p.cliente, p.fornecedor, \
                    p.telefone, p.email, p.cidade, p.uf, p.arquivado_em, \
                    (SELECT c.nome FROM contato c WHERE c.parceiro_id = p.id AND c.arquivado_em IS NULL \
                      ORDER BY c.principal DESC, c.id LIMIT 1) AS contato_principal \
               FROM parceiro p \
              WHERE (p.arquivado_em IS NOT NULL) = $1 \
                AND ($2::text IS NULL OR ($2 = 'cliente' AND p.cliente) OR ($2 = 'fornecedor' AND p.fornecedor)) \
                AND ($3::text IS NULL OR eng_norm(p.nome) LIKE '%' || eng_norm($3) || '%' \
                     OR eng_norm(coalesce(p.nome_fantasia, '')) LIKE '%' || eng_norm($3) || '%' \
                     OR (length(regexp_replace($3, '[^0-9A-Za-z]', '', 'g')) >= 3 \
                         AND p.documento LIKE '%' || upper(regexp_replace($3, '[^0-9A-Za-z]', '', 'g')) || '%')) \
              ORDER BY eng_norm(coalesce(p.nome_fantasia, p.nome)) LIMIT 500",
        )
        .bind(f.arquivados)
        .bind(f.papel)
        .bind(busca)
        .fetch_all(db)
        .await?;
        Ok(l)
    }

    /// O cadastro `id` com os contatos ativos.
    pub async fn buscar(db: &Db, id: i64) -> Resultado<Parceiro> {
        let mut tx = db.begin().await?;
        let p = Self::travar(&mut tx, id).await?;
        tx.rollback().await?;
        Ok(p)
    }

    /// O cadastro `id` travado até o fim da transação (para auditar o antes e o depois).
    pub async fn travar(tx: &mut Tx<'_>, id: i64) -> Resultado<Parceiro> {
        let l: Linha = sqlx::query_as(&format!(
            "SELECT {COLUNAS} FROM parceiro WHERE id=$1 FOR UPDATE"
        ))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Cliente ou fornecedor".into()))?;
        let contatos: Vec<Contato> = sqlx::query_as(
            "SELECT id, nome, cargo, telefone, email, principal FROM contato \
              WHERE parceiro_id=$1 AND arquivado_em IS NULL ORDER BY principal DESC, id",
        )
        .bind(id)
        .fetch_all(&mut **tx)
        .await?;
        l.parceiro(contatos)
    }

    /// Os cadastros ativos com o mesmo documento ou o mesmo nome (normalizado, contra o nome e o nome
    /// fantasia), até 5: (id, nome, documento, cidade). Para o aviso de cliente repetido (F3-R05).
    pub async fn parecidos(
        db: &Db,
        nome: &str,
        documento: &str,
    ) -> Resultado<Vec<(i64, String, Option<String>, Option<String>)>> {
        Ok(sqlx::query_as(
            "SELECT id, coalesce(nome_fantasia, nome), documento, cidade FROM parceiro \
              WHERE arquivado_em IS NULL AND ( ($2 <> '' AND documento = $2) \
                 OR ($1 <> '' AND (eng_norm(nome) = eng_norm($1) OR eng_norm(coalesce(nome_fantasia, '')) = eng_norm($1))) ) \
              ORDER BY id LIMIT 5",
        )
        .bind(nome.trim())
        .bind(documento)
        .fetch_all(db)
        .await?)
    }

    /// O cadastro ativo com este documento (para não cadastrar o mesmo CNPJ duas vezes).
    pub async fn por_documento(db: &Db, documento: &str) -> Resultado<Option<(i64, String)>> {
        Ok(sqlx::query_as(
            "SELECT id, coalesce(nome_fantasia, nome) FROM parceiro WHERE documento=$1 AND arquivado_em IS NULL",
        )
        .bind(documento)
        .fetch_optional(db)
        .await?)
    }

    /// O mesmo que [`Self::por_documento`], dentro da transação de quem chama (a correção que vem do celular).
    pub async fn por_documento_na_transacao(
        tx: &mut Tx<'_>,
        documento: &str,
    ) -> Resultado<Option<(i64, String)>> {
        Ok(sqlx::query_as(
            "SELECT id, coalesce(nome_fantasia, nome) FROM parceiro WHERE documento=$1 AND arquivado_em IS NULL",
        )
        .bind(documento)
        .fetch_optional(&mut **tx)
        .await?)
    }

    /// Grava os dados (sem os contatos): cria quando `id` é vazio. Devolve o id.
    pub async fn gravar(tx: &mut Tx<'_>, id: Option<i64>, d: &DadosParceiro) -> Resultado<i64> {
        let sql = match id {
            None => "INSERT INTO parceiro (tipo_pessoa, documento, nome, nome_fantasia, cliente, fornecedor, \
                     telefone, email, endereco, bairro, cidade, uf, cep, observacoes, situacao_receita) \
                     VALUES ($2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16) RETURNING id",
            Some(_) => "UPDATE parceiro SET tipo_pessoa=$2, documento=$3, nome=$4, nome_fantasia=$5, cliente=$6, \
                        fornecedor=$7, telefone=$8, email=$9, endereco=$10, bairro=$11, cidade=$12, uf=$13, cep=$14, \
                        observacoes=$15, situacao_receita=$16 WHERE id=$1 RETURNING id",
        };
        let id: i64 = sqlx::query_scalar(sql)
            .bind(id.unwrap_or(0))
            .bind(d.tipo_pessoa.as_str())
            .bind(&d.documento)
            .bind(&d.nome)
            .bind(&d.nome_fantasia)
            .bind(d.cliente)
            .bind(d.fornecedor)
            .bind(&d.telefone)
            .bind(&d.email)
            .bind(&d.endereco)
            .bind(&d.bairro)
            .bind(&d.cidade)
            .bind(&d.uf)
            .bind(&d.cep)
            .bind(&d.observacoes)
            .bind(&d.situacao_receita)
            .fetch_one(&mut **tx)
            .await?;
        Ok(id)
    }

    /// Deixa os contatos do cadastro iguais à lista: atualiza os que têm id, cria os novos e arquiva
    /// os que saíram (nada é apagado).
    pub async fn gravar_contatos(
        tx: &mut Tx<'_>,
        parceiro: i64,
        contatos: &[Contato],
    ) -> Resultado<()> {
        let mut manter: Vec<i64> = Vec::new();
        for c in contatos {
            let id: Option<i64> = match c.id {
                Some(id) => sqlx::query_scalar(
                    "UPDATE contato SET nome=$3, cargo=$4, telefone=$5, email=$6, principal=$7 \
                      WHERE id=$1 AND parceiro_id=$2 AND arquivado_em IS NULL RETURNING id",
                )
                .bind(id)
                .bind(parceiro)
                .bind(&c.nome)
                .bind(&c.cargo)
                .bind(&c.telefone)
                .bind(&c.email)
                .bind(c.principal)
                .fetch_optional(&mut **tx)
                .await?,
                None => None,
            };
            let id = match id {
                Some(id) => id,
                None => sqlx::query_scalar(
                    "INSERT INTO contato (parceiro_id, nome, cargo, telefone, email, principal) \
                         VALUES ($1,$2,$3,$4,$5,$6) RETURNING id",
                )
                .bind(parceiro)
                .bind(&c.nome)
                .bind(&c.cargo)
                .bind(&c.telefone)
                .bind(&c.email)
                .bind(c.principal)
                .fetch_one(&mut **tx)
                .await?,
            };
            manter.push(id);
        }
        sqlx::query(
            "UPDATE contato SET arquivado_em=LOCALTIMESTAMP(3) \
              WHERE parceiro_id=$1 AND arquivado_em IS NULL AND NOT (id = ANY($2))",
        )
        .bind(parceiro)
        .bind(&manter)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }

    /// Arquiva (`true`) ou volta a ativar (`false`). Erro se já estava assim.
    pub async fn arquivar(tx: &mut Tx<'_>, id: i64, arquivar: bool) -> Resultado<()> {
        let r = sqlx::query(
            "UPDATE parceiro SET arquivado_em = CASE WHEN $2 THEN LOCALTIMESTAMP(3) END \
              WHERE id=$1 AND (arquivado_em IS NULL) = $2",
        )
        .bind(id)
        .bind(arquivar)
        .execute(&mut **tx)
        .await?;
        if r.rows_affected() == 0 {
            return Err(Erro::Regra(if arquivar {
                "Esse cadastro já está arquivado".into()
            } else {
                "Esse cadastro já está ativo".into()
            }));
        }
        Ok(())
    }
}
