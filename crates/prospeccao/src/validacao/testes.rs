//! Testes das regras da validação (sem banco).

use super::*;

#[test]
fn emails() {
    assert_eq!(
        normalizar_email(" Contato@Empresa.com.br ").as_deref(),
        Some("contato@empresa.com.br")
    );
    assert!(normalizar_email("contato@empresa").is_none());
    assert!(normalizar_email("con tato@empresa.com").is_none());
    assert!(email_de_contador("fiscal@silvacontabilidade.com.br"));
    assert!(email_de_contador("escritorio.contabil@gmail.com"));
    assert!(!email_de_contador("vendas@padariaboa.com.br"));
}

#[test]
fn busca_separada_por_resultado() {
    let t = "Padaria Boa — https://padariaboa.com.br/\nLigue (31) 3333-4444\n\n\
             Padaria Boa LTDA - CNPJ — https://cnpj.biz/123\nTelefone (31) 3555-0000";
    let b = blocos_busca(t);
    assert_eq!(b.len(), 2);
    assert_eq!(tipo_resultado(&b[0].1), "busca");
    assert_eq!(tipo_resultado(&b[1].1), "diretorio");
    assert_eq!(
        tipo_resultado("https://www.instagram.com/padariaboa"),
        "rede_social"
    );
}

fn c(
    id: i64,
    tipo: &str,
    valor: &str,
    receita: bool,
    status: &str,
    fontes: &[&str],
) -> ContatoLead {
    ContatoLead {
        id,
        lead_id: 1,
        tipo: tipo.into(),
        valor: valor.into(),
        da_receita: receita,
        fontes: Some(Json(
            fontes
                .iter()
                .map(|t| FonteContato {
                    tipo: (*t).into(),
                    url: None,
                    titulo: String::new(),
                })
                .collect(),
        )),
        status: status.into(),
        observacao: None,
        atualizado_em: db::agora(),
    }
}

#[test]
fn escolha_dos_contatos() {
    let l = vec![
        c(
            1,
            "telefone",
            "3133334444",
            true,
            "suspeito_contador",
            &["receita"],
        ),
        c(
            2,
            "telefone",
            "31988887777",
            false,
            "encontrado",
            &["site", "maps"],
        ),
        c(
            3,
            "email",
            "contato@contabil.com",
            true,
            "suspeito_contador",
            &["receita"],
        ),
        c(
            4,
            "email",
            "vendas@padaria.com.br",
            false,
            "encontrado",
            &["site", "dominio"],
        ),
    ];
    let (sit, resumo, e) = escolher(&l, None);
    assert_eq!(sit, "divergente");
    assert_eq!(e.telefone.as_deref(), Some("31988887777"));
    assert_eq!(e.whatsapp.as_deref(), Some("31988887777"));
    assert_eq!(e.email.as_deref(), Some("vendas@padaria.com.br"));
    assert_eq!(e.descartados, vec!["3133334444", "contato@contabil.com"]);
    assert!(resumo.contains("parece ser do contador"), "{resumo}");

    let l = vec![c(
        1,
        "telefone",
        "3133334444",
        true,
        "confirmado",
        &["receita", "maps"],
    )];
    let (sit, _, e) = escolher(&l, None);
    assert_eq!(sit, "confirmado");
    assert_eq!(e.whatsapp, None);

    let l = vec![c(1, "email", "x@y.com.br", true, "invalido", &["receita"])];
    assert_eq!(escolher(&l, None).0, "problema");
    let l = vec![c(
        1,
        "email",
        "x@y.com.br",
        true,
        "so_receita",
        &["receita"],
    )];
    assert_eq!(escolher(&l, None).0, "sem_confirmacao");
    let m = InfoMaps {
        situacao: Some("CLOSED_PERMANENTLY".into()),
        consultado_em: db::agora(),
        ..Default::default()
    };
    assert_eq!(escolher(&l, Some(&m)).0, "fechada");
}
