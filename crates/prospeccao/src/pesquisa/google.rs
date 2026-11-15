//! Google sem API (2.35): abre os primeiros resultados da busca e lê o Google Maps pela página,
//! no navegador, no ritmo de uma pessoa. Uma página de resultado só dá contatos se tiver o CNPJ
//! da empresa (e só o trecho em volta dele: diretórios listam outras empresas na mesma página).

use super::*;

/// Lê a lista de lugares (busca no Maps) ou o lugar aberto.
const SCRIPT_MAPS: &str = r#"(async () => {
  const t = s => (s || '').trim();
  const lista = [...document.querySelectorAll('a.hfpxzc')].slice(0, 8).map(a => {
    const card = a.parentElement;
    return { nome: t(a.getAttribute('aria-label')), url: a.href, txt: t(card ? card.innerText : '').slice(0, 300) };
  });
  const h1 = document.querySelector('h1.DUwDvf') || document.querySelector('h1');
  let lugar = null;
  if (h1 && document.querySelector('[data-item-id]')) {
    const fone = document.querySelector('[data-item-id^="phone:tel:"]');
    const end = document.querySelector('[data-item-id="address"]');
    const site = document.querySelector('a[data-item-id="authority"]');
    const corpo = document.body.innerText;
    lugar = {
      nome: t(h1.innerText),
      endereco: end ? t((end.getAttribute('aria-label') || end.innerText).replace(/^Endereço:\s*/i, '')) : null,
      telefone: fone ? fone.getAttribute('data-item-id').replace('phone:tel:', '') : null,
      site: site ? site.href : null,
      fechado: /Fechado permanentemente|Permanently closed/i.test(corpo),
      temporario: /Fechado temporariamente|Temporarily closed/i.test(corpo),
      url: location.href,
    };
  }
  // resultado único: o Maps só mostra o alfinete (o painel não carrega); o identificador do lugar
  // vem da mesma busca que a página fez
  let pid = null;
  if (!lugar && !lista.length && performance.now() > 6000) {
    try {
      const q = (location.pathname.split('/maps/search/')[1] || '').split('/')[0];
      if (q) {
        const r = await fetch('/search?tbm=map&authuser=0&hl=pt-BR&q=' + q);
        const m = (await r.text()).match(/ChIJ[\w-]{20,}/);
        pid = m ? m[0] : null;
      }
    } catch (e) {}
  }
  return { lista, lugar, pid, txt: (document.body ? document.body.innerText : '').slice(0, 2000) };
})()"#;

fn maps_pronto(v: &Value) -> bool {
    !v["lugar"].is_null()
        || v["pid"].is_string()
        || v["lista"].as_array().is_some_and(|l| !l.is_empty())
}

fn lugar_pronto(v: &Value) -> bool {
    !v["lugar"].is_null()
}

/// O texto tem o CNPJ (só dígitos ou formatado)?
pub fn menciona_cnpj(texto: &str, cnpj: &str) -> bool {
    posicao_cnpj(texto, cnpj).is_some()
}

fn posicao_cnpj(texto: &str, c: &str) -> Option<usize> {
    if c.len() != 14 || !c.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let formatado = format!(
        "{}.{}.{}/{}-{}",
        &c[..2],
        &c[2..5],
        &c[5..8],
        &c[8..12],
        &c[12..]
    );
    texto.find(&formatado).or_else(|| texto.find(c))
}

/// O trecho da página em volta do CNPJ da empresa (±1.500 letras), ou nada se ela não o tiver.
pub fn trecho_da_empresa(texto: &str, alvo: &Alvo) -> Option<String> {
    let i = posicao_cnpj(texto, &alvo.cnpj)?;
    let limite = |mut k: usize| {
        k = k.min(texto.len());
        while !texto.is_char_boundary(k) {
            k -= 1;
        }
        k
    };
    let (ini, fim) = (limite(i.saturating_sub(1500)), limite(i + 1500));
    Some(texto[ini..fim].to_string())
}

/// Endereço de verdade de um link do Google (`/url?q=<destino>`).
fn sem_redirecionamento_google(u: &str) -> String {
    reqwest::Url::parse(u)
        .ok()
        .filter(|x| x.host_str().is_some_and(|h| h.contains("google.")) && x.path() == "/url")
        .and_then(|x| {
            x.query_pairs()
                .find(|(k, _)| k == "q" || k == "url")
                .map(|(_, v)| v.into_owned())
        })
        .unwrap_or_else(|| u.to_string())
}

/// O lugar lido da página no formato do Places API (a validação usa o mesmo caminho da chave).
pub fn lugar_como_places(l: &Value) -> Value {
    let situacao = if l["fechado"].as_bool() == Some(true) {
        "CLOSED_PERMANENTLY"
    } else if l["temporario"].as_bool() == Some(true) {
        "CLOSED_TEMPORARILY"
    } else {
        "OPERATIONAL"
    };
    serde_json::json!({
        "id": l["url"],
        "displayName": { "text": l["nome"] },
        "formattedAddress": l["endereco"],
        "nationalPhoneNumber": l["telefone"],
        "websiteUri": l["site"].as_str().map(sem_redirecionamento_google),
        "businessStatus": situacao,
    })
}

/// Entre os lugares da lista do Maps, o que parece a empresa (palavras do nome; na cidade, melhor).
pub fn escolher_na_lista(lista: &[Value], alvo: &Alvo) -> Option<String> {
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
    let cidade = alvo.cidade.as_deref().map(normalizar).unwrap_or_default();
    lista
        .iter()
        .filter_map(|l| {
            let nome = normalizar(l["nome"].as_str().unwrap_or(""));
            let acertos = palavras
                .iter()
                .filter(|p| nome.contains(p.as_str()))
                .count();
            let na_cidade =
                !cidade.is_empty() && normalizar(l["txt"].as_str().unwrap_or("")).contains(&cidade);
            (acertos > 0).then(|| (acertos * 10 + usize::from(na_cidade) * 5, l))
        })
        .max_by_key(|(p, _)| *p)
        .and_then(|(_, l)| l["url"].as_str().map(String::from))
}

/// Uma frase do lugar, para a fonte "maps" do Raio-X.
fn texto_do_lugar(l: &Value) -> String {
    [
        l["displayName"]["text"].as_str(),
        l["formattedAddress"].as_str(),
        l["nationalPhoneNumber"].as_str(),
        l["websiteUri"].as_str(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

impl Pesquisador {
    /// Abre os primeiros resultados da busca (além do site da empresa e das redes), até o limite.
    pub(super) async fn ler_primeiros(
        &mut self,
        alvo: &Alvo,
        resultados: &[ResultadoBusca],
        coleta: &mut Coleta,
    ) {
        let limite = self.cfg.resultados_lidos.min(5) as usize;
        let mut lidos = 0;
        for r in resultados.iter().take(8) {
            if lidos >= limite {
                break;
            }
            let Some(h) = host(&r.url) else { continue };
            let ja_lido = coleta
                .fontes
                .iter()
                .any(|f| f.tipo != "busca" && host(&f.url).as_deref() == Some(h.as_str()));
            if ja_lido || e_rede(&h) || h.contains("google.") || parece_contabilidade(&h) {
                continue;
            }
            lidos += 1;
            match self.ler(&r.url).await {
                Ok(p) => {
                    let texto = trecho_da_empresa(&p.texto, alvo)
                        .unwrap_or_else(|| p.texto.chars().take(4000).collect());
                    coleta.fontes.push(Fonte {
                        tipo: "resultado".into(),
                        url: p.url,
                        titulo: p.titulo,
                        texto,
                    });
                }
                Err(e) => tracing::debug!("resultado {}: {e}", r.url),
            }
        }
    }

    /// Procura a empresa no Google Maps pela página (sem a API). Devolve o lugar no formato do
    /// Places API (vazio = não achou ou sem navegador).
    pub(super) async fn lugares_no_maps(&mut self, alvo: &Alvo, nome: &str) -> Vec<Value> {
        if self.navegador().await.is_none() {
            return Vec::new();
        }
        let consulta = format!(
            "{} {} {}",
            nome.trim(),
            alvo.cidade.clone().unwrap_or_default(),
            alvo.uf.clone().unwrap_or_default()
        );
        let q: String = reqwest::Url::parse_with_params("http://x/", &[("q", consulta.trim())])
            .ok()
            .and_then(|u| u.query().map(|q| q.trim_start_matches("q=").to_string()))
            .unwrap_or_default();
        let url = format!("https://www.google.com/maps/search/{q}?hl=pt-BR");
        let espera = Duration::from_secs(if self.cfg.mostrar_navegador { 90 } else { 12 });
        self.esperar_google().await;
        let Some(n) = self.navegador().await else {
            return Vec::new();
        };
        let v = match n
            .avaliar_com_espera(&url, SCRIPT_MAPS, maps_pronto, espera)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                tracing::debug!("Maps: {e}");
                return Vec::new();
            }
        };
        if !v["lugar"].is_null() {
            return vec![lugar_como_places(&v["lugar"])];
        }
        let lista = v["lista"].as_array().cloned().unwrap_or_default();
        let escolhido = match v["pid"].as_str() {
            Some(pid) => Some(format!(
                "https://www.google.com/maps/place/?q=place_id:{pid}&hl=pt-BR"
            )),
            None => escolher_na_lista(&lista, alvo),
        };
        let Some(escolhido) = escolhido else {
            return Vec::new();
        };
        let espera = Duration::from_secs(9);
        match n
            .avaliar_com_espera(&escolhido, SCRIPT_MAPS, lugar_pronto, espera)
            .await
        {
            Ok(v) if !v["lugar"].is_null() => vec![lugar_como_places(&v["lugar"])],
            _ => Vec::new(),
        }
    }

    /// Maps pela página, guardado na coleta e como fonte do Raio-X.
    pub(super) async fn maps_na_coleta(&mut self, alvo: &Alvo, nome: &str, coleta: &mut Coleta) {
        if !self.cfg.ler_maps {
            return;
        }
        let lugares = self.lugares_no_maps(alvo, nome).await;
        if let Some(l) = lugares.first() {
            coleta.fontes.push(Fonte {
                tipo: "maps".into(),
                url: l["id"].as_str().unwrap_or("").to_string(),
                titulo: format!(
                    "Google Maps: {}",
                    l["displayName"]["text"].as_str().unwrap_or("")
                ),
                texto: texto_do_lugar(l),
            });
        }
        coleta.maps = lugares;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn alvo() -> Alvo {
        Alvo {
            razao_social: "Alfa Engenharia Ltda".into(),
            nome_fantasia: Some("Alfa Engenharia".into()),
            cidade: Some("Juiz de Fora".into()),
            uf: Some("MG".into()),
            email: None,
            cnpj: "11222333000181".into(),
        }
    }

    #[test]
    fn trecho_so_com_o_cnpj() {
        let longe = "x".repeat(4000);
        let t = format!(
            "{longe} ALFA ENGENHARIA 11.222.333/0001-81 (32) 3215-0000 {longe} Beta (11) 4000-0000"
        );
        let tr = trecho_da_empresa(&t, &alvo()).unwrap();
        assert!(tr.contains("3215-0000") && !tr.contains("4000-0000"));
        assert!(trecho_da_empresa("Alfa Engenharia, Juiz de Fora", &alvo()).is_none());
        assert!(menciona_cnpj("cnpj 11222333000181", "11222333000181"));
    }

    #[test]
    fn lugar_do_maps_como_places() {
        let l = serde_json::json!({
            "nome": "Alfa Engenharia", "endereco": "R. Halfeld, 100 - Centro, Juiz de Fora - MG",
            "telefone": "+553232150000", "site": "https://www.google.com/url?q=https://alfaeng.com.br/&sa=x",
            "fechado": false, "temporario": false, "url": "https://www.google.com/maps/place/Alfa"
        });
        let p = lugar_como_places(&l);
        assert_eq!(p["websiteUri"], "https://alfaeng.com.br/");
        assert_eq!(p["businessStatus"], "OPERATIONAL");
        assert_eq!(p["displayName"]["text"], "Alfa Engenharia");
        let lista = vec![
            serde_json::json!({"nome": "Beta Obras", "url": "b", "txt": "Juiz de Fora"}),
            serde_json::json!({"nome": "Alfa Engenharia", "url": "a1", "txt": "São Paulo"}),
            serde_json::json!({"nome": "Alfa Engenharia e Projetos", "url": "a2", "txt": "Juiz de Fora - MG"}),
        ];
        assert_eq!(escolher_na_lista(&lista, &alvo()).as_deref(), Some("a2"));
        assert_eq!(escolher_na_lista(&lista[..1], &alvo()), None);
    }
}
