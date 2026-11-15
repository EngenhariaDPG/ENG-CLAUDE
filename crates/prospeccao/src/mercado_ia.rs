//! Mapa de mercado sugerido pela IA: para cada serviço do catálogo, a IA propõe
//! motivos de compra (com a referência normativa) e segmentos de clientes; o Eng
//! traduz os segmentos em CNAEs pela base da Receita, cria as hipóteses, mede o
//! tamanho e ranqueia. Tudo nasce com origem "ia" — o engenheiro aceita ou arquiva.

use crate::campanha::Filtros;
use crate::vendas::{self, DadosHipotese, DadosMotivo, DadosSegmento, TipoMotivo};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::config::{ConfigIa, ConfigVendas};
use eng_sistema::db::Db;
use eng_sistema::ia::{Esquema, Ia};
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// O que a sugestão de mercado pela IA fez.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct ResultadoSugestao {
    /// Serviços analisados.
    pub servicos: u32,
    /// Motivos de compra novos.
    pub motivos_novos: u32,
    /// Segmentos novos.
    pub segmentos_novos: u32,
    /// Hipóteses novas.
    pub hipoteses_novas: u32,
    /// Avisos.
    pub avisos: Vec<String>,
}

fn esquema() -> Esquema {
    Esquema::Objeto(vec![
        (
            "motivos",
            Esquema::ListaObjeto {
                item: Box::new(Esquema::Objeto(vec![
                    ("tipo", Esquema::Texto),
                    ("descricao", Esquema::Texto),
                    ("referencia", Esquema::Texto),
                ])),
                max: 4,
            },
        ),
        (
            "segmentos",
            Esquema::ListaObjeto {
                item: Box::new(Esquema::Objeto(vec![
                    ("nome", Esquema::Texto),
                    ("atividades", Esquema::ListaTexto { max: 4 }),
                    ("porque", Esquema::Texto),
                ])),
                max: 4,
            },
        ),
    ])
}

/// UFs para os segmentos: as importadas da Receita, senão a do escritório.
async fn ufs(db: &Db) -> Resultado<Vec<String>> {
    let mut u: Vec<String> = crate::receita::importadas(db)
        .await?
        .into_iter()
        .map(|i| i.uf)
        .collect();
    if u.is_empty() {
        if let Some(e) = eng_base::escritorio::ver(db)
            .await?
            .uf
            .filter(|x| x.len() == 2)
        {
            u.push(e.to_uppercase());
        }
    }
    Ok(u)
}

fn texto(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").trim().to_string()
}

/// Gera sugestões para os serviços (todos, se `servicos` vazio).
pub async fn sugerir(
    db: &Db,
    ia: &Ia,
    cfg_ia: &ConfigIa,
    cfg_vendas: &ConfigVendas,
    servicos: &[i64],
    t: &Trabalho,
) -> Resultado<ResultadoSugestao> {
    if let Some(p) = eng_sistema::ia::instalacao(cfg_ia).problema {
        return Err(Erro::Regra(format!(
            "A IA não está disponível ({p}). Cadastre motivos, segmentos e hipóteses à mão em Vendas, ou instale a IA em Configurações."
        )));
    }
    let ufs = ufs(db).await?;
    if ufs.is_empty() {
        return Err(Erro::Regra(
            "Importe ao menos um estado da base da Receita ou preencha a UF do escritório".into(),
        ));
    }
    let lista: Vec<eng_crm::catalogo::Servico> = eng_crm::catalogo::listar(db, false)
        .await?
        .into_iter()
        .filter(|s| servicos.is_empty() || servicos.contains(&s.id))
        .collect();
    t.etapa(
        "Pensando no mercado de cada serviço",
        lista.len() as u64,
        "serviços",
    );
    let mut r = ResultadoSugestao::default();
    let esc = eng_base::escritorio::ver(db).await?;
    for s in lista {
        if t.cancelado() {
            break;
        }
        r.servicos += 1;
        let existentes: Vec<String> = vendas::motivos_listar(db, false)
            .await?
            .into_iter()
            .filter(|m| s.motivos.contains(&m.id))
            .map(|m| format!("- {} ({})", m.descricao, m.referencia.unwrap_or_default()))
            .collect();
        let usuario = pedido(&s, &ufs, esc.cidade.as_deref(), &existentes);
        t.texto(format!("Analisando: {}", s.nome));
        let g = match ia.gerar(cfg_ia, SISTEMA, &usuario, &esquema(), 900).await {
            Ok(g) => g,
            Err(e) => {
                r.avisos.push(format!("{}: {e}", s.nome));
                continue;
            }
        };
        let ids_motivos = gravar_motivos(db, &s, &g.json, &mut r).await?;
        // segmentos → CNAEs pela base → hipóteses
        for sg in g.json["segmentos"].as_array().cloned().unwrap_or_default() {
            hipotese_do_segmento(db, cfg_vendas, (s.id, &ufs, &ids_motivos), &sg, &mut r).await?;
        }
        t.somar(1);
    }
    Ok(r)
}

/// O papel da IA ao pensar o mercado.
const SISTEMA: &str = "Você é consultor comercial de escritórios de engenharia no Brasil. Conhece as Normas \
                       Regulamentadoras (NR), normas ABNT, leis e exigências de bombeiros, seguradoras e contratantes. \
                       Seja concreto e realista; não invente normas. Responda só o JSON.";

/// O pedido à IA para um serviço: região, cidade e os motivos que já existem.
fn pedido(
    s: &eng_crm::catalogo::Servico,
    ufs: &[String],
    cidade: Option<&str>,
    existentes: &[String],
) -> String {
    format!(
            "SERVIÇO DO ESCRITÓRIO: {}\nDESCRIÇÃO: {}\nREGIÃO: {}\nCIDADE DO ESCRITÓRIO: {}\nMOTIVOS JÁ CADASTRADOS:\n{}\n\n\
             TAREFA:\n- motivos: até 4 motivos de compra NOVOS (diferentes dos cadastrados). tipo: um destes, exatamente: \
             obrigacao_fiscalizada, exigencia_terceiro, evento, ganho_dinheiro, obrigacao_sem_fiscalizacao, seria_bom. \
             descricao: uma frase. referencia: a norma, lei ou quem exige (vazio se não houver).\n\
             - segmentos: até 4 tipos de empresa que mais compram este serviço. nome: curto (ex.: Padarias). atividades: \
             2 a 4 palavras-chave da atividade econômica, como aparecem na descrição do CNAE (ex.: panificação, padaria). \
             porque: uma frase.",
            s.nome,
            s.descricao_padrao.clone().unwrap_or_default(),
            ufs.join(", "),
            cidade.unwrap_or_default(),
            if existentes.is_empty() { "(nenhum)".into() } else { existentes.join("\n") },
        )
}

/// Grava os motivos de compra sugeridos (sem repetir os que já existem) e liga ao serviço.
/// Devolve os motivos do serviço, para as hipóteses.
async fn gravar_motivos(
    db: &Db,
    s: &eng_crm::catalogo::Servico,
    json: &Value,
    r: &mut ResultadoSugestao,
) -> Resultado<Vec<i64>> {
    let mut ids_motivos: Vec<i64> = s.motivos.clone();
    let todos = vendas::motivos_listar(db, true).await?;
    for m in json["motivos"].as_array().cloned().unwrap_or_default() {
        let descricao = texto(&m, "descricao");
        if descricao.len() < 8 {
            continue;
        }
        let referencia = texto(&m, "referencia");
        let tipo =
            TipoMotivo::de_texto(&texto(&m, "tipo").to_lowercase()).unwrap_or(TipoMotivo::Evento);
        // mesma norma (ex.: "NR-35" × "NR-35; ABNT NBR 16325") e mesmo tipo = mesmo motivo
        let norm = |r: &str| r.to_uppercase().replace([' ', '.'], "");
        let ref_n = norm(&referencia);
        let igual = todos.iter().find(|x| {
            eng_base::cadastros::chave_nome(&x.descricao)
                == eng_base::cadastros::chave_nome(&descricao)
                || (ref_n.len() >= 4
                    && x.tipo == tipo.as_str()
                    && x.referencia
                        .as_deref()
                        .map(norm)
                        .is_some_and(|r| r.contains(&ref_n) || ref_n.contains(&r)))
        });
        let id = match igual {
            Some(x) => x.id,
            None => {
                let novo = vendas::motivo_salvar(
                    db,
                    None,
                    DadosMotivo {
                        tipo: Some(tipo),
                        descricao: descricao.clone(),
                        referencia: Some(referencia).filter(|x| !x.is_empty()),
                        forca: None,
                        servicos: None,
                        origem: Some("ia".into()),
                    },
                )
                .await?;
                r.motivos_novos += 1;
                novo.id
            }
        };
        eng_crm::catalogo::ligar_motivo(db, s.id, id).await?;
        if !ids_motivos.contains(&id) {
            ids_motivos.push(id);
        }
    }
    Ok(ids_motivos)
}

/// Segmento sugerido → setor (pelos CNAEs) → segmento de público → hipótese medida.
async fn hipotese_do_segmento(
    db: &Db,
    cfg_vendas: &ConfigVendas,
    (servico_id, ufs, ids_motivos): (i64, &[String], &[i64]),
    sg: &Value,
    r: &mut ResultadoSugestao,
) -> Resultado<()> {
    let nome = texto(sg, "nome");
    if nome.len() < 3 {
        return Ok(());
    }
    let cnaes = cnaes_do_segmento(db, sg).await?;
    if cnaes.is_empty() {
        r.avisos.push(format!(
            "{nome}: nenhuma atividade da tabela oficial de CNAE combina; cadastre o setor à mão"
        ));
        return Ok(());
    }
    let Some(setor_id) = setor_do_segmento(db, &nome, sg, &cnaes, r).await? else {
        return Ok(());
    };
    let Some(seg_id) = segmento_da_hipotese(db, &nome, (ufs, setor_id), r).await? else {
        return Ok(());
    };
    if vendas::hipotese_existe(db, servico_id, seg_id).await? {
        return Ok(());
    }
    let h = vendas::hipotese_salvar(
        db,
        cfg_vendas,
        None,
        DadosHipotese {
            nome: None,
            servico_id: Some(servico_id),
            segmento_id: Some(seg_id),
            ticket: None,
            motivos: ids_motivos.to_vec(),
            notas: Some(format!("Sugerida pela IA: {}", texto(sg, "porque")))
                .filter(|n| n.len() > 20),
            origem: Some("ia".into()),
        },
    )
    .await?;
    r.hipoteses_novas += 1;
    if let Err(e) = vendas::hipotese_medir(db, cfg_vendas, h.h.id).await {
        tracing::info!("hipótese {} sem medida: {e}", h.h.codigo);
    }
    Ok(())
}

/// Os CNAEs da tabela oficial que combinam com as palavras do segmento (até 8).
async fn cnaes_do_segmento(db: &Db, sg: &Value) -> Resultado<Vec<i32>> {
    let mut cnaes: Vec<i32> = vec![];
    for p in sg["atividades"].as_array().cloned().unwrap_or_default() {
        let p = p.as_str().unwrap_or("").trim().to_string();
        if p.len() < 3 {
            continue;
        }
        for c in eng_base::cadastros::buscar_cnaes(db, &p)
            .await?
            .into_iter()
            .take(3)
        {
            if !cnaes.contains(&c.codigo) {
                cnaes.push(c.codigo);
            }
        }
    }
    cnaes.truncate(8);
    Ok(cnaes)
}

/// O setor cadastrado com esses CNAEs, ou um novo (com "(IA)" no nome se o nome já existe).
async fn setor_do_segmento(
    db: &Db,
    nome: &str,
    sg: &Value,
    cnaes: &[i32],
    r: &mut ResultadoSugestao,
) -> Resultado<Option<i64>> {
    let setor_id = match eng_base::cadastros::setor_igual(db, cnaes, None, false).await? {
        Some(id) => id,
        None => {
            let mut nome_setor = nome.to_string();
            if eng_base::cadastros::nome_existente(db, "setor", "nome", &nome_setor, None, false)
                .await?
                .is_some()
            {
                nome_setor = format!("{nome} (IA)");
            }
            match eng_base::cadastros::setor_salvar(
                db,
                None,
                eng_base::cadastros::DadosSetor {
                    nome: nome_setor,
                    observacao: Some(format!("Sugerido pela IA: {}", texto(sg, "porque"))),
                    cnaes: cnaes.iter().map(|c| serde_json::json!(c)).collect(),
                    palavras: None,
                    incluir_secundarios: false,
                    origem: Some("ia".into()),
                },
            )
            .await
            {
                Ok(s) => s.s.id,
                Err(e) => {
                    r.avisos.push(format!("{nome}: {e}"));
                    return Ok(None);
                }
            }
        }
    };
    Ok(Some(setor_id))
}

/// O segmento de público da região para o setor (o que já existe com o mesmo nome, ou um novo).
async fn segmento_da_hipotese(
    db: &Db,
    nome: &str,
    (ufs, setor_id): (&[String], i64),
    r: &mut ResultadoSugestao,
) -> Resultado<Option<i64>> {
    let filtros = Filtros {
        ufs: ufs.to_vec(),
        setores: vec![setor_id],
        contato: Some("qualquer".into()),
        excluir_individual: true,
        ..Default::default()
    };
    let nome_seg = format!("{nome} — {}", ufs.join("/"));
    let existente = vendas::segmentos_listar(db)
        .await?
        .into_iter()
        .find(|x| x.nome.eq_ignore_ascii_case(&nome_seg));
    let seg = match existente {
        Some(x) => x,
        None => match vendas::segmento_salvar(
            db,
            None,
            DadosSegmento {
                nome: nome_seg.clone(),
                filtros,
            },
        )
        .await
        {
            Ok(x) => {
                r.segmentos_novos += 1;
                x
            }
            Err(e) => {
                r.avisos.push(format!("{nome}: {e}"));
                return Ok(None);
            }
        },
    };
    Ok(Some(seg.id))
}

/// O engenheiro aceita a hipótese sugerida (passa a ser dele).
pub async fn aceitar(db: &Db, hipotese_id: i64) -> Resultado<()> {
    vendas::hipotese_aceitar(db, hipotese_id).await
}
