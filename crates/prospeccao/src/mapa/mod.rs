//! O mapa dos clientes do Eng CRM (2.41, ADR 0048): cada empresa no lugar do endereço dela e, se a
//! pessoa escolher, também os contatos de uma campanha (outra cor), para ver onde a prospecção está
//! e o que fica perto dos clientes. A posição vem do guardado (`local_endereco`) ou, enquanto o
//! endereço não foi procurado, do centro da cidade (`eng_geo`). "Localizar" procura os que faltam no
//! Nominatim, um por segundo. É o mesmo desenho do mapa do Eng ERP.

mod repositorio;

use eng_geo::{Item, Mapa};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use repositorio::{ComEndereco, Locais};
use serde::Serialize;
use ts_rs::TS;

/// O que uma rodada de "localizar" fez.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct LocalizadosCrm {
    /// Endereços procurados nesta rodada.
    pub procurados: usize,
    /// Deles, achados (os outros ficam no centro da cidade).
    pub achados: usize,
    /// Quantos ainda faltam procurar.
    pub faltam: usize,
}

/// Converte para item do mapa.
fn item(r: ComEndereco, grupo: &str, rota: String) -> Item {
    Item {
        id: r.id,
        nome: r.nome,
        extra: if grupo == "campanha" {
            r.situacao.replace('_', " ")
        } else {
            String::new()
        },
        grupo: if grupo == "empresa" {
            r.situacao
        } else {
            grupo.into()
        },
        rota,
        logradouro: r.endereco,
        bairro: r.bairro,
        cidade: r.cidade,
        uf: r.uf,
        cep: r.cep,
    }
}

/// Os itens: as empresas (só clientes ou todas) e, com `campanha_id`, os contatos dela.
async fn itens(db: &Db, todas: bool, campanha_id: Option<i64>) -> Resultado<Vec<Item>> {
    let mut l: Vec<Item> = Locais::empresas(db, todas)
        .await?
        .into_iter()
        .map(|e| {
            let rota = format!("/empresas/{}", e.id);
            item(e, "empresa", rota)
        })
        .collect();
    if let Some(c) = campanha_id {
        l.extend(Locais::leads(db, c).await?.into_iter().map(|e| {
            let rota = format!("/leads/{}", e.id);
            item(e, "campanha", rota)
        }));
    }
    Ok(l)
}

/// O mapa: os pontos, os sem endereço e quantos faltam procurar.
pub async fn mapa(db: &Db, todas: bool, campanha_id: Option<i64>) -> Resultado<Mapa> {
    let l = itens(db, todas, campanha_id).await?;
    Ok(eng_geo::montar(&l, &Locais::guardados(db).await?))
}

/// Procura até `limite` endereços que faltam (um por segundo, como pede o Nominatim) e guarda.
/// Sem internet, para no primeiro erro e diz qual.
pub async fn localizar(
    db: &Db,
    todas: bool,
    campanha_id: Option<i64>,
    limite: usize,
) -> Resultado<LocalizadosCrm> {
    let l = itens(db, todas, campanha_id).await?;
    let guardado = Locais::guardados(db).await?;
    let fila = eng_geo::pendentes(&l, &guardado, limite);
    let http = eng_geo::cliente_http("Eng CRM")?;
    let mut achados = 0;
    for (n, (chave, it)) in fila.iter().enumerate() {
        if n > 0 {
            tokio::time::sleep(eng_geo::PAUSA).await;
        }
        let p = eng_geo::localizar(&http, &it.endereco()).await?;
        achados += usize::from(p.is_some());
        Locais::guardar(db, chave, p.map(|p| (p.lat, p.lon))).await?;
    }
    let total = eng_geo::pendentes(&l, &guardado, usize::MAX).len();
    Ok(LocalizadosCrm {
        procurados: fila.len(),
        achados,
        faltam: total - fila.len(),
    })
}
