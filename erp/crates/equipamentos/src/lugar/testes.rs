//! Os testes do lugar da obra e do Raio-X da obra (fase 22). Sem internet: as respostas das fontes são cópias
//! reduzidas das respostas reais (o formato), com dados de exemplo; o ponto é o centro de uma cidade, não uma obra.

use super::fontes::*;
use super::fornecedores::{self, anos_do_aviso};
use super::raio_x::{evidencias, por_regras, Material, PendenciaAberta};
use super::*;
use crate::cno::NoCno;
use crate::obras::{ObraCompleta, ResumoObra};
use crate::servico::ResumoEquipamento;
use serde_json::json;

fn data(t: &str) -> NaiveDate {
    NaiveDate::parse_from_str(t, "%Y-%m-%d").unwrap()
}

/// A lista das versões do arquivo do Esri, no formato do `waybackconfig.json`.
fn versoes_exemplo() -> Value {
    let item = |d: &str, m: &str| json!({"itemTitle": format!("World Imagery (Wayback {d})"), "metadataLayerUrl": format!("https://exemplo/{m}/MapServer")});
    json!({
        "10": item("2014-02-20", "M2014a"),
        "200": item("2014-06-11", "M2014b"),
        "3": item("2015-01-21", "M2015"),
        "77": item("2026-01-29", "M2026a"),
        "3692": item("2026-11-18", "M2026b"),
        "999": {"itemTitle": "sem data"}
    })
}

use serde_json::Value;

#[test]
fn f22_r04_versoes_em_ordem_e_uma_por_ano() {
    let v = ler_versoes(&versoes_exemplo());
    assert_eq!(
        v.iter().map(|x| x.numero).collect::<Vec<_>>(),
        [10, 200, 3, 77, 3692],
        "a versão sem data fica fora"
    );
    assert_eq!(v[4].metadados, "https://exemplo/M2026b/MapServer");
    let a = amostra_por_ano(&v);
    // a primeira de cada ano e a última de todas (a mais nova, mesmo que o ano já tenha entrado)
    assert_eq!(
        a.iter().map(|x| x.numero).collect::<Vec<_>>(),
        [10, 3, 77, 3692]
    );
}

/// A resposta de uma camada de metadados com uma foto.
fn resposta_foto(ms: i64, res: f64) -> Value {
    json!({"features": [{"attributes": {"SRC_DATE2": ms, "SRC_RES": res, "SRC_ACC": 8.47, "NICE_NAME": "Vivid Advanced", "NICE_DESC": "Vantor"}}]})
}

#[test]
fn f22_r02_data_da_foto_do_esri() {
    // 1747785600000 ms = 21/05/2025
    let f = ler_foto(&resposta_foto(1_747_785_600_000, 0.34))
        .unwrap()
        .unwrap();
    assert_eq!(f.data, Some(data("2025-05-21")));
    assert_eq!(f.resolucao_m, Some(0.34));
    assert_eq!(f.origem.as_deref(), Some("Vantor"));
    assert_eq!(f.produto.as_deref(), Some("Vivid Advanced"));
    // a camada sem foto no ponto: nada; o erro do serviço: erro com o texto dele
    assert_eq!(ler_foto(&json!({"features": []})).unwrap(), None);
    assert!(
        ler_foto(&json!({"error": {"code": 404, "message": "não achado"}}))
            .unwrap_err()
            .to_string()
            .contains("não achado")
    );
}

#[test]
fn f22_r04_uma_foto_por_data_da_mais_nova() {
    let foto = |d: &str, v: i64| FotoSatelite {
        data: Some(data(d)),
        versao: Some(v),
        ..Default::default()
    };
    let l = uma_por_data(vec![
        foto("2017-07-30", 6036),
        foto("2017-07-30", 23001), // a mesma foto noutra versão: fica a primeira
        foto("2020-06-01", 1049),
        FotoSatelite::default(), // sem data: fora
        foto("2025-05-21", 22252),
    ]);
    assert_eq!(
        l.iter().map(|f| f.versao.unwrap()).collect::<Vec<_>>(),
        [22252, 1049, 6036]
    );
}

#[test]
fn f22_r05_ibge_altitude_e_endereco() {
    let m = ler_municipio(&json!({
        "id": 3100000, "nome": "Cidade Exemplo",
        "microrregiao": {"nome": "Micro", "mesorregiao": {"nome": "Zona Exemplo", "UF": {"sigla": "MG"}}},
        "regiao-imediata": {"nome": "Imediata Exemplo"}
    }))
    .unwrap();
    assert_eq!(
        (m.codigo, m.nome.as_str(), m.uf.as_deref()),
        (3100000, "Cidade Exemplo", Some("MG"))
    );
    assert_eq!(m.mesorregiao.as_deref(), Some("Zona Exemplo"));
    let pop = json!([{"resultados": [{"series": [{"serie": {"2022": "540756"}}]}]}]);
    assert_eq!(ler_populacao(&pop), Some(540_756));
    assert_eq!(
        ler_altitude(&json!({"results": [{"elevation": 694.0}]})),
        Some(694.0)
    );
    assert_eq!(
        ler_endereco(&json!({"display_name": "Rua Exemplo, Centro"})).as_deref(),
        Some("Rua Exemplo, Centro")
    );
    assert_eq!(ler_altitude(&json!({"results": []})), None);
}

#[test]
fn f22_r03_fornecedores_e_chaves() {
    let mut cfg = ConfigMapas::default();
    assert_eq!(
        cfg.fornecedor, "esri",
        "o padrão é o Esri, que funciona sem chave"
    );
    assert!(fornecedores::esri(&cfg)
        .url
        .starts_with("https://server.arcgisonline.com/"));
    assert!(fornecedores::mapbox(&cfg)
        .unwrap_err()
        .to_string()
        .contains("precisa de uma chave"));
    // grava: a chave nova entra, a `None` fica, a vazia apaga
    mudar_config(
        &mut cfg,
        "mapbox",
        &[
            ("mapbox".into(), Some(" pk.exemplo ".into())),
            ("esri".into(), Some("chave-esri".into())),
        ],
    )
    .unwrap();
    assert_eq!(
        (cfg.fornecedor.as_str(), cfg.mapbox_chave.as_str()),
        ("mapbox", "pk.exemplo")
    );
    assert!(
        fornecedores::esri(&cfg)
            .url
            .contains("ibasemaps-api.arcgis.com")
            && fornecedores::esri(&cfg).url.ends_with("token=chave-esri")
    );
    assert!(fornecedores::mapbox(&cfg)
        .unwrap()
        .url
        .ends_with("access_token=pk.exemplo"));
    mudar_config(
        &mut cfg,
        "esri",
        &[
            ("mapbox".into(), None),
            ("esri".into(), Some(String::new())),
        ],
    )
    .unwrap();
    assert_eq!(
        (cfg.mapbox_chave.as_str(), cfg.esri_chave.as_str()),
        ("pk.exemplo", "")
    );
    assert!(
        mudar_config(&mut cfg, "bing", &[]).is_err(),
        "o Bing gratuito acabou: não é fornecedor"
    );
    // a tela recebe só se cada chave existe
    let t = config_para_tela(&cfg);
    assert_eq!(
        t.fornecedores
            .iter()
            .map(|f| (f.codigo.as_str(), f.tem_chave, f.chave_obrigatoria))
            .collect::<Vec<_>>(),
        [
            ("esri", false, false),
            ("mapbox", true, true),
            ("google", false, true)
        ]
    );
    assert!(
        !serde_json::to_string(&t).unwrap().contains("pk.exemplo"),
        "a chave não vai para a tela"
    );
    // a versão antiga do Esri vai no endereço
    assert!(fornecedores::esri_antiga(6036)
        .url
        .contains("/tile/6036/{z}/{y}/{x}"));
}

#[test]
fn f22_r02_ano_da_foto_do_google() {
    assert_eq!(
        anos_do_aviso("Imagens ©2024 Airbus, Maxar Technologies").as_deref(),
        Some("2024")
    );
    assert_eq!(
        anos_do_aviso("Imagery ©2025 Airbus, ©2023 Maxar").as_deref(),
        Some("2023, 2025")
    );
    assert_eq!(anos_do_aviso("Google"), None);
}

/// Uma obra de exemplo com um equipamento atrasado e duas pendências (uma da obra, antiga).
fn material() -> Material {
    let dados: DadosObra = serde_json::from_value(json!({
        "nome": "Residencial Exemplo", "construtora": "Construtora Exemplo", "cidade": "Cidade Exemplo", "uf": "MG",
        "cno": "900000000000", "latitude": -21.7613, "longitude": -43.35
    }))
    .unwrap();
    let eq: ResumoEquipamento = serde_json::from_value(json!({
        "id": 1, "codigo": "EQ-1", "identificacao": "Mini grua MG-01", "tipo_id": 1, "tipo_nome": "Mini grua",
        "parceiro_id": 1, "parceiro_nome": "Locadora Exemplo", "situacao": "atrasada", "arquivado": false
    }))
    .unwrap();
    let no_cno = NoCno {
        achado: Some(true),
        situacao: Some("paralisada".into()),
        ..Default::default()
    };
    Material {
        obra: ObraCompleta {
            resumo: ResumoObra {
                id: 1,
                dados,
                equipamentos: 1,
                arquivada: false,
                no_cno: Some(no_cno),
            },
            equipamentos: vec![eq],
            anteriores: vec![],
        },
        lugar: LugarDaObra {
            ponto: Some((-21.7613, -43.35)),
            foto: Some(FotoSatelite {
                data: Some(data("2023-04-14")),
                resolucao_m: Some(0.5),
                origem: Some("Maxar".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        pendencias: vec![
            PendenciaAberta {
                equipamento: "Mini grua MG-01".into(),
                texto: "Guarda-corpo solto".into(),
                aberta_em: data("2026-10-01"),
                da_obra: true,
            },
            PendenciaAberta {
                equipamento: "Mini grua MG-01".into(),
                texto: "Placa ilegível".into(),
                aberta_em: data("2026-12-01"),
                da_obra: false,
            },
        ],
        hoje: data("2026-12-12"),
    }
}

#[test]
fn f22_r06_evidencias_numeradas_com_fonte() {
    let ev = evidencias(&material());
    assert_eq!(
        ev.iter().map(|e| e.numero).collect::<Vec<_>>(),
        (1..=ev.len() as u32).collect::<Vec<_>>()
    );
    let fontes: Vec<&str> = ev.iter().map(|e| e.fonte.as_str()).collect();
    for f in ["cadastro", "cno", "satelite", "equipamentos", "pendencias"] {
        assert!(fontes.contains(&f), "falta a fonte {f}");
    }
    assert!(
        ev.iter()
            .any(|e| e.fato.contains("14/04/2023") && e.fato.contains("50 cm")),
        "a foto com a data e a resolução"
    );
    assert!(ev.iter().any(|e| e.fato.contains("paralisada")));
    assert!(ev
        .iter()
        .any(|e| e.fato.contains("Pendência da obra") && e.fato.contains("Guarda-corpo")));
}

#[test]
fn f22_r06_raio_x_por_regras() {
    let m = material();
    let r = por_regras(&m, evidencias(&m));
    assert!(
        r.resumo.contains("1 equipamento na obra")
            && r.resumo.contains("2 pendências abertas, 1 da obra."),
        "{}",
        r.resumo
    );
    let atencao = r.atencao.join(" | ");
    assert!(atencao.contains("não está ativa no CNO"), "{atencao}");
    assert!(
        atencao.contains("foto de satélite tem 44 meses"),
        "{atencao}"
    );
    assert!(
        atencao.contains("Mini grua MG-01 está atrasada"),
        "{atencao}"
    );
    assert!(
        atencao.contains("1 pendência(s) da obra abertas há mais de 30 dias"),
        "{atencao}"
    );
    assert!(
        r.atencao.iter().all(|a| a.contains("[E")),
        "cada ponto cita a evidência: {atencao}"
    );
    let perguntas = r.perguntas.join(" | ");
    assert!(
        perguntas.contains("contato no canteiro") && perguntas.contains("pendências da obra"),
        "{perguntas}"
    );
    // a pergunta do contato cita a evidência do contato, não a primeira do cadastro
    let contato = r
        .evidencias
        .iter()
        .find(|e| e.fato.contains("contato no canteiro"))
        .unwrap()
        .numero;
    assert!(
        perguntas.contains(&format!("Quem é o contato no canteiro? [E{contato}]")),
        "{perguntas}"
    );
    assert_eq!(r.aviso, None);
}

/// As fontes de verdade, pela internet (fica fora do `cargo test` comum; rode com `--ignored`): a lista do Esri, a
/// data da foto no centro de uma cidade, as fotos antigas, o IBGE e a altitude.
#[tokio::test]
#[ignore]
async fn f22_fontes_de_verdade_pela_internet() {
    let http = cliente().unwrap();
    let v = ler_versoes(
        &pedir_json(&http, "Esri", WAYBACK_CONFIG, &[])
            .await
            .unwrap(),
    );
    assert!(v.len() > 100, "{} versões", v.len());
    let (lat, lon) = (-21.7613, -43.35);
    let f = foto_na_versao(&http, v.last().unwrap(), lat, lon)
        .await
        .unwrap()
        .expect("foto no ponto");
    assert!(f.data.is_some() && f.resolucao_m.is_some(), "{f:?}");
    let amostra = amostra_por_ano(&v);
    let mut fotos = Vec::new();
    for x in amostra.iter().rev().take(4) {
        fotos.extend(foto_na_versao(&http, x, lat, lon).await.unwrap());
    }
    assert!(uma_por_data(fotos).len() >= 2, "mais de uma foto antiga");
    let m = municipio(&http, 3136702).await.unwrap().unwrap();
    assert!(m.populacao.unwrap_or(0) > 100_000, "{m:?}");
    let a = altitude(&http, lat, lon).await.unwrap().unwrap();
    assert!((500.0..1200.0).contains(&a), "{a}");
    println!(
        "foto {:?} · {} fotos antigas na amostra · {} · {a} m",
        f.data,
        amostra.len(),
        m.nome
    );
}

/// [F23-R08] [F23-R01] [F23-R02] o prédio, as obras federais e os diários entram nas evidências da obra.
#[test]
fn f23_r08_vizinhanca_nas_evidencias_da_obra() {
    let mut m = material();
    m.lugar.publicos.predio = Some(eng_fontes::predio::Predio {
        tipo: "commercial".into(),
        nome: None,
        area_m2: 812.4,
        andares: Some(6),
        contem_o_ponto: true,
        link: "https://www.openstreetmap.org/way/1".into(),
    });
    m.lugar.publicos.obras_federais = Some((
        8,
        vec![eng_fontes::obrasgov::ObraFederal {
            id: "1.31-00".into(),
            nome: "Sistema de vapor de exemplo".into(),
            situacao: Some("Em execução".into()),
            endereco: None,
            executor: None,
            fim_previsto: None,
            investimento: None,
            link: "https://exemplo".into(),
        }],
    ));
    m.lugar.publicos.diarios = Some((
        2,
        vec![eng_fontes::diarios::Mencao {
            cidade: "Cidade Exemplo".into(),
            uf: "MG".into(),
            data: Some(data("2026-11-03")),
            trecho: String::new(),
            url: "https://exemplo/d.pdf".into(),
        }],
    ));
    let ev = evidencias(&m);
    let fato = |f: &str| {
        ev.iter()
            .find(|e| e.fonte == f)
            .map(|e| e.fato.clone())
            .unwrap_or_default()
    };
    assert!(
        fato("osm").contains("812 m²")
            && fato("osm").contains("comercial")
            && fato("osm").contains("6 andar"),
        "{}",
        fato("osm")
    );
    assert!(
        fato("obrasgov").starts_with("8 obra(s) federal(is)") && fato("obrasgov").contains("vapor"),
        "{}",
        fato("obrasgov")
    );
    assert!(
        fato("diarios").contains("03/11/2026"),
        "{}",
        fato("diarios")
    );
}

/// [F24-R07] os atos do diário de Juiz de Fora que citam o CNO entram nas evidências; só obras de JF consultam.
#[test]
fn f24_r07_diario_de_juiz_de_fora_na_obra() {
    use super::vizinhanca::eh_juiz_de_fora;
    assert!(
        eh_juiz_de_fora(" juiz de fora ")
            && eh_juiz_de_fora("JUIZ DE FORA")
            && !eh_juiz_de_fora("Matias Barbosa")
    );
    let mut m = material();
    m.lugar.publicos.atos_jf = Some(vec![eng_fontes::diario_jf::AtoJf {
        data: Some(data("2026-12-09")),
        tipo: "Alvará".into(),
        trecho: "ALVARÁ DE CONSTRUÇÃO".into(),
        url: "https://www.pjf.mg.gov.br/e_atos/e_atos_vis.php?id=1".into(),
    }]);
    let ev = evidencias(&m);
    let f = ev
        .iter()
        .find(|e| e.fonte == "diario_jf")
        .map(|e| e.fato.clone())
        .unwrap_or_default();
    assert_eq!(f, "1 ato(s) do Diário Oficial de Juiz de Fora citam o CNO; o mais novo é de 09/12/2026, Alvará.");
}
