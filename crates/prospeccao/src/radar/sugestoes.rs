//! Sugestões: das notícias (regras e IA local) e só dos dados do Eng.

use super::*;

pub(super) fn rotulo_tema(codigo: &str) -> &'static str {
    SINAIS
        .iter()
        .find(|(c, _, _)| *c == codigo)
        .map(|(_, r, _)| *r)
        .or_else(|| crate::raio_x::tema(codigo).map(|t| t.rotulo))
        .unwrap_or("")
}

pub(super) fn primeiro_passo_tema(codigo: &str) -> Option<String> {
    match codigo {
        "investimento" => Some("Ligar para quem cuida da obra ou da manutenção e perguntar o que já está contratado (laudos, ART, NRs).".into()),
        "risco" => Some("Oferecer a inspeção ou o laudo que a situação pede; quem acabou de passar por isso costuma decidir rápido.".into()),
        c => crate::raio_x::tema(c).map(|t| t.pergunta.to_string()),
    }
}

/// "juiz de fora" → "Juiz de Fora" (a cidade do escritório como cadastrada; as outras com maiúsculas).
pub(super) fn nome_cidade(ci: &str, c: &Contexto) -> String {
    if normalizar(&c.cidade) == ci {
        return c.cidade.clone();
    }
    ci.split(' ')
        .map(|w| match w {
            "de" | "da" | "do" | "das" | "dos" => w.to_string(),
            _ => {
                let mut ch = w.chars();
                ch.next()
                    .map(|f| f.to_uppercase().chain(ch).collect())
                    .unwrap_or_default()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Sugestão só com as regras (sem IA ou quando a IA não respondeu).
pub(super) fn sugestao_regras(n: &Noticia, a: &Analise, c: &Contexto) -> Option<NovaSugestao> {
    if a.pontos < 45 || !a.relevante() {
        return None;
    }
    let alvo = a.citados.first().or(a.afins.first()).map(|i| &c.alvos[*i]);
    let servico = a.servicos.first().copied();
    let nome_servico = servico
        .and_then(|s| c.catalogo.iter().find(|x| x.id == s))
        .map(|x| x.nome.clone());
    let fracos: &[String] = if a.citados.is_empty() {
        &[]
    } else {
        &a.temas_fracos
    };
    let temas: Vec<&str> = a
        .temas
        .iter()
        .chain(fracos)
        .chain(&a.sinais)
        .map(|t| rotulo_tema(t))
        .filter(|t| !t.is_empty())
        .collect();
    // "Cita X, em Juiz de Fora. Assuntos: caldeiras, investimento. Serviço que se encaixa: …"
    let mut motivo = String::new();
    if !a.citados.is_empty() {
        let nomes: Vec<&str> = a
            .citados
            .iter()
            .map(|i| c.alvos[*i].nome.as_str())
            .collect();
        motivo.push_str(&format!("Cita {}", nomes.join(", ")));
    } else if let Some(al) = alvo {
        motivo.push_str(&format!("O Raio-X de {} achou o mesmo assunto", al.nome));
    } else {
        motivo.push_str("Notícia da região");
    }
    if let Some(ci) = &a.cidade {
        motivo.push_str(&format!(", em {}", nome_cidade(ci, c)));
    }
    motivo.push('.');
    if !temas.is_empty() {
        motivo.push_str(&format!(" Assuntos: {}.", temas.join(", ").to_lowercase()));
    }
    if let Some(s) = &nome_servico {
        motivo.push_str(&format!(" Serviço que se encaixa: {s}."));
    }
    let tema = a
        .temas
        .first()
        .or(a.sinais.first())
        .or(fracos.first())
        .cloned();
    let passo = tema.as_deref().and_then(primeiro_passo_tema);
    Some(NovaSugestao {
        origem: "noticia",
        chave: format!("noticia:{}", n.id),
        noticia_id: Some(n.id),
        titulo: match (&nome_servico, alvo) {
            (Some(s), Some(al)) => format!("{s} — {}", al.nome),
            (Some(s), None) => format!("{s}: {}", n.titulo),
            (None, Some(al)) => format!("{} — {}", al.nome, n.titulo),
            (None, None) => n.titulo.clone(),
        },
        motivo,
        primeiro_passo: passo,
        servico_id: servico,
        empresa_id: alvo.and_then(|a| a.empresa_id),
        lead_id: alvo.and_then(|a| a.lead_id),
        tema,
        aderencia: a.pontos,
        feita_por: "regras",
    })
}

pub(super) fn esquema_ia(catalogo: &[ServicoCatalogo], candidatos: &[String]) -> Esquema {
    let mut servicos: Vec<String> = catalogo.iter().map(|s| s.nome.clone()).collect();
    servicos.push("Nenhum".into());
    let mut quem: Vec<String> = candidatos.to_vec();
    quem.push("Nenhum".into());
    Esquema::Objeto(vec![
        ("oportunidade", Esquema::Booleano),
        ("servico", Esquema::Escolha(servicos)),
        ("quem", Esquema::Escolha(quem)),
        ("aderencia", Esquema::Inteiro { min: 0, max: 100 }),
        ("motivo", Esquema::Texto),
        ("primeiro_passo", Esquema::Texto),
    ])
}

/// Pergunta à IA local se a notícia é uma oportunidade (e de quê, para quem).
pub(super) async fn com_ia(
    cfg: &Config,
    ia: &Ia,
    n: &Noticia,
    a: &Analise,
    c: &Contexto,
) -> Resultado<Option<NovaSugestao>> {
    let candidatos: Vec<&Alvo> = a
        .citados
        .iter()
        .chain(a.afins.iter())
        .take(8)
        .map(|i| &c.alvos[*i])
        .collect();
    let nomes: Vec<String> = candidatos.iter().map(|al| al.nome.clone()).collect();
    let (sistema, usuario) = pedido(n, a, c, &candidatos);
    let g = ia
        .gerar(
            &cfg.ia,
            &sistema,
            &usuario,
            &esquema_ia(&c.catalogo, &nomes),
            400,
        )
        .await?;
    Ok(sugestao_da_resposta(&g.json, n, a, c, &candidatos))
}

/// O pedido à IA: o escritório e seus serviços (sistema) e a notícia com os candidatos (usuário).
fn pedido(n: &Noticia, a: &Analise, c: &Contexto, candidatos: &[&Alvo]) -> (String, String) {
    let catalogo_txt: Vec<String> = c.catalogo.iter().map(|x| format!("- {}", x.nome)).collect();
    let sistema = format!(
        "Você é o assistente comercial de {}, escritório de engenharia em {}/{}. Serviços do escritório:\n{}\n\
         Diga se a notícia abre uma oportunidade de negócio concreta para algum destes serviços (obra nova, ampliação, \
         nova fábrica, equipamento instalado, fiscalização, exigência nova). Notícia genérica, de outro estado sem ligação \
         com os clientes, ou que não pede serviço de engenharia: oportunidade = false. Escolha o serviço e, se fizer \
         sentido, o cliente ou lead da lista. Seja objetivo; o motivo em uma frase; o primeiro passo como ação prática.",
        c.escritorio,
        c.cidade,
        c.uf,
        catalogo_txt.join("\n")
    );
    let cands: Vec<String> = candidatos.iter().map(|al| linha_do_candidato(al)).collect();
    let usuario = format!(
        "Notícia ({}{}):\n{}\n{}\n\nTemas achados: {}\nClientes e leads relacionados:\n{}",
        n.veiculo.clone().unwrap_or_default(),
        n.publicada_em
            .map(|d| format!(", {}", d.format("%d/%m/%Y")))
            .unwrap_or_default(),
        n.titulo,
        n.resumo.clone().unwrap_or_default(),
        if a.temas.is_empty() && a.sinais.is_empty() {
            "nenhum".into()
        } else {
            a.temas
                .iter()
                .chain(&a.sinais)
                .map(|t| rotulo_tema(t))
                .collect::<Vec<_>>()
                .join(", ")
        },
        if cands.is_empty() {
            "nenhum".into()
        } else {
            cands.join("\n")
        },
    );
    (sistema, usuario)
}

/// Uma linha da lista de candidatos: nome, cliente ou lead, cidade, temas e resumo do Raio-X.
fn linha_do_candidato(al: &Alvo) -> String {
    format!(
        "- {} ({}{}){}{}",
        al.nome,
        if al.empresa_id.is_some() {
            "cliente"
        } else {
            "lead"
        },
        if al.cidade.is_empty() {
            String::new()
        } else {
            format!(", {}", al.cidade)
        },
        if al.temas.is_empty() {
            String::new()
        } else {
            format!("; Raio-X: {}", al.temas.join(", "))
        },
        if al.resumo.is_empty() {
            String::new()
        } else {
            format!("; {}", al.resumo)
        },
    )
}

/// A sugestão pela resposta da IA: só se for oportunidade com aderência de 40 para cima, e só
/// vale o serviço do catálogo e o cliente/lead da lista.
fn sugestao_da_resposta(
    j: &serde_json::Value,
    n: &Noticia,
    a: &Analise,
    c: &Contexto,
    candidatos: &[&Alvo],
) -> Option<NovaSugestao> {
    if !j
        .get("oportunidade")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return None;
    }
    let aderencia = j.get("aderencia").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    if aderencia < 40 {
        return None;
    }
    // só vale o que bate com o catálogo e com os candidatos
    let servico = j
        .get("servico")
        .and_then(|v| v.as_str())
        .and_then(|s| c.catalogo.iter().find(|x| x.nome == s))
        .map(|x| (x.id, x.nome.clone()));
    let quem = j
        .get("quem")
        .and_then(|v| v.as_str())
        .and_then(|q| candidatos.iter().find(|al| al.nome == q))
        .copied();
    let motivo = j
        .get("motivo")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let passo = j
        .get("primeiro_passo")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    Some(NovaSugestao {
        origem: "noticia",
        chave: format!("noticia:{}", n.id),
        noticia_id: Some(n.id),
        titulo: match (&servico, quem) {
            (Some((_, s)), Some(al)) => format!("{s} — {}", al.nome),
            (Some((_, s)), None) => format!("{s}: {}", n.titulo),
            (None, Some(al)) => format!("{} — {}", al.nome, n.titulo),
            (None, None) => n.titulo.clone(),
        },
        motivo: if motivo.is_empty() {
            "Sugerida pela IA a partir da notícia.".into()
        } else {
            motivo
        },
        primeiro_passo: passo,
        servico_id: servico.map(|s| s.0),
        empresa_id: quem.and_then(|a| a.empresa_id),
        lead_id: quem.and_then(|a| a.lead_id),
        tema: a.temas.first().cloned(),
        aderencia,
        feita_por: "ia",
    })
}

/// Analisa as notícias novas: regras em todas, IA (se instalada) nas mais promissoras.
pub async fn analisar(
    db: &Db,
    cfg: &Config,
    ia: Option<&Ia>,
    max_ia: usize,
    r: &mut Resumo,
) -> Resultado<()> {
    let c = contexto(db).await?;
    let pendentes = Noticias::nao_analisadas(db).await?;
    let mut avaliadas: Vec<(Noticia, Analise)> = Vec::with_capacity(pendentes.len());
    for n in pendentes {
        let a = analisar_texto(
            &format!("{} {}", n.titulo, n.resumo.clone().unwrap_or_default()),
            &c,
        );
        Noticias::marcar_analisada(db, n.id, &a.temas, a.pontos).await?;
        r.analisadas += 1;
        avaliadas.push((n, a));
    }
    avaliadas.sort_by_key(|(_, a)| std::cmp::Reverse(a.pontos));
    let usar_ia = ia.is_some() && eng_sistema::ia::disponivel(&cfg.ia);
    for (n, a) in &avaliadas {
        if a.pontos < 35 || !a.relevante() {
            continue;
        }
        let mut s = None;
        if usar_ia && r.com_ia < max_ia {
            r.com_ia += 1;
            match com_ia(cfg, ia.expect("ia"), n, a, &c).await {
                Ok(x) => s = Some(x),
                Err(e) => r.erros.push(format!("IA: {e}")),
            }
        }
        // a IA respondeu "não é oportunidade": vale a resposta dela
        let nova = match s {
            Some(x) => x,
            None => sugestao_regras(n, a, &c),
        };
        if let Some(nova) = nova {
            r.sugestoes_novas += Sugestoes::inserir(db, &nova).await? as usize;
        }
    }
    Ok(())
}

/// Oportunidades que saem só dos dados do Eng.
pub async fn sugestoes_dos_dados(db: &Db, r: &mut Resumo) -> Resultado<()> {
    // 1) serviço relacionado ao que o cliente já comprou (catálogo: "serviços relacionados")
    let rel = ApoioRadar::servicos_relacionados(db).await?;
    for (eid, enome, _xid, xnome, yid, ynome) in rel {
        let s = NovaSugestao {
            origem: "dados",
            chave: format!("relacionado:{eid}:{yid}"),
            noticia_id: None,
            titulo: format!("{ynome} — {enome}"),
            motivo: format!("{enome} já contratou {xnome}; no catálogo, {ynome} costuma vir junto e ainda não foi oferecido."),
            primeiro_passo: Some(format!("Perguntar se {ynome} já está resolvido e oferecer junto com o próximo serviço.")),
            servico_id: Some(yid),
            empresa_id: Some(eid),
            lead_id: None,
            tema: None,
            aderencia: 60,
            feita_por: "regras",
        };
        r.sugestoes_novas += Sugestoes::inserir(db, &s).await? as usize;
    }
    // 2) lead quente (Raio-X com aderência alta) ainda sem contato
    let quentes = ApoioRadar::leads_quentes(db).await?;
    for (lid, nome, ader, resumo) in quentes {
        let s = NovaSugestao {
            origem: "dados",
            chave: format!("lead_quente:{lid}"),
            noticia_id: None,
            titulo: format!("Lead quente sem contato — {nome}"),
            motivo: format!(
                "O Raio-X deu {ader}% de aderência e ninguém falou com {nome} ainda.{}",
                resumo
                    .map(|r| format!(" {}", r.chars().take(200).collect::<String>()))
                    .unwrap_or_default()
            ),
            primeiro_passo: Some(
                "Abrir o lead, conferir o contato e mandar a primeira mensagem.".into(),
            ),
            servico_id: None,
            empresa_id: None,
            lead_id: Some(lid),
            tema: None,
            aderencia: ader.clamp(0, 100),
            feita_por: "regras",
        };
        r.sugestoes_novas += Sugestoes::inserir(db, &s).await? as usize;
    }
    // 3) cliente parado: última venda há mais de um ano, nenhuma oportunidade aberta
    let ano = chrono::Datelike::year(&hoje());
    let parados = ApoioRadar::clientes_parados(db).await?;
    for (eid, nome, ultimo) in parados {
        let s = NovaSugestao {
            origem: "dados",
            chave: format!("parado:{eid}:{ano}"),
            noticia_id: None,
            titulo: format!("Retomar contato — {nome}"),
            motivo: format!(
                "Última venda em {}; nada em aberto com {nome} desde então.",
                ultimo.format("%m/%Y")
            ),
            primeiro_passo: Some(
                "Ligar para saber como estão os equipamentos e o que vence este ano.".into(),
            ),
            servico_id: None,
            empresa_id: Some(eid),
            lead_id: None,
            tema: None,
            aderencia: 50,
            feita_por: "regras",
        };
        r.sugestoes_novas += Sugestoes::inserir(db, &s).await? as usize;
    }
    Ok(())
}
