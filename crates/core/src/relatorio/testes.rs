//! Os testes puros do relatório de funcionamento (os com banco estão em `crates/core/tests/relatorio_fase26.rs`).

use super::*;

/// [F26-R01] O resumo conta as falhas e as atenções, e o Markdown põe os problemas no topo.
#[test]
fn f26_r01_resumo_e_markdown() {
    let r = juntar(
        "2.54.0",
        false,
        3.0,
        vec![
            secao("A", "primeira", vec![item("um", "ok", "1", ""), item("dois", "falha", "0", "quebrou")]),
            secao("B", "segunda", vec![item("três", "atencao", "velha", "há 90 dias"), item("quatro", "info", "x", "")]),
        ],
    );
    assert_eq!((r.falhas, r.atencoes), (1, 1));
    let md = markdown(&r);
    assert!(md.contains("**1 falha(s)** e **1 atenção(ões)**"));
    let topo = md.find("## O que precisa de atenção").unwrap();
    assert!(topo < md.find("## A").unwrap());
    assert!(md.contains("- **FALHA** — A › dois: 0 (quebrou)"));
    assert!(md.contains("| ATENÇÃO | três | velha | há 90 dias |"));
}

/// [F26-R01] O arquivo vai para a pasta com o nome da data.
#[test]
fn f26_r01_gravar() {
    let pasta = std::env::temp_dir().join(format!("eng-relatorio-{}", std::process::id()));
    let r = juntar("2.54.0", true, 1.0, vec![secao("A", "x", vec![item("um", "ok", "1", "")])]);
    let arq = gravar(&pasta, &r).unwrap();
    let nome = arq.file_name().unwrap().to_string_lossy().to_string();
    assert!(nome.starts_with("relatorio-funcionamento-") && nome.ends_with(".md"));
    assert!(std::fs::read_to_string(&arq).unwrap().contains("Teste ao vivo das fontes: sim"));
    let _ = std::fs::remove_dir_all(pasta);
}

/// [F26-R05] A mensagem perde o CNPJ, o telefone e a consulta dos endereços, mas fica legível.
#[test]
fn f26_r05_sem_identificacao() {
    assert_eq!(
        sem_identificacao("CNPJ 12.345.678/0001-90 respondeu 404"),
        "CNPJ # respondeu 404"
    );
    assert_eq!(sem_identificacao("ligue (32) 99876-5432 já"), "ligue # já");
    assert_eq!(
        sem_identificacao("erro em https://x.gov.br/api?q=PADARIA BOA: 500"),
        "erro em https://x.gov.br/api?… BOA: 500"
    );
    assert_eq!(sem_identificacao("HTTP 429 em 2026"), "HTTP 429 em 2026");
    assert_eq!(sem_identificacao("sem acesso (internet?): erro"), "sem acesso (internet?): erro");
    assert_eq!(sem_identificacao(&"a".repeat(300)).chars().count(), 221);
}

/// [F26-R05] Os números do relatório em português.
#[test]
fn f26_r05_numeros() {
    assert_eq!(milhar(4_512_330), "4.512.330");
    assert_eq!(milhar(999), "999");
    assert_eq!(porcento(1, 8), "12,5%");
    assert_eq!(porcento(1, 0), "—");
    assert_eq!(tamanho(1_800_000_000), "1,8 GB");
}

/// [F26-R05] O placar por fonte: falha com mais da metade ruim, atenção com alguma falha, ok sem falha.
#[test]
fn f26_r05_placar_por_fonte() {
    use super::repositorio::{FalhaComum, UsoDaFonte};
    let u = |f: &str, s: &str, n: i64| UsoDaFonte { fonte: f.into(), situacao: s.into(), vezes: n };
    let uso = vec![
        u("bndes", "falhou", 6),
        u("bndes", "ok", 2),
        u("djen", "ok", 9),
        u("djen", "falhou", 1),
        u("pgfn", "nada", 5),
        u("redes", "pulado", 4),
    ];
    let falhas = vec![FalhaComum { fonte: "bndes".into(), detalhe: "BNDES respondeu 503".into(), vezes: 6 }];
    let itens = uso::itens_por_fonte(&uso, &falhas);
    let estado = |f: &str| itens.iter().find(|i| i.nome.contains(&format!("[{f}]"))).unwrap().estado.clone();
    assert_eq!(estado("bndes"), "falha");
    assert_eq!(estado("djen"), "atencao");
    assert_eq!(estado("pgfn"), "ok");
    assert_eq!(estado("redes"), "info");
    assert!(itens[0].detalhe.contains("BNDES respondeu 503"));
}

/// [F26-R02] As integrações nunca mostram a chave: só "configurada" ou "falta".
#[test]
fn f26_r02_chaves_nunca_aparecem() {
    let mut cfg = eng_sistema::config::Config::default();
    cfg.validacao.transparencia_chave = "CHAVE-SECRETA-123".into();
    cfg.validacao.maps_chave = "AIzaSECRETA".into();
    cfg.integracao.chave = "INTEGRA-SECRETA".into();
    cfg.email.senha_app = "senha secreta".into();
    let itens = programa::itens_das_integracoes(&cfg);
    let texto = format!("{itens:?}");
    for segredo in ["CHAVE-SECRETA", "AIzaSECRETA", "INTEGRA-SECRETA", "senha secreta"] {
        assert!(!texto.contains(segredo), "{segredo} apareceu");
    }
    let transp = itens.iter().find(|i| i.nome.contains("Transparência")).unwrap();
    assert_eq!((transp.estado.as_str(), transp.valor.as_str()), ("ok", "configurada"));
}

/// [F26-R06] O CNPJ de teste: o digitado com 14 algarismos, ou a CEMIG.
#[test]
fn f26_r06_cnpj_de_teste() {
    assert_eq!(ao_vivo::cnpj_de_teste(Some("11.222.333/0001-81")), "11222333000181");
    assert_eq!(ao_vivo::cnpj_de_teste(Some("123")), ao_vivo::CNPJ_PADRAO);
    assert_eq!(ao_vivo::cnpj_de_teste(None), ao_vivo::CNPJ_PADRAO);
}

/// [F26-R06] O nome da empresa digitada some do detalhe; o da CEMIG fica.
#[test]
fn f26_r06_sem_o_nome_do_cliente() {
    let alvo = |cnpj: &str| eng_prospeccao::dossie::Alvo {
        nome: "Padaria Boa".into(),
        razao_social: "PADARIA BOA LTDA".into(),
        cnpj: Some(cnpj.into()),
        ..Default::default()
    };
    assert_eq!(
        ao_vivo::sem_o_nome("Achei PADARIA BOA LTDA no diário de padaria boa", &alvo("11222333000181")),
        "Achei [empresa de teste] no diário de [empresa de teste]"
    );
    assert_eq!(ao_vivo::sem_o_nome("Achei Padaria Boa", &alvo(ao_vivo::CNPJ_PADRAO)), "Achei Padaria Boa");
}
