//! Testes das campanhas (sem banco).

use super::*;
use eng_plataforma::Estado;

#[test]
fn transicoes_do_lead() {
    use EtapaLead::*;
    assert!(Novo.conferir(Pesquisando).is_ok());
    assert!(Pesquisando.conferir(Mensagens).is_ok());
    assert!(Mensagens.conferir(Aprovado).is_ok());
    assert!(Aprovado.conferir(Contatado).is_ok());
    assert!(Contatado.conferir(Convertido).is_ok());
    assert!(
        Novo.conferir(Convertido).is_ok(),
        "contato direto, sem pesquisa"
    );
    assert!(Convertido.conferir(Novo).is_err());
    assert!(Convertido.conferir(Descartado).is_err());
    assert!(Descartado.conferir(Novo).is_ok());
}

#[test]
fn filtros_exigem_setor_e_uf() {
    let f = Filtros {
        ufs: vec!["mg".into()],
        ..Default::default()
    };
    assert!(f.clone().normalizar().is_err());
    let f = Filtros {
        cnaes: vec![4120400, 4120400],
        ..f
    }
    .normalizar()
    .unwrap();
    assert_eq!(f.ufs, vec!["MG"]);
    assert_eq!(f.cnaes, vec![4120400]);
    let json: Filtros = serde_json::from_str(r#"{"ufs":["SP"],"cnaes":[1]}"#).unwrap();
    assert!(json.excluir_clientes && json.excluir_outras_campanhas);
}

#[test]
fn cnae_formatado_e_url() {
    assert_eq!(formatar_cnae(4120400), "4120-4/00");
    assert_eq!(formatar_cnae(111301), "0111-3/01");
    assert_eq!(codificar_url("Olá, tudo?"), "Ol%C3%A1%2C%20tudo%3F");
}
