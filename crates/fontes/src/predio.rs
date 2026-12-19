//! A planta do prédio pelo OpenStreetMap (F23-R08), pela API Overpass, sem chave: o contorno do prédio no ponto, a
//! área desse contorno (que dá a ordem de grandeza do telhado, para a linha de vida, e da área do pavimento, para a
//! carga térmica), o número de andares e o tipo, quando o mapa tem.
//!
//! A conta da área: o contorno em graus vira metros numa projeção local (equiretangular no ponto, erro desprezível
//! num prédio) e a área sai pela fórmula do laço (shoelace). O prédio escolhido é o que contém o ponto; sem nenhum,
//! o mais perto (até 30 m). O mapa nem sempre tem o prédio desenhado: sem achado, o Raio-X só não mostra nada.

use super::{curto, pedir_json};
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// Os servidores públicos do Overpass, na ordem: se um falha, tenta o próximo.
const SERVIDORES: [&str; 3] = [
    "https://overpass-api.de/api/interpreter",
    // [F29-R03] o espelho do VK (maps.mail.ru) respondeu em 19/12; o private.coffee perdeu o banco (responde uma
    // página de erro com 200) e fica por último
    "https://maps.mail.ru/osm/tools/overpass/api/interpreter",
    "https://overpass.private.coffee/api/interpreter",
];
/// O raio da busca em volta do ponto, em metros.
const RAIO_M: u32 = 30;
/// Metros por grau de latitude (a Terra como esfera de raio médio).
const METROS_POR_GRAU: f64 = 111_195.0;

/// O prédio no ponto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Predio {
    /// O tipo no mapa ("residential", "commercial", "industrial", "yes" = sem tipo).
    pub tipo: String,
    /// O nome, quando o mapa tem.
    #[ts(optional = nullable)]
    pub nome: Option<String>,
    /// A área do contorno, em m² (a projeção do telhado).
    pub area_m2: f64,
    /// O número de andares, quando o mapa tem.
    #[ts(optional = nullable)]
    pub andares: Option<u32>,
    /// O ponto está dentro do contorno (senão, é o prédio mais perto).
    pub contem_o_ponto: bool,
    /// O prédio no OpenStreetMap (para conferir).
    pub link: String,
}

/// O tipo para a tela, em português ("residential" → "residencial").
pub fn tipo_em_portugues(t: &str) -> &str {
    match t {
        "residential" | "apartments" | "house" => "residencial",
        "commercial" | "retail" | "office" => "comercial",
        "industrial" | "warehouse" | "factory" => "industrial",
        "hospital" => "hospital",
        "school" | "university" | "college" => "escola",
        "church" => "igreja",
        "hotel" => "hotel",
        "construction" => "em construção",
        _ => "sem tipo no mapa",
    }
}

/// O contorno em metros, em volta do ponto (x para o leste, y para o norte).
fn em_metros(contorno: &[(f64, f64)], lat0: f64, lon0: f64) -> Vec<(f64, f64)> {
    let k = lat0.to_radians().cos();
    contorno
        .iter()
        .map(|(lat, lon)| {
            (
                (lon - lon0) * METROS_POR_GRAU * k,
                (lat - lat0) * METROS_POR_GRAU,
            )
        })
        .collect()
}

/// A área de um polígono em metros (fórmula do laço).
pub fn area(p: &[(f64, f64)]) -> f64 {
    let n = p.len();
    if n < 3 {
        return 0.0;
    }
    (0..n)
        .map(|i| p[i].0 * p[(i + 1) % n].1 - p[(i + 1) % n].0 * p[i].1)
        .sum::<f64>()
        .abs()
        / 2.0
}

/// O ponto (0, 0) está dentro do polígono (contagem de cruzamentos).
fn contem_a_origem(p: &[(f64, f64)]) -> bool {
    let mut dentro = false;
    let n = p.len();
    for i in 0..n {
        let (a, b) = (p[i], p[(i + n - 1) % n]);
        if (a.1 > 0.0) != (b.1 > 0.0) && 0.0 < (b.0 - a.0) * (0.0 - a.1) / (b.1 - a.1) + a.0 {
            dentro = !dentro;
        }
    }
    dentro
}

/// A distância da origem ao vértice mais perto (basta para escolher entre prédios vizinhos).
fn distancia(p: &[(f64, f64)]) -> f64 {
    p.iter()
        .map(|(x, y)| (x * x + y * y).sqrt())
        .fold(f64::MAX, f64::min)
}

/// Lê a resposta do Overpass (`elements` com `geometry`) e escolhe o prédio do ponto.
pub fn ler(v: &Value, lat: f64, lon: f64) -> Option<Predio> {
    let mut melhor: Option<(bool, f64, Predio)> = None;
    for e in v["elements"].as_array().into_iter().flatten() {
        let contorno: Vec<(f64, f64)> = e["geometry"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|g| Some((g["lat"].as_f64()?, g["lon"].as_f64()?)))
            .collect();
        let m = em_metros(&contorno, lat, lon);
        let a = area(&m);
        if a < 1.0 {
            continue;
        }
        let tags = &e["tags"];
        let p = Predio {
            tipo: tags["building"].as_str().unwrap_or("yes").to_string(),
            nome: tags["name"].as_str().map(|n| curto(n, 80)),
            area_m2: (a * 10.0).round() / 10.0,
            andares: tags["building:levels"]
                .as_str()
                .and_then(|n| n.trim().parse().ok()),
            contem_o_ponto: contem_a_origem(&m),
            link: format!(
                "https://www.openstreetmap.org/{}/{}",
                e["type"].as_str().unwrap_or("way"),
                e["id"]
            ),
        };
        let chave = (p.contem_o_ponto, -distancia(&m));
        if melhor
            .as_ref()
            .is_none_or(|(c, d, _)| (chave.0, chave.1) > (*c, *d))
        {
            melhor = Some((chave.0, chave.1, p));
        }
    }
    melhor.map(|(_, _, p)| p)
}

/// O nome do servidor para a mensagem ("overpass-api.de").
fn servidor(url: &str) -> &str {
    url.trim_start_matches("https://").split('/').next().unwrap_or(url)
}

/// O prédio no ponto, pelo Overpass (tenta o próximo servidor quando um falha).
pub async fn no_ponto(http: &reqwest::Client, lat: f64, lon: f64) -> Resultado<Option<Predio>> {
    let consulta = format!(
        "[out:json][timeout:25];way(around:{RAIO_M},{lat},{lon})[building];out tags geom 20;"
    );
    // [F29-R03] os erros de todos os servidores (antes ficava só o do último, e o do primeiro sumia)
    let mut erros = Vec::new();
    for s in SERVIDORES {
        match pedir_json(
            http,
            "OpenStreetMap (Overpass)",
            s,
            &[("data", consulta.clone())],
        )
        .await
        {
            Ok(v) if v.get("elements").is_some() => return Ok(ler(&v, lat, lon)),
            Ok(_) => erros.push(format!("{}: respondeu fora do esperado", servidor(s))),
            Err(e) => erros.push(format!("{}: {e}", servidor(s))),
        }
    }
    Err(Erro::Regra(format!(
        "Nenhum servidor do OpenStreetMap (Overpass) respondeu. {}",
        erros.join("; ")
    )))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    /// Um retângulo de `w` por `h` metros com o canto sudoeste em (dx, dy) metros do ponto, em graus.
    fn retangulo(lat: f64, lon: f64, dx: f64, dy: f64, w: f64, h: f64) -> Vec<Value> {
        let k = lat.to_radians().cos();
        let g = |x: f64, y: f64| json!({"lat": lat + y / METROS_POR_GRAU, "lon": lon + x / (METROS_POR_GRAU * k)});
        vec![
            g(dx, dy),
            g(dx + w, dy),
            g(dx + w, dy + h),
            g(dx, dy + h),
            g(dx, dy),
        ]
    }

    #[test]
    fn f23_r08_area_e_predio_que_contem_o_ponto() {
        let (lat, lon) = (-21.76, -43.35);
        let v = json!({"elements": [
            // o vizinho, maior, fora do ponto
            {"type": "way", "id": 1, "tags": {"building": "commercial"}, "geometry": retangulo(lat, lon, 15.0, 0.0, 40.0, 30.0)},
            // o do ponto: 20 m × 25 m = 500 m², 4 andares
            {"type": "way", "id": 2, "tags": {"building": "residential", "building:levels": "4", "name": "Edifício Exemplo"},
             "geometry": retangulo(lat, lon, -10.0, -10.0, 20.0, 25.0)}
        ]});
        let p = ler(&v, lat, lon).unwrap();
        assert!(p.contem_o_ponto);
        assert!((p.area_m2 - 500.0).abs() < 2.0, "{}", p.area_m2);
        assert_eq!(
            (p.andares, p.nome.as_deref()),
            (Some(4), Some("Edifício Exemplo"))
        );
        assert_eq!(p.link, "https://www.openstreetmap.org/way/2");
        assert_eq!(tipo_em_portugues(&p.tipo), "residencial");
    }

    #[test]
    fn f23_r08_sem_predio_no_ponto_fica_o_mais_perto() {
        let (lat, lon) = (-21.76, -43.35);
        let v = json!({"elements": [
            {"type": "way", "id": 7, "tags": {"building": "yes"}, "geometry": retangulo(lat, lon, 20.0, 0.0, 10.0, 10.0)},
            {"type": "way", "id": 8, "tags": {"building": "yes"}, "geometry": retangulo(lat, lon, 5.0, 0.0, 10.0, 10.0)}
        ]});
        let p = ler(&v, lat, lon).unwrap();
        assert!(!p.contem_o_ponto);
        assert!(p.link.ends_with("/8"));
        assert_eq!(ler(&json!({"elements": []}), lat, lon), None);
        assert_eq!(tipo_em_portugues("yes"), "sem tipo no mapa");
    }
}
