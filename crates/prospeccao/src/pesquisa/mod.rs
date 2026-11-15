//! Pesquisa de um lead na internet: acha o site da empresa (domínio do e-mail ou
//! busca na web), lê algumas páginas e extrai contatos.
//!
//! Boas práticas: respeita o robots.txt, espera entre acessos ao mesmo site,
//! guarda o que leu (não relê a mesma página por 30 dias) e, se o buscador pedir
//! verificação (captcha), para de buscar por um tempo em vez de insistir.

mod google;
mod pesquisador;
pub mod repositorio;
mod robots;

use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::texto::normalizar;
use eng_sistema::config::ConfigCampanhas;
use eng_sistema::db::Db;
use eng_sistema::navegador::{self, Navegador, Pagina};
pub use google::{menciona_cnpj, trecho_da_empresa};
pub use pesquisador::*;
use regex::Regex;
pub use robots::Robots;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use ts_rs::TS;

/// Uma fonte lida na pesquisa do lead.
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct Fonte {
    /// "site", "busca", "rede_social"
    pub tipo: String,
    /// Endereço.
    pub url: String,
    /// Título da página.
    pub titulo: String,
    /// Texto lido.
    pub texto: String,
}

/// Contatos achados na pesquisa.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
pub struct Contatos {
    /// Telefones.
    pub telefones: Vec<String>,
    /// E-mails.
    pub emails: Vec<String>,
    /// WhatsApp.
    pub whatsapp: Vec<String>,
    /// Perfis em redes sociais.
    pub redes: Vec<String>,
}

/// O que a pesquisa de um lead achou.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Coleta {
    /// Site.
    pub site: Option<String>,
    /// Fontes lidas.
    pub fontes: Vec<Fonte>,
    /// Contatos achados.
    pub contatos: Contatos,
    /// O buscador pediu verificação: a pesquisa ficou só com o que deu.
    pub busca_bloqueada: bool,
    /// O lugar lido da página do Google Maps (formato do Places API; vazio = não achou).
    pub maps: Vec<Value>,
    /// Avisos (site fora do ar, busca bloqueada…)
    pub avisos: Vec<String>,
}

/// O mínimo do lead que a pesquisa precisa.
#[derive(Debug, Clone, Default)]
pub struct Alvo {
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// CNPJ.
    pub cnpj: String,
}

/// Um resultado de busca.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ResultadoBusca {
    /// Título.
    pub titulo: String,
    /// Endereço.
    pub url: String,
    /// Trecho.
    pub trecho: String,
}

/// Provedores de e-mail gratuitos: o domínio não é o site da empresa.
const EMAIL_GENERICO: [&str; 24] = [
    "gmail.com",
    "hotmail.com",
    "outlook.com",
    "yahoo.com",
    "yahoo.com.br",
    "bol.com.br",
    "uol.com.br",
    "terra.com.br",
    "ig.com.br",
    "live.com",
    "icloud.com",
    "msn.com",
    "hotmail.com.br",
    "outlook.com.br",
    "globo.com",
    "globomail.com",
    "r7.com",
    "oi.com.br",
    "zipmail.com.br",
    "aol.com",
    "protonmail.com",
    "gmx.com",
    "me.com",
    "yandex.com",
];

/// Sites de cadastro/listas de CNPJ: não são o site da empresa.
const DIRETORIOS: [&str; 34] = [
    "cnpj.biz",
    "cnpja.com",
    "casadosdados.com.br",
    "econodata.com.br",
    "empresascnpj.com",
    "cnpj.services",
    "solutudo.com.br",
    "consultasocio.com",
    "informecadastral.com.br",
    "receitaws.com.br",
    "brasilapi.com.br",
    "guiamais.com.br",
    "telelistas.net",
    "apontador.com.br",
    "jusbrasil.com.br",
    "escavador.com",
    "cnpj.info",
    "cnpjs.rocks",
    "empresaqui.com.br",
    "speedio.com.br",
    "serasaexperian.com.br",
    "transparencia.cc",
    "consultacnpj.com",
    "listamais.com.br",
    "encontrabh.com.br",
    "guiafacil.com",
    "google.com",
    "bing.com",
    "duckduckgo.com",
    "wikipedia.org",
    "youtube.com",
    "reclameaqui.com.br",
    "glassdoor.com.br",
    "indeed.com",
];

const REDES: [&str; 6] = [
    "instagram.com",
    "facebook.com",
    "linkedin.com",
    "twitter.com",
    "x.com",
    "tiktok.com",
];

const PALAVRAS_INTERNAS: [&str; 12] = [
    "sobre",
    "quem-somos",
    "quem somos",
    "empresa",
    "institucional",
    "servico",
    "serviço",
    "servicos",
    "serviços",
    "contato",
    "fale",
    "solucoes",
];

fn re(p: &'static str, cel: &'static OnceLock<Regex>) -> &'static Regex {
    cel.get_or_init(|| Regex::new(p).expect("regex"))
}

static RE_EMAIL: OnceLock<Regex> = OnceLock::new();
static RE_FONE: OnceLock<Regex> = OnceLock::new();
static RE_WA: OnceLock<Regex> = OnceLock::new();

/// Extrai telefones, e-mails, WhatsApp e redes sociais de textos e links.
pub fn extrair_contatos(textos: &[&str], links: &[&str]) -> Contatos {
    let mut c = Contatos::default();
    let email = re(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}", &RE_EMAIL);
    let fone = re(
        r"(?:\+?55[\s.-]?)?\(?\b([1-9]{2})\)?[\s.-]?(9?\s?\d{4})[\s.-]?(\d{4})\b",
        &RE_FONE,
    );
    let wa = re(
        r"(?:wa\.me/|api\.whatsapp\.com/send\?phone=|whatsapp\.com/send/?\?phone=)\+?(\d{10,13})",
        &RE_WA,
    );
    let add = |v: &mut Vec<String>, s: String| {
        if !v.contains(&s) && v.len() < 8 {
            v.push(s);
        }
    };
    for t in textos.iter().chain(links.iter()) {
        for m in email.find_iter(t) {
            let e = m.as_str().trim_end_matches('.').to_lowercase();
            if !e.ends_with(".png")
                && !e.ends_with(".jpg")
                && !e.contains("sentry")
                && !e.contains("example")
            {
                add(&mut c.emails, e);
            }
        }
        for m in wa.captures_iter(t) {
            let n = m[1].to_string();
            let n = n
                .strip_prefix("55")
                .filter(|r| r.len() >= 10)
                .unwrap_or(&n)
                .to_string();
            add(&mut c.whatsapp, n);
        }
    }
    for t in textos {
        for m in fone.captures_iter(t) {
            let n = format!("{}{}{}", &m[1], m[2].replace(' ', ""), &m[3]);
            if n.len() == 10 || n.len() == 11 {
                add(&mut c.telefones, n);
            }
        }
    }
    for l in links {
        if let Some(h) = host(l) {
            if REDES
                .iter()
                .any(|r| h == *r || h.ends_with(&format!(".{r}")))
            {
                let limpo = l
                    .split('?')
                    .next()
                    .unwrap_or(l)
                    .trim_end_matches('/')
                    .to_string();
                // só perfis (não páginas de compartilhar)
                if !limpo.contains("sharer")
                    && !limpo.contains("/share")
                    && limpo.matches('/').count() >= 3
                {
                    add(&mut c.redes, limpo);
                }
            }
        }
    }
    c
}

/// Domínio sem "www.".
pub fn host(url: &str) -> Option<String> {
    let u = reqwest::Url::parse(url).ok()?;
    Some(u.host_str()?.trim_start_matches("www.").to_lowercase())
}

const PALAVRAS_VAZIAS: [&str; 22] = [
    "ltda",
    "eireli",
    "epp",
    "me",
    "sa",
    "s/a",
    "cia",
    "comercio",
    "servicos",
    "industria",
    "de",
    "da",
    "do",
    "das",
    "dos",
    "e",
    "em",
    "brasil",
    "empresa",
    "grupo",
    "limitada",
    "mei",
];

/// Palavras do nome que identificam a empresa num domínio.
pub fn palavras_nome(nome: &str) -> Vec<String> {
    normalizar(nome)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| {
            p.len() >= 4 && !PALAVRAS_VAZIAS.contains(p) && !p.chars().all(|c| c.is_ascii_digit())
        })
        .map(String::from)
        .collect()
}

/// Rede social (Instagram, Facebook, LinkedIn…).
pub fn e_rede(h: &str) -> bool {
    REDES
        .iter()
        .any(|d| h == *d || h.ends_with(&format!(".{d}")))
}

/// Provedor de e-mail gratuito (gmail, hotmail…).
pub fn e_email_generico(dominio: &str) -> bool {
    EMAIL_GENERICO.contains(&dominio)
}

/// Site de cadastro de CNPJ, buscador ou rede social (não é o site da empresa).
pub fn e_diretorio(h: &str) -> bool {
    DIRETORIOS
        .iter()
        .chain(REDES.iter())
        .any(|d| h == *d || h.ends_with(&format!(".{d}")))
}

/// Escolhe, entre os resultados da busca, o que parece ser o site da empresa.
pub fn escolher_site(resultados: &[ResultadoBusca], alvo: &Alvo) -> Option<String> {
    let mut palavras = palavras_nome(&alvo.razao_social);
    if let Some(f) = &alvo.nome_fantasia {
        for p in palavras_nome(f) {
            if !palavras.contains(&p) {
                palavras.insert(0, p);
            }
        }
    }
    if palavras.is_empty() {
        return None;
    }
    let mut melhor: Option<(usize, String)> = None;
    for (i, r) in resultados.iter().enumerate().take(8) {
        let Some(h) = host(&r.url) else { continue };
        if e_diretorio(&h) || h.ends_with(".gov.br") {
            continue;
        }
        let dominio = h.split('.').next().unwrap_or("").replace('-', "");
        let acertos = palavras
            .iter()
            .filter(|p| dominio.contains(p.as_str()))
            .count();
        if acertos == 0 {
            continue;
        }
        let pontos = acertos * 10 + (8 - i);
        if melhor.as_ref().is_none_or(|(p, _)| pontos > *p) {
            let raiz = reqwest::Url::parse(&r.url)
                .ok()
                .map(|u| format!("{}/", u.origin().ascii_serialization()))
                .unwrap_or_else(|| r.url.clone());
            melhor = Some((pontos, raiz));
        }
    }
    melhor.map(|(_, u)| u)
}

/// Site a partir do e-mail (se não for de provedor gratuito nem de escritório de contabilidade: o
/// e-mail da Receita muitas vezes é o do contador que abriu a empresa).
pub fn site_do_email(email: Option<&str>, alvo: &Alvo) -> Option<String> {
    let dominio = email?.split('@').nth(1)?.trim().to_lowercase();
    if dominio.is_empty()
        || EMAIL_GENERICO.contains(&dominio.as_str())
        || e_diretorio(&dominio)
        || (parece_contabilidade(&dominio) && !e_contabilidade(alvo))
    {
        return None;
    }
    Some(format!("https://{dominio}/"))
}

/// Endereço (e-mail ou domínio) com cara de escritório de contabilidade.
pub fn parece_contabilidade(texto: &str) -> bool {
    let n = normalizar(texto).replace(['-', '.', '_'], "");
    ["contab", "contador", "escritoriocont", "assessoriacont"]
        .iter()
        .any(|p| n.contains(p))
}

/// A própria empresa é um escritório de contabilidade (aí o domínio contábil é dela mesma).
pub fn e_contabilidade(alvo: &Alvo) -> bool {
    parece_contabilidade(&alvo.razao_social)
        || alvo
            .nome_fantasia
            .as_deref()
            .is_some_and(parece_contabilidade)
}

/// O domínio tem a ver com o nome: uma palavra do nome ou as iniciais dele.
pub fn dominio_confere(url: &str, alvo: &Alvo) -> bool {
    let Some(h) = host(url) else { return false };
    let rotulo = h.split('.').next().unwrap_or("").replace('-', "");
    let mut palavras = palavras_nome(&alvo.razao_social);
    palavras.extend(
        alvo.nome_fantasia
            .as_deref()
            .map(palavras_nome)
            .unwrap_or_default(),
    );
    if palavras
        .iter()
        .any(|p| rotulo.contains(p.as_str()) || (rotulo.len() >= 4 && p.contains(&rotulo)))
    {
        return true;
    }
    let iniciais: String = normalizar(&alvo.razao_social)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty() && !PALAVRAS_VAZIAS.contains(p))
        .filter_map(|p| p.chars().next())
        .collect();
    iniciais.len() >= 2 && rotulo.starts_with(&iniciais)
}

/// O texto do site fala da empresa: tem o CNPJ ou (com nome de mais de uma palavra) ao menos duas
/// palavras do nome. Página de escritório de contabilidade nunca confere (salvo se a empresa for um).
pub fn texto_confere(textos: &[String], alvo: &Alvo) -> bool {
    let tudo = normalizar(&textos.join(" "));
    if texto_de_contabilidade(&tudo) && !e_contabilidade(alvo) {
        return false;
    }
    if alvo.cnpj.len() == 14 && alvo.cnpj.is_ascii() {
        let c = &alvo.cnpj;
        let formatado = format!(
            "{}.{}.{}/{}-{}",
            &c[..2],
            &c[2..5],
            &c[5..8],
            &c[8..12],
            &c[12..]
        );
        if tudo.contains(c.as_str()) || tudo.contains(&formatado) {
            return true;
        }
    }
    let mut palavras = palavras_nome(&alvo.razao_social);
    for p in alvo
        .nome_fantasia
        .as_deref()
        .map(palavras_nome)
        .unwrap_or_default()
    {
        if !palavras.contains(&p) {
            palavras.push(p);
        }
    }
    let achadas: Vec<&String> = palavras
        .iter()
        .filter(|p| tudo.contains(p.as_str()))
        .collect();
    // ao menos uma palavra que não é de ramo (arquitetos, engenharia… aparecem em qualquer site)
    let proprias = palavras.iter().any(|p| !GENERICAS.contains(&p.as_str()));
    let propria_achada = achadas.iter().any(|p| !GENERICAS.contains(&p.as_str()));
    !achadas.is_empty() && achadas.len() >= palavras.len().min(2) && (propria_achada || !proprias)
}

/// Palavras de ramo que aparecem no nome de muitas empresas (não identificam a empresa).
const GENERICAS: &[&str] = &[
    "associados",
    "engenharia",
    "construcoes",
    "construtora",
    "construcao",
    "arquitetos",
    "arquitetura",
    "consultoria",
    "solucoes",
    "transportes",
    "empreendimentos",
    "participacoes",
    "administracao",
    "grupo",
    "brasil",
    "industrial",
    "comercial",
    "representacoes",
    "tecnologia",
    "sistemas",
    "imobiliaria",
    "incorporadora",
    "holding",
    "servico",
    "assessoria",
    "projetos",
    "montagens",
];

/// Página de escritório de contabilidade: três ou mais marcas do serviço contábil.
pub fn texto_de_contabilidade(texto: &str) -> bool {
    let n = normalizar(texto);
    [
        "contabilidade",
        "contador",
        "abrir empresa",
        "abertura de empresa",
        "trocar de contador",
        "planejamento tributario",
        "folha de pagamento",
        "escritorio contabil",
        "imposto de renda",
        "simples nacional",
    ]
    .iter()
    .filter(|p| n.contains(*p))
    .count()
        >= 3
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contatos_de_texto_e_links() {
        let c = extrair_contatos(
            &["Fale conosco: (31) 3333-4444 ou 31 98888-7777. contato@alfa.com.br"],
            &[
                "https://wa.me/5531988887777",
                "https://www.instagram.com/alfaengenharia/",
                "https://www.facebook.com/sharer/sharer.php?u=x",
            ],
        );
        assert_eq!(c.telefones, vec!["3133334444", "31988887777"]);
        assert_eq!(c.emails, vec!["contato@alfa.com.br"]);
        assert_eq!(c.whatsapp, vec!["31988887777"]);
        assert_eq!(c.redes, vec!["https://www.instagram.com/alfaengenharia"]);
    }

    #[test]
    fn email_e_site_do_contador_nao_sao_da_empresa() {
        let arq = Alvo {
            razao_social: "Aaa Arsenic Arquitetos Associados Ltda".into(),
            cnpj: "09059360000133".into(),
            ..Default::default()
        };
        assert_eq!(
            site_do_email(Some("fiscal@novuscontabilidade.com.br"), &arq),
            None
        );
        assert_eq!(site_do_email(Some("x@contadoresjf.com.br"), &arq), None);
        let contab = Alvo {
            razao_social: "Novus Contabilidade Ltda".into(),
            ..Default::default()
        };
        assert!(site_do_email(Some("x@novuscontabilidade.com.br"), &contab).is_some());
        assert!(!dominio_confere("https://novus.com.br/", &arq));
        assert!(dominio_confere("https://arsenicarquitetos.com.br/", &arq));
        assert!(dominio_confere("https://aaaa.com.br/", &arq));
        let contabil = vec![
            "Novus Contabilidade: abrir empresa, trocar de contador, planejamento tributário, folha de pagamento".to_string(),
        ];
        assert!(texto_de_contabilidade(&contabil[0]));
        assert!(!texto_confere(&contabil, &arq));
        assert!(texto_confere(
            &["Arsenic Arquitetos — projetos".to_string()],
            &arq
        ));
        assert!(texto_confere(
            &["CNPJ 09.059.360/0001-33".to_string()],
            &arq
        ));
        assert!(!texto_confere(
            &["Arquitetos associados de JF".to_string()],
            &arq
        ));
    }

    #[test]
    fn site_pelo_email_e_pela_busca() {
        let alfa = Alvo {
            razao_social: "Alfa Engenharia Ltda".into(),
            ..Default::default()
        };
        assert_eq!(
            site_do_email(Some("joao@alfaeng.com.br"), &alfa).as_deref(),
            Some("https://alfaeng.com.br/")
        );
        assert_eq!(site_do_email(Some("joao@gmail.com"), &alfa), None);
        let alvo = Alvo {
            razao_social: "CONSTRUTORA ALFA LTDA".into(),
            nome_fantasia: Some("Alfa Engenharia".into()),
            ..Default::default()
        };
        let r = |u: &str| ResultadoBusca {
            titulo: String::new(),
            url: u.into(),
            trecho: String::new(),
        };
        let res = vec![
            r("https://cnpj.biz/11222333000181"),
            r("https://www.instagram.com/alfa"),
            r("https://www.alfaengenharia.com.br/contato"),
            r("https://outra.com.br/"),
        ];
        assert_eq!(
            escolher_site(&res, &alvo).as_deref(),
            Some("https://www.alfaengenharia.com.br/")
        );
        assert_eq!(escolher_site(&res[..2], &alvo), None);
    }

    #[test]
    fn robots_respeitado() {
        let r = Robots::interpretar(
            "User-agent: Googlebot\nDisallow: /\n\nUser-agent: *\nDisallow: /admin\nDisallow: /privado/\nAllow: /privado/publico\n",
        );
        assert!(r.permite("/"));
        assert!(r.permite("/sobre"));
        assert!(!r.permite("/admin/x"));
        assert!(!r.permite("/privado/a"));
        assert!(r.permite("/privado/publico/a"));
        assert!(!Robots::interpretar("User-agent: *\nDisallow: /").permite("/qualquer"));
    }

    #[test]
    fn busca_duckduckgo_sem_navegador() {
        let html = r#"<div class="result"><h2><a rel="nofollow" class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Falfa.com.br%2F&amp;rut=x">Alfa <b>Engenharia</b></a></h2>
<a class="result__snippet" href="x">Obras em <b>BH</b></a></div>"#;
        let r = resultados_do_html(html, &Pagina::default());
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].url, "https://alfa.com.br/");
        assert_eq!(r[0].titulo, "Alfa Engenharia");
        assert_eq!(r[0].trecho, "Obras em BH");
    }

    #[test]
    fn palavras_do_nome() {
        assert_eq!(
            palavras_nome("CONSTRUTORA SÃO JOSÉ LTDA - ME"),
            vec!["construtora", "jose"]
        );
    }
}
