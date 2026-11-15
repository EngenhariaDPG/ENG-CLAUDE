//! Google Maps sem chave: a busca `https://www.google.com/search?tbm=map&q=…` devolve, por HTTP
//! simples, o lugar com nome, categorias, nota, avaliações, site, telefone, endereço e horário
//! (é o "modo rápido" do gosom/google-maps-scraper, licença MIT). Uma consulta por empresa.
//!
//! A resposta começa com `)]}'` e é uma lista aninhada; as posições abaixo foram conferidas numa
//! resposta real (05/11/2026, `teste_maps.txt`). Se o Google mudar o formato, a fonte devolve
//! "nada" e o resto do Raio-X segue.

use super::{evidencia, Alvo, Extras};
use crate::pesquisa::palavras_nome;
use eng_plataforma::texto::normalizar;
use serde_json::Value;

/// Um lugar do Google Maps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lugar {
    /// Nome no Maps.
    pub nome: String,
    /// Categorias ("Serviço de guindastes", "Hospital particular"…).
    pub categorias: Vec<String>,
    /// Endereço completo.
    pub endereco: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// Site.
    pub site: Option<String>,
    /// Nota média (0–5).
    pub nota: Option<f64>,
    /// Quantas avaliações.
    pub avaliacoes: Option<i64>,
    /// Identificador do lugar (ChIJ…), para o link.
    pub place_id: Option<String>,
    /// Abre 24 horas.
    pub vinte_quatro_horas: bool,
}

impl Lugar {
    /// Link do lugar no Google Maps.
    pub fn link(&self) -> Option<String> {
        self.place_id.as_ref().map(|p| {
            format!(
                "https://www.google.com/maps/search/?api=1&query={}&query_place_id={p}",
                urlencoding(&self.nome)
            )
        })
    }
}

fn urlencoding(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '.' | '_' => c.to_string(),
            ' ' => "+".into(),
            _ => c.to_string().bytes().map(|b| format!("%{b:02X}")).collect(),
        })
        .collect()
}

fn texto(v: &Value) -> Option<String> {
    v.as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
}

/// Um lugar a partir do bloco de dados dele (o item 14 de cada resultado).
fn lugar(e: &Value) -> Option<Lugar> {
    let nome = texto(&e[11])?;
    let categorias = e[13]
        .as_array()
        .map(|a| a.iter().filter_map(texto).collect())
        .unwrap_or_default();
    let horario = e[203].to_string();
    Some(Lugar {
        nome,
        categorias,
        endereco: texto(&e[39]).or_else(|| texto(&e[18])),
        telefone: texto(&e[178][0][0]),
        site: texto(&e[7][0]),
        nota: e[4][7].as_f64(),
        avaliacoes: e[4][8].as_i64(),
        place_id: texto(&e[78]),
        vinte_quatro_horas: horario.contains("24 horas"),
    })
}

/// Os lugares de uma resposta do `tbm=map` (vazio se o formato não for o esperado).
pub fn ler(resposta: &str) -> Vec<Lugar> {
    let corpo = resposta
        .trim_start()
        .trim_start_matches(")]}'")
        .trim_start();
    let Ok(j) = serde_json::from_str::<Value>(corpo) else {
        return vec![];
    };
    j[0][1]
        .as_array()
        .map(|a| a.iter().filter_map(|x| lugar(&x[14])).collect())
        .unwrap_or_default()
}

/// O lugar que é a empresa: o nome do Maps divide uma palavra significativa com o nome dela e,
/// quando se sabe a cidade, o endereço é dessa cidade.
pub fn escolher<'a>(lugares: &'a [Lugar], alvo: &Alvo) -> Option<&'a Lugar> {
    let da_cidade = palavras_nome(alvo.cidade.as_deref().unwrap_or(""));
    let palavras: Vec<String> = palavras_nome(&alvo.nome)
        .into_iter()
        .chain(palavras_nome(&alvo.razao_social))
        .filter(|p| !da_cidade.contains(p))
        .collect();
    let cidade = alvo.cidade.as_deref().map(normalizar);
    lugares.iter().find(|l| {
        let nome = palavras_nome(&l.nome);
        let mesmo_nome = nome.iter().any(|p| palavras.contains(p));
        let mesma_cidade = match (&cidade, &l.endereco) {
            (Some(c), Some(e)) => normalizar(e).contains(c.as_str()),
            _ => true,
        };
        mesmo_nome && mesma_cidade
    })
}

/// As evidências do lugar: uma por categoria (forte: é como a empresa se declara), a nota e o
/// horário.
pub fn evidencias(l: &Lugar) -> Vec<super::Evidencia> {
    let link = l.link();
    let mut v: Vec<_> = l
        .categorias
        .iter()
        .take(4)
        .map(|c| evidencia("maps", format!("categoria: {c}"), "forte", link.clone()))
        .collect();
    if let (Some(n), Some(a)) = (l.nota, l.avaliacoes) {
        v.push(evidencia(
            "maps",
            format!("nota {:.1} com {a} avaliações", n).replace('.', ","),
            "media",
            link.clone(),
        ));
    }
    if l.vinte_quatro_horas {
        v.push(evidencia("maps", "funciona 24 horas".into(), "media", link));
    }
    v
}

/// O endereço da busca no Maps por um nome (com a cidade e a UF do alvo).
pub fn url_busca(nome: &str, alvo: &Alvo) -> String {
    let consulta = format!(
        "{nome} {} {}",
        alvo.cidade.clone().unwrap_or_default(),
        alvo.uf.clone().unwrap_or_default()
    );
    format!(
        "https://www.google.com/search?tbm=map&hl=pt-BR&gl=br&q={}",
        urlencoding(consulta.trim())
    )
}

/// A resposta do Maps: pelo navegador (Edge/Chrome, como uma pessoa) ou, sem ele, por HTTP.
async fn baixar(
    pesq: &mut crate::pesquisa::Pesquisador,
    url: &str,
) -> Result<String, (String, String)> {
    if let Some(t) = pesq.baixar_no_navegador(url).await {
        return Ok(t);
    }
    let r = pesq.http().get(url).send().await;
    match r {
        Ok(r) if r.status().is_success() => Ok(r.text().await.unwrap_or_default()),
        Ok(r) if r.status().as_u16() == 429 || r.status().as_u16() == 403 => Err((
            "bloqueado".into(),
            "O Google recusou a consulta sem navegador (ligue o navegador em Configurações → Campanhas)".into(),
        )),
        Ok(r) => Err(("falhou".into(), format!("O Google respondeu {}", r.status()))),
        Err(e) => Err(("falhou".into(), e.to_string())),
    }
}

/// Procura a empresa no Maps (pelo nome; sem achar, pela razão social) e junta as evidências.
pub async fn coletar(pesq: &mut crate::pesquisa::Pesquisador, alvo: &Alvo, x: &mut Extras) {
    let mut nomes = vec![alvo.nome.trim().to_string()];
    if normalizar(&alvo.razao_social) != normalizar(&alvo.nome) {
        nomes.push(alvo.razao_social.trim().to_string());
    }
    for nome in nomes {
        let corpo = match baixar(pesq, &url_busca(&nome, alvo)).await {
            Ok(c) => c,
            Err((situacao, detalhe)) => return x.consulta("maps", &situacao, detalhe),
        };
        if !corpo.trim_start().starts_with(")]}'") {
            return x.consulta("maps", "bloqueado", "O Google pediu verificação (captcha)");
        }
        if let Some(l) = escolher(&ler(&corpo), alvo) {
            x.evidencias.extend(evidencias(l));
            x.consulta(
                "maps",
                "ok",
                format!("{} ({})", l.nome, l.categorias.join(", ")),
            );
            x.lugar = Some(l.clone());
            return;
        }
    }
    x.consulta(
        "maps",
        "nada",
        "Nenhum lugar com o nome da empresa nesta cidade",
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    const RESPOSTA: &str = include_str!("teste_maps.txt");

    #[test]
    fn le_o_lugar_da_resposta_real() {
        let l = ler(RESPOSTA);
        assert_eq!(l.len(), 1);
        let h = &l[0];
        assert_eq!(h.nome, "Hospital Monte Sinai Juiz de Fora");
        assert_eq!(h.categorias[0], "Hospital particular");
        assert_eq!(h.telefone.as_deref(), Some("(32) 2104-4000"));
        assert_eq!(
            h.site.as_deref(),
            Some("http://www.hospitalmontesinai.com.br/")
        );
        assert_eq!((h.nota, h.avaliacoes), (Some(4.2), Some(1802)));
        assert!(h.endereco.as_deref().unwrap().contains("Juiz de Fora"));
        assert!(h.vinte_quatro_horas);
        assert!(h.link().unwrap().contains("query_place_id=ChIJ"));
        let ev = evidencias(h);
        assert_eq!(ev[0].fato, "categoria: Hospital particular");
        assert!(ev.iter().any(|e| e.fato == "nota 4,2 com 1802 avaliações"));
        assert!(ler("<html>captcha</html>").is_empty());
    }

    #[test]
    fn escolhe_so_a_mesma_empresa_na_mesma_cidade() {
        let l = ler(RESPOSTA);
        let alvo = |nome: &str, cidade: &str| Alvo {
            nome: nome.into(),
            razao_social: nome.into(),
            cidade: Some(cidade.into()),
            ..Default::default()
        };
        assert!(escolher(&l, &alvo("Monte Sinai", "Juiz de Fora")).is_some());
        assert!(
            escolher(&l, &alvo("Monte Sinai", "Ubá")).is_none(),
            "outra cidade"
        );
        assert!(
            escolher(&l, &alvo("Clínica Bela Vista", "Juiz de Fora")).is_none(),
            "outro nome"
        );
        assert!(
            escolher(&l, &alvo("Padaria Juiz de Fora", "Juiz de Fora")).is_none(),
            "o nome da cidade não conta como nome igual"
        );
    }
}
