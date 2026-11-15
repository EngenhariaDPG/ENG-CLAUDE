//! A tradução da ação do Prumo no comando do Eng (com as edições parciais e o resumo para o cartão).

use super::*;

/// Um comando de `App::chamar` (ou a tela a abrir, para `abrir_tela`).
#[derive(Debug, Clone, PartialEq)]
pub enum Comando {
    /// O comando e os argumentos.
    Chamar(String, Value),
    /// Ler o registro, sobrepor os campos e gravar (edições parciais).
    Editar {
        /// O comando que lê o registro e os argumentos dele.
        ler: (String, Value),
        /// Os campos que o engenheiro pediu para mudar.
        campos: Vec<&'static str>,
        /// O comando que grava.
        gravar: String,
        /// O registro.
        id: i64,
    },
    /// A tela a abrir (rota).
    Tela(String),
    /// Setor sem CNAE informado: o Eng procura as atividades pelas palavras e pelo nome.
    SetorComCnaes {
        /// Os dados do setor.
        dados: Value,
        /// As palavras para procurar as atividades.
        termos: Vec<String>,
    },
}

/// Ordena CNAEs achados por uma raiz: primeiro os que começam por ela ("constr" → CONSTRUÇÃO DE
/// EDIFÍCIOS), depois os que têm uma palavra começando por ela; comércio, fabricação e
/// representação vão para o fim (o setor de clientes costuma ser quem faz a atividade).
pub fn melhores_cnaes(achados: &[Value], raiz_: &str, n: usize) -> Vec<Value> {
    let mut l: Vec<(i32, usize, Value)> = achados
        .iter()
        .filter_map(|c| {
            let d = normalizar(c.get("descricao")?.as_str()?);
            let mut nota = 0;
            if d.starts_with(raiz_) {
                nota += 10;
            }
            if d.split(|ch: char| !ch.is_alphanumeric())
                .any(|w| w.starts_with(raiz_))
            {
                nota += 3;
            }
            if [
                "comercio",
                "fabricacao",
                "representantes",
                "aluguel",
                "reparacao",
                "extracao",
            ]
            .iter()
            .any(|x| d.starts_with(x) && !x.starts_with(raiz_))
            {
                nota -= 5;
            }
            Some((nota, d.len(), c.get("codigo")?.clone()))
        })
        .collect();
    l.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    l.into_iter()
        .filter(|x| x.0 > 0)
        .take(n)
        .map(|x| x.2)
        .collect()
}

/// Raiz curta da palavra para achar a atividade ("construtora" → "constr", acha "Construção").
pub fn raiz(palavra: &str) -> String {
    let n = normalizar(palavra.trim());
    n.chars().take(6).collect()
}

const CAMPOS_DADOS_EMPRESA: &[&str] = &[
    "razao_social",
    "nome_fantasia",
    "cnpj",
    "cidade",
    "uf",
    "endereco",
    "bairro",
    "cep",
    "setor_id",
    "cliente",
    "fornecedor",
    "cnae",
    "porte",
    "data_abertura",
    "situacao_receita",
    "origem",
    "telefone",
    "email",
    "observacoes",
];

/// Traduz a ação do Prumo no comando do Eng.
pub fn comando(a: &Acao) -> Resultado<Comando> {
    let g = &a.args;
    let f = ferramenta(&a.ferramenta).ok_or_else(|| {
        Erro::validacao(
            "ferramenta",
            format!("Ferramenta desconhecida: {}", a.ferramenta),
        )
    })?;
    conferir_obrigatorios(f, g)?;
    let ch = |cmd: &str, v: Value| Ok(Comando::Chamar(cmd.into(), v));
    match f.nome {
        "buscar" => ch("busca_global", json!({ "texto": texto(g, "texto") })),
        "listar_empresas" => ch(
            "empresa_listar",
            json!({ "filtro": { "texto": texto(g, "texto"), "cidade": texto(g, "cidade"), "papel": texto(g, "papel"), "limite": 15 } }),
        ),
        "ver_empresa" => ch("empresa_ficha", json!({ "id": exigir_id(g, "id")? })),
        "listar_setores" => ch("setor_listar", json!({})),
        "buscar_cnae" => ch(
            "cnae_buscar",
            json!({ "texto": texto(g, "texto").map(|t| raiz(&t)) }),
        ),
        "listar_servicos" => ch("servico_listar", json!({})),
        "listar_campanhas" => ch("campanha_listar", json!({})),
        "listar_oportunidades" => ch(
            "oportunidade_listar",
            json!({ "filtro": { "texto": texto(g, "texto"), "abertas": true, "limite": 20 } }),
        ),
        "agenda_hoje" => ch("agenda_hoje", json!({})),
        "abrir_tela" => cmd_abrir_tela(g),
        "cadastrar_empresa" => cmd_cadastrar_empresa(g),
        "editar_empresa" => cmd_editar_empresa(g),
        "arquivar_empresa" => ch(
            "empresa_arquivar",
            json!({ "id": exigir_id(g, "id")?, "arquivar": true }),
        ),
        "cadastrar_contato" => cmd_cadastrar_contato(g),
        "cadastrar_setor" => cmd_cadastrar_setor(g),
        "editar_setor" => cmd_editar_setor(g),
        "arquivar_setor" => ch(
            "setor_arquivar",
            json!({ "id": exigir_id(g, "id")?, "arquivar": true }),
        ),
        "criar_campanha" => cmd_criar_campanha(g),
        "mudar_campanha" => ch(
            "campanha_status",
            json!({ "id": exigir_id(g, "id")?, "status": texto(g, "status") }),
        ),
        "arquivar_campanha" => ch("campanha_arquivar", json!({ "id": exigir_id(g, "id")? })),
        "criar_oportunidade" => cmd_criar_oportunidade(g),
        "criar_tarefa" => cmd_criar_tarefa(g),
        outro => Err(Erro::validacao(
            "ferramenta",
            format!("Ferramenta sem comando: {outro}"),
        )),
    }
}

/// Junta o registro lido com os campos novos (edição parcial) e devolve os `dados` a gravar.
pub fn mesclar(atual: &Value, args: &Map<String, Value>, campos: &[&str], gravar: &str) -> Value {
    let base: &[&str] = if gravar == "empresa_editar" {
        CAMPOS_DADOS_EMPRESA
    } else {
        &[
            "nome",
            "palavras",
            "cnaes",
            "observacao",
            "incluir_secundarios",
            "origem",
        ]
    };
    let mut d = Map::new();
    for k in base {
        if let Some(v) = atual.get(*k) {
            d.insert((*k).into(), v.clone());
        }
    }
    let mut novos = args.clone();
    if gravar == "setor_salvar" {
        if let Some(t) = texto(args, "cnaes") {
            let l: Vec<Value> = t
                .split([',', ';', ' '])
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map(|x| json!(x))
                .collect();
            novos.insert("cnaes".into(), Value::Array(l));
        }
        // setor_ver devolve os CNAEs como objetos; o salvar aceita os códigos
        if let Some(Value::Array(l)) = d.get("cnaes").cloned() {
            let codigos: Vec<Value> = l
                .iter()
                .map(|c| c.get("codigo").cloned().unwrap_or_else(|| c.clone()))
                .collect();
            d.insert("cnaes".into(), Value::Array(codigos));
        }
    }
    sobrepor(&mut d, &novos, campos);
    Value::Object(d)
}

/// Linhas do cartão de confirmação ("Razão social" → "Construtora X").
pub fn resumo(a: &Acao) -> Vec<(String, String)> {
    resumo_em(&PERFIL_CRM, a)
}

/// Os argumentos da ação em linguagem de gente (rótulo, valor), com as ferramentas do perfil `p`.
pub fn resumo_em(p: &Perfil, a: &Acao) -> Vec<(String, String)> {
    let Some(f) = p.ferramenta(&a.ferramenta) else {
        return vec![];
    };
    let mut extra = Vec::new();
    if f.nome == "cadastrar_setor" && texto(&a.args, "cnaes").is_none() {
        extra.push((
            "CNAEs".to_string(),
            "o Eng escolhe pelas palavras (dá para ajustar em Setores)".to_string(),
        ));
    }
    f.campos
        .iter()
        .filter_map(|c| {
            let v = a.args.get(c.nome)?;
            let t = match v {
                Value::Null => return None,
                Value::String(s) if s.trim().is_empty() => return None,
                Value::String(s) => s.clone(),
                Value::Bool(b) => if *b { "sim" } else { "não" }.into(),
                x => x.to_string(),
            };
            Some((c.rotulo.to_string(), t))
        })
        .chain(extra)
        .collect()
}

/// A tela pelo nome (e o id, nas telas de um registro).
fn cmd_abrir_tela(g: &Map<String, Value>) -> Resultado<Comando> {
    let tela = texto(g, "tela").unwrap_or_default();
    let rota = TELAS
        .iter()
        .find(|(n, _)| *n == tela)
        .map(|(_, r)| *r)
        .ok_or_else(|| Erro::validacao("tela", "Tela desconhecida"))?;
    let rota = if rota.contains("{id}") {
        rota.replace("{id}", &exigir_id(g, "id")?.to_string())
    } else {
        rota.to_string()
    };
    Ok(Comando::Tela(rota))
}

/// Nova empresa: os dados informados; sem razão social, usa o nome fantasia; cliente salvo se for fornecedor.
fn cmd_cadastrar_empresa(g: &Map<String, Value>) -> Resultado<Comando> {
    let mut d = Map::new();
    sobrepor(&mut d, g, CAMPOS_DADOS_EMPRESA);
    if !d.contains_key("razao_social") {
        if let Some(n) = texto(g, "nome_fantasia") {
            d.insert("razao_social".into(), json!(n));
        } else {
            return Err(Erro::validacao("razao_social", "Falta: Razão social"));
        }
    }
    d.insert(
        "cliente".into(),
        json!(!g
            .get("fornecedor")
            .and_then(Value::as_bool)
            .unwrap_or(false)),
    );
    d.entry("fornecedor").or_insert(json!(false));
    chamar("empresa_criar", json!({ "dados": d }))
}

/// Novo contato da empresa (não principal).
fn cmd_cadastrar_contato(g: &Map<String, Value>) -> Resultado<Comando> {
    let mut d = Map::new();
    sobrepor(
        &mut d,
        g,
        &[
            "empresa_id",
            "nome",
            "cargo",
            "telefone",
            "whatsapp",
            "email",
        ],
    );
    d.insert("principal".into(), json!(false));
    chamar("contato_salvar", json!({ "dados": d }))
}

/// Novo setor; sem CNAE informado, o Eng procura as atividades pelas raízes das palavras e do nome.
fn cmd_cadastrar_setor(g: &Map<String, Value>) -> Resultado<Comando> {
    let cnaes = lista(g, "cnaes");
    let dados = json!({
        "nome": texto(g, "nome"),
        "palavras": texto(g, "palavras"),
        "observacao": texto(g, "observacao"),
        "cnaes": cnaes,
        "incluir_secundarios": false,
    });
    if cnaes.is_empty() {
        let mut termos: Vec<String> = lista(g, "palavras");
        termos.extend(
            texto(g, "nome")
                .into_iter()
                .flat_map(|n| n.split_whitespace().map(String::from).collect::<Vec<_>>()),
        );
        let mut vistos = Vec::new();
        for t in termos.iter().map(|t| raiz(t)).filter(|t| t.len() >= 4) {
            if !vistos.contains(&t) {
                vistos.push(t);
            }
        }
        Ok(Comando::SetorComCnaes {
            dados,
            termos: vistos,
        })
    } else {
        chamar("setor_salvar", json!({ "dados": dados }))
    }
}

/// Nova campanha: canais traduzidos (zap → whatsapp, telefone → ligação; padrão WhatsApp e e-mail), UFs e setor.
fn cmd_criar_campanha(g: &Map<String, Value>) -> Resultado<Comando> {
    let mut canais: Vec<String> = lista(g, "canais")
        .into_iter()
        .map(|c| normalizar(&c).replace("-", ""))
        .map(|c| match c.as_str() {
            "zap" | "wpp" | "whats" => "whatsapp".into(),
            "telefone" | "ligar" => "ligacao".into(),
            _ => c,
        })
        .filter(|c| ["whatsapp", "email", "ligacao", "visita"].contains(&c.as_str()))
        .collect();
    if canais.is_empty() {
        canais = vec!["whatsapp".into(), "email".into()];
    }
    canais.dedup();
    let ufs: Vec<String> = lista(g, "ufs")
        .into_iter()
        .map(|u| u.to_uppercase())
        .filter(|u| u.len() == 2)
        .collect();
    chamar(
        "campanha_criar",
        json!({ "dados": {
            "nome": texto(g, "nome"),
            "oferta": texto(g, "oferta"),
            "servico_id": id(g, "servico_id"),
            "canais": canais,
            "filtros": { "ufs": ufs, "setores": id(g, "setor_id").into_iter().collect::<Vec<_>>() },
        } }),
    )
}

/// Nova tarefa da agenda (prioridade urgente = 1, baixa = 3, o resto 2).
fn cmd_criar_tarefa(g: &Map<String, Value>) -> Resultado<Comando> {
    let prioridade = match texto(g, "prioridade").as_deref() {
        Some("urgente") => 1,
        Some("baixa") => 3,
        _ => 2,
    };
    chamar(
        "tarefa_criar",
        json!({ "dados": {
            "titulo": texto(g, "titulo"),
            "descricao": texto(g, "descricao"),
            "data": texto(g, "data"),
            "empresa_id": id(g, "empresa_id"),
            "prioridade": prioridade,
        } }),
    )
}

/// Um comando de `App::chamar`.
fn chamar(cmd: &str, v: Value) -> Resultado<Comando> {
    Ok(Comando::Chamar(cmd.into(), v))
}

/// Edição parcial da empresa: lê, sobrepõe os campos pedidos e grava.
fn cmd_editar_empresa(g: &Map<String, Value>) -> Resultado<Comando> {
    let id = exigir_id(g, "id")?;
    Ok(Comando::Editar {
        ler: ("empresa_ver".into(), json!({ "id": id })),
        campos: CAMPOS_EDITAR_EMPRESA
            .iter()
            .map(|c| c.nome)
            .filter(|n| *n != "id")
            .collect(),
        gravar: "empresa_editar".into(),
        id,
    })
}

/// Edição parcial do setor.
fn cmd_editar_setor(g: &Map<String, Value>) -> Resultado<Comando> {
    let id = exigir_id(g, "id")?;
    Ok(Comando::Editar {
        ler: ("setor_ver".into(), json!({ "id": id })),
        campos: vec!["nome", "palavras", "cnaes", "observacao"],
        gravar: "setor_salvar".into(),
        id,
    })
}

/// Nova oportunidade.
fn cmd_criar_oportunidade(g: &Map<String, Value>) -> Resultado<Comando> {
    chamar(
        "oportunidade_criar",
        json!({ "dados": {
        "empresa_id": exigir_id(g, "empresa_id")?,
        "titulo": texto(g, "titulo"),
        "origem_comercial": texto(g, "origem"),
        "servico_id": id(g, "servico_id"),
        "valor_estimado": g.get("valor_estimado").filter(|v| !v.is_null()).map(|v| v.to_string().trim_matches('"').to_string()),
    } }),
    )
}

/// Os campos obrigatórios da ferramenta precisam ter valor (texto vazio não conta).
/// Os campos obrigatórios da ferramenta vieram preenchidos? (senão, o erro diz qual falta)
pub fn conferir_obrigatorios(f: &Ferramenta, g: &Map<String, Value>) -> Resultado<()> {
    for campo in f.campos.iter().filter(|c| c.obrigatorio) {
        let falta = match g.get(campo.nome) {
            None | Some(Value::Null) => true,
            Some(Value::String(s)) => s.trim().is_empty(),
            _ => false,
        };
        if falta {
            return Err(Erro::validacao(
                campo.nome,
                format!("Falta: {}", campo.rotulo),
            ));
        }
    }
    Ok(())
}
