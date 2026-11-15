//! Análise das notícias por regras: temas pelas palavras, empresas e leads citados pelo nome, região.

use super::*;

/// Palavras comuns em nome de empresa: não identificam ninguém sozinhas.
const GENERICAS: &[&str] = &[
    "construtora",
    "engenharia",
    "industria",
    "industrial",
    "comercial",
    "transportes",
    "servicos",
    "solucoes",
    "metalurgica",
    "construcoes",
    "empreendimentos",
    "participacoes",
    "hospital",
    "escola",
    "associacao",
    "laticinio",
    "laticinios",
    "frigorifico",
    "supermercado",
    "supermercados",
    "mineracao",
    "transportadora",
    "locadora",
    "distribuidora",
    "farmacia",
    "clinica",
    "condominio",
    "cooperativa",
    "fabrica",
    "comercio",
    "siderurgica",
    "siderurgicas",
    "usina",
    "usinas",
    "agropecuaria",
    "logistica",
    "equipamentos",
    "maquinas",
    "alimentos",
    "prefeitura",
    "municipal",
    "instituto",
    "fundacao",
    "grupo",
    "brasil",
];

/// Todas as palavras do nome normalizadas, na ordem, sem "Ltda", "S/A", "ME"…
fn palavras_em_ordem(nome: &str) -> Vec<String> {
    eng_plataforma::texto::normalizar(nome)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty() && !["ltda", "sa", "s", "a", "me", "epp", "eireli"].contains(w))
        .map(String::from)
        .collect()
}

/// Parte distintiva do nome de uma empresa para achar na notícia ("Usiminas", "Construtora Horizonte").
pub fn chave_nome(nome: &str) -> String {
    // "USINAS SIDERURGICAS DE MINAS GERAIS S/A - USIMINAS": o que vem depois do traço costuma ser o nome conhecido
    if let Some((_, depois)) = nome.rsplit_once(" - ") {
        let k = chave_nome(depois);
        if k.len() >= 5 {
            return k;
        }
    }
    let p = crate::pesquisa::palavras_nome(nome);
    // todas as palavras, na ordem, para a chave de duas palavras sair como aparece no texto da notícia
    let todas = palavras_em_ordem(nome);
    let par = |i: usize| -> String {
        let propria = |w: &String| w.len() >= 4 && !GENERICAS.contains(&w.as_str());
        if todas.get(i + 1).is_some_and(propria) {
            todas[i..=i + 1].join(" ")
        } else if i > 0 {
            todas[i - 1..=i].join(" ")
        } else if todas.len() >= 2 {
            todas[..2].join(" ")
        } else {
            todas.first().cloned().unwrap_or_default()
        }
    };
    match p.iter().find(|w| !GENERICAS.contains(&w.as_str())) {
        // palavra própria longa basta; curta vai com a vizinha ("São Lucas", "Usinas Siderúrgicas")
        Some(e) if e.len() >= 7 => e.clone(),
        Some(e) => par(todas.iter().position(|w| w == e).unwrap_or(0)),
        None if p.len() >= 2 => par(0),
        None => String::new(),
    }
}

pub(super) fn contem_palavra(texto: &str, palavra: &str) -> bool {
    if palavra.is_empty() {
        return false;
    }
    let mut ini = 0;
    while let Some(i) = texto[ini..].find(palavra) {
        let a = ini + i;
        let b = a + palavra.len();
        let antes = texto[..a]
            .chars()
            .last()
            .is_none_or(|c| !c.is_alphanumeric());
        let depois = texto[b..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if antes && depois {
            return true;
        }
        ini = b;
    }
    false
}

/// Um cliente ou lead que pode estar na notícia.
#[derive(Debug, Clone)]
pub struct Alvo {
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Nome para mostrar.
    pub nome: String,
    /// partes distintivas do nome (razão social e nome fantasia), normalizadas
    pub chaves: Vec<String>,
    /// nome sem "Ltda", normalizado: citado por inteiro, vale mesmo sem a cidade
    pub nome_completo: String,
    /// Cidade.
    pub cidade: String,
    /// temas e serviços que o Raio-X dele achou, e o resumo
    pub temas: Vec<String>,
    /// Serviços que o Raio-X dele indicou.
    pub servicos: Vec<String>,
    /// Resumo do Raio-X dele.
    pub resumo: String,
}

/// Tudo o que a análise precisa, lido uma vez por rodada.
#[derive(Debug, Clone, Default)]
pub struct Contexto {
    /// Nome do escritório.
    pub escritorio: String,
    /// Cidade.
    pub cidade: String,
    /// UF (sigla do estado).
    pub uf: String,
    /// Catálogo de serviços (id, nome)
    pub catalogo: Vec<ServicoCatalogo>,
    /// Clientes e leads.
    pub alvos: Vec<Alvo>,
    /// Cidades da região (do escritório e dos clientes)
    pub cidades: Vec<String>,
    /// municípios do Brasil fora da região, como escritos (com maiúscula: "central de esterilização" não é
    /// Central/BA): cliente citado só pelo nome numa notícia que fala de outra cidade é homônimo
    /// ("Hospital São Lucas … em Aracaju")
    pub outras_cidades: Vec<String>,
    /// descartes por tema (o que o engenheiro não quer)
    pub descartes: HashMap<String, i64>,
    /// Sugestões aceitas por tema (pesam a favor)
    pub aceitas: HashMap<String, i64>,
}

/// O contexto da análise, lido do banco.
pub async fn contexto(db: &Db) -> Resultado<Contexto> {
    let esc = eng_base::escritorio::ver(db).await?;
    let catalogo = crate::raio_x::catalogo(db).await?;
    let linhas = ApoioRadar::alvos(db).await?;
    let alvos: Vec<Alvo> = linhas
        .into_iter()
        .map(|(e, l, razao, fantasia, cidade, rx)| {
            let rx = rx.map(|j| j.0);
            let mut chaves: Vec<String> = [Some(&razao), fantasia.as_ref()]
                .into_iter()
                .flatten()
                .map(|n| normalizar(&chave_nome(n)))
                .filter(|k| k.len() >= 5)
                .collect();
            chaves.dedup();
            let nome = fantasia.clone().unwrap_or_else(|| razao.clone());
            Alvo {
                empresa_id: e,
                lead_id: l,
                chaves,
                nome_completo: normalizar(&nome_sem_sufixo(&nome)),
                nome,
                cidade: normalizar(cidade.as_deref().unwrap_or("")),
                temas: rx
                    .as_ref()
                    .map(|r| r.temas.iter().map(|t| t.0.clone()).collect())
                    .unwrap_or_default(),
                servicos: rx
                    .as_ref()
                    .map(|r| r.servicos.iter().map(|s| s.nome.clone()).collect())
                    .unwrap_or_default(),
                resumo: rx
                    .map(|r| r.resumo.chars().take(240).collect())
                    .unwrap_or_default(),
            }
        })
        .collect();
    let mut cidades: Vec<String> = alvos
        .iter()
        .filter(|a| a.empresa_id.is_some())
        .map(|a| a.cidade.clone())
        .filter(|c| c.len() >= 4)
        .collect();
    if let Some(c) = esc.cidade.as_deref() {
        cidades.push(normalizar(c));
    }
    cidades.sort();
    cidades.dedup();
    let por_tema = Sugestoes::decididas_por_tema(db).await?;
    let mut descartes = HashMap::new();
    let mut aceitas = HashMap::new();
    for (t, s, n) in por_tema {
        if s == "descartada" {
            descartes.insert(t, n);
        } else {
            aceitas.insert(t, n);
        }
    }
    let municipios = ApoioRadar::municipios(db).await?;
    let outras_cidades: Vec<String> = municipios
        .into_iter()
        .filter(|n| n.chars().count() >= 4 && !cidades.contains(&normalizar(n)))
        .collect();
    Ok(Contexto {
        escritorio: esc
            .nome_fantasia
            .clone()
            .filter(|n| !n.is_empty())
            .unwrap_or(esc.razao_social.clone()),
        cidade: esc.cidade.clone().unwrap_or_default(),
        uf: esc.uf.clone().unwrap_or_default(),
        catalogo,
        alvos,
        cidades,
        outras_cidades,
        descartes,
        aceitas,
    })
}

/// O que as regras acharam numa notícia.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct Analise {
    /// temas com evidência forte (palavra específica ou duas palavras do tema)
    pub temas: Vec<String>,
    /// temas só com palavra comum ("obra", "frota", "telhado"): valem quando a notícia cita um cliente ou lead
    pub temas_fracos: Vec<String>,
    /// sinais de negócio: "investimento" (nova fábrica, ampliação, edital) e "risco" (incêndio, interdição…)
    pub sinais: Vec<String>,
    /// índices em `Contexto::alvos` citados com certeza (nome + cidade dele, ou o nome inteiro)
    pub citados: Vec<usize>,
    /// índices de alvos com os mesmos temas (o Raio-X deles achou o tema)
    pub afins: Vec<usize>,
    /// Serviços do catálogo ligados aos temas (ids)
    pub servicos: Vec<i64>,
    /// Cidade.
    pub cidade: Option<String>,
    /// Pontuação da notícia (0–100)
    pub pontos: i32,
}

impl Analise {
    /// Tem assunto (serviço de engenharia ou sinal de negócio) e é perto (cliente, lead ou cidade da região)?
    pub fn relevante(&self) -> bool {
        let assunto = !self.temas.is_empty()
            || (!self.citados.is_empty()
                && (!self.temas_fracos.is_empty() || !self.sinais.is_empty()));
        let perto = !self.citados.is_empty() || self.cidade.is_some();
        assunto && perto
    }
}

/// Palavras dos temas comuns demais para valer sozinhas numa notícia ("frota de ônibus", "fugiu pelo telhado").
pub(super) const PALAVRAS_FRACAS: &[&str] = &[
    "obra",
    "construcao",
    "edificacao",
    "empreendimento",
    "incorporacao",
    "reforma",
    "canteiro",
    "construtora",
    "frota",
    "caminhoes",
    "locadora",
    "telhado",
    "fachada",
    "andaime",
    "vapor",
    "split",
    "torno",
    "prensa",
    "talha",
    "portico",
    "refrigeracao",
    "epi",
    "cipa",
    "auditoria",
    "certificacao",
    "certificada",
];

/// Sinais de negócio que o Raio-X de cliente não tem (lá "crescimento" é vaga de emprego; aqui é investimento).
pub(super) const SINAIS: &[(&str, &str, &[&str])] = &[
    (
        "investimento",
        "Investimento",
        &[
            "investimento",
            "investimentos",
            "investe",
            "investira",
            "aporte",
            "nova fabrica",
            "nova planta",
            "nova unidade",
            "nova sede",
            "ampliacao",
            "amplia",
            "ampliar",
            "expansao",
            "inaugura",
            "inauguracao",
            "galpao",
            "centro logistico",
            "centro de distribuicao",
            "licitacao",
            "edital",
        ],
    ),
    (
        "risco",
        "Acidente, incêndio ou fiscalização",
        &[
            "incendio",
            "explosao",
            "acidente de trabalho",
            "acidente",
            "interditada",
            "interditado",
            "interdicao",
            "fiscalizacao",
            "autuada",
            "autuacao",
            "embargada",
            "embargo",
            "vazamento",
            "desabamento",
        ],
    ),
];

/// Regras: temas pelas palavras, sinais de negócio, clientes e leads citados pelo nome, cidade da região e serviços
/// do catálogo. Os descartes do tema tiram pontos; os aceites dão.
pub fn analisar_texto(texto: &str, c: &Contexto) -> Analise {
    let t = normalizar(texto);
    let mut a = Analise::default();
    let temas = temas_do_catalogo(&c.catalogo);
    achar_temas(&t, &temas, &mut a);
    for (codigo, _, palavras) in SINAIS {
        if palavras.iter().any(|p| contem_palavra(&t, p)) {
            a.sinais.push(codigo.to_string());
        }
    }
    a.citados = citados(texto, &t, c, &a);
    a.citados.truncate(5);
    a.cidade = c.cidades.iter().find(|ci| contem_palavra(&t, ci)).cloned();
    a.servicos = servicos_achados(&t, &temas, c, &a);
    if !a.temas.is_empty() {
        a.afins = c
            .alvos
            .iter()
            .enumerate()
            .filter(|(i, al)| {
                !a.citados.contains(i) && al.temas.iter().any(|x| a.temas.contains(x))
            })
            .filter(|(_, al)| a.cidade.as_ref().is_none_or(|ci| &al.cidade == ci))
            .map(|(i, _)| i)
            .take(5)
            .collect();
    }
    let p = pontos(&a, c);
    a.pontos = p.clamp(0, 100);
    a
}

/// Temas pelas palavras: forte com palavra específica ou duas do tema; fraco só com palavra comum.
fn achar_temas(t: &str, temas: &[&crate::raio_x::Tema], a: &mut Analise) {
    for tema in temas {
        let achadas: Vec<String> = tema
            .palavras
            .iter()
            .map(|p| normalizar(p))
            .filter(|p| contem_palavra(t, p))
            .collect();
        if achadas.is_empty() {
            continue;
        }
        let forte = achadas.len() >= 2
            || achadas
                .iter()
                .any(|p| !PALAVRAS_FRACAS.contains(&p.as_str()));
        if forte {
            a.temas.push(tema.codigo.to_string());
        } else {
            a.temas_fracos.push(tema.codigo.to_string());
        }
    }
}

/// Clientes e leads citados com certeza: nome + cidade dele, ou o nome inteiro numa notícia de engenharia.
fn citados(texto: &str, t: &str, c: &Contexto, a: &Analise) -> Vec<usize> {
    let mut citados = Vec::new();
    for (i, alvo) in c.alvos.iter().enumerate() {
        let pelo_nome = alvo.chaves.iter().any(|k| contem_palavra(t, k));
        // "Horizonte" de Belo Horizonte, "São Lucas" de outro estado: o nome vale com a cidade dele na notícia
        if !pelo_nome {
            continue;
        }
        let certo = alvo.cidade.is_empty() || contem_palavra(t, &alvo.cidade);
        // só o nome inteiro, sem cidade: vale se a notícia é de engenharia (tema forte) e não fala de outra cidade
        let provavel = alvo.nome_completo.len() >= 8
            && contem_palavra(t, &alvo.nome_completo)
            && !a.temas.is_empty()
            // a própria empresa pode ter nome de cidade (Horizonte/CE)
            && !c
                .outras_cidades
                .iter()
                .any(|o| !contem_palavra(&alvo.nome_completo, &normalizar(o)) && contem_palavra(texto, o));
        if certo || provavel {
            citados.push(i);
        }
    }
    citados
}

/// Serviços do catálogo: citados no texto ou ligados aos temas achados.
fn servicos_achados(
    t: &str,
    temas: &[&crate::raio_x::Tema],
    c: &Contexto,
    a: &Analise,
) -> Vec<i64> {
    let mut servicos = Vec::new();
    for sc in &c.catalogo {
        let (id, n) = (&sc.id, normalizar(&sc.nome));
        let no_texto = contem_palavra(t, &n);
        let do_tema = temas
            .iter()
            .filter(|tm| {
                a.temas
                    .iter()
                    .chain(&a.temas_fracos)
                    .any(|x| x == tm.codigo)
            })
            .filter(|tm| a.temas.iter().any(|x| x == tm.codigo) || !a.citados.is_empty())
            .any(|tm| super::atende(sc, tm));
        if no_texto || do_tema {
            servicos.push(*id);
        }
    }
    servicos
}

/// A pontuação (antes do limite 0–100): temas, citados, sinais, cidade, serviços e o histórico do engenheiro.
fn pontos(a: &Analise, c: &Contexto) -> i32 {
    let mut p = 25 * (a.temas.len().min(2) as i32);
    if !a.citados.is_empty() {
        p += 40;
        if a.temas.is_empty() && !a.temas_fracos.is_empty() {
            p += 15;
        }
    }
    p += 15 * (a.sinais.len() as i32);
    if a.cidade.is_some() {
        p += 20;
    }
    if !a.servicos.is_empty() {
        p += 10;
    }
    for tm in a.temas.iter().chain(&a.sinais) {
        let d = *c.descartes.get(tm).unwrap_or(&0);
        let ac = *c.aceitas.get(tm).unwrap_or(&0);
        p += (ac.min(3) * 5 - d.min(6) * 5) as i32;
    }
    p
}
