//! Pilotos: a campanha de teste de uma hipótese, o placar, a sugestão e a decisão (escalar,
//! ajustar ou abandonar).

use super::repositorio::{Hipoteses, NumerosComerciais};
use crate::campanha;
use crate::campanha::PilotoCriado;
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::Reacao;
use eng_sistema::config::ConfigVendas;
use eng_sistema::db::Tx;
use eng_sistema::db::{self, auditar, Db};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::json;
use ts_rs::TS;

/// Os números do piloto até agora.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Placar {
    /// Leads do piloto.
    pub leads: i64,
    /// Abordados.
    pub abordadas: i64,
    /// Responderam.
    pub responderam: i64,
    /// Conversas.
    pub conversas: i64,
    /// Propostas.
    pub propostas: i64,
    /// Vendas fechadas.
    pub fechadas: i64,
    /// Recusas.
    pub recusas: i64,
    /// Valor vendido.
    #[ts(type = "string")]
    pub valor_fechado: Decimal,
    /// Taxa de resposta (%)
    pub taxa_resposta_pct: f64,
}

/// O piloto (campanha de teste da hipótese) com o placar e a sugestão.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Piloto {
    /// Campanha (id).
    pub campanha_id: i64,
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: String,
    /// Nome da campanha.
    pub nome: String,
    /// Situação da campanha.
    pub status: String,
    /// Hipótese (id).
    pub hipotese_id: Option<i64>,
    /// Tamanho da amostra.
    pub amostra: i32,
    /// Meta de taxa de resposta (%)
    pub meta_resposta_pct: i32,
    /// Meta de propostas.
    pub meta_propostas: i32,
    /// Prazo.
    pub prazo: Option<NaiveDate>,
    /// O placar.
    pub placar: Placar,
    /// "em_andamento", "escalar", "ajustar" ou "abandonar".
    #[ts(type = "\"em_andamento\" | \"escalar\" | \"ajustar\" | \"abandonar\"")]
    pub sugestao: String,
    /// Por que a sugestão.
    pub motivo_sugestao: String,
}

/// O placar da campanha: leads, abordagens, respostas, conversas, propostas e fechamentos.
pub async fn placar(db: &Db, campanha_id: i64) -> Resultado<Placar> {
    let (leads, abordadas, responderam, conversas, recusas) =
        NumerosComerciais::leads_da_campanha(db, campanha_id).await?;
    let propostas = NumerosComerciais::propostas_da_campanha(db, campanha_id).await?;
    let (fechadas, valor) = NumerosComerciais::fechadas_da_campanha(db, campanha_id).await?;
    let n = |d: Decimal| d.to_i64().unwrap_or(0);
    let abordadas = n(abordadas);
    let responderam = n(responderam);
    Ok(Placar {
        leads,
        abordadas,
        responderam,
        conversas: n(conversas),
        propostas,
        fechadas,
        recusas: n(recusas),
        valor_fechado: valor.unwrap_or_default(),
        taxa_resposta_pct: if abordadas > 0 {
            (responderam as f64 * 1000.0 / abordadas as f64).round() / 10.0
        } else {
            0.0
        },
    })
}

/// Sugestão (o engenheiro decide): escalar, ajustar ou abandonar.
pub fn sugerir(
    cfg: &ConfigVendas,
    p: &Placar,
    amostra: i32,
    meta_resp: i32,
    meta_prop: i32,
    prazo_passou: bool,
) -> (String, String) {
    let quase_todos = p.abordadas as f64 >= (amostra.max(1) as f64) * 0.8;
    if !quase_todos && !prazo_passou {
        return (
            "em_andamento".into(),
            format!(
                "{} de {} abordadas; termine as abordagens antes de decidir.",
                p.abordadas, amostra
            ),
        );
    }
    if p.abordadas == 0 {
        return (
            "ajustar".into(),
            "Prazo terminou sem nenhuma abordagem registrada.".into(),
        );
    }
    if p.taxa_resposta_pct >= meta_resp as f64 && p.propostas >= meta_prop as i64 {
        return (
            "escalar".into(),
            format!(
                "Resposta {}% (meta {}%) e {} proposta(s) (meta {}).",
                p.taxa_resposta_pct, meta_resp, p.propostas, meta_prop
            ),
        );
    }
    if p.taxa_resposta_pct < cfg.abandonar_abaixo_pct {
        return (
            "abandonar".into(),
            format!(
                "Resposta de só {}% (abaixo de {}%).",
                p.taxa_resposta_pct, cfg.abandonar_abaixo_pct
            ),
        );
    }
    (
        "ajustar".into(),
        format!(
            "Resposta {}% (meta {}%), {} proposta(s) (meta {}): mude a mensagem, o canal ou o segmento.",
            p.taxa_resposta_pct, meta_resp, p.propostas, meta_prop
        ),
    )
}

/// O piloto com o placar e a sugestão (o engenheiro decide).
pub async fn piloto(db: &Db, cfg: &ConfigVendas, campanha_id: i64) -> Resultado<Piloto> {
    let c = campanha::buscar(db, campanha_id).await?;
    if !c.piloto {
        return Err(Erro::Regra(format!("{} não é um piloto", c.codigo)));
    }
    let p = placar(db, campanha_id).await?;
    let amostra = c.amostra.unwrap_or(cfg.amostra_piloto);
    let meta_r = c.meta_resposta_pct.unwrap_or(cfg.meta_resposta_pct);
    let meta_p = c.meta_propostas.unwrap_or(cfg.meta_propostas);
    let prazo_passou = c.prazo.map(|d| d <= db::hoje()).unwrap_or(false);
    // a base pode ter menos empresas do que a amostra pedida
    let efetiva = if p.leads > 0 {
        amostra.min(p.leads as i32)
    } else {
        amostra
    };
    let (sugestao, motivo) = if c.status == "ativa" {
        sugerir(cfg, &p, efetiva, meta_r, meta_p, prazo_passou)
    } else {
        ("decidido".into(), "Piloto encerrado.".into())
    };
    Ok(Piloto {
        campanha_id,
        codigo: c.codigo,
        nome: c.nome,
        status: c.status,
        hipotese_id: c.hipotese_id,
        amostra,
        meta_resposta_pct: meta_r,
        meta_propostas: meta_p,
        prazo: c.prazo,
        placar: p,
        sugestao,
        motivo_sugestao: motivo,
    })
}

enum_texto!(
    /// Decisão sobre o piloto: escalar, ajustar ou abandonar.
    DecisaoPiloto {
        Escalar => "escalar",
        Ajustar => "ajustar",
        Abandonar => "abandonar",
    }
);

/// O que a decisão do piloto fez.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ResultadoDecisao {
    /// O piloto.
    pub piloto: Piloto,
    /// Campanha completa criada ao escalar.
    pub campanha_nova_id: Option<i64>,
}

/// Registra a decisão do engenheiro sobre o piloto. Escalar cria a campanha completa
/// (mesmos filtros, modelos e canais; sem quem já foi abordado no piloto).
pub async fn piloto_decidir(
    db: &Db,
    cfg: &ConfigVendas,
    campanha_id: i64,
    decisao: DecisaoPiloto,
    notas: Option<String>,
) -> Resultado<ResultadoDecisao> {
    let pil = piloto(db, cfg, campanha_id).await?;
    if pil.status != "ativa" {
        return Err(Erro::Regra("Este piloto já foi decidido".into()));
    }
    let c = campanha::buscar(db, campanha_id).await?;
    let p = &pil.placar;
    let texto = format!(
        "Piloto {}: {} — {} abordadas, {}% de resposta, {} proposta(s), {} fechada(s).{}",
        c.codigo,
        decisao.as_str(),
        p.abordadas,
        p.taxa_resposta_pct,
        p.propostas,
        p.fechadas,
        db::opcional(&notas)
            .map(|n| format!(" {n}"))
            .unwrap_or_default()
    );
    let taxa_real = taxa_real(p);
    let nova = if decisao == DecisaoPiloto::Escalar {
        Some(escalar(db, &c).await?)
    } else {
        None
    };
    let mut tx = db.begin().await?;
    campanha::concluir_tx(&mut tx, campanha_id).await?;
    if let Some(h) = c.hipotese_id {
        let situacao = match decisao {
            DecisaoPiloto::Escalar => "validada",
            DecisaoPiloto::Ajustar => "ajustar",
            DecisaoPiloto::Abandonar => "abandonada",
        };
        Hipoteses::gravar_situacao(&mut tx, h, situacao, Some(texto.clone()), taxa_real).await?;
        let (tipo, pontos) = match decisao {
            DecisaoPiloto::Escalar => ("piloto_bom", 25),
            DecisaoPiloto::Ajustar => ("contra", -10),
            DecisaoPiloto::Abandonar => ("contra", -25),
        };
        Hipoteses::inserir_evidencia(&mut tx, h, tipo, &texto, None, pontos, "sistema").await?;
    }
    auditar(
        &mut tx,
        "campanha",
        campanha_id,
        "piloto_decidir",
        None::<&()>,
        Some(&json!({ "decisao": decisao, "nova": nova })),
    )
    .await?;
    tx.commit().await?;
    Ok(ResultadoDecisao {
        piloto: piloto(db, cfg, campanha_id).await?,
        campanha_nova_id: nova,
    })
}

/// Taxa real do piloto: fechadas/abordadas; sem fechamento ainda, propostas × 30%.
fn taxa_real(p: &Placar) -> Option<Decimal> {
    if p.abordadas > 0 {
        let f = if p.fechadas > 0 {
            p.fechadas as f64
        } else {
            p.propostas as f64 * 0.3
        };
        Decimal::from_f64(f * 100.0 / p.abordadas as f64).map(|d| d.round_dp(4))
    } else {
        None
    }
}

/// Escalar: a campanha completa com os mesmos filtros, modelos e canais, sem quem já foi abordado.
async fn escalar(db: &Db, c: &campanha::Campanha) -> Resultado<i64> {
    let modelos = c.modelos.as_ref().map(|m| m.0.clone());
    let mut filtros = c.filtros.0.clone();
    filtros.excluir_outras_campanhas = true;
    let v = campanha::criar(
        db,
        campanha::DadosCampanha {
            nome: c.nome.replace("Piloto: ", "").replace("Piloto ", "") + " (escala)",
            filtros,
            servico_id: c.servico_id,
            oferta: c.oferta.clone(),
            canais: c.canais.0.clone(),
            tom: crate::campanha::Tom::de_texto(&c.tom).ok(),
            gancho: c.gancho.clone(),
            nota_minima: c.nota_minima,
            modelos,
            usar_ia_pesquisa: Some(c.usar_ia_pesquisa),
            usar_ia_mensagens: Some(c.usar_ia_mensagens),
            hipotese_id: c.hipotese_id,
            segmento_id: c.segmento_id,
            ..Default::default()
        },
    )
    .await?;
    Ok(v.campanha.id)
}

/// Reação a [`PilotoCriado`]: a hipótese ainda em ideia passa a "em piloto".
pub fn ao_criar_piloto<'a>(tx: &'a mut Tx<'_>, e: &'a PilotoCriado) -> Reacao<'a> {
    Box::pin(Hipoteses::por_em_piloto(tx, e.hipotese_id))
}
