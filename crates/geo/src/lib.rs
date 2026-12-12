//! # eng-geo
//!
//! Onde fica cada cliente, para o **mapa** do Eng CRM e do Eng ERP (pedido do Denys, CRM 2.41 / ERP
//! 1.3, ADR 0048). Duas fontes, da mais certa para a mais rápida:
//!
//! 1. **O endereço** pelo Nominatim (o buscador do OpenStreetMap, pela internet): rua, número,
//!    bairro, CEP, cidade e UF → latitude e longitude. A regra de uso dele pede no máximo um pedido
//!    por segundo e um nome de programa: quem chama espera [`PAUSA`] entre um e outro e guarda o
//!    resultado (o endereço é procurado uma vez só; a [`chave`] diz quando ele mudou).
//! 2. **O centro da cidade**, sem internet: a tabela dos 5.570 municípios do IBGE com a posição da
//!    sede (`dados/municipios.csv`, licença MIT). É o que aparece enquanto o endereço não foi
//!    procurado, ou quando não foi achado.
//!
//! O mapa (o desenho) é do front (`$lib/ui/Mapa.svelte`, Leaflet); aqui só as posições.

use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::texto::normalizar;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;
use ts_rs::TS;

/// Espera entre dois pedidos ao Nominatim (a regra dele: no máximo um por segundo).
pub const PAUSA: Duration = Duration::from_millis(1100);

/// O endereço de busca do Nominatim.
const NOMINATIM: &str = "https://nominatim.openstreetmap.org/search";

/// Quão certa é a posição.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Precisao {
    /// Achada pelo endereço (rua e número, ou o CEP).
    Endereco,
    /// O centro da cidade (o endereço ainda não foi procurado, ou não foi achado).
    Cidade,
}

/// Uma posição no mapa.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq)]
pub struct Ponto {
    /// Latitude (graus; negativa no sul).
    pub lat: f64,
    /// Longitude (graus; negativa no oeste).
    pub lon: f64,
    /// Quão certa.
    pub precisao: Precisao,
}

/// Um município da tabela: (nome, UF, latitude, longitude).
type Municipio = (String, String, f64, f64);

/// A tabela lida: pelo código IBGE e por "nome normalizado|UF" → (latitude, longitude).
type Tabela = (HashMap<i64, Municipio>, HashMap<String, (f64, f64)>);

/// A tabela dos municípios, lida uma vez: pelo código IBGE e por "nome normalizado|UF".
fn municipios() -> &'static Tabela {
    static TABELA: OnceLock<Tabela> = OnceLock::new();
    TABELA.get_or_init(|| {
        let mut por_codigo = HashMap::new();
        let mut por_nome = HashMap::new();
        for linha in include_str!("../dados/municipios.csv").lines() {
            if linha.starts_with('#') || linha.trim().is_empty() {
                continue;
            }
            let c: Vec<&str> = linha.split(';').collect();
            let (Some(cod), Some(lat), Some(lon)) = (
                c.first().and_then(|x| x.parse::<i64>().ok()),
                c.get(3).and_then(|x| x.parse::<f64>().ok()),
                c.get(4).and_then(|x| x.parse::<f64>().ok()),
            ) else {
                continue;
            };
            let (nome, uf) = (c[1].to_string(), c[2].to_string());
            por_nome.insert(format!("{}|{}", normalizar(&nome), uf), (lat, lon));
            por_codigo.insert(cod, (nome, uf, lat, lon));
        }
        (por_codigo, por_nome)
    })
}

/// O centro da cidade pelo nome e pela UF (com ou sem acento, maiúsculas ou não).
pub fn centro_da_cidade(cidade: &str, uf: &str) -> Option<Ponto> {
    let chave = format!("{}|{}", normalizar(cidade.trim()), uf.trim().to_uppercase());
    municipios().1.get(&chave).map(|&(lat, lon)| Ponto {
        lat,
        lon,
        precisao: Precisao::Cidade,
    })
}

/// O código IBGE da cidade pelo nome e pela UF (com ou sem acento, maiúsculas ou não). Usado pela ficha da obra do
/// Eng ERP (fase 22, F22-R05) para pedir ao IBGE os dados do município.
pub fn codigo_ibge(cidade: &str, uf: &str) -> Option<i64> {
    let (nome, uf) = (normalizar(cidade.trim()), uf.trim().to_uppercase());
    municipios()
        .0
        .iter()
        .find(|(_, m)| m.1 == uf && normalizar(&m.0) == nome)
        .map(|(c, _)| *c)
}

/// O centro da cidade pelo código IBGE.
pub fn centro_ibge(codigo: i64) -> Option<Ponto> {
    municipios().0.get(&codigo).map(|m| Ponto {
        lat: m.2,
        lon: m.3,
        precisao: Precisao::Cidade,
    })
}

/// Um endereço para procurar.
#[derive(Debug, Clone, Default)]
pub struct Endereco<'a> {
    /// Rua e número.
    pub logradouro: Option<&'a str>,
    /// Bairro.
    pub bairro: Option<&'a str>,
    /// Cidade.
    pub cidade: Option<&'a str>,
    /// UF.
    pub uf: Option<&'a str>,
    /// CEP (só dígitos ou com traço).
    pub cep: Option<&'a str>,
}

/// Texto aparado; vazio vira nada.
fn cheio(t: Option<&str>) -> Option<&str> {
    t.map(str::trim).filter(|x| !x.is_empty())
}

impl Endereco<'_> {
    /// Tem o mínimo para procurar (a cidade e a UF, ou o CEP).
    pub fn procuravel(&self) -> bool {
        (cheio(self.cidade).is_some() && cheio(self.uf).is_some()) || self.cep_digitos().is_some()
    }

    /// O CEP só com os 8 dígitos.
    fn cep_digitos(&self) -> Option<String> {
        let d: String = cheio(self.cep)?
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        (d.len() == 8).then_some(d)
    }
}

/// A chave do endereço (normalizada): igual = mesmo lugar, já procurado. Vazia = não dá para procurar.
pub fn chave(e: &Endereco<'_>) -> Option<String> {
    if !e.procuravel() {
        return None;
    }
    let p = |t: Option<&str>| cheio(t).map(normalizar).unwrap_or_default();
    Some(format!(
        "{}|{}|{}|{}|{}",
        p(e.logradouro),
        p(e.bairro),
        p(e.cidade),
        p(e.uf),
        e.cep_digitos().unwrap_or_default()
    ))
}

/// O cliente HTTP para o Nominatim, com o nome do programa (a regra de uso pede).
pub fn cliente_http(programa: &str) -> Resultado<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(format!(
            "{programa} (mapa de clientes; github.com/EngenhariaDPG/ENG-CLAUDE)"
        ))
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| Erro::Regra(format!("Não consegui preparar a busca de endereços: {e}")))
}

/// Uma resposta do Nominatim (só o que importa).
#[derive(Deserialize)]
struct Achado {
    lat: String,
    lon: String,
}

/// Um pedido ao Nominatim com os parâmetros dados; o primeiro achado.
async fn buscar(http: &reqwest::Client, q: &[(&str, String)]) -> Resultado<Option<(f64, f64)>> {
    let mut params: Vec<(&str, String)> = vec![
        ("format", "jsonv2".into()),
        ("limit", "1".into()),
        ("countrycodes", "br".into()),
    ];
    params.extend(q.iter().cloned());
    let r = http
        .get(NOMINATIM)
        .query(&params)
        .send()
        .await
        .map_err(|e| {
            Erro::Regra(format!(
                "Sem acesso ao buscador de endereços (internet?): {e}"
            ))
        })?;
    if r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(Erro::Regra(
            "O OpenStreetMap pediu uma pausa (muitas buscas seguidas). Tente de novo daqui a alguns minutos: \
             o que já foi achado fica guardado."
                .into(),
        ));
    }
    if !r.status().is_success() {
        return Err(Erro::Regra(format!(
            "O buscador de endereços respondeu {}",
            r.status()
        )));
    }
    let l: Vec<Achado> = r.json().await.map_err(|e| {
        Erro::Regra(format!(
            "Resposta do buscador de endereços fora do esperado: {e}"
        ))
    })?;
    Ok(l.first()
        .and_then(|a| Some((a.lat.parse().ok()?, a.lon.parse().ok()?))))
}

/// Procura o endereço: primeiro a rua com a cidade; não achando, o CEP. `None` = não achou (use o
/// centro da cidade). Faz até dois pedidos: quem chama espera [`PAUSA`] antes do próximo endereço.
pub async fn localizar(http: &reqwest::Client, e: &Endereco<'_>) -> Resultado<Option<Ponto>> {
    let ponto = |(lat, lon): (f64, f64)| Ponto {
        lat,
        lon,
        precisao: Precisao::Endereco,
    };
    if let (Some(rua), Some(cidade), Some(uf)) = (cheio(e.logradouro), cheio(e.cidade), cheio(e.uf))
    {
        let q = [
            ("street", rua.to_string()),
            ("city", cidade.to_string()),
            ("state", uf.to_string()),
        ];
        if let Some(p) = buscar(http, &q).await? {
            return Ok(Some(ponto(p)));
        }
    }
    if let Some(cep) = e.cep_digitos() {
        tokio::time::sleep(PAUSA).await; // a regra do Nominatim: um pedido por segundo
        let q = [("postalcode", format!("{}-{}", &cep[..5], &cep[5..]))];
        if let Some(p) = buscar(http, &q).await? {
            return Ok(Some(ponto(p)));
        }
    }
    Ok(None)
}

/// Um ponto no mapa (o que a tela desenha).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct MarcadorMapa {
    /// O id do registro (cliente, fornecedor, contato da campanha).
    pub id: i64,
    /// O nome.
    pub nome: String,
    /// Cidade/UF e o que mais ajudar ("Juiz de Fora/MG · 3 projetos").
    pub detalhe: String,
    /// O grupo, para a cor e o filtro (`cliente`, `fornecedor`, `campanha`…).
    pub grupo: String,
    /// A tela que abre ao clicar ("/clientes/12").
    pub rota: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Achado pelo endereço ou só o centro da cidade.
    pub precisao: Precisao,
}

/// O mapa pronto: os pontos e o que ficou de fora.
#[derive(Debug, Clone, Serialize, TS, PartialEq, Default)]
pub struct Mapa {
    /// Os pontos.
    pub marcadores: Vec<MarcadorMapa>,
    /// Sem cidade/UF nem CEP: não dá para pôr no mapa.
    pub sem_endereco: Vec<String>,
    /// Endereços ainda não procurados (aparecem no centro da cidade até lá).
    pub a_procurar: usize,
}

/// Um registro para o mapa, com o endereço dele.
#[derive(Debug, Clone, Default)]
pub struct Item {
    /// Id.
    pub id: i64,
    /// Nome.
    pub nome: String,
    /// Detalhe além da cidade (pode ser vazio).
    pub extra: String,
    /// Grupo (cor e filtro).
    pub grupo: String,
    /// A tela que abre.
    pub rota: String,
    /// Rua e número.
    pub logradouro: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// CEP.
    pub cep: Option<String>,
}

impl Item {
    /// O endereço emprestado (para a chave e a busca).
    pub fn endereco(&self) -> Endereco<'_> {
        Endereco {
            logradouro: self.logradouro.as_deref(),
            bairro: self.bairro.as_deref(),
            cidade: self.cidade.as_deref(),
            uf: self.uf.as_deref(),
            cep: self.cep.as_deref(),
        }
    }
}

/// Monta o mapa: a posição guardada do endereço (`guardado`: chave → achado ou não) ou, sem ela,
/// o centro da cidade.
pub fn montar(itens: &[Item], guardado: &HashMap<String, Option<(f64, f64)>>) -> Mapa {
    let mut m = Mapa::default();
    for i in itens {
        let Some(chave) = chave(&i.endereco()) else {
            m.sem_endereco.push(i.nome.clone());
            continue;
        };
        let achado = guardado.get(&chave);
        if achado.is_none() {
            m.a_procurar += 1;
        }
        let cidade = || centro_da_cidade(i.cidade.as_deref()?, i.uf.as_deref()?);
        let ponto = match achado {
            Some(Some((lat, lon))) => Some(Ponto {
                lat: *lat,
                lon: *lon,
                precisao: Precisao::Endereco,
            }),
            _ => cidade(),
        };
        let Some(p) = ponto else {
            m.sem_endereco.push(i.nome.clone());
            continue;
        };
        let lugar = match (i.cidade.as_deref(), i.uf.as_deref()) {
            (Some(c), Some(u)) => format!("{c}/{u}"),
            _ => String::new(),
        };
        m.marcadores.push(MarcadorMapa {
            id: i.id,
            nome: i.nome.clone(),
            detalhe: [lugar, i.extra.clone()]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
            grupo: i.grupo.clone(),
            rota: i.rota.clone(),
            lat: p.lat,
            lon: p.lon,
            precisao: p.precisao,
        });
    }
    m
}

/// Os endereços ainda não procurados (sem repetir), até `limite`.
pub fn pendentes(
    itens: &[Item],
    guardado: &HashMap<String, Option<(f64, f64)>>,
    limite: usize,
) -> Vec<(String, Item)> {
    let mut vistos = std::collections::HashSet::new();
    itens
        .iter()
        .filter_map(|i| chave(&i.endereco()).map(|c| (c, i.clone())))
        .filter(|(c, _)| !guardado.contains_key(c) && vistos.insert(c.clone()))
        .take(limite)
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn centro_das_cidades() {
        let jf = centro_da_cidade("juiz de fora", "mg").unwrap();
        assert!((jf.lat + 21.76).abs() < 0.05 && (jf.lon + 43.34).abs() < 0.05);
        assert_eq!(jf.precisao, Precisao::Cidade);
        assert_eq!(centro_da_cidade("São Paulo", "SP"), centro_ibge(3550308));
        assert!(
            centro_da_cidade("Juiz de Fora", "SP").is_none(),
            "a UF conta"
        );
        assert!(municipios().0.len() >= 5570);
    }

    #[test]
    fn chave_do_endereco() {
        let e = Endereco {
            logradouro: Some(" Rua Halfeld, 100 "),
            cidade: Some("Juiz de Fora"),
            uf: Some("MG"),
            cep: Some("36010-000"),
            ..Default::default()
        };
        assert_eq!(
            chave(&e).as_deref(),
            Some("rua halfeld, 100||juiz de fora|mg|36010000")
        );
        assert!(
            chave(&Endereco {
                cidade: Some("Juiz de Fora"),
                ..Default::default()
            })
            .is_none(),
            "sem UF nem CEP"
        );
        assert!(Endereco {
            cep: Some("36010000"),
            ..Default::default()
        }
        .procuravel());
    }

    #[test]
    fn mapa_com_e_sem_endereco_achado() {
        let item = |id, cidade: &str, rua: Option<&str>| Item {
            id,
            nome: format!("Cliente {id}"),
            grupo: "cliente".into(),
            rota: format!("/clientes/{id}"),
            logradouro: rua.map(String::from),
            cidade: Some(cidade.into()),
            uf: Some("MG".into()),
            ..Default::default()
        };
        let itens = vec![
            item(1, "Juiz de Fora", Some("Rua A, 1")),
            item(2, "Juiz de Fora", Some("Rua A, 1")),
            item(3, "Lugar Nenhum", None),
            item(4, "", None),
        ];
        let mut g = HashMap::new();
        let m = montar(&itens, &g);
        assert_eq!(
            (m.marcadores.len(), m.a_procurar, m.sem_endereco.len()),
            (2, 3, 2)
        );
        assert_eq!(
            pendentes(&itens, &g, 10).len(),
            2,
            "o mesmo endereço é procurado uma vez"
        );
        g.insert(chave(&itens[0].endereco()).unwrap(), Some((-21.7, -43.3)));
        let m = montar(&itens, &g);
        assert_eq!(
            (m.marcadores[0].precisao, m.marcadores[0].lat),
            (Precisao::Endereco, -21.7)
        );
        assert_eq!(m.marcadores[0].detalhe, "Juiz de Fora/MG");
    }
}
