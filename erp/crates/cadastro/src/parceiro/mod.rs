//! Clientes e fornecedores (`cadastro.parceiro` e os contatos em `cadastro.contato`).
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | [`DadosParceiro`], [`Contato`] e as regras ([`conferir`]) |
//! | repositório | [`repositorio`] | todo o SQL ([`Parceiros`]) |
//! | serviço | este arquivo | listar, ver, salvar, arquivar e consultar o CNPJ |
//!
//! Uma tabela só para os dois papéis: muita empresa é cliente e fornecedora ao mesmo tempo.

pub mod modelo;
pub mod repositorio;

pub use modelo::{conferir, dados_da_receita, Contato, DadosParceiro, TipoPessoa};
pub use repositorio::{FiltroParceiros, Parceiros};

use chrono::NaiveDateTime;
use eng_plataforma::banco::{auditar, auditar_acao};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::cnpj::{self, DadosReceita};
use eng_sistema::db::Db;
use serde::Serialize;
use ts_rs::TS;

/// Um cliente ou fornecedor como a tela de edição o vê.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct Parceiro {
    /// Id.
    pub id: i64,
    /// Os dados editáveis (com os contatos).
    pub dados: DadosParceiro,
    /// Quando foi arquivado (vazio = ativo).
    pub arquivado_em: Option<NaiveDateTime>,
    /// Quando foi cadastrado.
    pub criado_em: NaiveDateTime,
}

/// Uma linha da lista de clientes e fornecedores.
#[derive(Debug, Clone, Serialize, sqlx::FromRow, TS)]
pub struct ResumoParceiro {
    /// Id.
    pub id: i64,
    /// pj ou pf.
    pub tipo_pessoa: String,
    /// CNPJ ou CPF.
    pub documento: Option<String>,
    /// Razão social ou nome.
    pub nome: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// É cliente.
    pub cliente: bool,
    /// É fornecedor.
    pub fornecedor: bool,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// Nome do contato principal.
    pub contato_principal: Option<String>,
    /// Quando foi arquivado.
    pub arquivado_em: Option<NaiveDateTime>,
}

/// A consulta de um CNPJ na Receita, com o cadastro sugerido e o aviso se ele já existe aqui.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ConsultaCnpj {
    /// O que a Receita respondeu.
    pub receita: DadosReceita,
    /// O cadastro preenchido com esses dados (o usuário confere e salva).
    pub sugestao: DadosParceiro,
    /// Id e nome do cadastro que já tem esse CNPJ, se houver.
    pub ja_cadastrado: Option<(i64, String)>,
}

/// A lista de clientes e fornecedores.
pub async fn listar(db: &Db, filtro: &FiltroParceiros<'_>) -> Resultado<Vec<ResumoParceiro>> {
    Parceiros::listar(db, filtro).await
}

/// Um cadastro parecido com o que está sendo criado (F3-R05).
#[derive(Debug, Clone, Serialize, TS)]
pub struct Parecido {
    /// Id do cadastro que já existe.
    pub id: i64,
    /// Nome (o fantasia, se houver).
    pub nome: String,
    /// CNPJ ou CPF, só números.
    #[ts(optional = nullable)]
    pub documento: Option<String>,
    /// Cidade.
    #[ts(optional = nullable)]
    pub cidade: Option<String>,
    /// Por que parece: `documento` (mesmo CNPJ/CPF) ou `nome`.
    pub motivo: String,
}

/// Os cadastros ativos com o mesmo CNPJ/CPF ou o mesmo nome (sem acento nem maiúscula), para
/// avisar antes de criar um repetido. Só avisa: quem decide é o usuário (F3-R05).
pub async fn parecidos(db: &Db, nome: &str, documento: Option<&str>) -> Resultado<Vec<Parecido>> {
    let doc: String = documento
        .unwrap_or("")
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    Ok(Parceiros::parecidos(db, nome, &doc)
        .await?
        .into_iter()
        .map(|(id, nome, documento, cidade)| {
            let motivo = if !doc.is_empty() && documento.as_deref() == Some(doc.as_str()) {
                "documento"
            } else {
                "nome"
            };
            Parecido {
                id,
                nome,
                documento,
                cidade,
                motivo: motivo.into(),
            }
        })
        .collect())
}

/// Um cliente ou fornecedor com os contatos.
pub async fn ver(db: &Db, id: i64) -> Resultado<Parceiro> {
    Parceiros::buscar(db, id).await
}

/// Confere e grava (cria quando `id` é vazio), com os contatos, numa transação auditada com o
/// antes e o depois. Recusa um CNPJ/CPF que já está em outro cadastro ativo.
pub async fn salvar(db: &Db, id: Option<i64>, dados: DadosParceiro) -> Resultado<Parceiro> {
    let d = conferir(dados)?;
    if let Some(doc) = &d.documento {
        if let Some((outro, nome)) = Parceiros::por_documento(db, doc).await? {
            if Some(outro) != id {
                return Err(Erro::validacao(
                    "documento",
                    format!("Esse documento já está no cadastro de {nome}"),
                ));
            }
        }
    }
    let mut tx = db.begin().await?;
    let antes = match id {
        Some(id) => Some(Parceiros::travar(&mut tx, id).await?),
        None => None,
    };
    let id = Parceiros::gravar(&mut tx, id, &d).await?;
    Parceiros::gravar_contatos(&mut tx, id, &d.contatos).await?;
    let depois = Parceiros::travar(&mut tx, id).await?;
    let acao = if antes.is_some() { "editar" } else { "criar" };
    auditar(&mut tx, "parceiro", id, acao, antes.as_ref(), Some(&depois)).await?;
    tx.commit().await?;
    Ok(depois)
}

/// Cria o cliente dentro da transação de quem chama (a importação do Eng Campo, F8-R13: o cliente
/// novo que o RT digitou no celular, só com o nome). Confere e audita como [`salvar`]; não confere o
/// documento repetido (o celular não manda documento). Devolve o id; não faz o commit.
pub async fn criar_na_transacao(
    tx: &mut eng_plataforma::Tx<'_>,
    dados: DadosParceiro,
) -> Resultado<i64> {
    let d = conferir(dados)?;
    let id = Parceiros::gravar(tx, None, &d).await?;
    Parceiros::gravar_contatos(tx, id, &d.contatos).await?;
    let depois = Parceiros::travar(tx, id).await?;
    auditar::<Parceiro, _>(tx, "parceiro", id, "criar", None, Some(&depois)).await?;
    Ok(id)
}

/// Corrige o cadastro dentro da transação de quem chama (fase 15, F15-R02: a correção do cliente que vem do
/// celular): `mudar` recebe os dados de agora e muda o que o celular mandou. Confere, recusa o CNPJ que já está em
/// outro cadastro ativo e audita com o antes e o depois, como [`salvar`]. Não faz o commit.
pub async fn corrigir_na_transacao(
    tx: &mut eng_plataforma::Tx<'_>,
    id: i64,
    mudar: impl FnOnce(&mut DadosParceiro),
) -> Resultado<i64> {
    let antes = Parceiros::travar(tx, id).await?;
    let mut d = antes.dados.clone();
    mudar(&mut d);
    let d = conferir(d)?;
    if let Some(doc) = &d.documento {
        if let Some((outro, nome)) = Parceiros::por_documento_na_transacao(tx, doc).await? {
            if outro != id {
                return Err(Erro::validacao(
                    "documento",
                    format!("Esse documento já está no cadastro de {nome}"),
                ));
            }
        }
    }
    Parceiros::gravar(tx, Some(id), &d).await?;
    let depois = Parceiros::travar(tx, id).await?;
    auditar(tx, "parceiro", id, "editar", Some(&antes), Some(&depois)).await?;
    Ok(id)
}

/// Arquiva (sai das listas, nada é apagado) ou volta a ativar.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<Parceiro> {
    let mut tx = db.begin().await?;
    Parceiros::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar_acao(&mut tx, "parceiro", id, acao).await?;
    tx.commit().await?;
    Parceiros::buscar(db, id).await
}

/// Consulta o CNPJ nas bases públicas da Receita e devolve o cadastro sugerido. Não grava nada.
pub async fn consultar_cnpj(db: &Db, documento: &str) -> Resultado<ConsultaCnpj> {
    let receita = cnpj::consultar(documento).await?;
    let ja_cadastrado = Parceiros::por_documento(db, &receita.cnpj).await?;
    Ok(ConsultaCnpj {
        sugestao: dados_da_receita(&receita),
        receita,
        ja_cadastrado,
    })
}
