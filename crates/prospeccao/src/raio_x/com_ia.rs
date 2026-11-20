//! Raio-X com a IA local: prompt, conferência da resposta e junção com as regras.

use super::*;

/// Quantas evidências a IA lê (as fortes primeiro): cabe no contexto dos modelos pequenos.
pub const MAX_EVIDENCIAS_IA: usize = 30;

fn esquema(n_evidencias: usize) -> Esquema {
    let codigos: Vec<String> = TEMAS.iter().map(|t| t.codigo.to_string()).collect();
    Esquema::Objeto(vec![
        ("resumo", Esquema::Texto),
        ("observacoes", Esquema::ListaTexto { max: 4 }),
        ("aderencia", Esquema::Inteiro { min: 0, max: 100 }),
        ("justificativa", Esquema::Texto),
        (
            "necessidades",
            Esquema::ListaObjeto {
                item: Box::new(Esquema::Objeto(vec![
                    ("tema", Esquema::Escolha(codigos)),
                    (
                        "evidencias",
                        Esquema::ListaObjeto {
                            item: Box::new(Esquema::Inteiro {
                                min: 1,
                                max: n_evidencias.max(1) as u32,
                            }),
                            max: 4,
                        },
                    ),
                    ("motivo", Esquema::Texto),
                ])),
                max: 5,
            },
        ),
        ("perguntas", Esquema::ListaTexto { max: 3 }),
        ("abordagem", Esquema::Texto),
        ("decisor", Esquema::Texto),
    ])
}

/// As evidências que a IA lê: as fortes primeiro, depois as médias e as fracas, no máximo
/// [`MAX_EVIDENCIAS_IA`], cada uma numa linha curta com o número dela.
pub fn evidencias_do_prompt(ev: &[Evidencia]) -> (String, Vec<u32>) {
    let peso = |f: &str| match f {
        "forte" => 0,
        "media" => 1,
        _ => 2,
    };
    let mut lista: Vec<&Evidencia> = ev.iter().collect();
    lista.sort_by_key(|x| (peso(&x.forca), x.numero));
    lista.truncate(MAX_EVIDENCIAS_IA);
    lista.sort_by_key(|x| x.numero);
    let mut s = String::new();
    for x in &lista {
        let fato: String = x.fato.chars().take(220).collect();
        let data = x
            .data
            .map(|d| format!(" ({})", d.format("%d/%m/%Y")))
            .unwrap_or_default();
        let risco = if x.risco { ", RISCO" } else { "" };
        s.push_str(&format!(
            "[E{}] ({}{risco}) {fato}{data}\n",
            x.numero, x.fonte
        ));
    }
    if lista.is_empty() {
        s.push_str("Nenhuma evidência encontrada.\n");
    }
    (s, lista.iter().map(|x| x.numero).collect())
}

/// Prompt do Raio-X (sistema, usuário). A IA lê os dados da Receita, as evidências numeradas e um
/// trecho curto do site; os serviços saem das necessidades pelo catálogo (a IA não escolhe serviço).
pub fn prompt(cfg: &Config, e: &Entrada, base: &RaioX, oferta: Option<&str>) -> (String, String) {
    let sistema = "Você é analista comercial de um escritório de engenharia no Brasil (laudos, NR, PMOC, rigging, \
                   responsabilidade técnica). Monte o raio-x de uma empresa para o vendedor entender do que ela \
                   precisa. Regras: use SOMENTE as evidências e dados fornecidos; cada afirmação cita a evidência \
                   assim: [E3]; não invente fatos, números, clientes ou obras; uma necessidade só existe se houver \
                   evidência para ela; evidência marcada RISCO (dívida, recuperação judicial) não é necessidade: \
                   cite-a nas observações como alerta; se algo não foi encontrado, diga que não foi encontrado. \
                   Português do Brasil, frases curtas. Responda só o JSON."
        .to_string();
    let dados = dados_da_empresa(&base.perfil);
    let (evid, _) = evidencias_do_prompt(&base.evidencias);
    let temas: Vec<String> = TEMAS
        .iter()
        .map(|t| {
            let norma = if t.norma.is_empty() {
                String::new()
            } else {
                format!(", {}", t.norma)
            };
            format!("{} ({}{norma})", t.codigo, t.rotulo)
        })
        .collect();
    let usuario = format!(
        "EMPRESA (dados da Receita Federal):\n{}\n\nCONTATOS: {}\n\nEVIDÊNCIAS (cite pelo número):\n{}\n\
         TRECHO DO SITE:\n{}\n\n{}TEMAS POSSÍVEIS (código, nome, norma): {}\n\n\
         Responda em JSON com:\n\
         - resumo: 3 a 5 frases sobre como a empresa é (o que faz, porte, presença) e do que parece precisar, citando [E#].\n\
         - observacoes: até 4 pontos úteis para a venda, cada um citando [E#].\n\
         - aderencia: 0 a 100, chance de precisar dos serviços do escritório.\n\
         - justificativa: 1 ou 2 frases sobre a aderência.\n\
         - necessidades: até 5, cada uma com o código do tema, os números das evidências que a mostram e o motivo.\n\
         - perguntas: 3 perguntas para a primeira conversa.\n\
         - abordagem: 1 ou 2 frases de como abordar (quem procurar, por qual canal, que gancho usar).\n\
         - decisor: nome e cargo de quem decide, se aparecer; senão vazio.",
        dados.join("\n"),
        base.presenca.contatos.as_deref().unwrap_or("não validados"),
        evid,
        trecho_do_site(cfg, e),
        oferta.map(|o| format!("SERVIÇO FOCO DA CAMPANHA: {o}\n")).unwrap_or_default(),
        temas.join("; "),
    );
    (sistema, usuario)
}

/// Os dados da Receita, uma linha por informação.
fn dados_da_empresa(p: &Perfil) -> Vec<String> {
    let mut dados = vec![format!(
        "- Nome: {} (razão social: {})",
        p.nome, p.razao_social
    )];
    if let Some(po) = &p.porte {
        dados.push(format!("- Porte: {po}"));
    }
    if let Some(c) = p.capital_social {
        dados.push(format!("- Capital social: R$ {}", c.round()));
    }
    if let Some(i) = p.idade_anos {
        dados.push(format!("- Aberta há {i} anos"));
    }
    if let Some(c) = &p.cidade {
        dados.push(format!(
            "- Local: {c}{}",
            p.uf.as_deref().map(|u| format!("/{u}")).unwrap_or_default()
        ));
    }
    if let Some(a) = &p.atividade {
        dados.push(format!("- Atividade principal: {a}"));
    }
    if !p.atividades_secundarias.is_empty() {
        dados.push(format!(
            "- Atividades secundárias: {}",
            p.atividades_secundarias.join("; ")
        ));
    }
    if let Some(n) = p.estabelecimentos {
        dados.push(format!("- Estabelecimentos (matriz + filiais): {n}"));
    }
    if !p.socios.is_empty() {
        dados.push(format!("- Sócios/contatos: {}", p.socios.join("; ")));
    }
    dados
}

/// O começo da página inicial do site (o resto já está nas evidências), cortado ao contexto da IA.
fn trecho_do_site(cfg: &Config, e: &Entrada) -> String {
    let limite = ((cfg.ia.contexto as usize).saturating_sub(4000)).clamp(600, 1500);
    e.fontes
        .iter()
        .find(|f| f.tipo == "site" && !f.texto.trim().is_empty())
        .map(|f| f.texto.chars().take(limite).collect())
        .unwrap_or_else(|| "Site não encontrado.".into())
}

/// Tira as citações [E#] que não estão entre as evidências dadas à IA.
pub fn limpar_citacoes(texto: &str, validos: &[u32]) -> String {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    static MARCA: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"\s?\[E(\d+)\]").expect("regex"));
    // a marca do prompt ("RISCO") às vezes volta copiada como citação
    let marca = MARCA.get_or_init(|| regex::Regex::new(r"(?i)\s?\[risco\]").expect("regex"));
    let texto = marca.replace_all(texto, "");
    re.replace_all(&texto, |c: &regex::Captures| {
        let ok = c[1].parse::<u32>().is_ok_and(|n| validos.contains(&n));
        if ok {
            c[0].to_string()
        } else {
            String::new()
        }
    })
    .trim()
    .to_string()
}

/// As necessidades da resposta: tema do vocabulário com ao menos uma evidência válida (o resto é
/// descartado); o mesmo tema repetido vira um só.
fn necessidades_da_ia(j: &Value, validos: &[u32]) -> Vec<Necessidade> {
    let mut v: Vec<Necessidade> = Vec::new();
    for n in j["necessidades"].as_array().cloned().unwrap_or_default() {
        let codigo = normalizar(n["tema"].as_str().unwrap_or(""));
        let Some(t) = TEMAS
            .iter()
            .find(|x| codigo == x.codigo || normalizar(x.rotulo) == codigo)
        else {
            continue;
        };
        let nums: Vec<u32> = n["evidencias"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_u64())
                    .map(|x| x as u32)
                    .collect()
            })
            .unwrap_or_default();
        let nums: Vec<u32> = nums.into_iter().filter(|x| validos.contains(x)).collect();
        if nums.is_empty() {
            continue;
        }
        let motivo = Some(limpar_citacoes(n["motivo"].as_str().unwrap_or(""), validos))
            .filter(|m| m.len() > 3);
        match v.iter_mut().find(|x| x.tema == t.codigo) {
            Some(x) => {
                for n in nums {
                    if !x.evidencias.contains(&n) {
                        x.evidencias.push(n);
                    }
                }
            }
            None => v.push(Necessidade {
                tema: t.codigo.into(),
                rotulo: t.rotulo.into(),
                norma: t.norma.into(),
                evidencias: nums,
                motivo,
            }),
        }
    }
    v
}

/// Confere a resposta da IA: necessidades só do vocabulário e com evidência dada a ela
/// (`validos`), citações [E#] só das evidências que existem. A IA não indica serviço.
pub fn conferir_ia(j: &Value, validos: &[u32]) -> ParteIa {
    let txt = |k: &str| limpar_citacoes(j[k].as_str().unwrap_or("").trim(), validos);
    let lista = |k: &str| -> Vec<String> {
        j[k].as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.trim().trim_start_matches(['-', '•']).trim())
                    .map(|s| limpar_citacoes(s, validos))
                    .filter(|s| s.len() > 2)
                    .collect()
            })
            .unwrap_or_default()
    };
    let necessidades = necessidades_da_ia(j, validos);
    ParteIa {
        resumo: txt("resumo"),
        observacoes: lista("observacoes"),
        aderencia: j["aderencia"].as_i64().map(|a| a.clamp(0, 100) as i32),
        justificativa: Some(txt("justificativa")).filter(|s| !s.is_empty()),
        temas: necessidades.iter().map(|n| n.tema.clone()).collect(),
        necessidades,
        servicos: vec![],
        perguntas: lista("perguntas"),
        abordagem: Some(txt("abordagem")).filter(|s| s.len() > 5),
        decisor: Some(txt("decisor")).filter(|s| s.len() > 2),
    }
}

/// Junta a parte da IA no Raio-X das regras: necessidades somadas (com o motivo da IA) e os
/// serviços que o catálogo liga às necessidades novas.
pub fn juntar(mut rx: RaioX, ia: Option<ParteIa>, catalogo: &[ServicoCatalogo]) -> RaioX {
    let Some(p) = ia else {
        rx.ia = None;
        return rx;
    };
    if p.resumo.chars().count() > 20 {
        rx.resumo = p.resumo.clone();
        rx.resumo_origem = "ia".into();
    }
    rx.aderencia = p.aderencia;
    rx.justificativa = p.justificativa.clone();
    rx.observacoes = p.observacoes.clone();
    // evidência de risco nunca sustenta necessidade (nem quando a IA cita)
    let riscos: Vec<u32> = rx
        .evidencias
        .iter()
        .filter(|e| e.risco)
        .map(|e| e.numero)
        .collect();
    let necessidades: Vec<Necessidade> = p
        .necessidades
        .iter()
        .cloned()
        .filter_map(|mut n| {
            n.evidencias.retain(|e| !riscos.contains(e));
            (!n.evidencias.is_empty()).then_some(n)
        })
        .collect();
    for n in &necessidades {
        match rx.necessidades.iter_mut().find(|x| x.tema == n.tema) {
            Some(x) => {
                for e in &n.evidencias {
                    if !x.evidencias.contains(e) {
                        x.evidencias.push(*e);
                    }
                }
                x.motivo = n.motivo.clone().or(x.motivo.take());
            }
            None => rx.necessidades.push(n.clone()),
        }
    }
    rx.temas = rx
        .necessidades
        .iter()
        .map(|n| (n.tema.clone(), n.rotulo.clone()))
        .collect();
    for (id, nome, motivo) in super::sinais::servicos_dos_temas(&rx.temas, catalogo) {
        super::sinais::indicar(&mut rx, id, &nome, motivo);
    }
    super::sinais::ordenar_servicos(&mut rx);
    if !p.perguntas.is_empty() {
        rx.perguntas = p.perguntas.clone();
    }
    if let Some(a) = &p.abordagem {
        rx.abordagem = a.clone();
    }
    if rx.perfil.decisor.is_none() {
        rx.perfil.decisor = p.decisor.clone();
    }
    rx.ia = Some(p);
    rx
}

/// Catálogo de serviços ativos, com os temas que cada um atende (e os das obrigações ligadas a um
/// serviço do Eng ERP pelo código, 2.44).
pub async fn catalogo(db: &Db) -> Resultado<Vec<ServicoCatalogo>> {
    Ok(eng_crm::catalogo::erp::com_obrigacoes(db)
        .await?
        .into_iter()
        .map(|s| ServicoCatalogo {
            id: s.id,
            nome: s.nome,
            temas: s.temas,
        })
        .collect())
}

/// Hipóteses ativas cujo segmento usa um setor com este CNAE: (serviço, nome, "H-… segmento").
pub async fn hipoteses_do_cnae(
    db: &Db,
    cnae: Option<i32>,
) -> Resultado<Vec<(i64, String, String)>> {
    let Some(c) = cnae else { return Ok(vec![]) };
    ApoioRaioX::hipoteses_do_cnae(db, c).await
}

pub(super) async fn chamar_ia(
    cfg: &Config,
    ia: &Ia,
    e: &Entrada,
    base: &RaioX,
    catalogo: &[ServicoCatalogo],
    oferta: Option<&str>,
) -> Resultado<ParteIa> {
    let (s, u) = prompt(cfg, e, base, oferta);
    let (_, validos) = evidencias_do_prompt(&base.evidencias);
    let maior = validos.iter().copied().max().unwrap_or(1) as usize;
    let g = ia.gerar(&cfg.ia, &s, &u, &esquema(maior), 1100).await?;
    let mut p = conferir_ia(&g.json, &validos);
    let temas: Vec<(String, String)> = p
        .necessidades
        .iter()
        .map(|n| (n.tema.clone(), n.rotulo.clone()))
        .collect();
    p.servicos = super::sinais::servicos_dos_temas(&temas, catalogo)
        .into_iter()
        .map(|(id, _, motivo)| (id, motivo))
        .collect();
    Ok(p)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tira_a_marca_de_risco_copiada_pela_ia() {
        // resposta real do Llama 3.2 3B (06/11/2026)
        assert_eq!(
            limpar_citacoes(
                "um risco para a empresa.[RISCO][E9]. Ela [E40] fabrica.",
                &[9]
            ),
            "um risco para a empresa.[E9]. Ela fabrica."
        );
    }

    #[test]
    fn gramatica_obriga_tema_do_vocabulario_e_numero_de_evidencia() {
        let g = esquema(12).gramatica();
        assert!(
            g.contains("\"\\\"vasos_pressao\\\"\""),
            "tema só do vocabulário"
        );
        let regra = g
            .lines()
            .find(|l| l.contains("evidencias-item-int ::="))
            .unwrap();
        assert!(
            regra.contains("\"12\"") && !regra.contains("\"13\""),
            "evidência só até a maior dada: {regra}"
        );
    }
}
