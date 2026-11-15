//! As mensagens que a fila escreve para cada canal da campanha (IA local) e como ficam no texto.

use super::analise::{nome_escritorio, oferta};
use super::*;
use crate::campanha::ModeloMensagem;

fn contexto_mensagem(esc: &Escritorio, camp: &Campanha, lead: &Lead) -> String {
    let decisor = lead
        .decisor
        .clone()
        .or_else(|| lead.decisor_receita().map(|(n, q)| format!("{n} ({q})")));
    let primeiro_nome = decisor
        .as_deref()
        .and_then(|d| d.split_whitespace().next())
        .map(String::from);
    let pontos = lead
        .pontos
        .as_ref()
        .map(|p| {
            p.0.iter()
                .map(|x| format!("- {x}"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    let tom = Tom::de_texto(&camp.tom).unwrap_or(Tom::Consultivo);
    let remetente = [
        esc.responsavel.clone(),
        Some(nome_escritorio(esc)),
        esc.telefone.clone(),
        esc.email.clone(),
    ]
    .into_iter()
    .flatten()
    .filter(|s| !s.trim().is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    format!(
        "EMPRESA QUE VAI RECEBER: {} — {}{}\n\
         ATIVIDADE: {}\n\
         PESSOA DE CONTATO: {}\n\
         RESUMO DA PESQUISA: {}\n\
         FATOS ÚTEIS:\n{}\n\n\
         O QUE OFERECEMOS: {}\n{}\
         TOM: {}\n\
         REMETENTE: {}",
        lead.nome(),
        lead.cidade.clone().unwrap_or_default(),
        lead.uf
            .as_deref()
            .map(|u| format!("/{u}"))
            .unwrap_or_default(),
        lead.cnae_descricao.clone().unwrap_or_default(),
        primeiro_nome
            .map(|n| format!("{n} (use só o primeiro nome)"))
            .unwrap_or_else(|| "desconhecida (não use nome; cumprimente de forma geral)".into()),
        lead.resumo.clone().unwrap_or_default(),
        if pontos.is_empty() {
            "- (nenhum)".into()
        } else {
            pontos
        },
        oferta(camp),
        camp.gancho
            .as_deref()
            .map(|g| format!("ARGUMENTO: {g}\n"))
            .unwrap_or_default(),
        tom.descricao(),
        if remetente.is_empty() {
            "nosso escritório".into()
        } else {
            remetente
        },
    )
}

pub(super) async fn gerar_mensagens(
    db: &Db,
    cfg: &Config,
    ia: &Ia,
    lead: &Lead,
    camp: &Campanha,
    esc: &Escritorio,
) -> Resultado<()> {
    let canais: Vec<Canal> = if camp.canais.0.is_empty() {
        Canal::TODOS.to_vec()
    } else {
        camp.canais.0.clone()
    };
    // com IA: mensagem personalizada (a partir do modelo do engenheiro, se houver);
    // sem IA: o próprio modelo com os campos preenchidos; sem modelo nem IA: o engenheiro escreve
    let usar_ia = camp.usar_ia_mensagens && ia::disponivel(&cfg.ia);
    let treino = if usar_ia {
        Some(Treino::carregar(db, esc, camp, lead).await?)
    } else {
        None
    };
    let mut feitas = 0;
    for canal in canais {
        let modelo = camp.modelo(canal);
        let (assunto, conteudo) = if let Some(t) = &treino {
            let (sistema, ctx) = t.pedido(db, canal, camp.id).await?;
            mensagem_com_ia(cfg, ia, (&sistema, &ctx), canal, modelo, esc).await?
        } else if let Some(m) = modelo {
            (
                m.assunto
                    .as_deref()
                    .map(|a| campanha::aplicar_modelo(a, lead, camp, esc)),
                campanha::aplicar_modelo(&m.texto, lead, camp, esc),
            )
        } else {
            continue;
        };
        if conteudo.trim().is_empty() {
            if usar_ia {
                return Err(Erro::Regra(format!(
                    "A IA devolveu a mensagem de {} vazia",
                    canal.rotulo()
                )));
            }
            continue;
        }
        feitas += 1;
        Leads::gravar_mensagem_gerada(db, lead.id, canal, assunto.as_deref(), &conteudo, usar_ia)
            .await?;
    }
    if feitas == 0 {
        Leads::desistir_das_mensagens(db, lead.id).await?;
        campanha::evento_db(
            db,
            lead.id,
            "nota",
            "Campanha sem modelo de mensagem e sem IA: escreva as mensagens na tela do lead",
        )
        .await?;
        return Ok(());
    }
    Leads::mensagens_prontas(db, lead.id).await?;
    campanha::evento_db(
        db,
        lead.id,
        "etapa",
        "Mensagens de contato prontas para revisar",
    )
    .await?;
    Ok(())
}

/// O que vai no pedido à IA além da pesquisa: a persona da campanha, o manual de vendas e as
/// correções do engenheiro (ADR 0038).
struct Treino {
    sistema: String,
    ctx: String,
    manual: String,
}

impl Treino {
    async fn carregar(
        db: &Db,
        esc: &Escritorio,
        camp: &Campanha,
        lead: &Lead,
    ) -> Resultado<Treino> {
        let mut ctx = contexto_mensagem(esc, camp, lead);
        if let Some(p) = camp.persona_id {
            let p = crate::persona::buscar(db, p).await?;
            ctx.push_str(&format!("\n\n{}", p.texto_para_ia()));
        }
        Ok(Treino {
            sistema: sistema_das_mensagens(esc),
            ctx,
            manual: crate::treino::manual(db).await?.texto,
        })
    }

    /// As instruções (com o trecho do manual do canal) e o contexto (com as correções do canal).
    async fn pedido(&self, db: &Db, canal: Canal, campanha: i64) -> Resultado<(String, String)> {
        let sistema = format!(
            "{}\n\nMANUAL DE VENDAS DO ESCRITÓRIO (siga estas orientações):\n{}",
            self.sistema,
            crate::treino::trecho_para(&self.manual, canal.as_str())
        );
        let exemplos = crate::treino::exemplos(db, canal.as_str(), Some(campanha)).await?;
        let ctx = format!(
            "{}{}",
            self.ctx,
            crate::treino::texto_dos_exemplos(&exemplos)
        );
        Ok((sistema, ctx))
    }
}

/// As instruções de sistema para a IA escrever em nome do escritório.
fn sistema_das_mensagens(esc: &Escritorio) -> String {
    format!(
        "Você escreve mensagens de primeiro contato comercial (prospecção B2B) em nome de {}{}. \
         Português do Brasil, natural e educado, sem exageros, no máximo um emoji, sem prometer nada que não esteja no texto \
         e sem inventar fatos sobre o cliente. Nunca deixe campos para preencher.",
        esc.responsavel.clone().filter(|r| !r.trim().is_empty()).map(|r| format!("{r}, da ")).unwrap_or_default(),
        nome_escritorio(esc)
    )
}

/// A mensagem de um canal escrita pela IA (a partir do modelo do engenheiro, se houver).
async fn mensagem_com_ia(
    cfg: &Config,
    ia: &Ia,
    (sistema, ctx): (&str, &str),
    canal: Canal,
    modelo: Option<&ModeloMensagem>,
    esc: &Escritorio,
) -> Resultado<(Option<String>, String)> {
    let (instrucao, esquema, max) = instrucao_canal(canal);
    let base = modelo
                .map(|m| {
                    format!(
                        "\n\nMODELO DO ENGENHEIRO (mantenha a ideia e o tom, personalize com a pesquisa):\n{}{}",
                        m.assunto.as_deref().map(|a| format!("Assunto: {a}\n")).unwrap_or_default(),
                        m.texto
                    )
                })
                .unwrap_or_default();
    let usuario = format!("{ctx}{base}\n\nTAREFA: {instrucao}");
    let g = ia.gerar(&cfg.ia, sistema, &usuario, &esquema, max).await?;
    Ok(renderizar(canal, &g.json, esc))
}

fn instrucao_canal(canal: Canal) -> (&'static str, Esquema, u32) {
    match canal {
        Canal::Whatsapp => (
            "Escreva uma mensagem de WhatsApp: no máximo 4 frases curtas (até 450 caracteres). Cumprimente pelo primeiro nome \
             se souber, diga quem é em uma frase, ligue um fato da pesquisa ao que oferecemos e termine com UMA pergunta simples \
             (por exemplo, se pode enviar mais informações ou ligar). Sem links.",
            Esquema::Objeto(vec![("texto", Esquema::Mensagem)]),
            260,
        ),
        Canal::Email => (
            "Escreva um e-mail. assunto: curto (até 60 caracteres) e específico para a empresa. corpo: 80 a 140 palavras com \
             saudação, por que está escrevendo para ELES (use a pesquisa), o valor do que oferecemos, convite para uma conversa \
             de 15 minutos e assinatura com nome, empresa e telefone do remetente. Termine com a linha: \
             \"Se não fizer sentido para vocês, é só responder e não envio mais mensagens.\"",
            Esquema::Objeto(vec![("assunto", Esquema::Mensagem), ("corpo", Esquema::Mensagem)]),
            480,
        ),
        Canal::Ligacao => (
            "Escreva um roteiro de ligação fria (cold call). abertura: até 3 frases para os primeiros 20 segundos (quem é, por que \
             está ligando, pedido de 2 minutos). perguntas: 3 ou 4 perguntas de qualificação. objecoes: até 3 objeções prováveis \
             com resposta curta. fechamento: como propor o próximo passo (visita técnica, envio de proposta ou reunião).",
            Esquema::Objeto(vec![
                ("abertura", Esquema::Mensagem),
                ("perguntas", Esquema::ListaTexto { max: 4 }),
                (
                    "objecoes",
                    Esquema::ListaObjeto {
                        item: Box::new(Esquema::Objeto(vec![
                            ("objecao", Esquema::Mensagem),
                            ("resposta", Esquema::Mensagem),
                        ])),
                        max: 3,
                    },
                ),
                ("fechamento", Esquema::Mensagem),
            ]),
            650,
        ),
        Canal::Visita => (
            "Escreva um roteiro para uma visita presencial sem agendamento. objetivo: o que conseguir na visita (1 frase). \
             preparar: até 4 itens para checar antes de ir. abertura: como se apresentar na recepção e pedir para falar com o \
             responsável. observar: até 4 coisas para observar no local que indiquem necessidade do serviço. perguntas: até 4 \
             perguntas para o responsável. levar: até 4 materiais para levar.",
            Esquema::Objeto(vec![
                ("objetivo", Esquema::Mensagem),
                ("preparar", Esquema::ListaTexto { max: 4 }),
                ("abertura", Esquema::Mensagem),
                ("observar", Esquema::ListaTexto { max: 4 }),
                ("perguntas", Esquema::ListaTexto { max: 4 }),
                ("levar", Esquema::ListaTexto { max: 4 }),
            ]),
            650,
        ),
    }
}

fn itens(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(|s| {
                    s.trim()
                        .trim_start_matches(['-', '•', '*'])
                        .trim()
                        .to_string()
                })
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn txt(v: &Value) -> String {
    v.as_str().unwrap_or("").trim().to_string()
}

/// Transforma o JSON da IA no texto final da mensagem. Devolve (assunto, conteúdo).
pub fn renderizar(canal: Canal, j: &Value, esc: &Escritorio) -> (Option<String>, String) {
    let lista = |titulo: &str, v: &Value| -> String {
        let i = itens(v);
        if i.is_empty() {
            return String::new();
        }
        format!(
            "{titulo}\n{}\n\n",
            i.iter()
                .map(|x| format!("• {x}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    match canal {
        Canal::Whatsapp => (None, txt(&j["texto"])),
        Canal::Email => {
            let mut corpo = txt(&j["corpo"]);
            let opt_out =
                "Se não fizer sentido para vocês, é só responder e não envio mais mensagens.";
            if !corpo.contains("não envio mais") {
                corpo.push_str(&format!("\n\n{opt_out}"));
            }
            let assunto = txt(&j["assunto"]);
            (Some(assunto.chars().take(200).collect()), corpo)
        }
        Canal::Ligacao => {
            let mut s = format!("ABERTURA\n{}\n\n", txt(&j["abertura"]));
            s.push_str(&lista("PERGUNTAS DE QUALIFICAÇÃO", &j["perguntas"]));
            if let Some(obj) = j["objecoes"].as_array().filter(|a| !a.is_empty()) {
                s.push_str("SE O CLIENTE DISSER…\n");
                for o in obj {
                    s.push_str(&format!(
                        "• \"{}\" → {}\n",
                        txt(&o["objecao"]),
                        txt(&o["resposta"])
                    ));
                }
                s.push('\n');
            }
            s.push_str(&format!("PRÓXIMO PASSO\n{}", txt(&j["fechamento"])));
            (None, s.trim().to_string())
        }
        Canal::Visita => {
            let mut s = format!("OBJETIVO\n{}\n\n", txt(&j["objetivo"]));
            s.push_str(&lista("ANTES DE IR", &j["preparar"]));
            s.push_str(&format!("NA RECEPÇÃO\n{}\n\n", txt(&j["abertura"])));
            s.push_str(&lista("OBSERVE NO LOCAL", &j["observar"]));
            s.push_str(&lista("PERGUNTE AO RESPONSÁVEL", &j["perguntas"]));
            s.push_str(&lista("LEVE", &j["levar"]));
            if let Some(t) = esc.telefone.as_ref().filter(|t| !t.is_empty()) {
                s.push_str(&format!("Deixe o cartão com o telefone {t}."));
            }
            (None, s.trim().to_string())
        }
    }
}
