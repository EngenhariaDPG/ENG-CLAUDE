//! Os serviços do catálogo (`catalogo.servico`).
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | [`DadosServico`], checklist, documentos, composição e as regras ([`conferir`]) |
//! | conta | [`custo`] | o custo pela composição e a margem sobre o preço base ([`calcular`]) |
//! | modelos prontos | [`modelos`] | pontos de partida (PMOC, NR-13, linha de vida, rigging, laudo, visita) |
//! | repositório | [`repositorio`] | todo o SQL ([`Servicos`]) |
//! | serviço | este arquivo | listar, ver, salvar, arquivar |

pub mod custo;
pub mod modelo;
pub mod modelos;
pub mod repositorio;

pub use custo::{calcular, centavos, custo_composicao, CustoComposicao, CustoServico, ValoresHora};
pub use modelo::{conferir, DadosServico, UnidadeServico};
pub use repositorio::Servicos;

use chrono::NaiveDateTime;
use eng_plataforma::banco::{auditar, auditar_acao};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use serde::Serialize;
use ts_rs::TS;

/// Um serviço como a tela de edição o vê, com o custo pela composição.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct Servico {
    /// Id.
    pub id: i64,
    /// Os dados editáveis.
    pub dados: DadosServico,
    /// O custo pela composição, com os valores atuais das horas.
    pub custo: CustoServico,
    /// Quando foi arquivado.
    pub arquivado_em: Option<NaiveDateTime>,
}

/// Uma linha da lista do catálogo.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ResumoServico {
    /// Id.
    pub id: i64,
    /// Código.
    pub codigo: Option<String>,
    /// Nome.
    pub nome: String,
    /// Categoria.
    pub categoria: Option<String>,
    /// Como é cobrado.
    pub unidade: UnidadeServico,
    /// Preço base.
    #[ts(type = "string | null")]
    pub preco_base: Option<Decimal>,
    /// Custo pela composição.
    #[ts(type = "string")]
    pub custo: Decimal,
    /// Margem sobre o preço base, em %.
    #[ts(type = "string | null")]
    pub margem_percentual: Option<Decimal>,
    /// Exige ART.
    pub exige_art: bool,
    /// Recorrente.
    pub recorrente: bool,
    /// Quantos avisos o custo tem (ART sem taxa, preço abaixo do custo…).
    pub avisos: usize,
    /// Quando foi arquivado.
    pub arquivado_em: Option<NaiveDateTime>,
}

/// A lista do catálogo, com o custo e a margem de cada serviço.
pub async fn listar(
    db: &Db,
    busca: Option<&str>,
    arquivados: bool,
) -> Resultado<Vec<ResumoServico>> {
    let horas = eng_erp_cadastro::custo_hora::valores(db).await?;
    let mut l = Vec::new();
    for linha in Servicos::listar(db, busca, arquivados).await? {
        let (id, d, arquivado_em) = linha.dados()?;
        let c = calcular(&d, &horas);
        l.push(ResumoServico {
            id,
            codigo: d.codigo,
            nome: d.nome,
            categoria: d.categoria,
            unidade: d.unidade,
            preco_base: d.preco_base,
            custo: c.total,
            margem_percentual: c.margem_percentual,
            exige_art: d.exige_art,
            recorrente: d.recorrente,
            avisos: c.avisos.len(),
            arquivado_em,
        });
    }
    Ok(l)
}

/// O serviço `id` com o custo.
pub async fn ver(db: &Db, id: i64) -> Resultado<Servico> {
    let mut tx = db.begin().await?;
    let linha = Servicos::travar(&mut tx, id).await?;
    tx.rollback().await?;
    montar(db, linha).await
}

async fn montar(db: &Db, linha: repositorio::LinhaServico) -> Resultado<Servico> {
    let horas = eng_erp_cadastro::custo_hora::valores(db).await?;
    let (id, dados, arquivado_em) = linha.dados()?;
    Ok(Servico {
        id,
        custo: calcular(&dados, &horas),
        dados,
        arquivado_em,
    })
}

/// O custo de um serviço ainda não salvo (a tela mostra enquanto você edita).
pub async fn custo(db: &Db, dados: &DadosServico) -> Resultado<CustoServico> {
    Ok(calcular(
        dados,
        &eng_erp_cadastro::custo_hora::valores(db).await?,
    ))
}

/// Confere e grava (cria quando `id` é vazio), auditado com o antes e o depois. Recusa um código
/// que já está em outro serviço ativo e um custo da hora que não existe.
pub async fn salvar(db: &Db, id: Option<i64>, dados: DadosServico) -> Resultado<Servico> {
    let d = conferir(dados)?;
    if let Some(codigo) = &d.codigo {
        if let Some((outro, nome)) = Servicos::por_codigo(db, codigo).await? {
            if Some(outro) != id {
                return Err(Erro::validacao(
                    "codigo",
                    format!("O código {codigo} já é do serviço {nome}"),
                ));
            }
        }
    }
    let horas = eng_erp_cadastro::custo_hora::valores(db).await?;
    if let Some(i) = d
        .composicao
        .iter()
        .find(|i| i.custo_hora_id.is_some_and(|h| !horas.contains_key(&h)))
    {
        return Err(Erro::validacao(
            "composicao",
            format!("{}: o custo da hora escolhido não existe", i.descricao),
        ));
    }
    let mut tx = db.begin().await?;
    let antes = match id {
        Some(id) => Some(Servicos::travar(&mut tx, id).await?.dados()?.1),
        None => None,
    };
    let id = Servicos::gravar(&mut tx, id, &d).await?;
    let depois = Servicos::travar(&mut tx, id).await?;
    let acao = if antes.is_some() { "editar" } else { "criar" };
    auditar(&mut tx, "servico", id, acao, antes.as_ref(), Some(&d)).await?;
    tx.commit().await?;
    montar(db, depois).await
}

/// Arquiva (sai do catálogo, nada é apagado) ou volta a ativar.
pub async fn arquivar(db: &Db, id: i64, arquivar: bool) -> Resultado<Servico> {
    let mut tx = db.begin().await?;
    Servicos::arquivar(&mut tx, id, arquivar).await?;
    let acao = if arquivar { "arquivar" } else { "desarquivar" };
    auditar_acao(&mut tx, "servico", id, acao).await?;
    let linha = Servicos::travar(&mut tx, id).await?;
    tx.commit().await?;
    montar(db, linha).await
}

/// Os modelos prontos, com o custo da hora padrão do Cadastro nas horas.
pub async fn modelos_prontos(db: &Db) -> Resultado<Vec<DadosServico>> {
    let padrao = eng_erp_cadastro::custo_hora::listar(db, false)
        .await?
        .into_iter()
        .find(|c| c.dados.padrao)
        .map(|c| c.id);
    Ok(modelos::modelos(padrao))
}
