//! A pesquisa e a análise do lead pela fila: Receita, internet e IA viram nota e pontos.

use super::*;

/// Pesquisa o lead (internet e contatos), analisa com a IA quando pode, grava a nota e monta o Raio-X.
pub(super) async fn pesquisar_e_analisar(
    db: &Db,
    cfg: &Config,
    ia: &Ia,
    pesq: &mut Pesquisador,
    lead: &Lead,
    camp: &Campanha,
    fila: &Fila,
) -> Resultado<()> {
    let coleta = coletar(db, cfg, pesq, lead, fila).await?;

    // com IA: a análise do Raio-X (resumo, aderência, temas, serviços do catálogo, perguntas);
    // sem IA: nota = prioridade pela Receita e o Raio-X fica só com as regras
    let usar_ia = camp.usar_ia_pesquisa && ia::disponivel(&cfg.ia);
    let parte_ia = if usar_ia {
        fila.mudar(|e| e.passo = Some("analisando com a IA (Raio-X)".into()));
        Some(crate::raio_x::analisar_lead(db, cfg, ia, lead.id).await?)
    } else {
        None
    };
    let catalogo_ids = crate::raio_x::catalogo(db).await?;
    let (resumo, pontos, aderencia, justificativa, servicos_ok, decisor) = match &parte_ia {
        Some(p) => (
            Some(p.resumo.clone()),
            p.observacoes.clone(),
            Some(p.aderencia.unwrap_or(0)),
            p.justificativa.clone(),
            p.servicos
                .iter()
                .filter_map(|(id, _)| {
                    catalogo_ids
                        .iter()
                        .find(|s| s.id == *id)
                        .map(|s| s.nome.clone())
                })
                .collect::<Vec<String>>(),
            p.decisor.clone(),
        ),
        None => (None, Vec::new(), None, None, Vec::new(), None),
    };
    // nota final: 75% IA + 25% prioridade pelos dados da Receita (sem IA, só a prioridade)
    let nota = match aderencia {
        Some(a) => ((a as f64) * 0.75 + (lead.prioridade as f64) * 0.25).round() as i32,
        None => lead.prioridade,
    };
    let nota_min = camp.nota_minima.unwrap_or(cfg.campanhas.nota_minima);
    let pede_mensagens = nota >= nota_min;
    Leads::gravar_pesquisa(
        db,
        lead.id,
        &PesquisaFeita {
            resumo,
            pontos,
            aderencia,
            nota,
            justificativa,
            servicos: servicos_ok,
            decisor,
            site: coleta.site.clone(),
            contatos: &coleta.contatos,
            urgente: lead.urgente && pede_mensagens,
            pede_mensagens,
        },
    )
    .await?;
    let texto = texto_da_pesquisa(cfg, &coleta, lead, (aderencia, nota, nota_min));
    campanha::evento_db(db, lead.id, "pesquisa", &texto).await?;

    conferir_maps_e_raio_x(db, cfg, ia, (lead.id, parte_ia, pede_mensagens), fila).await
}

/// Pesquisa na internet (se ligada), grava o que achou e valida os contatos da Receita.
async fn coletar(
    db: &Db,
    cfg: &Config,
    pesq: &mut Pesquisador,
    lead: &Lead,
    fila: &Fila,
) -> Resultado<Coleta> {
    let coleta = if cfg.campanhas.pesquisar_web {
        fila.mudar(|e| e.passo = Some("pesquisando na internet".into()));
        let alvo = Alvo {
            razao_social: capitalizar(&lead.razao_social),
            nome_fantasia: lead.nome_fantasia.as_deref().map(capitalizar),
            cidade: lead.cidade.clone(),
            uf: lead.uf.clone(),
            email: lead.email.clone(),
            cnpj: lead.cnpj.clone(),
        };
        pesq.pesquisar(db, &alvo).await
    } else {
        Coleta::default()
    };

    // fontes, site e contatos achados (a validação e o Raio-X usam)
    Leads::gravar_coleta(db, lead.id, &coleta).await?;
    // o Google Maps lido da página vale como a consulta com a chave (sem gastar consulta)
    if !coleta.maps.is_empty() {
        crate::validacao::maps_da_pagina(db, lead.id, &coleta.maps).await?;
    }
    // validação dos contatos da Receita (sem o Maps por enquanto: ele depende da nota)
    fila.mudar(|e| e.passo = Some("validando os contatos".into()));
    if let Err(e) = crate::validacao::validar(db, &cfg.validacao, lead.id, Default::default()).await
    {
        tracing::warn!("validação do lead {}: {e}", lead.id);
        campanha::evento_db(
            db,
            lead.id,
            "erro",
            &format!("Falha ao validar os contatos: {e}"),
        )
        .await?;
    }
    Ok(coleta)
}

/// O texto do evento "pesquisa" na linha do tempo do lead: nota, origem e avisos.
fn texto_da_pesquisa(
    cfg: &Config,
    coleta: &Coleta,
    lead: &Lead,
    (aderencia, nota, nota_min): (Option<i32>, i32, i32),
) -> String {
    let pede_mensagens = nota >= nota_min;
    let mut avisos = coleta.avisos.clone();
    if coleta.busca_bloqueada {
        avisos.push(
            "O buscador pediu verificação; pesquisa feita só com o site/dados da Receita".into(),
        );
    }
    let fontes_site = coleta.fontes.iter().filter(|f| f.tipo == "site").count();
    let origem = if !cfg.campanhas.pesquisar_web {
        "pesquisa na internet desligada".to_string()
    } else if fontes_site == 0 {
        "site não encontrado".to_string()
    } else {
        format!("{fontes_site} página(s) do site lida(s)")
    };
    let mut texto = match aderencia {
        Some(a) => format!(
            "Pesquisa concluída: nota {nota}/100 (IA {a}, Receita {}); {origem}.",
            lead.prioridade
        ),
        None => format!(
            "Pesquisa concluída sem IA: nota {nota}/100 pelos dados da Receita; {origem}. Resumo e nota podem ser editados à mão."
        ),
    };
    if !pede_mensagens {
        texto.push_str(&format!(
            " Abaixo da nota mínima ({nota_min}): mensagens não geradas."
        ));
    }
    if !avisos.is_empty() {
        texto.push_str(&format!(
            " Avisos: {}",
            avisos.into_iter().take(3).collect::<Vec<_>>().join("; ")
        ));
    }
    texto
}

/// Confere no Google Maps quem vai ser abordado (se configurado) e monta o Raio-X do lead.
async fn conferir_maps_e_raio_x(
    db: &Db,
    cfg: &Config,
    ia: &Ia,
    (lead_id, parte_ia, pede_mensagens): (i64, Option<crate::raio_x::ParteIa>, bool),
    fila: &Fila,
) -> Resultado<()> {
    // quem vai ser abordado: confere também no Google Maps (se configurado)
    if pede_mensagens && cfg.validacao.maps_automatico && cfg.validacao.maps_configurado() {
        fila.mudar(|e| e.passo = Some("conferindo no Google Maps".into()));
        let op = crate::validacao::Opcoes {
            maps: true,
            maps_de_novo: false,
        };
        if let Err(e) = crate::validacao::validar(db, &cfg.validacao, lead_id, op).await {
            tracing::warn!("validação com o Maps do lead {}: {e}", lead_id);
        }
    }
    // Raio-X do cliente (regras + a análise da IA feita acima)
    fila.mudar(|e| e.passo = Some("montando o Raio-X".into()));
    if let Err(e) = crate::raio_x::gerar_lead(db, cfg, ia, lead_id, parte_ia, false).await {
        tracing::warn!("raio-x do lead {}: {e}", lead_id);
        campanha::evento_db(
            db,
            lead_id,
            "erro",
            &format!("Falha ao montar o Raio-X: {e}"),
        )
        .await?;
    }
    Ok(())
}

pub(super) fn nome_escritorio(esc: &Escritorio) -> String {
    esc.nome_fantasia
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| Some(esc.razao_social.clone()).filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| "nosso escritório de engenharia".into())
}

pub(super) fn oferta(camp: &Campanha) -> String {
    match (&camp.servico_nome, &camp.oferta) {
        (Some(s), Some(o)) => format!("{s} — {o}"),
        (Some(s), None) => s.clone(),
        (None, Some(o)) => o.clone(),
        (None, None) => camp.nome.clone(),
    }
}

fn dados_receita(lead: &Lead) -> String {
    let mut l = vec![format!(
        "- Nome: {} (razão social: {})",
        lead.nome(),
        capitalizar(&lead.razao_social)
    )];
    l.push(format!("- CNPJ: {}", lead.cnpj));
    if let Some(c) = &lead.cnae_descricao {
        l.push(format!("- Atividade principal: {c}"));
    }
    let mut porte = vec![format!(
        "porte {}",
        receita::porte_texto(lead.porte.as_deref())
    )];
    if let Some(c) = lead.capital_social.filter(|c| !c.is_zero()) {
        porte.push(format!("capital social R$ {}", c.round()));
    }
    if let Some(d) = lead.data_abertura {
        let anos = (eng_sistema::db::hoje() - d).num_days() / 365;
        porte.push(format!("aberta em {} ({anos} anos)", d.format("%Y")));
    }
    l.push(format!("- {}", porte.join(", ")));
    l.push(format!(
        "- Local: {}{}{}",
        lead.bairro
            .as_deref()
            .map(|b| format!("{}, ", capitalizar(b)))
            .unwrap_or_default(),
        lead.cidade.clone().unwrap_or_default(),
        lead.uf
            .as_deref()
            .map(|u| format!("/{u}"))
            .unwrap_or_default()
    ));
    if let Some(s) = &lead.socios {
        let nomes: Vec<String> =
            s.0.iter()
                .take(4)
                .map(|x| {
                    format!(
                        "{} ({})",
                        capitalizar(&x.nome),
                        receita::qualificacao(x.qualificacao)
                    )
                })
                .collect();
        if !nomes.is_empty() {
            l.push(format!("- Sócios: {}", nomes.join("; ")));
        }
    }
    l.join("\n")
}

fn limite_fontes(cfg: &Config) -> usize {
    ((cfg.ia.contexto as usize).saturating_sub(2800) * 2).clamp(1500, 7000)
}

/// O pedido de análise para a IA (o escritório, o catálogo e o que a pesquisa achou)
pub fn prompt_analise(
    cfg: &Config,
    esc: &Escritorio,
    servicos: &[String],
    camp: &Campanha,
    lead: &Lead,
    coleta: &Coleta,
) -> (String, String) {
    let sistema = format!(
        "Você é analista comercial de {}, empresa de engenharia{}. Avalie se uma empresa (lead) é um bom cliente \
         potencial para o serviço oferecido. Regras: use SOMENTE as informações fornecidas; não invente fatos, números, \
         nomes, clientes ou obras; se algo não foi encontrado, diga que não foi encontrado. Escreva em português do Brasil, \
         em frases curtas e objetivas.",
        nome_escritorio(esc),
        esc.cidade.as_deref().map(|c| format!(" de {c}")).unwrap_or_default()
    );
    let mut fontes = String::new();
    let limite = limite_fontes(cfg);
    let uteis: Vec<_> = coleta
        .fontes
        .iter()
        .filter(|f| !f.texto.trim().is_empty())
        .collect();
    if uteis.is_empty() {
        fontes.push_str("Nada foi encontrado na internet sobre esta empresa. Avalie só pelos dados da Receita.\n");
    } else {
        let por_fonte = (limite / uteis.len()).max(600);
        for (i, f) in uteis.iter().enumerate() {
            let texto: String = f.texto.chars().take(por_fonte).collect();
            fontes.push_str(&format!(
                "[{}] {} — {}\n{}\n\n",
                i + 1,
                f.titulo,
                f.url,
                texto
            ));
        }
    }
    let usuario = format!(
        "SERVIÇO OFERECIDO NA CAMPANHA: {}\n{}SERVIÇOS DO ESCRITÓRIO: {}\n\n\
         EMPRESA (dados da Receita Federal):\n{}\n\n\
         INFORMAÇÕES ENCONTRADAS NA INTERNET:\n{}\
         Responda em JSON com:\n\
         - resumo: 3 a 5 frases sobre o que a empresa faz, o porte e sinais relevantes para o serviço; cite as fontes como [1], [2].\n\
         - pontos: até 5 fatos curtos e úteis para uma abordagem comercial, cada um com a fonte.\n\
         - aderencia: 0 a 100, chance de esta empresa precisar do serviço oferecido. 80 ou mais = a atividade claramente exige o serviço; \
         50 a 79 = provável; 20 a 49 = possível, sem sinais claros; abaixo de 20 = não combina.\n\
         - justificativa: 1 ou 2 frases explicando a aderência.\n\
         - servicos: quais serviços do escritório se aplicam (nomes exatos da lista).\n\
         - decisor: nome e cargo de quem decide, se aparecer nas fontes ou nos sócios; senão deixe vazio.",
        oferta(camp),
        camp.gancho.as_deref().map(|g| format!("ARGUMENTO DA CAMPANHA: {g}\n")).unwrap_or_default(),
        if servicos.is_empty() { "(catálogo vazio)".to_string() } else { servicos.join("; ") },
        dados_receita(lead),
        fontes
    );
    (sistema, usuario)
}
