//! Campanhas de prospecção: filtros sobre a base local da Receita geram leads,
//! que a fila pesquisa (internet + IA) e para os quais escreve mensagens.
//!
//! Etapas do lead: novo → pesquisando → pesquisado → mensagens → aprovado →
//! contatado → convertido | descartado. Toda mudança passa por [`transicao`].
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | situações, etapas, canais, tom, a campanha, os modelos de mensagem |
//! | filtros | [`filtros`] | o público e a contagem ao vivo |
//! | leads | [`leads`] | o lead, a lista, a ficha e os contatos escolhidos |
//! | ações | [`acoes`] | o que o engenheiro faz com o lead |
//! | conversão | [`conversao`] | lead → empresa + oportunidade |
//! | lote | [`lote`] | a mesma ação para um grupo de leads, os erros agrupados, a exportação |
//! | repositório | [`repositorio`] | todo o SQL ([`Campanhas`], [`Leads`], [`PublicoDaReceita`]) |
//! | serviço | este arquivo | criar, editar, situação, arquivar, ver, listar |

pub mod acoes;
pub mod cadencia;
pub mod conversao;
pub mod filtros;
pub mod leads;
pub mod lista_base;
pub mod lote;
pub mod modelo;
pub mod repositorio;
#[cfg(test)]
mod testes;

pub use acoes::*;
pub use conversao::*;
pub use filtros::*;
pub use leads::*;
pub use lote::*;
pub use modelo::*;
pub use repositorio::{
    onde_publico, sql_prioridade, Campanhas, Leads, PesquisaFeita, PesquisaManual, PublicoDaReceita,
};

use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::{self, Evento as EventoDeDominio};
use eng_plataforma::Repositorio;
use eng_sistema::db::{self, auditar, auditar_acao, proximo_codigo, Db, Tx};
use repositorio::CampanhaNova;
use serde_json::json;

/// Uma campanha piloto foi criada para a hipótese (vendas a põe "em piloto").
#[derive(Debug, Clone)]
pub struct PilotoCriado {
    /// a hipótese testada pelo piloto
    pub hipotese_id: i64,
}

impl EventoDeDominio for PilotoCriado {
    const NOME: &'static str = "piloto criado";
}

/// A campanha `id`.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Campanha> {
    Campanhas::buscar(db, id).await
}

/// Cria a campanha e já gera os leads pelos filtros.
/// Piloto: sorteia uma amostra (padrão 25) entre as empresas com contato.
pub async fn criar(db: &Db, d: DadosCampanha) -> Resultado<CampanhaVer> {
    let (nome, canais, tom) = d.validar()?;
    // o que a campanha oferece é um serviço do catálogo (o mesmo cadastrado, não texto solto)
    eng_crm::crm::servico_do_catalogo(db, d.servico_id).await?;
    let mut filtros = d.filtros.clone().preparar(db, true).await?;
    verificar_ufs_importadas(db, &filtros.ufs).await?;
    let modelos = d.modelos_limpos();
    let (amostra, meta_resp, meta_prop, prazo) =
        if d.piloto {
            if filtros.contato.is_none() {
                filtros.contato = Some("qualquer".into());
            }
            let a = d.amostra.unwrap_or(25);
            if !(5..=500).contains(&a) {
                return Err(Erro::validacao(
                    "amostra",
                    "Amostra do piloto entre 5 e 500 empresas",
                ));
            }
            (
                Some(a),
                Some(d.meta_resposta_pct.unwrap_or(15)),
                Some(d.meta_propostas.unwrap_or(1)),
                Some(d.prazo.unwrap_or_else(|| {
                    chrono::Local::now().date_naive() + chrono::Duration::days(21)
                })),
            )
        } else {
            (None, d.meta_resposta_pct, d.meta_propostas, d.prazo)
        };
    let nova = CampanhaNova {
        nome: &nome,
        filtros: &filtros,
        servico_id: d.servico_id,
        oferta: db::opcional(&d.oferta),
        canais: &canais,
        tom: tom.as_str(),
        gancho: db::opcional(&d.gancho),
        nota_minima: d.nota_minima,
        modelos,
        usar_ia_pesquisa: d.usar_ia_pesquisa.unwrap_or(true),
        usar_ia_mensagens: d.usar_ia_mensagens.unwrap_or(true),
        piloto: d.piloto,
        hipotese_id: d.hipotese_id,
        segmento_id: d.segmento_id,
        amostra,
        meta_resposta_pct: meta_resp,
        meta_propostas: meta_prop,
        prazo,
    };
    let mut tx = db.begin().await?;
    let codigo = proximo_codigo(&mut tx, "CP").await?;
    let id = Campanhas::inserir(&mut tx, &codigo, &nova).await?;
    let n = Campanhas::gerar_leads(&mut tx, id, &filtros, amostra.map(i64::from)).await?;
    if let (true, Some(h)) = (d.piloto, d.hipotese_id) {
        evento::avisar(&mut tx, &PilotoCriado { hipotese_id: h }).await?;
    }
    auditar(
        &mut tx,
        "campanha",
        id,
        "criar",
        None::<&()>,
        Some(&json!({ "nome": nome, "leads": n, "piloto": d.piloto })),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Procura de novo na base (ex.: depois de atualizar a Receita) e acrescenta os leads novos.
pub async fn atualizar_leads(db: &Db, id: i64) -> Resultado<u64> {
    let c = buscar(db, id).await?;
    if c.piloto {
        return Err(Erro::Regra(
            "Piloto tem amostra fixa; para ampliar, escale o piloto para uma campanha completa"
                .into(),
        ));
    }
    verificar_ufs_importadas(db, &c.filtros.0.ufs).await?;
    let f = c.filtros.0.clone().preparar(db, false).await?;
    let mut tx = db.begin().await?;
    let n = Campanhas::gerar_leads(&mut tx, id, &f, None).await?;
    auditar(
        &mut tx,
        "campanha",
        id,
        "atualizar_leads",
        None::<&()>,
        Some(&json!({ "novos": n })),
    )
    .await?;
    tx.commit().await?;
    Ok(n)
}

/// Edita a campanha (os filtros, o piloto e a amostra não mudam).
pub async fn editar(db: &Db, id: i64, d: DadosCampanha) -> Resultado<CampanhaVer> {
    let antes = buscar(db, id).await?;
    let (nome, canais, tom) = d.validar()?;
    eng_crm::crm::servico_do_catalogo(db, d.servico_id.or(antes.servico_id)).await?;
    let nova = CampanhaNova {
        nome: &nome,
        filtros: &antes.filtros.0,
        servico_id: d.servico_id,
        oferta: db::opcional(&d.oferta),
        canais: &canais,
        tom: tom.as_str(),
        gancho: db::opcional(&d.gancho),
        nota_minima: d.nota_minima,
        modelos: d.modelos_limpos(),
        usar_ia_pesquisa: d.usar_ia_pesquisa.unwrap_or(antes.usar_ia_pesquisa),
        usar_ia_mensagens: d.usar_ia_mensagens.unwrap_or(antes.usar_ia_mensagens),
        piloto: antes.piloto,
        hipotese_id: antes.hipotese_id,
        segmento_id: antes.segmento_id,
        amostra: antes.amostra,
        meta_resposta_pct: d.meta_resposta_pct,
        meta_propostas: d.meta_propostas,
        prazo: d.prazo,
    };
    let mut tx = db.begin().await?;
    Campanhas::atualizar(&mut tx, id, &nova).await?;
    auditar(
        &mut tx,
        "campanha",
        id,
        "editar",
        Some(&antes),
        Some(&json!({ "nome": nome })),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Pausa, reativa ou conclui.
pub async fn mudar_status(db: &Db, id: i64, status: StatusCampanha) -> Resultado<CampanhaVer> {
    let c = buscar(db, id).await?;
    let de = StatusCampanha::de_texto(&c.status)?;
    if de == status {
        return ver(db, id).await;
    }
    let mut tx = db.begin().await?;
    Campanhas::gravar_status(&mut tx, id, status).await?;
    auditar(&mut tx, "campanha", id, "status", Some(&de), Some(&status)).await?;
    tx.commit().await?;
    ver(db, id).await
}

/// Marca a campanha (piloto) como concluída, dentro da transação de quem decidiu (que audita).
pub async fn concluir_tx(tx: &mut Tx<'_>, id: i64) -> Resultado<()> {
    Campanhas::gravar_status(tx, id, StatusCampanha::Concluida).await
}

/// Arquiva (e conclui) a campanha.
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    buscar(db, id).await?;
    let mut tx = db.begin().await?;
    Campanhas::marcar_arquivada(&mut tx, id).await?;
    auditar_acao(&mut tx, "campanha", id, "arquivar").await?;
    tx.commit().await?;
    Ok(())
}

/// A campanha com os números (nota mínima padrão 50).
pub async fn ver(db: &Db, id: i64) -> Resultado<CampanhaVer> {
    ver_com(db, id, 50).await
}

/// A campanha com os números, com a nota mínima padrão de Configurações.
pub async fn ver_com(db: &Db, id: i64, nota_padrao: i32) -> Resultado<CampanhaVer> {
    let c = buscar(db, id).await?;
    let nota = c.nota_minima.unwrap_or(nota_padrao);
    let numeros = Campanhas::numeros(db, id, nota).await?;
    Ok(CampanhaVer {
        campanha: c,
        numeros,
        nota_minima_efetiva: nota,
    })
}
/// As campanhas com os números.
pub async fn listar(db: &Db, f: FiltroCampanha, nota_padrao: i32) -> Resultado<Vec<CampanhaVer>> {
    let lista = Campanhas::listar(db, &f).await?;
    let mut out = Vec::with_capacity(lista.len());
    for c in lista {
        let nota = c.nota_minima.unwrap_or(nota_padrao);
        let numeros = Campanhas::numeros(db, c.id, nota).await?;
        out.push(CampanhaVer {
            campanha: c,
            numeros,
            nota_minima_efetiva: nota,
        });
    }
    Ok(out)
}
