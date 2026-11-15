//! A conversa com a IA: os esquemas que prendem a resposta, o texto do sistema e do pedido, e o passo
//! seguinte (responder ou uma ferramenta, com os campos preenchidos numa segunda etapa).

use super::*;

fn esquema_campo(t: Tipo) -> Esquema {
    match t {
        Texto => Esquema::Texto,
        Id => Esquema::Id,
        Numero => Esquema::Numero,
        Booleano => Esquema::Booleano,
        Data => Esquema::Data,
        Escolha(o) => Esquema::Escolha(o.iter().map(|s| s.to_string()).collect()),
    }
}

/// Esquema dos campos de uma ferramenta (opcionais aceitam `null`).
pub fn esquema_ferramenta(f: &Ferramenta) -> Esquema {
    Esquema::Objeto(
        f.campos
            .iter()
            .map(|c| {
                let e = esquema_campo(c.tipo);
                (
                    c.nome,
                    if c.obrigatorio {
                        e
                    } else {
                        Esquema::Opcional(Box::new(e))
                    },
                )
            })
            .collect(),
    )
}

/// Esquema da decisão do Eng CRM (ver [`esquema_decisao_em`]).
pub fn esquema_decisao(excluir: &[&str]) -> Esquema {
    esquema_decisao_em(&PERFIL_CRM, excluir)
}

/// Esquema da decisão: a ação (responder ou uma ferramenta do perfil) e a mensagem ao engenheiro.
pub fn esquema_decisao_em(p: &Perfil, excluir: &[&str]) -> Esquema {
    let mut acoes = vec!["responder".to_string()];
    acoes.extend(
        p.ferramentas
            .iter()
            .filter(|f| !excluir.contains(&f.nome))
            .map(|f| f.nome.to_string()),
    );
    Esquema::Objeto(vec![
        ("acao", Esquema::Escolha(acoes)),
        ("mensagem", Esquema::Mensagem),
    ])
}

fn lista_ferramentas(p: &Perfil) -> String {
    p.ferramentas
        .iter()
        .map(|f| {
            let campos: Vec<&str> = f.campos.iter().map(|c| c.nome).collect();
            let marca = match f.perigo {
                Perigo::Consulta => "",
                Perigo::Grava => " (pede confirmação)",
                Perigo::Arquiva => " (pede confirmação)",
            };
            if campos.is_empty() {
                format!("- {}: {}{marca}", f.nome, f.descricao)
            } else {
                format!(
                    "- {}({}): {}{marca}",
                    f.nome,
                    campos.join(", "),
                    f.descricao
                )
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn conversa_em_texto(h: &[Mensagem]) -> String {
    // as últimas trocas bastam (contexto de modelo pequeno)
    let ini = h.len().saturating_sub(14);
    h[ini..]
        .iter()
        .map(|m| match m.papel.as_str() {
            "usuario" => format!("Usuário: {}", m.texto),
            "resultado" => format!("RESULTADO: {}", m.texto),
            _ => format!("{NOME}: {}", m.texto),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn ultimo_pedido(h: &[Mensagem]) -> &str {
    h.iter()
        .rev()
        .find(|m| m.papel == "usuario")
        .map(|m| m.texto.as_str())
        .unwrap_or("")
}

fn sistema(p: &Perfil) -> String {
    let programa = p.programa;
    format!(
        "Você é o {NOME}, assistente do {programa}: o programa que cuida do lado não técnico do escritório de engenharia do usuário \
({}). \
Fale em português do Brasil, curto e direto, como um colega de escritório.\n\
Regras:\n\
1. Dúvida sobre como usar o {programa}: responda direto (acao=responder) explicando os passos com base nos trechos do manual; se não estiverem lá, diga onde procurar no menu. Só abra uma tela se o usuário pedir.\n\
2. Pedido sobre dados do escritório: use uma ferramenta de consulta antes de responder. Nunca invente dados, nomes ou ids.\n\
3. Para editar, arquivar ou ligar algo a um registro (cliente, empresa, contrato, OS…), descubra o id com uma consulta (buscar, listar_*).\n\
4. Se faltar algo obrigatório (ex.: o nome da empresa), pergunte com acao=responder.\n\
5. Depois de um RESULTADO que atende o pedido, use acao=responder e diga em uma ou duas frases o que foi feito ou encontrado.\n\
6. \"Apagar\" no {programa} é arquivar (dá para desfazer). Ao escolher uma ferramenta que grava, escreva só o que vai fazer (ex.: Vou cadastrar o cliente X): o {programa} mostra um cartão para o usuário confirmar; não pergunte sim ou não.\n\
7. Não repita a mesma ferramenta com os mesmos dados.\n\
Ferramentas:\n{}",
        p.cuida_de,
        lista_ferramentas(p)
    )
}

fn hoje_texto() -> String {
    let h = eng_sistema::db::hoje();
    format!("{} ({})", h.format("%d/%m/%Y"), h.format("%Y-%m-%d"))
}

/// Sem IA instalada: explica e mostra o trecho do manual que mais combina.
fn sem_ia(p: &Perfil, pergunta: &str) -> Passo {
    let trecho = trechos(p.manual, pergunta, 900);
    let mut texto = format!(
        "Para eu conversar e operar o {}, instale a IA local em Configurações → IA local \
(uma vez só; roda neste computador, sem internet depois).",
        p.programa
    );
    if !trecho.is_empty() {
        texto.push_str("\n\nDo manual:\n");
        texto.push_str(&trecho.replace("**", ""));
    }
    Passo::Resposta { texto }
}

/// O que se responde sem a IA: pedido vazio (cumprimento) ou IA não instalada (o manual).
fn sem_pensar(p: &Perfil, cfg: &ConfigIa, pedido: &str) -> Option<Passo> {
    if pedido.trim().is_empty() {
        return Some(Passo::Resposta {
            texto: format!(
                "Oi, eu sou o {NOME}. Pergunte sobre o {} ou peça para eu fazer algo.",
                p.programa
            ),
        });
    }
    let externa = cfg
        .url_externa
        .as_ref()
        .is_some_and(|u| !u.trim().is_empty());
    (!externa && ia::instalacao(cfg).problema.is_some()).then(|| sem_ia(p, pedido))
}

/// Decide o próximo passo da conversa no programa do perfil `p`.
pub async fn passo(
    ia_srv: &Ia,
    cfg: &ConfigIa,
    p: &Perfil,
    historico: &[Mensagem],
) -> Resultado<Passo> {
    let pedido = ultimo_pedido(historico);
    if let Some(r) = sem_pensar(p, cfg, pedido) {
        return Ok(r);
    }
    let passos = historico
        .iter()
        .rev()
        .take_while(|m| m.papel != "usuario")
        .filter(|m| m.papel == "resultado")
        .count();
    // acabou de vir o resultado de uma consulta: não repetir a mesma, e o normal é responder
    let ultima_consulta = ultima_consulta(p, historico);
    let mut excluir: Vec<&str> = ultima_consulta.map(|f| f.nome).into_iter().collect();
    let manual = trechos(p.manual, pedido, 1400);
    let manual = if manual.is_empty() {
        "(nada específico)".to_string()
    } else {
        manual
    };
    let mut aviso_id = String::new();
    for _ in 0..2 {
        let usuario = pedido_de_decisao(p, historico, &manual, passos, ultima_consulta, &aviso_id);
        let g = ia_srv
            .gerar(
                cfg,
                &sistema(p),
                &usuario,
                &esquema_decisao_em(p, &excluir),
                350,
            )
            .await?;
        let acao = g.json["acao"].as_str().unwrap_or("responder").to_string();
        let mensagem = g.json["mensagem"].as_str().unwrap_or("").trim().to_string();
        let Some(f) = p.ferramenta(&acao).filter(|_| passos < MAX_PASSOS) else {
            return Ok(Passo::Resposta {
                texto: if mensagem.is_empty() {
                    "Não entendi. Pode dizer de outro jeito?".into()
                } else {
                    mensagem
                },
            });
        };
        let args = if f.campos.is_empty() {
            Map::new()
        } else {
            preencher(ia_srv, cfg, p, f, historico).await?
        };
        let acao = Acao {
            ferramenta: f.nome.into(),
            args,
        };
        // id que não apareceu em nenhum resultado (nem foi dito pelo usuário) é chute: consulta antes
        let chutes = ids_sem_origem(f, &acao.args, historico);
        if !chutes.is_empty() {
            excluir.push(f.nome);
            aviso_id = format!(
                "ATENÇÃO: antes de {} é preciso descobrir o id certo com buscar ou listar_*; o id {} não apareceu em nenhum RESULTADO.\n",
                f.nome,
                chutes.join(", ")
            );
            continue;
        }
        return Ok(passo_de_acao(p, f, acao, mensagem));
    }
    Ok(Passo::Resposta {
        texto: "Não achei esse registro. Pode me dizer o nome (ou o código) para eu procurar?"
            .into(),
    })
}

/// Segunda etapa: só os campos da ferramenta escolhida.
async fn preencher(
    ia_srv: &Ia,
    cfg: &ConfigIa,
    p: &Perfil,
    f: &Ferramenta,
    historico: &[Mensagem],
) -> Resultado<Map<String, Value>> {
    let campos = f
        .campos
        .iter()
        .map(|c| {
            format!(
                "- {} ({}{}){}",
                c.nome,
                c.rotulo,
                if c.obrigatorio { ", obrigatório" } else { "" },
                if c.dica.is_empty() {
                    String::new()
                } else {
                    format!(": {}", c.dica)
                }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let sist = format!(
        "Você preenche os campos da ferramenta {} do {} ({}). Use só o que o usuário disse ou o que aparece nos RESULTADOS; \
campo que ninguém informou fica null. Ids só de RESULTADOS. Textos como o usuário escreveu, sem inventar.",
        f.nome, p.programa, f.descricao
    );
    let usu = format!(
        "Hoje: {}\nCampos:\n{campos}\n\nConversa:\n{}\n\nPreencha os campos para atender o último pedido do usuário.",
        hoje_texto(),
        conversa_em_texto(historico)
    );
    let g = ia_srv
        .gerar(cfg, &sist, &usu, &esquema_ferramenta(f), 400)
        .await?;
    Ok(g.json.as_object().cloned().unwrap_or_default())
}

/// Ids informados na ação que não aparecem em nenhum RESULTADO nem no que o usuário escreveu.
pub fn ids_sem_origem(
    f: &Ferramenta,
    args: &Map<String, Value>,
    historico: &[Mensagem],
) -> Vec<String> {
    let textos: Vec<&str> = historico
        .iter()
        .filter(|m| m.papel == "resultado" || m.papel == "usuario")
        .map(|m| m.texto.as_str())
        .collect();
    f.campos
        .iter()
        .filter(|c| matches!(c.tipo, Id))
        .filter_map(|c| id(args, c.nome))
        .filter(|n| {
            let n = n.to_string();
            !textos.iter().any(|t| {
                t.match_indices(&n).any(|(i, _)| {
                    let antes = t[..i].chars().next_back();
                    let depois = t[i + n.len()..].chars().next();
                    !antes.is_some_and(|c| c.is_ascii_digit())
                        && !depois.is_some_and(|c| c.is_ascii_digit())
                })
            })
        })
        .map(|n| n.to_string())
        .collect()
}

/// A ferramenta de consulta cujo resultado acabou de chegar (sem erro): não repetir a mesma, e o normal é
/// responder.
fn ultima_consulta(p: &Perfil, historico: &[Mensagem]) -> Option<&'static Ferramenta> {
    historico
        .last()
        .filter(|m| m.papel == "resultado" && !m.texto.contains(": ERRO"))
        .and_then(|m| {
            p.ferramentas.iter().find(|f| {
                f.perigo == Perigo::Consulta && m.texto.starts_with(&format!("{}:", f.titulo))
            })
        })
}

/// O pedido à IA na etapa da decisão: data, trechos do manual, a conversa e os avisos.
fn pedido_de_decisao(
    p: &Perfil,
    historico: &[Mensagem],
    manual: &str,
    passos: usize,
    ultima_consulta: Option<&Ferramenta>,
    aviso_id: &str,
) -> String {
    format!(
    "Hoje: {}\n\nTrechos do manual do {}:\n{}\n\nConversa:\n{}\n\n{}{}{}Escolha a acao e escreva a mensagem ao usuário.",
    hoje_texto(),
    p.programa,
    manual,
    conversa_em_texto(historico),
    if passos >= MAX_PASSOS - 1 {
        "Já foram muitos passos: responda agora com o que tem.\n"
    } else {
        ""
    },
    match ultima_consulta {
        Some(f) => format!(
            "O último RESULTADO veio de {}. Se ele atende ao pedido, use acao=responder e conte ao usuário o que o RESULTADO mostra, \
sem acrescentar nada que não esteja nele (lista vazia = não há nenhum).\n",
            f.nome
        ),
        None => String::new(),
    },
    aviso_id,
)
}

/// O passo de ferramenta: a mensagem (ou o título), o cartão e o resumo dos argumentos.
fn passo_de_acao(p: &Perfil, f: &Ferramenta, acao: Acao, mensagem: String) -> Passo {
    Passo::Acao {
        texto: if mensagem.is_empty() {
            f.titulo.to_string()
        } else {
            mensagem
        },
        titulo: f.titulo.into(),
        resumo: resumo_em(p, &acao),
        perigo: f.perigo,
        acao,
    }
}
