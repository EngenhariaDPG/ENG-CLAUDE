//! Testes do núcleo pelos comandos, como as telas chamam.

use super::*;
use serde_json::json;

fn hvac(nome: &str) -> (Hvac, PathBuf) {
    let pasta = std::env::temp_dir().join(format!("hvac-api-{}-{nome}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    (Hvac::novo(pasta.clone()), pasta)
}

async fn chamar(h: &Hvac, cmd: &str, args: serde_json::Value) -> Painel {
    let v = h
        .chamar(cmd, args)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e}"));
    serde_json::from_value::<serde_json::Value>(v.clone()).unwrap();
    // o painel volta como JSON; para os testes, basta ler de novo o estado
    h.painel()
}

fn quadrado() -> serde_json::Value {
    json!([{"x": 0.0, "y": 0.0}, {"x": 4.0, "y": 0.0}, {"x": 4.0, "y": 5.0}, {"x": 0.0, "y": 5.0}])
}

#[tokio::test]
async fn criar_desfazer_refazer() {
    let (h, pasta) = hvac("desfazer");
    let p = chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala 1", "contorno": quadrado(), "tipo_uso": "escritorio"}),
    )
    .await;
    let a = &p.projeto.ambientes[0];
    assert_eq!(a.paredes.len(), 4);
    // 20 m² ÷ 10 m²/pessoa = 2 pessoas sugeridas pela regra do escritório
    assert_eq!(a.pessoas.quantidade, 2.0);
    assert!(p.resultado.ambientes[0].carga.is_some());
    assert_eq!(p.desfazer.as_deref(), Some("Criar Sala 1"));
    let p = chamar(&h, "hvac_desfazer", json!({})).await;
    assert!(p.projeto.ambientes.is_empty());
    assert_eq!(p.refazer.as_deref(), Some("Criar Sala 1"));
    let p = chamar(&h, "hvac_refazer", json!({})).await;
    assert_eq!(p.projeto.ambientes.len(), 1);
    // o projeto sem nome foi para o arquivo de recuperação
    assert!(pasta.join(ARQUIVO_RECUPERACAO).exists());
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn validacao_recusa_e_nada_muda() {
    let (h, pasta) = hvac("validacao");
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala", "contorno": quadrado()}),
    )
    .await;
    let id = h.painel().projeto.ambientes[0].id;
    let antes = h.painel().projeto;
    // janela de 3,5 m num pé-direito de 2,8 m
    let e = h
        .chamar(
            "hvac_adicionar_abertura",
            json!({"id": id, "abertura": {"parede": 0, "largura_m": 1.0, "altura_m": 3.5}}),
        )
        .await
        .unwrap_err();
    assert!(matches!(e, Erro::Validacao { .. }), "{e}");
    assert_eq!(h.painel().projeto, antes);
    // contorno de dois pontos
    assert!(h
        .chamar(
            "hvac_definir_contorno",
            json!({"id": id, "contorno": [{"x": 0, "y": 0}, {"x": 1, "y": 0}]})
        )
        .await
        .is_err());
    assert!(h.chamar("hvac_nao_existe", json!({})).await.is_err());
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn salvar_e_abrir_com_historico() {
    let (h, pasta) = hvac("salvar");
    std::fs::create_dir_all(&pasta).unwrap();
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala", "contorno": quadrado()}),
    )
    .await;
    let arquivo = pasta.join("obra");
    let p = chamar(
        &h,
        "hvac_salvar",
        json!({"caminho": arquivo.display().to_string()}),
    )
    .await;
    assert!(p.caminho.as_deref().unwrap().ends_with(".enghvac"));
    assert!(!p.alterado);
    let (h2, _) = hvac("salvar-2");
    let p2 = chamar(&h2, "hvac_abrir", json!({"caminho": p.caminho.unwrap()})).await;
    assert_eq!(p2.projeto, p.projeto);
    // o desfazer veio junto com o arquivo
    assert_eq!(p2.desfazer.as_deref(), Some("Criar Sala"));
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn parede_externa_e_janela_entram_na_carga() {
    let (h, pasta) = hvac("janela");
    chamar(
        &h,
        "hvac_criar_ambiente",
        json!({"nome": "Sala", "contorno": quadrado()}),
    )
    .await;
    let id = h.painel().projeto.ambientes[0].id;
    chamar(
        &h,
        "hvac_definir_parede",
        json!({"id": id, "indice": 2, "parede": {"tipo": "externa"}}),
    )
    .await;
    let p = chamar(&h, "hvac_adicionar_abertura", json!({"id": id, "abertura": {"parede": 2, "largura_m": 2.0, "altura_m": 1.2, "peitoril_m": 1.0}})).await;
    let c = p.resultado.ambientes[0].carga.as_ref().unwrap();
    let vidro = c
        .componentes
        .iter()
        .find(|c| c.nome == "NORTE (VIDROS)")
        .unwrap();
    assert!(vidro.maximo() > 0.0);
    let _ = std::fs::remove_dir_all(pasta);
}

#[tokio::test]
async fn cadastro_grava_em_arquivo() {
    let (h, pasta) = hvac("cadastro");
    let v = h.chamar("hvac_salvar_item", json!({"item": {"tipo": "evaporadora", "fabricante": "X", "modelo": "HW-12", "capacidade_kcal_h": 3024.0}})).await.unwrap();
    assert_eq!(v["itens"][0]["id"], 1);
    let h2 = Hvac::novo(pasta.clone());
    assert_eq!(h2.cadastro().itens.len(), 1);
    assert!(h
        .chamar("hvac_salvar_item", json!({"item": {"modelo": " "}}))
        .await
        .is_err());
    let _ = std::fs::remove_dir_all(pasta);
}
