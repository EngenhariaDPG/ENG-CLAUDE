//! O mapa dos projetos (ERP 1.4, ADR 0049): cada projeto no ponto do cliente dele (o endereço do
//! cliente; o "Local" da ficha é texto livre e não é procurado). As posições são as mesmas do mapa
//! dos clientes (o guardado de `cadastro.local`, ADR 0048): "Localizar" lá vale para cá.
//! Vários projetos do mesmo cliente se abrem em roda, uns metros ao redor do ponto, para dar para
//! clicar em cada um. A cor é a situação do projeto.

use crate::repositorio::Projetos;
use eng_geo::{Item, Mapa, MarcadorMapa};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use std::collections::HashMap;

/// O mapa: os projetos abertos (planejados, em andamento e pausados) ou, com `todos`, também os
/// concluídos e cancelados. Os arquivados nunca aparecem.
pub async fn mapa(db: &Db, todos: bool) -> Resultado<Mapa> {
    let itens: Vec<Item> = Projetos::com_endereco(db, todos)
        .await?
        .into_iter()
        .map(|p| Item {
            id: p.id,
            nome: format!("{} · {}", p.codigo, p.titulo),
            extra: p.cliente,
            grupo: p.status,
            rota: format!("/projetos/{}", p.id),
            logradouro: p.endereco,
            bairro: p.bairro,
            cidade: p.cidade,
            uf: p.uf,
            cep: p.cep,
        })
        .collect();
    let mut m = eng_geo::montar(&itens, &eng_erp_cadastro::mapa::guardados(db).await?);
    espalhar(&mut m.marcadores);
    Ok(m)
}

/// Afastamento entre os pontos de um mesmo lugar, em graus (≈ 30 m).
const PASSO: f64 = 0.0003;

/// Pontos no mesmo lugar (projetos do mesmo cliente) se abrem numa espiral pequena: o primeiro fica
/// no lugar, os outros saem a ângulos de ouro (não se alinham) e cada vez um pouco mais longe.
pub fn espalhar(l: &mut [MarcadorMapa]) {
    let mut vistos: HashMap<(u64, u64), usize> = HashMap::new();
    for m in l.iter_mut() {
        let k = vistos.entry((m.lat.to_bits(), m.lon.to_bits())).or_insert(0);
        if *k > 0 {
            let angulo = *k as f64 * 2.399_963; // ângulo de ouro, em radianos
            let raio = PASSO * (*k as f64).sqrt();
            m.lat += raio * angulo.cos();
            m.lon += raio * angulo.sin();
        }
        *k += 1;
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use eng_geo::Precisao;

    fn ponto(id: i64, lat: f64, lon: f64) -> MarcadorMapa {
        MarcadorMapa {
            id,
            nome: format!("PRJ-{id}"),
            detalhe: String::new(),
            grupo: "em_andamento".into(),
            rota: format!("/projetos/{id}"),
            lat,
            lon,
            precisao: Precisao::Cidade,
        }
    }

    #[test]
    fn projetos_do_mesmo_cliente_se_abrem_em_roda() {
        let mut l = vec![ponto(1, -21.76, -43.35), ponto(2, -21.76, -43.35), ponto(3, -21.76, -43.35), ponto(4, -22.0, -43.0)];
        espalhar(&mut l);
        // o primeiro e o de outro lugar não se mexem
        assert_eq!((l[0].lat, l[0].lon), (-21.76, -43.35));
        assert_eq!((l[3].lat, l[3].lon), (-22.0, -43.0));
        // os outros saem do ponto, perto (menos de 100 m) e em lugares diferentes
        for m in &l[1..3] {
            let d = ((m.lat + 21.76).powi(2) + (m.lon + 43.35).powi(2)).sqrt();
            assert!(d > 0.0001 && d < 0.001, "{d}");
        }
        assert_ne!((l[1].lat, l[1].lon), (l[2].lat, l[2].lon));
    }
}
