//! As contas da rota, sem banco nem rede: a distância em linha reta, a ordem da visita e os endereços do Google
//! Maps.
//!
//! A ordem sai do vizinho mais próximo (do ponto de saída, vai sempre para a obra mais perto que falta) e depois é
//! melhorada pelo "2-opt" (desfaz os cruzamentos do caminho). Com até 60 obras, é instantâneo. A distância é em
//! linha reta: o Google Maps calcula a estrada quando a rota é aberta lá.
//!
//! O Google Maps aceita até 9 paradas no meio e o destino num endereço: rota maior vira trechos de 10 obras, e
//! cada trecho começa na última obra do anterior. Sem ponto de saída, o primeiro trecho começa onde a pessoa
//! está (o Maps usa a localização do celular ou do computador).

use crate::modelo::Trecho;

/// Paradas por trecho do Google Maps (9 no meio e o destino).
pub const PARADAS_POR_TRECHO: usize = 10;

/// Um ponto (latitude, longitude).
pub type Ponto = (f64, f64);

/// A distância em linha reta entre dois pontos, em km (fórmula do haversine).
pub fn distancia_km(a: Ponto, b: Ponto) -> f64 {
    let r = 6371.0;
    let (la1, la2) = (a.0.to_radians(), b.0.to_radians());
    let dla = (b.0 - a.0).to_radians();
    let dlo = (b.1 - a.1).to_radians();
    let h = (dla / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlo / 2.0).sin().powi(2);
    2.0 * r * h.sqrt().asin()
}

/// O comprimento do caminho (da saída, se houver, passando pelos pontos na ordem).
pub fn comprimento(partida: Option<Ponto>, pontos: &[Ponto]) -> f64 {
    let mut total = 0.0;
    let mut atual = partida;
    for &p in pontos {
        if let Some(a) = atual {
            total += distancia_km(a, p);
        }
        atual = Some(p);
    }
    total
}

/// A ordem de visita: as posições de `pontos` na ordem boa (vizinho mais próximo e 2-opt).
pub fn ordenar(partida: Option<Ponto>, pontos: &[Ponto]) -> Vec<usize> {
    if pontos.len() < 2 {
        return (0..pontos.len()).collect();
    }
    let mut ordem = vizinho_mais_proximo(partida, pontos);
    melhorar(partida, pontos, &mut ordem);
    ordem
}

/// Do ponto de saída (ou do primeiro ponto), vai sempre para o mais perto que falta.
fn vizinho_mais_proximo(partida: Option<Ponto>, pontos: &[Ponto]) -> Vec<usize> {
    let mut falta: Vec<usize> = (0..pontos.len()).collect();
    let mut ordem = Vec::with_capacity(pontos.len());
    let mut atual = match partida {
        Some(p) => p,
        None => {
            ordem.push(falta.remove(0));
            pontos[ordem[0]]
        }
    };
    while !falta.is_empty() {
        let (k, _) = falta
            .iter()
            .enumerate()
            .map(|(k, &i)| (k, distancia_km(atual, pontos[i])))
            .fold((0, f64::INFINITY), |m, x| if x.1 < m.1 { x } else { m });
        let i = falta.remove(k);
        atual = pontos[i];
        ordem.push(i);
    }
    ordem
}

/// O 2-opt: inverte um pedaço do caminho sempre que isso encurta; para quando nenhuma inversão ajuda (ou depois
/// de 50 voltas, por segurança).
fn melhorar(partida: Option<Ponto>, pontos: &[Ponto], ordem: &mut [usize]) {
    let caminho =
        |o: &[usize]| comprimento(partida, &o.iter().map(|&i| pontos[i]).collect::<Vec<_>>());
    // sem ponto de saída, a primeira obra é o começo e fica onde está
    let inicio = usize::from(partida.is_none());
    let mut melhor = caminho(ordem);
    for _ in 0..50 {
        let mut melhorou = false;
        for i in inicio..ordem.len() - 1 {
            for j in i + 1..ordem.len() {
                ordem[i..=j].reverse();
                let c = caminho(ordem);
                if c + 1e-9 < melhor {
                    melhor = c;
                    melhorou = true;
                } else {
                    ordem[i..=j].reverse();
                }
            }
        }
        if !melhorou {
            break;
        }
    }
}

/// O ponto como o Google Maps lê ("-21.761300,-43.350000").
fn coordenada(p: Ponto) -> String {
    format!("{:.6},{:.6}", p.0, p.1)
}

/// Os endereços do Google Maps da rota, em trechos de até 10 obras.
pub fn trechos(partida: Option<Ponto>, paradas: &[Ponto]) -> Vec<Trecho> {
    let mut l = Vec::new();
    let mut origem = partida;
    for (k, pedaco) in paradas.chunks(PARADAS_POR_TRECHO).enumerate() {
        let (meio, destino) = pedaco.split_at(pedaco.len() - 1);
        let mut url = format!(
            "https://www.google.com/maps/dir/?api=1&travelmode=driving&destination={}",
            coordenada(destino[0])
        );
        if let Some(o) = origem {
            url.push_str(&format!("&origin={}", coordenada(o)));
        }
        if !meio.is_empty() {
            let w: Vec<String> = meio.iter().map(|&p| coordenada(p)).collect();
            url.push_str(&format!("&waypoints={}", w.join("%7C")));
        }
        let primeira = k * PARADAS_POR_TRECHO + 1;
        let rotulo = if paradas.len() <= PARADAS_POR_TRECHO {
            "A rota inteira".to_string()
        } else {
            format!("Obras {} a {}", primeira, primeira + pedaco.len() - 1)
        };
        l.push(Trecho { rotulo, url });
        origem = Some(destino[0]);
    }
    l
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Juiz de Fora (centro) e três pontos em linha, fora de ordem.
    const CENTRO: Ponto = (-21.7613, -43.3500);

    #[test]
    fn distancia_de_juiz_de_fora_a_belo_horizonte() {
        let d = distancia_km(CENTRO, (-19.9167, -43.9345));
        assert!((d - 213.0).abs() < 5.0, "{d}");
    }

    #[test]
    fn ordena_do_mais_perto_e_desfaz_o_cruzamento() {
        // três pontos ao norte do centro, a 1, 2 e 3 km, na ordem 3, 1, 2
        let p = [(-21.7343, -43.35), (-21.7523, -43.35), (-21.7433, -43.35)];
        assert_eq!(ordenar(Some(CENTRO), &p), vec![1, 2, 0]);
        // sem saída, começa no primeiro da lista
        assert_eq!(ordenar(None, &p)[0], 0);
        let antes = comprimento(Some(CENTRO), &p);
        let depois = comprimento(Some(CENTRO), &[p[1], p[2], p[0]]);
        assert!(depois < antes);
    }

    #[test]
    fn o_2opt_nao_piora_o_vizinho_mais_proximo() {
        // um quadrado com pontos no meio: o vizinho mais próximo cruza; o 2-opt nunca deixa mais longo
        let p: Vec<Ponto> = (0..12)
            .map(|i| {
                (
                    -21.70 - 0.01 * ((i * 7) % 12) as f64,
                    -43.30 - 0.013 * ((i * 5) % 12) as f64,
                )
            })
            .collect();
        let nn = vizinho_mais_proximo(Some(CENTRO), &p);
        let bom = ordenar(Some(CENTRO), &p);
        let c =
            |o: &[usize]| comprimento(Some(CENTRO), &o.iter().map(|&i| p[i]).collect::<Vec<_>>());
        assert!(c(&bom) <= c(&nn) + 1e-9);
        let mut todos = bom.clone();
        todos.sort();
        assert_eq!(todos, (0..12).collect::<Vec<_>>());
    }

    #[test]
    fn trechos_do_google_maps() {
        let p: Vec<Ponto> = (0..12)
            .map(|i| (-21.70 - 0.01 * i as f64, -43.35))
            .collect();
        let t = trechos(Some(CENTRO), &p);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].rotulo, "Obras 1 a 10");
        assert!(t[0].url.contains("&origin=-21.761300,-43.350000"));
        assert!(t[0].url.contains("&destination=-21.790000,-43.350000"));
        assert_eq!(t[0].url.matches("%7C").count(), 8, "9 paradas no meio");
        // o segundo trecho começa na última obra do primeiro
        assert!(t[1].url.contains("&origin=-21.790000,-43.350000"));
        assert_eq!(t[1].rotulo, "Obras 11 a 12");
        // sem saída e com uma obra só: o Maps sai de onde a pessoa está
        let u = trechos(None, &p[..1]);
        assert_eq!(u[0].rotulo, "A rota inteira");
        assert!(!u[0].url.contains("origin") && !u[0].url.contains("waypoints"));
    }
}
