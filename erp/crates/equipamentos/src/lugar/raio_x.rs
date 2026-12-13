//! O Raio-X da obra (fase 22, F22-R06), como o Raio-X dos leads do CRM: as evidências numeradas sobre a obra (o
//! cadastro, o CNO, as fotos de satélite com as datas, os dados públicos, os equipamentos e as pendências) e, em
//! cima delas, o resumo, os pontos de atenção e as perguntas para a próxima visita.
//!
//! Com a IA local, ela escreve o texto citando as evidências ([E3]). Sem a IA (ou quando ela não responde), o ERP
//! monta o mesmo com regras e diz isso na tela. O Raio-X fica guardado com a data (`raio_x_obra`).

use super::repositorio::RaiosX;
use super::{FotoSatelite, LugarDaObra};
use crate::cno::NoCno;
use crate::inspecoes_repositorio::Pendencias;
use crate::obras::{self, ObraCompleta};
use crate::periodicidade::Situacao;
use chrono::{NaiveDate, NaiveDateTime};
use eng_erp_inspecao_base::checklist::Responsavel;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::ConfigIa;
use eng_sistema::db::{hoje, Db};
use eng_sistema::ia::{Esquema, Ia};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Um fato sobre a obra, com o número e a fonte.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct EvidenciaObra {
    /// O número (E1, E2...), para o texto citar.
    pub numero: u32,
    /// De onde veio: `cadastro`, `cno`, `satelite`, `ibge`, `altitude`, `osm`, `equipamentos` ou `pendencias`.
    pub fonte: String,
    /// O fato, numa frase.
    pub fato: String,
}

/// O Raio-X da obra.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct RaioXObra {
    /// O resumo da obra, em poucas frases.
    pub resumo: String,
    /// O que pede atenção.
    pub atencao: Vec<String>,
    /// As perguntas para a próxima visita.
    pub perguntas: Vec<String>,
    /// As evidências numeradas.
    pub evidencias: Vec<EvidenciaObra>,
    /// Por que saiu sem a IA (a IA desligada ou sem resposta); nada quando veio da IA ou foi pedido sem ela.
    #[ts(optional = nullable)]
    pub aviso: Option<String>,
}

/// O Raio-X guardado.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct RaioXObraGravado {
    /// O id.
    pub id: i64,
    /// `ia` ou `regras`.
    pub origem: String,
    /// Quando foi gerado.
    pub gerado_em: NaiveDateTime,
    /// O conteúdo.
    pub dados: RaioXObra,
}

/// Uma pendência aberta de um equipamento da obra (o que o Raio-X precisa dela).
#[derive(Debug, Clone, PartialEq)]
pub struct PendenciaAberta {
    /// O equipamento.
    pub equipamento: String,
    /// O texto.
    pub texto: String,
    /// Desde quando.
    pub aberta_em: NaiveDate,
    /// Quem resolve.
    pub da_obra: bool,
}

/// Tudo que o Raio-X olha da obra, já lido do banco (as regras abaixo são puras e testadas).
#[derive(Debug, Clone)]
pub struct Material {
    /// A ficha da obra.
    pub obra: ObraCompleta,
    /// O lugar (a foto, as fotos antigas e os dados públicos).
    pub lugar: LugarDaObra,
    /// As pendências abertas dos equipamentos que estão na obra.
    pub pendencias: Vec<PendenciaAberta>,
    /// Hoje (para a idade da foto e das pendências).
    pub hoje: NaiveDate,
}

/// A data no jeito brasileiro.
fn br(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// A idade da foto em meses, vista de hoje.
fn meses_da_foto(f: &FotoSatelite, hoje: NaiveDate) -> Option<i64> {
    Some((hoje - f.data?).num_days() / 30)
}

/// A frase da foto de satélite: a data, a resolução e de quem é.
fn frase_da_foto(f: &FotoSatelite) -> String {
    let mut t = match f.data {
        Some(d) => format!("A foto de satélite atual do ponto é de {}", br(d)),
        None => "A foto de satélite atual do ponto não tem data informada".into(),
    };
    if let Some(r) = f.resolucao_m {
        t.push_str(&format!(", com {:.0} cm por pixel", r * 100.0));
    }
    if let Some(o) = &f.origem {
        t.push_str(&format!(", de {o}"));
    }
    t + " (Esri)."
}

/// As evidências do cadastro e do CNO.
fn evidencias_da_ficha(m: &Material, ev: &mut Vec<(String, String)>) {
    let d = &m.obra.resumo.dados;
    let onde = [d.endereco.as_deref(), d.cidade.as_deref(), d.uf.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
    let mut f = format!("A obra se chama {}.", d.nome);
    if let Some(c) = &d.construtora {
        f.push_str(&format!(" Construtora: {c}."));
    }
    if !onde.is_empty() {
        f.push_str(&format!(" Endereço: {onde}."));
    }
    ev.push(("cadastro".into(), f));
    match &d.contato_nome {
        Some(c) => ev.push(("cadastro".into(), format!("O contato no canteiro é {c}."))),
        None => ev.push((
            "cadastro".into(),
            "O cadastro não tem o contato no canteiro.".into(),
        )),
    }
    if let Some(o) = d
        .observacoes
        .as_deref()
        .map(str::trim)
        .filter(|o| !o.is_empty())
    {
        ev.push(("cadastro".into(), format!("Observações do cadastro: {o}")));
    }
    match (&d.cno, &m.obra.resumo.no_cno) {
        (None, _) => ev.push((
            "cno".into(),
            "A obra não tem o número do CNO no cadastro.".into(),
        )),
        (
            Some(n),
            Some(NoCno {
                achado: Some(false),
                ..
            }),
        ) => ev.push((
            "cno".into(),
            format!("O número {n} não está no CNO da Receita."),
        )),
        (Some(n), Some(c)) if c.situacao.is_some() => {
            let mut t = format!(
                "No CNO, a obra {n} está {}",
                c.situacao.as_deref().unwrap_or("")
            );
            if let Some(s) = c.situacao_data {
                t.push_str(&format!(" desde {}", br(s)));
            }
            if let Some(i) = c.inicio {
                t.push_str(&format!("; o início registrado é {}", br(i)));
            }
            if let Some(r) = &c.responsavel {
                t.push_str(&format!("; o responsável é {r}"));
            }
            ev.push(("cno".into(), t + "."));
        }
        (Some(n), _) => ev.push((
            "cno".into(),
            format!("O número do CNO é {n}, ainda não conferido na Receita."),
        )),
    }
}

/// As evidências do lugar: as fotos de satélite e os dados públicos.
fn evidencias_do_lugar(m: &Material, ev: &mut Vec<(String, String)>) {
    let l = &m.lugar;
    if l.ponto.is_none() {
        ev.push((
            "satelite".into(),
            "A obra ainda não tem o ponto marcado no mapa.".into(),
        ));
    }
    if let Some(f) = &l.foto {
        ev.push(("satelite".into(), frase_da_foto(f)));
    }
    if l.antigas.len() > 1 {
        let datas: Vec<String> = l.antigas.iter().filter_map(|f| f.data).map(br).collect();
        ev.push((
            "satelite".into(),
            format!(
                "O arquivo do Esri tem {} fotos do ponto: {}.",
                datas.len(),
                datas.join(", ")
            ),
        ));
    }
    let p = &l.publicos;
    if let Some(mu) = &p.municipio {
        let mut t = format!(
            "O município é {} ({}), código IBGE {}",
            mu.nome,
            mu.uf.as_deref().unwrap_or(""),
            mu.codigo
        );
        if let (Some(pop), Some(ano)) = (mu.populacao, mu.ano_censo) {
            t.push_str(&format!(", com {pop} habitantes no censo {ano}"));
        }
        ev.push(("ibge".into(), t + "."));
    }
    if let Some(a) = p.altitude_m {
        ev.push((
            "altitude".into(),
            format!("O terreno no ponto está a {a:.0} m de altitude."),
        ));
    }
    if let Some(e) = &p.endereco_osm {
        ev.push((
            "osm".into(),
            format!("O OpenStreetMap dá para o ponto o endereço: {e}."),
        ));
    }
    evidencias_da_vizinhanca(p, ev);
}

/// As evidências da fase 23: o prédio no ponto, as obras federais da cidade e os diários que citam o CNO.
fn evidencias_da_vizinhanca(p: &super::DadosPublicos, ev: &mut Vec<(String, String)>) {
    if let Some(pr) = &p.predio {
        let mut f = format!(
            "O prédio no ponto tem contorno de {:.0} m² no OpenStreetMap ({})",
            pr.area_m2,
            eng_fontes::predio::tipo_em_portugues(&pr.tipo)
        );
        if let Some(a) = pr.andares {
            f.push_str(&format!(", {a} andar(es)"));
        }
        ev.push(("osm".into(), f + "."));
    }
    if let Some((n, l)) = p.obras_federais.as_ref().filter(|(n, _)| *n > 0) {
        let nomes: Vec<&str> = l.iter().take(2).map(|o| o.nome.as_str()).collect();
        ev.push((
            "obrasgov".into(),
            format!(
                "{n} obra(s) federal(is) em execução na cidade, entre elas: {}.",
                nomes.join("; ")
            ),
        ));
    }
    if let Some((n, l)) = p.diarios.as_ref().filter(|(n, _)| *n > 0) {
        let m = &l[0];
        let quando = m.data.map(br).unwrap_or_default();
        ev.push((
            "diarios".into(),
            format!("{n} diário(s) oficial(is) citam o CNO da obra; o mais novo é de {}/{} de {quando}.", m.cidade, m.uf),
        ));
    }
    if let Some(a) = p.atos_jf.as_ref().and_then(|l| l.first()) {
        let quando = a.data.map(br).unwrap_or_default();
        let n = p.atos_jf.as_ref().map_or(0, Vec::len);
        ev.push((
            "diario_jf".into(),
            format!("{n} ato(s) do Diário Oficial de Juiz de Fora citam o CNO; o mais novo é de {quando}, {}.", a.tipo),
        ));
    }
}

/// As evidências dos equipamentos e das pendências.
fn evidencias_dos_equipamentos(m: &Material, ev: &mut Vec<(String, String)>) {
    if m.obra.equipamentos.is_empty() {
        ev.push((
            "equipamentos".into(),
            "Nenhum equipamento está na obra agora.".into(),
        ));
    }
    for e in &m.obra.equipamentos {
        let mut t = format!(
            "Na obra: {} ({}), de {}",
            e.identificacao, e.tipo_nome, e.parceiro_nome
        );
        if let Some(p) = e.proxima {
            t.push_str(&format!("; a próxima inspeção é em {}", br(p)));
        }
        if e.situacao == Some(Situacao::Atrasada) {
            t.push_str(", com a inspeção atrasada");
        }
        ev.push(("equipamentos".into(), t + "."));
    }
    if !m.obra.anteriores.is_empty() {
        ev.push((
            "equipamentos".into(),
            format!(
                "{} equipamento(s) já passaram pela obra.",
                m.obra.anteriores.len()
            ),
        ));
    }
    for p in &m.pendencias {
        let quem = if p.da_obra {
            "da obra"
        } else {
            "do dono do equipamento"
        };
        ev.push((
            "pendencias".into(),
            format!(
                "Pendência {quem} em {}, aberta em {}: {}",
                p.equipamento,
                br(p.aberta_em),
                p.texto
            ),
        ));
    }
}

/// As evidências numeradas, na ordem: a ficha e o CNO, o lugar, os equipamentos e as pendências.
pub fn evidencias(m: &Material) -> Vec<EvidenciaObra> {
    let mut ev = Vec::new();
    evidencias_da_ficha(m, &mut ev);
    evidencias_do_lugar(m, &mut ev);
    evidencias_dos_equipamentos(m, &mut ev);
    ev.into_iter()
        .enumerate()
        .map(|(i, (fonte, fato))| EvidenciaObra {
            numero: i as u32 + 1,
            fonte,
            fato,
        })
        .collect()
}

/// O número da primeira evidência da fonte (para as regras citarem).
fn citar(ev: &[EvidenciaObra], fonte: &str) -> String {
    ev.iter()
        .find(|e| e.fonte == fonte)
        .map(|e| format!(" [E{}]", e.numero))
        .unwrap_or_default()
}

/// As regras do cadastro e do CNO: o número que falta, o que não está na Receita, a obra parada com equipamento.
fn regras_do_cno(
    m: &Material,
    ev: &[EvidenciaObra],
    atencao: &mut Vec<String>,
    perguntas: &mut Vec<String>,
) {
    let d = &m.obra.resumo.dados;
    let cno = citar(ev, "cno");
    match &m.obra.resumo.no_cno {
        _ if d.cno.is_none() => perguntas.push(format!("Qual é o número do CNO da obra?{cno}")),
        Some(NoCno {
            achado: Some(false),
            ..
        }) => atencao.push(format!(
            "O número do CNO não está na Receita: confira com a construtora.{cno}"
        )),
        Some(c)
            if c.situacao.as_deref().is_some_and(|s| s != "ativa")
                && !m.obra.equipamentos.is_empty() =>
        {
            atencao.push(format!(
                "A obra não está ativa no CNO, mas tem equipamento dentro.{cno}"
            ))
        }
        _ => {}
    }
    if d.contato_nome.is_none() {
        perguntas.push(format!(
            "Quem é o contato no canteiro?{}",
            citar_fato(ev, "contato no canteiro")
        ));
    }
}

/// As regras do lugar: a foto de satélite com um ano ou mais e a obra sem o ponto no mapa.
fn regras_do_lugar(
    m: &Material,
    ev: &[EvidenciaObra],
    atencao: &mut Vec<String>,
    perguntas: &mut Vec<String>,
) {
    let meses = m
        .lugar
        .foto
        .as_ref()
        .and_then(|f| meses_da_foto(f, m.hoje))
        .filter(|&x| x >= 12);
    if let Some(meses) = meses {
        atencao.push(format!(
            "A foto de satélite tem {meses} meses: o canteiro pode estar diferente.{}",
            citar(ev, "satelite")
        ));
        perguntas.push(
            "O que mudou no canteiro desde a foto de satélite (estrutura, acessos, rede elétrica)?"
                .into(),
        );
    }
    if m.lugar.ponto.is_none() {
        atencao.push("Sem o ponto da obra no mapa: marque o ponto para ver o satélite.".into());
    }
}

/// As regras dos equipamentos: a inspeção atrasada e as pendências da obra (as antigas pedem atenção).
fn regras_dos_equipamentos(
    m: &Material,
    ev: &[EvidenciaObra],
    atencao: &mut Vec<String>,
    perguntas: &mut Vec<String>,
) {
    for e in m
        .obra
        .equipamentos
        .iter()
        .filter(|e| e.situacao == Some(Situacao::Atrasada))
    {
        atencao.push(format!(
            "A inspeção de {} está atrasada.{}",
            e.identificacao,
            citar(ev, "equipamentos")
        ));
    }
    let da_obra = m.pendencias.iter().filter(|p| p.da_obra);
    let velhas = da_obra
        .clone()
        .filter(|p| (m.hoje - p.aberta_em).num_days() > 30)
        .count();
    if velhas > 0 {
        atencao.push(format!(
            "{velhas} pendência(s) da obra abertas há mais de 30 dias.{}",
            citar(ev, "pendencias")
        ));
    }
    if da_obra.count() > 0 {
        perguntas.push(format!(
            "As pendências da obra já foram resolvidas?{}",
            citar(ev, "pendencias")
        ));
    }
}

/// O número da evidência cujo fato tem o trecho (quando a fonte tem várias, como o cadastro).
fn citar_fato(ev: &[EvidenciaObra], trecho: &str) -> String {
    ev.iter()
        .find(|e| e.fato.contains(trecho))
        .map(|e| format!(" [E{}]", e.numero))
        .unwrap_or_default()
}

/// "1 equipamento", "2 equipamentos", "nenhum equipamento".
fn quantos(n: usize, um: &str, varios: &str, nenhum: &str) -> String {
    match n {
        0 => nenhum.to_string(),
        1 => format!("1 {um}"),
        _ => format!("{n} {varios}"),
    }
}

/// O Raio-X montado com regras, sem a IA (F22-R06, item 4): o resumo em números e as regras acima.
pub fn por_regras(m: &Material, ev: Vec<EvidenciaObra>) -> RaioXObra {
    let da_obra = m.pendencias.iter().filter(|p| p.da_obra).count();
    let mut resumo = format!(
        "{}: {} na obra e {}",
        m.obra.resumo.dados.nome,
        quantos(
            m.obra.equipamentos.len(),
            "equipamento",
            "equipamentos",
            "nenhum equipamento"
        ),
        quantos(
            m.pendencias.len(),
            "pendência aberta",
            "pendências abertas",
            "nenhuma pendência aberta"
        ),
    );
    resumo.push_str(&match (m.pendencias.len(), da_obra) {
        (0, _) => ".".to_string(),
        (_, 0) => ", nenhuma da obra.".to_string(),
        (1, 1) => ", da obra.".to_string(),
        (_, n) => format!(", {n} da obra."),
    });
    if let Some(f) = &m.lugar.foto {
        resumo.push(' ');
        resumo.push_str(&frase_da_foto(f));
    }
    let (mut atencao, mut perguntas) = (Vec::new(), Vec::new());
    regras_do_cno(m, &ev, &mut atencao, &mut perguntas);
    regras_do_lugar(m, &ev, &mut atencao, &mut perguntas);
    regras_dos_equipamentos(m, &ev, &mut atencao, &mut perguntas);
    RaioXObra {
        resumo,
        atencao,
        perguntas,
        evidencias: ev,
        aviso: None,
    }
}

/// O texto que vai para a IA: as evidências numeradas.
fn texto_para_ia(ev: &[EvidenciaObra]) -> String {
    ev.iter()
        .map(|e| format!("E{} [{}] {}", e.numero, e.fonte, e.fato))
        .collect::<Vec<_>>()
        .join("\n")
}

/// O Raio-X escrito pela IA local; `Err(aviso)` quando ela não pode responder agora.
async fn pela_ia(ia: &Ia, cfg: &ConfigIa, ev: &[EvidenciaObra]) -> Result<RaioXObra, String> {
    let sistema = "Você ajuda um engenheiro, responsável técnico de uma locadora de equipamentos de obra (gruas, \
mini gruas, elevadores de cremalheira e balancins). Recebe fatos numerados sobre uma obra. Escreva em português do \
Brasil, em frases curtas. Use só os fatos; cite o número entre colchetes, como [E3]. Não invente dados. \
Resumo: até 4 frases sobre a obra e a situação dos equipamentos. Atenção: riscos e prazos que pedem ação. \
Perguntas: o que perguntar ou conferir na próxima visita ao canteiro.";
    let esquema = Esquema::Objeto(vec![
        ("resumo", Esquema::Texto),
        ("atencao", Esquema::ListaTexto { max: 6 }),
        ("perguntas", Esquema::ListaTexto { max: 6 }),
    ]);
    let v = eng_erp_sugestoes::perguntar(
        ia,
        cfg,
        sistema,
        &format!("Fatos da obra:\n{}", texto_para_ia(ev)),
        &esquema,
        700,
    )
    .await?;
    let lista = |c: &str| -> Vec<String> {
        v.get(c)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(String::from)
            .collect()
    };
    let resumo = v
        .get("resumo")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string();
    if resumo.is_empty() {
        return Err("A IA respondeu vazio; Raio-X sem a IA".into());
    }
    Ok(RaioXObra {
        resumo,
        atencao: lista("atencao"),
        perguntas: lista("perguntas"),
        evidencias: ev.to_vec(),
        aviso: None,
    })
}

/// Lê do banco o que o Raio-X olha da obra.
async fn juntar(db: &Db, obra_id: i64) -> Resultado<Material> {
    let obra = obras::ver(db, obra_id).await?;
    let lugar = super::ver(db, obra_id).await?;
    let mut pendencias = Vec::new();
    for e in &obra.equipamentos {
        for p in Pendencias::do_equipamento(db, e.id)
            .await?
            .iter()
            .map(|l| l.pendencia())
            .filter(|p| p.aberta)
        {
            pendencias.push(PendenciaAberta {
                equipamento: e.identificacao.clone(),
                texto: p.texto,
                aberta_em: p.aberta_em,
                da_obra: p.responsavel == Responsavel::Obra,
            });
        }
    }
    Ok(Material {
        obra,
        lugar,
        pendencias,
        hoje: hoje(),
    })
}

/// Gera e guarda o Raio-X da obra (com a IA quando `com_ia` e ela está pronta; senão, por regras).
pub async fn gerar(
    db: &Db,
    ia: &Ia,
    cfg: &ConfigIa,
    obra_id: i64,
    com_ia: bool,
) -> Resultado<RaioXObraGravado> {
    let m = juntar(db, obra_id).await?;
    let ev = evidencias(&m);
    let (origem, dados) = if com_ia {
        match pela_ia(ia, cfg, &ev).await {
            Ok(r) => ("ia", r),
            Err(aviso) => (
                "regras",
                RaioXObra {
                    aviso: Some(aviso),
                    ..por_regras(&m, ev)
                },
            ),
        }
    } else {
        ("regras", por_regras(&m, ev))
    };
    let json = serde_json::to_value(&dados)
        .map_err(|e| Erro::Regra(format!("Não consegui guardar o Raio-X: {e}")))?;
    let mut tx = db.begin().await?;
    let id = RaiosX::gravar(&mut tx, obra_id, origem, &json).await?;
    auditar::<(), Value>(
        &mut tx,
        "obra",
        obra_id,
        "gerar_raio_x",
        None,
        Some(&serde_json::json!({ "raio_x": id, "origem": origem })),
    )
    .await?;
    tx.commit().await?;
    ultimo(db, obra_id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Raio-X da obra".into()))
}

/// O último Raio-X da obra.
pub async fn ultimo(db: &Db, obra_id: i64) -> Resultado<Option<RaioXObraGravado>> {
    Ok(RaiosX::ultimo(db, obra_id)
        .await?
        .and_then(|(id, origem, dados, gerado_em)| {
            Some(RaioXObraGravado {
                id,
                origem,
                gerado_em,
                dados: serde_json::from_value(dados).ok()?,
            })
        }))
}
