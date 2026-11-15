//! Redes sociais com a conta do escritório (Instagram e Facebook), lidas no ritmo de uma pessoa.
//!
//! Quase tudo que interessa nas redes fica atrás de login. O Eng usa um perfil de navegador só
//! para isso (`navegador_redes`, separado do da pesquisa): você entra uma vez com a conta do
//! escritório (Configurações → Campanhas → "Entrar nas redes"), e o Raio-X lê o perfil da empresa
//! com esse login. Regras para não perder a conta (ADR 0027): só leitura (nada de seguir, curtir
//! ou mandar mensagem), uma empresa por vez, um minuto entre perfis, só quando você pede o
//! Raio-X e só com a opção ligada; na primeira verificação ou bloqueio, para e avisa.
//!
//! O que vira evidência: seguidores e número de posts, a data do último post (empresa ativa?),
//! a categoria e a bio, e as legendas dos últimos posts que falam de um tema (obra, caldeira,
//! munck, inauguração, vaga…). Fotos ficam só no link.

use super::{curto, evidencia, Alvo, Extras};
use chrono::{DateTime, NaiveDate};
use eng_plataforma::texto::normalizar;
use eng_sistema::config::ConfigCampanhas;
use eng_sistema::navegador::{self, Navegador};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Identificador público do aplicativo web do Instagram (o mesmo que o site manda).
const IG_APP_ID: &str = "936619743392459";
/// Intervalo mínimo entre dois perfis lidos.
const INTERVALO: Duration = Duration::from_secs(60);
/// Legendas que viram evidência, no máximo.
const MAX_POSTS: usize = 4;

static ULTIMA_LEITURA: Mutex<Option<Instant>> = Mutex::new(None);

/// Pasta do perfil de navegador das redes (separado do da pesquisa).
pub fn pasta_perfil() -> PathBuf {
    eng_sistema::servidor_postgres::pasta_base().join("navegador_redes")
}

/// Abre o Edge/Chrome com janela no perfil das redes, nas páginas de login do Instagram e do
/// Facebook. Você entra com a conta do escritório e fecha a janela.
pub fn abrir_para_login(cfg: &ConfigCampanhas) -> eng_plataforma::erro::Resultado<()> {
    let exe = navegador::localizar(cfg.navegador.as_deref()).ok_or_else(|| {
        eng_plataforma::erro::Erro::Regra("Não achei o Edge nem o Chrome neste computador".into())
    })?;
    navegador::abrir_janela(
        &exe,
        &pasta_perfil(),
        &[
            "https://www.instagram.com/accounts/login/",
            "https://www.facebook.com/login/",
        ],
    )
}

/// O usuário do Instagram num endereço (`instagram.com/usuario`), sem as páginas do próprio site.
pub fn usuario_instagram(url: &str) -> Option<String> {
    let resto = url.split("instagram.com/").nth(1)?;
    let u = resto.split(['/', '?', '#']).next()?.trim_start_matches('@');
    let valido = !u.is_empty()
        && u.len() <= 30
        && u.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
        && ![
            "p",
            "reel",
            "reels",
            "explore",
            "accounts",
            "stories",
            "tv",
            "direct",
            "about",
            "legal",
            "developer",
        ]
        .contains(&u);
    valido.then(|| u.to_lowercase())
}

/// A página do Facebook num endereço (`facebook.com/pagina`), sem as páginas do próprio site.
pub fn pagina_facebook(url: &str) -> Option<String> {
    let resto = url.split("facebook.com/").nth(1)?;
    let p = resto.split(['?', '#']).next()?.trim_end_matches('/');
    let primeiro = p.split('/').next()?;
    let proibido = [
        "sharer",
        "sharer.php",
        "share",
        "login",
        "dialog",
        "plugins",
        "tr",
        "events",
        "groups",
        "watch",
        "help",
        "policies",
        "privacy",
    ];
    (!primeiro.is_empty() && !proibido.contains(&primeiro))
        .then(|| format!("https://www.facebook.com/{p}"))
}

/// Um post: (data, legenda, local marcado, código do post).
pub type Post = (Option<NaiveDate>, String, Option<String>, Option<String>);

/// Um perfil do Instagram (o que o Eng usa).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PerfilInstagram {
    /// Usuário.
    pub usuario: String,
    /// Bio.
    pub bio: String,
    /// Categoria do perfil comercial.
    pub categoria: Option<String>,
    /// Seguidores.
    pub seguidores: u64,
    /// Posts publicados.
    pub posts: u64,
    /// Últimos posts: (data, legenda, local marcado, código do post).
    pub recentes: Vec<Post>,
}

/// O perfil da resposta de `web_profile_info` (`{"data":{"user":{…}}}`).
pub fn ler_instagram(v: &Value) -> Option<PerfilInstagram> {
    let u = &v["data"]["user"];
    let usuario = u["username"].as_str()?.to_string();
    let recentes = u["edge_owner_to_timeline_media"]["edges"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|e| {
                    let n = &e["node"];
                    let data = n["taken_at_timestamp"]
                        .as_i64()
                        .and_then(|t| DateTime::from_timestamp(t, 0))
                        .map(|d| d.date_naive());
                    let legenda = n["edge_media_to_caption"]["edges"][0]["node"]["text"]
                        .as_str()
                        .unwrap_or("")
                        .to_string();
                    let local = n["location"]["name"].as_str().map(String::from);
                    let codigo = n["shortcode"].as_str().map(String::from);
                    (data, legenda, local, codigo)
                })
                .collect()
        })
        .unwrap_or_default();
    Some(PerfilInstagram {
        usuario,
        bio: u["biography"].as_str().unwrap_or("").trim().to_string(),
        categoria: u["category_name"].as_str().map(String::from),
        seguidores: u["edge_followed_by"]["count"].as_u64().unwrap_or(0),
        posts: u["edge_owner_to_timeline_media"]["count"]
            .as_u64()
            .unwrap_or(0),
        recentes,
    })
}

/// As evidências do perfil: o resumo (com a data do último post) e as legendas que falam de um
/// tema do vocabulário.
pub fn evidencias_instagram(p: &PerfilInstagram, hoje: NaiveDate) -> Vec<super::Evidencia> {
    let url = format!("https://www.instagram.com/{}/", p.usuario);
    let ultimo = p.recentes.iter().filter_map(|r| r.0).max();
    let atividade = match ultimo {
        Some(d) if (hoje - d).num_days() > 180 => {
            format!("; último post em {} (parado)", d.format("%d/%m/%Y"))
        }
        Some(d) => format!("; último post em {}", d.format("%d/%m/%Y")),
        None => String::new(),
    };
    let mut resumo = evidencia(
        "instagram",
        format!(
            "Instagram @{}: {} seguidores, {} posts{}{}",
            p.usuario,
            eng_plataforma::dinheiro::milhar(p.seguidores),
            p.posts,
            p.categoria
                .as_ref()
                .map(|c| format!(", categoria “{c}”"))
                .unwrap_or_default(),
            atividade
        ),
        "media",
        Some(url.clone()),
    );
    resumo.data = ultimo;
    let mut v = vec![resumo];
    if !p.bio.is_empty() {
        v.push(evidencia(
            "instagram",
            format!("Bio do Instagram: “{}”", curto(&p.bio, 160)),
            "media",
            Some(url.clone()),
        ));
    }
    let mut n = 0;
    for (data, legenda, local, codigo) in &p.recentes {
        if n >= MAX_POSTS {
            break;
        }
        if eng_crm::catalogo::temas::tema_do_texto(legenda).is_none() {
            continue;
        }
        let mut e = evidencia(
            "instagram",
            format!(
                "Post no Instagram{}: “{}”",
                local
                    .as_ref()
                    .map(|l| format!(" (em {l})"))
                    .unwrap_or_default(),
                curto(legenda, 160)
            ),
            "media",
            codigo
                .as_ref()
                .map(|c| format!("https://www.instagram.com/p/{c}/"))
                .or(Some(url.clone())),
        );
        e.data = *data;
        v.push(e);
        n += 1;
    }
    v
}

/// As frases do texto da página do Facebook que falam de um tema (no máximo 3).
pub fn evidencias_facebook(texto: &str, url: &str) -> Vec<super::Evidencia> {
    let mut v = Vec::new();
    let mut vistos = std::collections::HashSet::new();
    for frase in texto
        .split(['\n', '.', '!', '?'])
        .map(str::trim)
        .filter(|f| (25..=300).contains(&f.chars().count()))
    {
        if v.len() >= 3 {
            break;
        }
        if eng_crm::catalogo::temas::tema_do_texto(frase).is_some()
            && vistos.insert(normalizar(frase))
        {
            v.push(evidencia(
                "facebook",
                format!("Na página do Facebook: “{}”", curto(frase, 160)),
                "media",
                Some(url.into()),
            ));
        }
    }
    v
}

/// O texto da página pede login ou verificação.
pub fn pede_login(texto: &str) -> bool {
    let n = normalizar(texto);
    [
        "entrar no facebook",
        "log in to facebook",
        "esqueceu a senha",
        "forgot password",
        "confirme que voce e humano",
        "checkpoint",
    ]
    .iter()
    .any(|p| n.contains(p))
}

/// Espera o intervalo entre perfis (uma empresa por vez, no ritmo de uma pessoa).
async fn esperar_vez() {
    let falta = ULTIMA_LEITURA
        .lock()
        .ok()
        .and_then(|g| *g)
        .map(|t| INTERVALO.saturating_sub(t.elapsed()))
        .unwrap_or_default();
    if !falta.is_zero() {
        tokio::time::sleep(falta).await;
    }
    if let Ok(mut g) = ULTIMA_LEITURA.lock() {
        *g = Some(Instant::now());
    }
}

const SCRIPT_IG: &str = r#"fetch('/api/v1/users/web_profile_info/?username={U}', {credentials: 'include',
  headers: {'x-ig-app-id': '{APP}', 'x-requested-with': 'XMLHttpRequest'}})
  .then(async r => JSON.stringify({s: r.status, t: await r.text()}))"#;

async fn ler_instagram_no_navegador(
    n: &Navegador,
    usuario: &str,
) -> Result<Value, (String, String)> {
    let script = SCRIPT_IG
        .replace("{U}", usuario)
        .replace("{APP}", IG_APP_ID);
    let v = n
        .avaliar("https://www.instagram.com/robots.txt", &script)
        .await
        .map_err(|e| ("falhou".to_string(), e.to_string()))?;
    let r: Value = serde_json::from_str(v.as_str().unwrap_or("{}")).unwrap_or_default();
    let corpo = r["t"].as_str().unwrap_or("");
    match r["s"].as_u64().unwrap_or(0) {
        200 => serde_json::from_str(corpo).map_err(|_| {
            (
                "falhou".to_string(),
                "Resposta do Instagram inesperada".into(),
            )
        }),
        401 | 403 => Err((
            "bloqueado".into(),
            "O Instagram pediu login: entre com a conta do escritório (Configurações → Campanhas)"
                .into(),
        )),
        404 => Err(("nada".into(), format!("@{usuario} não existe mais"))),
        429 => Err((
            "bloqueado".into(),
            "O Instagram pediu para esperar; o Eng parou as leituras desta vez".into(),
        )),
        s => Err(("falhou".into(), format!("O Instagram respondeu {s}"))),
    }
}

/// Lê o Instagram e o Facebook da empresa (os perfis achados no site ou na busca) com o login do
/// escritório. Desligado nas configurações: só registra que pulou.
pub async fn coletar(cfg: &ConfigCampanhas, alvo: &Alvo, x: &mut Extras) {
    let ig = alvo.redes.iter().find_map(|u| usuario_instagram(u));
    let fb = alvo.redes.iter().find_map(|u| pagina_facebook(u));
    if !cfg.redes_com_login {
        if ig.is_some() || fb.is_some() {
            x.consulta(
                "redes",
                "pulado",
                "Leitura das redes com a conta do escritório desligada (Configurações → Campanhas)",
            );
        }
        return;
    }
    if ig.is_none() && fb.is_none() {
        return x.consulta(
            "redes",
            "nada",
            "Não achei Instagram nem Facebook da empresa",
        );
    }
    let Some(exe) = navegador::localizar(cfg.navegador.as_deref()) else {
        return x.consulta("redes", "pulado", "Sem Edge/Chrome neste computador");
    };
    let n = match Navegador::abrir(&exe, &pasta_perfil()).await {
        Ok(n) => n,
        Err(e) => {
            return x.consulta(
                "redes",
                "falhou",
                format!("{e} (a janela de login das redes está aberta? feche-a)"),
            )
        }
    };
    let hoje = eng_sistema::db::agora().date();
    if let Some(u) = &ig {
        esperar_vez().await;
        match ler_instagram_no_navegador(&n, u).await {
            Ok(v) => match ler_instagram(&v) {
                Some(p) => {
                    let ev = evidencias_instagram(&p, hoje);
                    x.consulta(
                        "instagram",
                        "ok",
                        format!("@{}: {} posts lidos", p.usuario, p.recentes.len()),
                    );
                    x.evidencias.extend(ev);
                }
                None => x.consulta("instagram", "nada", format!("@{u} sem dados")),
            },
            Err((situacao, detalhe)) => x.consulta("instagram", &situacao, detalhe),
        }
    }
    if let Some(url) = &fb {
        esperar_vez().await;
        match tokio::time::timeout(Duration::from_secs(45), n.pagina(url)).await {
            Ok(Ok(p)) if pede_login(&p.texto) => x.consulta(
                "facebook",
                "bloqueado",
                "O Facebook pediu login: entre com a conta do escritório (Configurações → Campanhas)",
            ),
            Ok(Ok(p)) => {
                let ev = evidencias_facebook(&p.texto, url);
                x.consulta(
                    "facebook",
                    if ev.is_empty() { "nada" } else { "ok" },
                    format!("{} trecho(s) com tema", ev.len()),
                );
                x.evidencias.extend(ev);
            }
            Ok(Err(e)) => x.consulta("facebook", "falhou", e.to_string()),
            Err(_) => x.consulta("facebook", "falhou", "A página demorou demais"),
        }
    }
    n.fechar().await;
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_os_perfis_nos_links() {
        assert_eq!(
            usuario_instagram("https://www.instagram.com/Transmovimento.JF/?hl=pt").as_deref(),
            Some("transmovimento.jf")
        );
        assert_eq!(usuario_instagram("https://instagram.com/p/ABC123/"), None);
        assert_eq!(
            pagina_facebook("https://www.facebook.com/transmovimento/").as_deref(),
            Some("https://www.facebook.com/transmovimento")
        );
        assert_eq!(
            pagina_facebook("https://www.facebook.com/sharer.php?u=x"),
            None
        );
    }

    #[test]
    fn le_o_perfil_do_instagram() {
        // estrutura de `web_profile_info` (a mesma que o Instaloader e outros leitores usam)
        let v = serde_json::json!({"data": {"user": {"username": "transmovimento", "full_name": "Transmovimento",
            "biography": "Guindastes e munck em Juiz de Fora", "category_name": "Serviço de transporte",
            "edge_followed_by": {"count": 1520}, "edge_owner_to_timeline_media": {"count": 87, "edges": [
              {"node": {"shortcode": "C1", "taken_at_timestamp": 1760000000,
                "edge_media_to_caption": {"edges": [{"node": {"text": "Içamento de estrutura metálica com nosso guindaste 50t"}}]},
                "location": {"name": "Juiz de Fora"}}},
              {"node": {"shortcode": "C2", "taken_at_timestamp": 1750000000,
                "edge_media_to_caption": {"edges": [{"node": {"text": "Bom dia!"}}]}, "location": null}}
            ]}}}, "status": "ok"});
        let p = ler_instagram(&v).unwrap();
        assert_eq!((p.seguidores, p.posts, p.recentes.len()), (1520, 87, 2));
        let ev = evidencias_instagram(&p, NaiveDate::from_ymd_opt(2026, 11, 6).unwrap());
        assert_eq!(
            ev[0].fato,
            "Instagram @transmovimento: 1.520 seguidores, 87 posts, categoria “Serviço de transporte”; último post em 09/10/2025 (parado)"
        );
        assert_eq!(
            ev[1].fato,
            "Bio do Instagram: “Guindastes e munck em Juiz de Fora”"
        );
        assert_eq!(ev.len(), 3, "o post sem tema fica de fora");
        assert!(ev[2]
            .fato
            .starts_with("Post no Instagram (em Juiz de Fora): “Içamento"));
        assert_eq!(
            ev[2].url.as_deref(),
            Some("https://www.instagram.com/p/C1/")
        );
    }

    #[test]
    fn facebook_frases_com_tema_e_login() {
        let t = "Curtir\nSomos especialistas em manutenção de caldeiras e vasos de pressão desde 1998\nBom dia a todos!";
        let ev = evidencias_facebook(t, "https://www.facebook.com/x");
        assert_eq!(ev.len(), 1);
        assert!(ev[0].fato.contains("caldeiras"));
        assert!(pede_login("Entrar no Facebook\nEsqueceu a senha?"));
    }
}
