//! Raio-X só com dados e regras: sinais por tema, serviços indicados, atenção e abordagem.

use super::*;
use eng_crm::catalogo::temas::contem_palavra;

/// Trecho de ~180 caracteres em volta da palavra (no texto original).
fn trecho(texto: &str, palavra_norm: &str) -> Option<String> {
    let norm = normalizar(texto);
    // normalizar troca letra por letra: as posições em caracteres batem com o original
    let pos_bytes = norm.find(palavra_norm)?;
    let pos = norm[..pos_bytes].chars().count();
    let chars: Vec<char> = texto.chars().collect();
    let ini = pos.saturating_sub(80);
    let fim = (pos + palavra_norm.chars().count() + 100).min(chars.len());
    let mut s: String = chars[ini..fim].iter().collect();
    s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(format!(
        "{}{}{}",
        if ini > 0 { "…" } else { "" },
        s.trim(),
        if fim < chars.len() { "…" } else { "" }
    ))
}

/// Monta o Raio-X só com dados e regras (sem IA).
/// `catalogo`: serviços ativos com os temas que atendem; `hipoteses`: (servico_id, nome do serviço,
/// rótulo da hipótese) das hipóteses cujo setor tem o CNAE da empresa.
pub fn regras(
    e: &Entrada,
    catalogo: &[ServicoCatalogo],
    hipoteses: &[(i64, String, String)],
) -> RaioX {
    let mut rx = RaioX {
        perfil: e.perfil.clone(),
        presenca: e.presenca.clone(),
        resumo_origem: "regras".into(),
        consultas: e.consultas.clone(),
        links: e.links.clone(),
        ..Default::default()
    };
    rx.evidencias = evidencias(e);
    rx.necessidades = necessidades(&rx.evidencias);
    rx.temas = rx
        .necessidades
        .iter()
        .map(|n| (n.tema.clone(), n.rotulo.clone()))
        .collect();
    indicar_servicos(e, catalogo, hipoteses, &mut rx);
    rx.atencao = pontos_de_atencao(e);
    for x in rx.evidencias.iter().filter(|x| x.risco) {
        rx.atencao.push(format!("{} [E{}]", x.fato, x.numero));
    }
    // perguntas-padrão dos temas
    for (codigo, _) in &rx.temas {
        if let Some(t) = tema(codigo) {
            rx.perguntas.push(t.pergunta.into());
        }
    }
    rx.perguntas.truncate(3);
    rx.perguntas
        .push("Quem decide sobre laudos e serviços de engenharia na empresa?".into());
    rx.abordagem = abordagem(e);
    rx.resumo = resumo_regras(&rx);
    rx
}

/// Todas as evidências, numeradas: Receita, páginas lidas (site primeiro, até duas por tema) e
/// as fontes públicas. Evidência sem tema recebe o tema das palavras, se houver.
pub fn evidencias(e: &Entrada) -> Vec<Evidencia> {
    let mut v: Vec<Evidencia> = Vec::new();
    let atividades: Vec<&String> = e
        .perfil
        .atividade
        .iter()
        .chain(e.perfil.atividades_secundarias.iter())
        .collect();
    for a in atividades {
        if let Some(t) = tema_do_texto(a) {
            v.push(Evidencia {
                fonte: "receita".into(),
                fato: format!("Atividade registrada na Receita: {a}"),
                tema: Some(t.codigo.into()),
                forca: "forte".into(),
                ..Default::default()
            });
        }
    }
    // o que a atividade obriga (NR-4 e tabela de obrigações): já vem com o tema da regra
    v.extend(e.obrigacoes.iter().cloned());
    v.extend(evidencias_das_paginas(e));
    for x in &e.extras {
        let mut x = x.clone();
        // o autocompletar repete o nome da empresa: a palavra do tema pode estar no nome; risco
        // (dívida, recuperação judicial) nunca vira tema
        if x.tema.is_none() && x.fonte != "autocompletar" && !x.risco {
            x.tema = tema_do_texto(&x.fato).map(|t| t.codigo.to_string());
        }
        v.push(x);
    }
    // o mesmo trecho em duas páginas (cabeçalho, rodapé) conta uma vez
    let mut vistos = std::collections::HashSet::new();
    v.retain(|x| vistos.insert((x.fonte.clone(), x.fato.clone())));
    for (i, x) in v.iter_mut().enumerate() {
        x.numero = i as u32 + 1;
    }
    v
}

/// Trechos das páginas lidas por tema (site, redes, busca), até dois por tema.
fn evidencias_das_paginas(e: &Entrada) -> Vec<Evidencia> {
    let mut fontes: Vec<&FonteTexto> = e.fontes.iter().collect();
    fontes.sort_by_key(|f| match f.tipo.as_str() {
        "site" => 0,
        "rede_social" => 1,
        _ => 2,
    });
    let mut v = Vec::new();
    for t in TEMAS {
        let mut achados = 0;
        for f in &fontes {
            if achados >= 2 {
                break;
            }
            let n = normalizar(&f.texto);
            if let Some(p) = t.palavras.iter().find(|p| contem_palavra(&n, p)) {
                if let Some(tr) = trecho(&f.texto, p) {
                    let busca = f.tipo == "busca";
                    v.push(Evidencia {
                        fonte: if busca { "busca" } else { "site" }.into(),
                        fato: tr,
                        tema: Some(t.codigo.into()),
                        url: Some(f.url.clone()).filter(|u| u.starts_with("http")),
                        forca: if busca { "fraca" } else { "media" }.into(),
                        ..Default::default()
                    });
                    achados += 1;
                }
            }
        }
    }
    v
}

/// Necessidades: cada tema com evidência, na ordem do vocabulário.
pub fn necessidades(ev: &[Evidencia]) -> Vec<Necessidade> {
    TEMAS
        .iter()
        .filter_map(|t| {
            let nums: Vec<u32> = ev
                .iter()
                .filter(|x| !x.risco && x.tema.as_deref() == Some(t.codigo))
                .map(|x| x.numero)
                .collect();
            (!nums.is_empty()).then(|| Necessidade {
                tema: t.codigo.into(),
                rotulo: t.rotulo.into(),
                norma: t.norma.into(),
                evidencias: nums,
                motivo: None,
            })
        })
        .collect()
}

/// O serviço atende o tema: pelos temas marcados nele no catálogo; serviço sem nenhum tema
/// marcado vale pelos nomes de reserva do vocabulário.
pub fn atende(s: &ServicoCatalogo, codigo: &str) -> bool {
    if s.temas.is_empty() {
        tema(codigo).is_some_and(|t| {
            t.servicos.iter().any(|n| {
                eng_base::cadastros::chave_nome(n) == eng_base::cadastros::chave_nome(&s.nome)
            })
        })
    } else {
        s.temas.iter().any(|t| t == codigo)
    }
}

/// Os serviços do catálogo que atendem os temas das necessidades: (id, nome, motivo).
pub fn servicos_dos_temas(
    temas: &[(String, String)],
    catalogo: &[ServicoCatalogo],
) -> Vec<(i64, String, String)> {
    let mut v = Vec::new();
    for (codigo, rotulo) in temas {
        for s in catalogo.iter().filter(|s| atende(s, codigo)) {
            v.push((
                s.id,
                s.nome.clone(),
                format!("Necessidade: {}", rotulo.to_lowercase()),
            ));
        }
    }
    v
}

/// Serviços indicados (só do catálogo): o da campanha, os das hipóteses e os das necessidades.
fn indicar_servicos(
    e: &Entrada,
    catalogo: &[ServicoCatalogo],
    hipoteses: &[(i64, String, String)],
    rx: &mut RaioX,
) {
    let mut lista: Vec<(i64, String, String)> = Vec::new();
    if let Some((id, nome)) = &e.servico_campanha {
        lista.push((*id, nome.clone(), "Serviço oferecido na campanha".into()));
    }
    for (id, nome, hip) in hipoteses {
        lista.push((*id, nome.clone(), format!("Hipótese de mercado: {hip}")));
    }
    lista.extend(servicos_dos_temas(&rx.temas, catalogo));
    for (id, nome, motivo) in lista {
        indicar(rx, id, &nome, motivo);
    }
    ordenar_servicos(rx);
}

/// Junta o motivo no serviço (ou o cria).
pub(super) fn indicar(rx: &mut RaioX, id: i64, nome: &str, motivo: String) {
    if let Some(s) = rx.servicos.iter_mut().find(|s| s.servico_id == id) {
        if !s.motivos.contains(&motivo) {
            s.motivos.push(motivo);
        }
    } else {
        rx.servicos.push(ServicoIndicado {
            servico_id: id,
            nome: nome.into(),
            motivos: vec![motivo],
        });
    }
}

/// Mais motivos primeiro, no máximo 5.
pub(super) fn ordenar_servicos(rx: &mut RaioX) {
    rx.servicos
        .sort_by_key(|s| std::cmp::Reverse(s.motivos.len()));
    rx.servicos.truncate(5);
}

/// Pontos de atenção: alertas dos contatos, sem site, empresa nova, capital baixo.
fn pontos_de_atencao(e: &Entrada) -> Vec<String> {
    let mut atencao = e.alertas_contato.clone();
    if e.sem_site {
        atencao.push(
            "Não achei site da empresa: a conversa vai depender do telefone e da visita".into(),
        );
    }
    if let Some(i) = e.perfil.idade_anos {
        if i < 1 {
            atencao.push("Empresa aberta há menos de 1 ano".into());
        }
    }
    if e.perfil
        .capital_social
        .is_some_and(|c| c < Decimal::from(10_000))
    {
        atencao.push(
            "Capital social baixo (abaixo de R$ 10 mil): ticket provavelmente pequeno".into(),
        );
    }
    atencao
}

/// Como abordar: pelo canal mais confiável, pedindo o decisor quando se sabe quem é.
fn abordagem(e: &Entrada) -> String {
    let quem = e
        .perfil
        .decisor
        .clone()
        .map(|d| format!(" e pedir para falar com {d}"))
        .unwrap_or_default();
    match (
        &e.presenca.whatsapp,
        &e.presenca.telefone,
        &e.presenca.email,
    ) {
        (Some(w), _, _)
            if e.presenca.contatos.as_deref() == Some("confirmado")
                || e.presenca.contatos.as_deref() == Some("divergente") =>
        {
            format!(
                "WhatsApp {}{quem}.",
                eng_base::contato::formatar_telefone(w)
            )
        }
        (_, Some(t), _) => format!(
            "Ligar para {}{quem}.",
            eng_base::contato::formatar_telefone(t)
        ),
        (_, _, Some(m)) => format!("E-mail para {m}{quem}."),
        _ => "Sem contato confiável: confirme o telefone (Google Maps, site) ou faça uma visita."
            .into(),
    }
}

/// O resumo em texto do Raio-X por regras.
fn resumo_regras(rx: &RaioX) -> String {
    let p = &rx.perfil;
    let mut s = p.nome.to_string();
    let mut partes = vec![];
    if let Some(po) = p.porte.as_deref().filter(|x| *x != "Não informado") {
        partes.push(match po {
            "Demais" => "empresa de médio ou grande porte".to_string(),
            "Microempresa" => "uma microempresa".to_string(),
            "Empresa de Pequeno Porte" => "empresa de pequeno porte".to_string(),
            outro => outro.to_lowercase(),
        });
    }
    if let Some(c) = &p.cidade {
        partes.push(format!(
            "de {c}{}",
            p.uf.as_deref().map(|u| format!("/{u}")).unwrap_or_default()
        ));
    }
    if !partes.is_empty() {
        s.push_str(&format!(" é {}", partes.join(" ")));
    }
    if let Some(i) = p.idade_anos {
        s.push_str(&format!(
            ", aberta há {i} {}",
            if i == 1 { "ano" } else { "anos" }
        ));
    }
    s.push('.');
    if let Some(a) = &p.atividade {
        s.push_str(&format!(" Atividade principal: {}.", a.to_lowercase()));
    }
    if let Some(n) = p.estabelecimentos.filter(|n| *n > 1) {
        s.push_str(&format!(" Tem {n} estabelecimentos (matriz e filiais)."));
    }
    if rx.presenca.site.is_some() {
        s.push_str(&format!(
            " Tem site ({} página(s) lida(s)).",
            rx.presenca.paginas_lidas
        ));
    }
    if !rx.temas.is_empty() {
        s.push_str(&format!(
            " Necessidades com evidência: {}.",
            rx.temas
                .iter()
                .map(|(_, r)| r.to_lowercase())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    s
}
