//! O mapa dos clientes e fornecedores (ERP 1.3, ADR 0048): cada um no lugar do endereço dele. A
//! posição vem do guardado (`cadastro.local`) ou, enquanto o endereço não foi procurado, do centro
//! da cidade (`eng_geo`). "Localizar" procura os que faltam no Nominatim, um por segundo.

mod repositorio;

use eng_geo::{Item, Mapa};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;
use repositorio::Locais;
use serde::Serialize;
use ts_rs::TS;

/// O que uma rodada de "localizar" fez.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Localizados {
    /// Endereços procurados nesta rodada.
    pub procurados: usize,
    /// Deles, achados (os outros ficam no centro da cidade).
    pub achados: usize,
    /// Quantos ainda faltam procurar.
    pub faltam: usize,
}

/// Os clientes e fornecedores (não arquivados) como itens do mapa; `papel` = `cliente`,
/// `fornecedor` ou vazio (todos).
async fn itens(db: &Db, papel: Option<&str>) -> Resultado<Vec<Item>> {
    Ok(Locais::parceiros(db, papel)
        .await?
        .into_iter()
        .map(|p| Item {
            id: p.id,
            grupo: if p.cliente { "cliente" } else { "fornecedor" }.into(),
            rota: format!("/clientes/{}", p.id),
            extra: if p.cliente && p.fornecedor {
                "cliente e fornecedor".into()
            } else {
                String::new()
            },
            nome: p.nome,
            logradouro: p.endereco,
            bairro: p.bairro,
            cidade: p.cidade,
            uf: p.uf,
            cep: p.cep,
        })
        .collect())
}

/// O mapa: os pontos, os sem endereço e quantos faltam procurar.
pub async fn mapa(db: &Db, papel: Option<&str>) -> Resultado<Mapa> {
    let l = itens(db, papel).await?;
    Ok(eng_geo::montar(&l, &Locais::guardados(db).await?))
}

/// O guardado das buscas (chave do endereço → posição, ou nada se não achou). Público para o mapa dos
/// projetos (ERP 1.4), que põe cada projeto no ponto do cliente dele.
pub async fn guardados(db: &Db) -> Resultado<std::collections::HashMap<String, Option<(f64, f64)>>> {
    Locais::guardados(db).await
}

/// Procura até `limite` endereços que faltam (um por segundo, como pede o Nominatim) e guarda.
/// Sem internet, para no primeiro erro e diz qual.
pub async fn localizar(db: &Db, limite: usize, programa: &str) -> Resultado<Localizados> {
    let l = itens(db, None).await?;
    let guardado = Locais::guardados(db).await?;
    let fila = eng_geo::pendentes(&l, &guardado, limite);
    let http = eng_geo::cliente_http(programa)?;
    let mut achados = 0;
    for (n, (chave, item)) in fila.iter().enumerate() {
        if n > 0 {
            tokio::time::sleep(eng_geo::PAUSA).await;
        }
        let p = eng_geo::localizar(&http, &item.endereco()).await?;
        achados += usize::from(p.is_some());
        Locais::guardar(db, chave, p.map(|p| (p.lat, p.lon))).await?;
    }
    let total = eng_geo::pendentes(&l, &guardado, usize::MAX).len();
    Ok(Localizados {
        procurados: fila.len(),
        achados,
        faltam: total - fila.len(),
    })
}
