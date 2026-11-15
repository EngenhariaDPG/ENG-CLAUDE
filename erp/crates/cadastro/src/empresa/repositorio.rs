//! Repositório da empresa: todo o SQL da tabela `cadastro.empresa` (uma linha só, id = 1).

use super::modelo::{Empresa, RegimeTributario};
use eng_plataforma::erro::Resultado;
use eng_plataforma::Tx;
use eng_sistema::db::Db;
use rust_decimal::Decimal;

/// A linha como vem do banco (o regime é texto lá; vira [`RegimeTributario`] ao ler).
#[derive(sqlx::FromRow)]
struct Linha {
    razao_social: String,
    nome_fantasia: Option<String>,
    cnpj: Option<String>,
    registro_crea: Option<String>,
    responsavel_tecnico: Option<String>,
    telefone: Option<String>,
    email: Option<String>,
    endereco: Option<String>,
    cidade: Option<String>,
    uf: Option<String>,
    regime_tributario: String,
    anexo_simples: Option<String>,
    aliquota_iss: Option<Decimal>,
    texto_rodape: Option<String>,
    impostos_percentual: Option<Decimal>,
}

impl Linha {
    fn empresa(self) -> Resultado<Empresa> {
        Ok(Empresa {
            razao_social: self.razao_social,
            nome_fantasia: self.nome_fantasia,
            cnpj: self.cnpj,
            registro_crea: self.registro_crea,
            responsavel_tecnico: self.responsavel_tecnico,
            telefone: self.telefone,
            email: self.email,
            endereco: self.endereco,
            cidade: self.cidade,
            uf: self.uf,
            regime_tributario: RegimeTributario::de_texto(&self.regime_tributario)?,
            anexo_simples: self.anexo_simples,
            aliquota_iss: self.aliquota_iss,
            texto_rodape: self.texto_rodape,
            impostos_percentual: self.impostos_percentual,
        })
    }
}

/// Todo o SQL dos dados da empresa.
pub struct RepositorioEmpresa;

impl RepositorioEmpresa {
    const SELECT: &'static str = "SELECT razao_social, nome_fantasia, cnpj, registro_crea, \
        responsavel_tecnico, telefone, email, endereco, cidade, uf, regime_tributario, \
        anexo_simples, aliquota_iss, texto_rodape, impostos_percentual FROM empresa WHERE id = 1";

    /// Os dados da empresa (a linha é criada pela migração; vazia até alguém preencher).
    pub async fn ler(db: &Db) -> Resultado<Empresa> {
        let l: Linha = sqlx::query_as(Self::SELECT).fetch_one(db).await?;
        l.empresa()
    }

    /// Os dados travados até o fim da transação (para auditar o antes e o depois).
    pub async fn travar(tx: &mut Tx<'_>) -> Resultado<Empresa> {
        let l: Linha = sqlx::query_as(&format!("{} FOR UPDATE", Self::SELECT))
            .fetch_one(&mut **tx)
            .await?;
        l.empresa()
    }

    /// Grava os dados já conferidos (`modelo::conferir`).
    pub async fn gravar(tx: &mut Tx<'_>, d: &Empresa) -> Resultado<()> {
        sqlx::query(
            "UPDATE empresa SET razao_social=$1, nome_fantasia=$2, cnpj=$3, registro_crea=$4, \
             responsavel_tecnico=$5, telefone=$6, email=$7, endereco=$8, cidade=$9, uf=$10, \
             regime_tributario=$11, anexo_simples=$12, aliquota_iss=$13, texto_rodape=$14, \
             impostos_percentual=$15 WHERE id = 1",
        )
        .bind(&d.razao_social)
        .bind(&d.nome_fantasia)
        .bind(&d.cnpj)
        .bind(&d.registro_crea)
        .bind(&d.responsavel_tecnico)
        .bind(&d.telefone)
        .bind(&d.email)
        .bind(&d.endereco)
        .bind(&d.cidade)
        .bind(&d.uf)
        .bind(d.regime_tributario.as_str())
        .bind(&d.anexo_simples)
        .bind(d.aliquota_iss)
        .bind(&d.texto_rodape)
        .bind(d.impostos_percentual)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}
