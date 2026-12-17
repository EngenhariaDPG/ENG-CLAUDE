//! Testes do JF Obras com o `cno.zip` de exemplo (dados fictícios) e um banco SQLite numa pasta temporária: a
//! leitura das cidades escolhidas, as obras novas e as que sumiram, o centro da cidade, as marcações e as rotas.

use crate::atualizar;
use crate::comandos::{registro, Dados};
use crate::modelo::{Cidade, Config, Partida};
use eng_cno::exemplo::{gravar, obras_padrao, ObraExemplo};
use eng_cno::Situacao;
use eng_plataforma::tarefa::Trabalho;
use serde_json::{json, Value};

/// Chama um comando pelo nome, como a tela.
async fn chamar(d: &Dados, cmd: &str, args: Value) -> Value {
    registro()
        .chamar(d, cmd, args)
        .unwrap_or_else(|| panic!("comando {cmd} não existe"))
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

/// Juiz de Fora, obras ativas e paralisadas, saindo do centro.
fn config() -> Config {
    Config {
        cidades: vec![Cidade {
            cidade: "Juiz de Fora".into(),
            uf: "mg".into(),
        }],
        situacoes: vec![Situacao::Ativa, Situacao::Paralisada],
        inicio_desde: None,
        partida: Some(Partida {
            nome: "Escritório".into(),
            lat: -21.7613,
            lon: -43.35,
        }),
        token: String::new(),
        faixas: crate::modelo::faixas_padrao(),
    }
    .conferir()
    .unwrap()
}

/// Grava o zip, lê as cidades da configuração e guarda (sem baixar e sem o OpenStreetMap).
fn carregar(d: &Dados, pasta: &std::path::Path, obras: &[ObraExemplo]) -> (usize, usize) {
    let zip = pasta.join("cno.zip");
    gravar(&zip, obras).unwrap();
    let (lidas, cnaes) =
        atualizar::ler(&zip, &d.banco.config().unwrap(), &Trabalho::default()).unwrap();
    let r = d
        .banco
        .gravar_obras(&lidas, &cnaes, eng_plataforma::tempo::agora())
        .unwrap();
    atualizar::centro_da_cidade(&d.banco).unwrap();
    r
}

#[tokio::test]
async fn base_marcacoes_e_rotas() {
    let pasta = tempfile::tempdir().unwrap();
    let d = Dados::abrir(&pasta.path().join("dados")).unwrap();
    chamar(&d, "config_salvar", json!({"config": config()})).await;
    // só as 3 de Juiz de Fora ativas ou paralisadas (BH e a encerrada ficam de fora); na 1ª carga nada é "novo"
    assert_eq!(carregar(&d, pasta.path(), &obras_padrao()), (3, 0));
    let l = chamar(&d, "obras_listar", json!({})).await;
    assert_eq!(l["obras"].as_array().unwrap().len(), 3);
    assert!(l["obras"]
        .as_array()
        .unwrap()
        .iter()
        .all(|o| o["nova"] == false && o["aproximado"] == true));
    assert!(
        l["obras"][0]["lat"]
            .as_f64()
            .is_some_and(|x| (x + 21.76).abs() < 0.2),
        "centro de Juiz de Fora"
    );
    // 2ª carga: uma obra nova e uma que sumiu (a casa saiu)
    let mut obras: Vec<ObraExemplo> = obras_padrao()
        .into_iter()
        .filter(|o| o.cno != "900000000003")
        .collect();
    obras.push(ObraExemplo {
        cno: "900000000009",
        nome: "RESIDENCIAL NOVO EXEMPLO",
        ..obras[0].clone()
    });
    assert_eq!(carregar(&d, pasta.path(), &obras), (3, 1));
    let novas = chamar(&d, "obras_listar", json!({"filtro": "novas"})).await;
    assert_eq!(novas["obras"][0]["cno"], "900000000009");
    let sumidas = chamar(&d, "obras_listar", json!({"filtro": "sumidas"})).await;
    assert_eq!(sumidas["obras"][0]["cno"], "900000000003");
    marcacoes(&d).await;
    rotas(&d).await;
}

/// Visita (a data vem de hoje), interesse e descarte com o motivo; a busca acha sem acento.
async fn marcacoes(d: &Dados) {
    let o = chamar(d, "obra_marcar", json!({"cno": "900000000001", "marcacao": {"visitada": true, "anotacao": " Falar com o mestre de obras "}})).await;
    assert_eq!(
        o["marcacao"]["data_visita"],
        eng_plataforma::tempo::hoje().to_string()
    );
    assert_eq!(o["marcacao"]["anotacao"], "Falar com o mestre de obras");
    chamar(d, "obra_marcar", json!({"cno": "900000000002", "marcacao": {"visitada": false, "interesse": "descartada", "motivo": "Obra parada"}})).await;
    let l = chamar(d, "obras_listar", json!({"filtro": "nao_visitadas"})).await;
    assert_eq!(
        l["obras"].as_array().unwrap().len(),
        1,
        "a visitada e a descartada saem: {l}"
    );
    let n = |f: &str| {
        l["contagens"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["filtro"] == f)
            .unwrap()["n"]
            .clone()
    };
    assert_eq!(
        (n("todas"), n("visitadas"), n("descartadas"), n("sumidas")),
        (json!(3), json!(1), json!(1), json!(1))
    );
    let b = chamar(d, "obras_listar", json!({"busca": "edifício"})).await;
    assert_eq!(b["obras"][0]["cno"], "900000000002");
    // a data no futuro é recusada
    let futuro = (eng_plataforma::tempo::hoje() + chrono::Duration::days(3)).to_string();
    let r = registro()
        .chamar(
            d,
            "obra_marcar",
            json!({"cno": "900000000001", "marcacao": {"visitada": true, "data_visita": futuro}}),
        )
        .unwrap()
        .await;
    assert!(r.is_err());
}

/// A rota: ordem a partir do escritório, trechos do Maps, apagar.
async fn rotas(d: &Dados) {
    chamar(
        d,
        "obra_acertar_ponto",
        json!({"cno": "900000000002", "lat": -21.70, "lon": -43.35}),
    )
    .await;
    chamar(
        d,
        "obra_acertar_ponto",
        json!({"cno": "900000000001", "lat": -21.75, "lon": -43.35}),
    )
    .await;
    let r = chamar(d, "rota_salvar", json!({"rota": {"id": 0, "nome": "Terça", "obras": ["900000000002", "900000000001"]}, "ordenar": true})).await;
    assert_eq!(
        r["rota"]["obras"],
        json!(["900000000001", "900000000002"]),
        "a mais perto do escritório primeiro"
    );
    assert_eq!(r["trechos"].as_array().unwrap().len(), 1);
    assert!(r["trechos"][0]["url"]
        .as_str()
        .unwrap()
        .contains("origin=-21.761300,-43.350000"));
    assert!(r["km_linha_reta"].as_f64().unwrap() > 6.0);
    let id = r["rota"]["id"].as_i64().unwrap();
    assert_eq!(
        chamar(d, "rotas_listar", json!({}))
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );
    chamar(d, "rota_apagar", json!({"id": id})).await;
    assert!(registro()
        .chamar(d, "rota_abrir", json!({"id": id}))
        .unwrap()
        .await
        .is_err());
    // rota sem nome é recusada
    assert!(registro()
        .chamar(
            d,
            "rota_salvar",
            json!({"rota": {"id": 0, "nome": "", "obras": ["900000000001"]}})
        )
        .unwrap()
        .await
        .is_err());
}

/// O recorte por área e as ordens: pequena (300 m²), média (1.500 m²) e grande (8.000 m²); a sem área sai do recorte.
#[tokio::test]
async fn area_e_ordem() {
    let pasta = tempfile::tempdir().unwrap();
    let d = Dados::abrir(&pasta.path().join("dados")).unwrap();
    chamar(&d, "config_salvar", json!({"config": config()})).await;
    let base = obras_padrao()[0].clone();
    let obras = vec![
        ObraExemplo {
            cno: "900000000011",
            nome: "PEQUENA",
            area: "300",
            empresa: "B CONSTRUTORA",
            ..base.clone()
        },
        ObraExemplo {
            cno: "900000000012",
            nome: "MEDIA",
            area: "1500.5",
            empresa: "A CONSTRUTORA",
            ..base.clone()
        },
        ObraExemplo {
            cno: "900000000013",
            nome: "GRANDE",
            area: "8000",
            empresa: "C CONSTRUTORA",
            ..base.clone()
        },
        ObraExemplo {
            cno: "900000000014",
            nome: "SEM AREA",
            area: "",
            cnpj: "",
            empresa: "",
            ..base
        },
    ];
    carregar(&d, pasta.path(), &obras);
    let cnos = |v: &Value| -> Vec<String> {
        v["obras"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["nome"].as_str().unwrap().to_string())
            .collect()
    };
    let maior = chamar(&d, "obras_listar", json!({"ordem": "maior_area"})).await;
    assert_eq!(cnos(&maior), ["GRANDE", "MEDIA", "PEQUENA", "SEM AREA"]);
    let menor = chamar(&d, "obras_listar", json!({"ordem": "menor_area"})).await;
    assert_eq!(cnos(&menor), ["PEQUENA", "MEDIA", "GRANDE", "SEM AREA"]);
    let por_construtora = chamar(&d, "obras_listar", json!({"ordem": "construtora"})).await;
    assert_eq!(cnos(&por_construtora)[0], "MEDIA");
    // a faixa média (acima de 500 até 2.000) e o recorte livre (acima de 1.000)
    let media = chamar(
        &d,
        "obras_listar",
        json!({"area": {"acima_de": 500.0, "ate": 2000.0}}),
    )
    .await;
    assert_eq!(cnos(&media), ["MEDIA"]);
    assert_eq!(media["contagens"][0]["n"], 1, "as abas contam só o recorte");
    let acima = chamar(
        &d,
        "obras_listar",
        json!({"area": {"acima_de": 1000.0}, "ordem": "menor_area"}),
    )
    .await;
    assert_eq!(cnos(&acima), ["MEDIA", "GRANDE"]);
    // pessoa física (a obra sem CNPJ) e jurídica, no filtro e na ordem
    let pf = chamar(&d, "obras_listar", json!({"pessoa": "fisica"})).await;
    assert_eq!(cnos(&pf), ["SEM AREA"]);
    assert_eq!(
        chamar(&d, "obras_listar", json!({"pessoa": "juridica"})).await["obras"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let pf_primeiro = chamar(&d, "obras_listar", json!({"ordem": "fisica_primeiro"})).await;
    assert_eq!(cnos(&pf_primeiro)[0], "SEM AREA");
}

/// As faixas de área da configuração: a padrão (três) e a recusa de limites fora de ordem.
#[tokio::test]
async fn faixas_da_config() {
    let pasta = tempfile::tempdir().unwrap();
    let d = Dados::abrir(&pasta.path().join("dados")).unwrap();
    let cfg = chamar(&d, "config_ler", json!({})).await;
    assert_eq!(cfg["faixas"].as_array().unwrap().len(), 3);
    let mut errada = config();
    use eng_plataforma::faixas::faixa;
    errada.faixas = vec![
        faixa("A", Some(900.0)),
        faixa("B", Some(100.0)),
        faixa("C", None),
    ];
    assert!(registro()
        .chamar(&d, "config_salvar", json!({"config": errada}))
        .unwrap()
        .await
        .is_err());
}

/// Os tipos da tela em dia. Para regravar: `ENG_GERAR_TIPOS=1 cargo test -p eng-obras tipos_da_tela`.
#[test]
fn tipos_da_tela() {
    let ts = registro()
        .gerar_typescript()
        .replace("eng-core", "eng-obras")
        .replace(
            "-p eng-obras tipos_das_telas_em_dia",
            "-p eng-obras tipos_da_tela",
        );
    let arquivo =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/src/obras/gerado/api.ts");
    if std::env::var_os("ENG_GERAR_TIPOS").is_some() {
        std::fs::create_dir_all(arquivo.parent().unwrap()).unwrap();
        std::fs::write(&arquivo, &ts).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&arquivo).unwrap_or_default(),
        ts,
        "rode com ENG_GERAR_TIPOS=1"
    );
}
