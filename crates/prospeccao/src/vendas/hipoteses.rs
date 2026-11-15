//! Hipóteses (serviço × segmento): motivos, evidências, tamanho do segmento, potencial e
//! prioridade, e o mercado (todas as hipóteses em ordem).

use super::metas::taxas;
use super::motivos::Motivo;
use super::pilotos::{piloto, Piloto};
use super::repositorio::{HipoteseNova, Hipoteses};
use super::segmentos::{segmento_buscar, segmento_tamanho};
use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Repositorio;
use eng_sistema::config::ConfigVendas;
use eng_sistema::db::{self, auditar, auditar_acao, obrigatorio, proximo_codigo, Db};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use ts_rs::TS;

enum_texto!(
    /// Situação da hipótese: ideia, em piloto, validada, ajustar ou abandonada.
    SituacaoHipotese {
        Ideia => "ideia",
        EmPiloto => "em_piloto",
        Validada => "validada",
        Ajustar => "ajustar",
        Abandonada => "abandonada",
    }
);

enum_texto!(
    /// Tipo de evidência a favor (ou contra) a hipótese.
    TipoEvidencia {
        VendaPropria => "venda_propria",
        PedidoOrcamento => "pedido_orcamento",
        FiscalizacaoNoticia => "fiscalizacao_noticia",
        Concorrente => "concorrente",
        ConversaDor => "conversa_dor",
        PilotoBom => "piloto_bom",
        Contra => "contra",
    }
);

impl TipoEvidencia {
    /// Os pontos do tipo.
    pub fn pontos_padrao(&self) -> i32 {
        match self {
            TipoEvidencia::VendaPropria => 15,
            TipoEvidencia::PedidoOrcamento => 10,
            TipoEvidencia::FiscalizacaoNoticia => 10,
            TipoEvidencia::Concorrente => 5,
            TipoEvidencia::ConversaDor => 10,
            TipoEvidencia::PilotoBom => 25,
            TipoEvidencia::Contra => -15,
        }
    }

    /// O nome do tipo para a tela.
    pub fn rotulo(&self) -> &'static str {
        match self {
            TipoEvidencia::VendaPropria => "Já vendi para esse segmento",
            TipoEvidencia::PedidoOrcamento => "Recebi pedido de orçamento",
            TipoEvidencia::FiscalizacaoNoticia => "Fiscalização ou notícia",
            TipoEvidencia::Concorrente => "Concorrente anunciando",
            TipoEvidencia::ConversaDor => "Conversa confirmando a dor",
            TipoEvidencia::PilotoBom => "Piloto com bom resultado",
            TipoEvidencia::Contra => "Evidência contra",
        }
    }
}

/// Uma evidência a favor ou contra a hipótese.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Evidencia {
    /// Identificador no banco.
    pub id: i64,
    /// Hipótese (id).
    pub hipotese_id: i64,
    /// Tipo da evidência.
    #[ts(as = "TipoEvidencia")]
    pub tipo: String,
    /// O que foi visto.
    pub descricao: String,
    /// Endereço para abrir na tela.
    pub link: Option<String>,
    /// Pontos (quanto pesa; negativo = contra)
    pub pontos: i32,
    /// De onde veio: `engenheiro`, `piloto` ou `sistema`
    pub origem: String,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
}

/// A hipótese (serviço × segmento) como está no banco.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct HipoteseLinha {
    /// Identificador no banco.
    pub id: i64,
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: String,
    /// Nome da hipótese.
    pub nome: String,
    /// Serviço do catálogo (id).
    pub servico_id: i64,
    /// Nome do serviço (para mostrar).
    pub servico_nome: String,
    /// Preço base do serviço.
    #[ts(type = "string")]
    pub preco_base: Decimal,
    /// Segmento (id).
    pub segmento_id: i64,
    /// Nome do segmento.
    pub segmento_nome: String,
    /// Ticket esperado (vazio = o preço base)
    #[ts(type = "string | null")]
    pub ticket: Option<Decimal>,
    /// Situação da hipótese.
    #[ts(as = "SituacaoHipotese")]
    pub situacao: String,
    /// Empresas do segmento na base (última contagem)
    pub tamanho: Option<i32>,
    /// Quando foi contada.
    pub tamanho_em: Option<NaiveDateTime>,
    /// Taxa de resposta real (dos pilotos)
    #[ts(type = "string | null")]
    pub taxa_real: Option<Decimal>,
    /// Anotações livres.
    pub notas: Option<String>,
    /// Última decisão sobre a hipótese.
    pub decisao: Option<String>,
    /// De onde veio: `engenheiro` ou `ia`
    pub origem: String,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
    /// Quando foi arquivado (`None` = ativo).
    pub arquivado_em: Option<NaiveDateTime>,
}

/// Números da hipótese (o "porquê" da prioridade fica visível).
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Calculo {
    /// Maior força entre os motivos.
    pub forca_max: i16,
    /// Taxa de resposta esperada, pela força dos motivos (%)
    pub taxa_esperada_pct: f64,
    /// Taxa usada no potencial: a real (de piloto) se houver, senão a esperada.
    pub taxa_usada_pct: f64,
    /// A taxa usada é a real.
    pub taxa_e_real: bool,
    /// Ticket usado.
    #[ts(type = "string")]
    pub ticket: Decimal,
    /// Empresas do segmento.
    pub tamanho: Option<i32>,
    /// Potencial (tamanho × taxa × ticket)
    #[ts(type = "string")]
    pub potencial: Decimal,
    /// Confiança na hipótese (0–100, pelas evidências)
    pub confianca: i32,
    /// Prioridade (maior = mais urgente).
    #[ts(type = "string")]
    pub prioridade: Decimal,
    /// Explicação em frases curtas.
    pub explicacao: Vec<String>,
}

/// A hipótese com motivos, evidências, o cálculo e os pilotos.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Hipotese {
    /// A hipótese.
    #[serde(flatten)]
    pub h: HipoteseLinha,
    /// Os motivos de compra.
    pub motivos: Vec<Motivo>,
    /// As evidências.
    pub evidencias: Vec<Evidencia>,
    /// Os números.
    pub calculo: Calculo,
    /// Os pilotos.
    pub pilotos: Vec<Piloto>,
}

/// Confiança: 20 + evidências (vendas próprias contam até +30), entre 0 e 100.
pub fn confianca(evidencias: &[(String, i32)]) -> i32 {
    let mut vendas = 0;
    let mut outros = 0;
    for (t, p) in evidencias {
        if t == "venda_propria" {
            vendas += p;
        } else {
            outros += p;
        }
    }
    (20 + vendas.min(30) + outros).clamp(0, 100)
}

/// Taxa, potencial, confiança e prioridade da hipótese, com a explicação.
pub fn calcular(
    cfg: &ConfigVendas,
    forca_max: i16,
    tamanho: Option<i32>,
    ticket: Decimal,
    taxa_real: Option<Decimal>,
    evidencias: &[(String, i32)],
) -> Calculo {
    let idx = (forca_max.clamp(1, 5) - 1) as usize;
    let esperada = if forca_max == 0 {
        0.0
    } else {
        cfg.taxa_por_forca[idx]
    };
    let real = taxa_real.and_then(|t| t.to_f64());
    let usada = real.unwrap_or(esperada);
    let conf = confianca(evidencias);
    let tam = tamanho.unwrap_or(0);
    let potencial = (Decimal::from(tam) * ticket * Decimal::from_f64(usada).unwrap_or_default()
        / Decimal::from(100))
    .round_dp(2);
    let prioridade = (potencial * Decimal::from(conf) / Decimal::from(100)).round_dp(2);
    let mut explicacao = vec![];
    if forca_max == 0 {
        explicacao.push("Sem motivo de compra ligado: ligue ao menos um motivo.".into());
    } else {
        explicacao.push(format!(
            "Motivo mais forte: força {forca_max} → taxa esperada {esperada}%."
        ));
    }
    if let Some(r) = real {
        explicacao.push(format!(
            "Taxa real medida no piloto: {r:.2}% (substitui a esperada)."
        ));
    }
    match tamanho {
        Some(t) => explicacao.push(format!(
            "{t} empresas no segmento (sem clientes e sem \"não contatar\")."
        )),
        None => explicacao.push("Tamanho ainda não medido: clique em Medir.".into()),
    }
    explicacao.push(format!("Confiança {conf}/100 (20 + evidências)."));
    Calculo {
        forca_max,
        taxa_esperada_pct: esperada,
        taxa_usada_pct: usada,
        taxa_e_real: real.is_some(),
        ticket,
        tamanho,
        potencial,
        confianca: conf,
        prioridade,
        explicacao,
    }
}

async fn montar(db: &Db, cfg: &ConfigVendas, h: HipoteseLinha) -> Resultado<Hipotese> {
    let motivos = Hipoteses::motivos(db, h.id).await?;
    let evidencias = Hipoteses::evidencias(db, h.id).await?;
    let ev: Vec<(String, i32)> = evidencias
        .iter()
        .map(|e| (e.tipo.clone(), e.pontos))
        .collect();
    let forca = motivos
        .iter()
        .filter(|m| m.arquivado_em.is_none())
        .map(|m| m.forca)
        .max()
        .unwrap_or(0);
    let (ticket, estimado) = ticket_de(db, &h).await?;
    let mut calculo = calcular(cfg, forca, h.tamanho, ticket, h.taxa_real, &ev);
    if estimado {
        calculo.explicacao.push(format!(
            "Ticket estimado em R$ {} (serviço sob orçamento): informe o ticket da hipótese para um número melhor.",
            eng_plataforma::dinheiro::valor(ticket)
        ));
    }
    let mut pilotos = vec![];
    for id in Hipoteses::pilotos(db, h.id).await? {
        pilotos.push(piloto(db, cfg, id).await?);
    }
    Ok(Hipotese {
        h,
        motivos,
        evidencias,
        calculo,
        pilotos,
    })
}

/// Ticket da hipótese: o informado, senão o preço base do serviço, senão o ticket médio (histórico ou estimado).
async fn ticket_de(db: &Db, h: &HipoteseLinha) -> Resultado<(Decimal, bool)> {
    Ok(match (h.ticket, h.preco_base > Decimal::ZERO) {
        (Some(t), _) => (t, false),
        (None, true) => (h.preco_base, false),
        (None, false) => (taxas(db).await?.ticket_medio, true),
    })
}

/// A hipótese completa.
pub async fn hipotese_ver(db: &Db, cfg: &ConfigVendas, id: i64) -> Resultado<Hipotese> {
    let h = Hipoteses::buscar(db, id).await?;
    montar(db, cfg, h).await
}

/// Uma hipótese na lista do mercado.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ItemMercado {
    /// A hipótese.
    #[serde(flatten)]
    pub h: HipoteseLinha,
    /// Os motivos (descrições)
    pub motivos: Vec<String>,
    /// Quantas evidências.
    pub evidencias: usize,
    /// Os números.
    pub calculo: Calculo,
    /// Pilotos ativos.
    pub pilotos_ativos: usize,
}

/// Mercado: todas as hipóteses, da maior prioridade para a menor.
pub async fn mercado(
    db: &Db,
    cfg: &ConfigVendas,
    incluir_abandonadas: bool,
) -> Resultado<Vec<ItemMercado>> {
    let linhas = Hipoteses::listar(db, incluir_abandonadas).await?;
    let mut out = vec![];
    let ticket_padrao = taxas(db).await?.ticket_medio;
    for h in linhas {
        let motivos = Hipoteses::motivos(db, h.id).await?;
        let ev = Hipoteses::pontos(db, h.id).await?;
        let ativos = Hipoteses::pilotos_ativos(db, h.id).await?;
        let forca = motivos
            .iter()
            .filter(|m| m.arquivado_em.is_none())
            .map(|m| m.forca)
            .max()
            .unwrap_or(0);
        let ticket = match (h.ticket, h.preco_base > Decimal::ZERO) {
            (Some(t), _) => t,
            (None, true) => h.preco_base,
            (None, false) => ticket_padrao,
        };
        let calculo = calcular(cfg, forca, h.tamanho, ticket, h.taxa_real, &ev);
        out.push(ItemMercado {
            motivos: motivos.iter().map(|m| m.descricao.clone()).collect(),
            evidencias: ev.len(),
            calculo,
            pilotos_ativos: ativos as usize,
            h,
        });
    }
    out.sort_by(|a, b| {
        b.calculo
            .prioridade
            .cmp(&a.calculo.prioridade)
            .then(b.calculo.confianca.cmp(&a.calculo.confianca))
    });
    Ok(out)
}

/// O que a tela manda para criar ou editar uma hipótese.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosHipotese {
    /// Nome (vazio = o serviço e o segmento)
    pub nome: Option<String>,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Segmento (id).
    pub segmento_id: Option<i64>,
    /// Ticket esperado.
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub ticket: Option<Decimal>,
    /// Motivos de compra (ids)
    #[ts(optional = nullable, as = "Option<Vec<i64>>")]
    pub motivos: Vec<i64>,
    /// Anotações livres.
    pub notas: Option<String>,
    /// De onde veio (padrão: engenheiro)
    pub origem: Option<String>,
}

/// Cria ou edita a hipótese e troca os motivos.
pub async fn hipotese_salvar(
    db: &Db,
    cfg: &ConfigVendas,
    id: Option<i64>,
    d: DadosHipotese,
) -> Resultado<Hipotese> {
    let servico_id = d
        .servico_id
        .ok_or_else(|| Erro::validacao("servico_id", "Escolha o serviço"))?;
    let segmento_id = d
        .segmento_id
        .ok_or_else(|| Erro::validacao("segmento_id", "Escolha o segmento"))?;
    let serv = eng_crm::catalogo::buscar(db, servico_id).await?;
    let seg = segmento_buscar(db, segmento_id).await?;
    if let Some(t) = d.ticket {
        if t <= Decimal::ZERO {
            return Err(Erro::validacao("ticket", "Ticket deve ser maior que zero"));
        }
    }
    let nome = db::opcional(&d.nome).unwrap_or_else(|| format!("{} para {}", serv.nome, seg.nome));
    let origem = if d.origem.as_deref() == Some("ia") {
        "ia"
    } else {
        "engenheiro"
    };
    let nova = HipoteseNova {
        nome: &nome,
        servico_id,
        segmento_id,
        ticket: d.ticket,
        notas: db::opcional(&d.notas),
    };
    let mut tx = db.begin().await?;
    let id = match id {
        None => {
            let codigo = proximo_codigo(&mut tx, "HP").await?;
            Hipoteses::inserir(&mut tx, &codigo, &nova, origem).await?
        }
        Some(id) => {
            let seg_antes = Hipoteses::segmento_de(&mut tx, id)
                .await?
                .ok_or_else(|| Erro::NaoEncontrado("Hipótese".into()))?;
            Hipoteses::atualizar(&mut tx, id, &nova, seg_antes == segmento_id).await?;
            id
        }
    };
    Hipoteses::trocar_motivos(&mut tx, id, &d.motivos).await?;
    auditar(
        &mut tx,
        "hipotese",
        id,
        "salvar",
        None::<&()>,
        Some(&json!({ "nome": nome })),
    )
    .await?;
    tx.commit().await?;
    hipotese_ver(db, cfg, id).await
}

/// Mede o tamanho do segmento agora (contagem na base da Receita).
pub async fn hipotese_medir(db: &Db, cfg: &ConfigVendas, id: i64) -> Resultado<Hipotese> {
    let h = hipotese_ver(db, cfg, id).await?;
    let seg = segmento_buscar(db, h.h.segmento_id).await?;
    let c = segmento_tamanho(db, &seg.filtros.0).await?;
    if !c.ufs_faltando.is_empty() {
        return Err(Erro::Regra(format!(
            "Importe a base da Receita de {} antes de medir (Configurações → Base da Receita)",
            c.ufs_faltando.join(", ")
        )));
    }
    let mut tx = db.begin().await?;
    Hipoteses::gravar_tamanho(&mut tx, id, c.total as i32).await?;
    auditar(
        &mut tx,
        "hipotese",
        id,
        "medir",
        Some(&json!({ "tamanho": h.h.tamanho })),
        Some(&json!({ "tamanho": c.total })),
    )
    .await?;
    tx.commit().await?;
    hipotese_ver(db, cfg, id).await
}

/// Muda a situação (e anota a decisão).
pub async fn hipotese_situacao(
    db: &Db,
    cfg: &ConfigVendas,
    id: i64,
    situacao: SituacaoHipotese,
    decisao: Option<String>,
) -> Resultado<Hipotese> {
    let antes = hipotese_ver(db, cfg, id).await?;
    let mut tx = db.begin().await?;
    Hipoteses::gravar_situacao(&mut tx, id, situacao.as_str(), db::opcional(&decisao), None)
        .await?;
    auditar(
        &mut tx,
        "hipotese",
        id,
        "situacao",
        Some(&antes.h.situacao),
        Some(&situacao),
    )
    .await?;
    tx.commit().await?;
    hipotese_ver(db, cfg, id).await
}

/// Arquiva a hipótese.
pub async fn hipotese_arquivar(db: &Db, id: i64) -> Resultado<()> {
    eng_sistema::db::arquivar(db, "hipotese", id).await
}

/// O que a tela manda para registrar uma evidência.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosEvidencia {
    /// Tipo da evidência.
    pub tipo: Option<TipoEvidencia>,
    /// O que foi visto.
    #[ts(optional = nullable, as = "Option<String>")]
    pub descricao: String,
    /// Endereço para abrir na tela.
    pub link: Option<String>,
    /// Padrão: os pontos do tipo. "Contra" aceita de -10 a -25.
    pub pontos: Option<i32>,
    /// De onde veio (padrão: engenheiro)
    pub origem: Option<String>,
}

/// Registra uma evidência (os pontos vêm do tipo; "contra" aceita de -10 a -25).
pub async fn evidencia_adicionar(
    db: &Db,
    cfg: &ConfigVendas,
    hipotese_id: i64,
    d: DadosEvidencia,
) -> Resultado<Hipotese> {
    let tipo = d
        .tipo
        .ok_or_else(|| Erro::validacao("tipo", "Escolha o tipo da evidência"))?;
    let descricao = obrigatorio("descricao", "Descrição", &d.descricao)?;
    let pontos = match tipo {
        TipoEvidencia::Contra => d.pontos.map(|p| -p.abs()).unwrap_or(-15).clamp(-25, -10),
        t => t.pontos_padrao(),
    };
    hipotese_ver(db, cfg, hipotese_id).await?;
    let origem = if d.origem.as_deref() == Some("ia") {
        "ia"
    } else {
        "engenheiro"
    };
    let mut tx = db.begin().await?;
    let r = Hipoteses::inserir_evidencia(
        &mut tx,
        hipotese_id,
        tipo.as_str(),
        &descricao,
        db::opcional(&d.link),
        pontos,
        origem,
    )
    .await?;
    auditar_acao(&mut tx, "evidencia", r, "criar").await?;
    tx.commit().await?;
    hipotese_ver(db, cfg, hipotese_id).await
}

/// Retira a evidência (fica arquivada).
pub async fn evidencia_remover(db: &Db, cfg: &ConfigVendas, id: i64) -> Resultado<Hipotese> {
    let mut tx = db.begin().await?;
    let h = Hipoteses::hipotese_da_evidencia(&mut tx, id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Evidência".into()))?;
    Hipoteses::arquivar_evidencia(&mut tx, id).await?;
    auditar_acao(&mut tx, "evidencia", id, "arquivar").await?;
    tx.commit().await?;
    hipotese_ver(db, cfg, h).await
}

/// Já há hipótese ativa para o serviço no segmento?
pub async fn hipotese_existe(db: &Db, servico_id: i64, segmento_id: i64) -> Resultado<bool> {
    Hipoteses::existe(db, servico_id, segmento_id).await
}

/// O engenheiro aceita a hipótese sugerida pela IA (passa a ser dele).
pub async fn hipotese_aceitar(db: &Db, id: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    if !Hipoteses::aceitar(&mut tx, id).await? {
        return Err(Erro::NaoEncontrado("Hipótese".into()));
    }
    auditar_acao(&mut tx, "hipotese", id, "aceitar").await?;
    tx.commit().await?;
    Ok(())
}
