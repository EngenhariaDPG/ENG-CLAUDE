//! A ação do Prumo → o comando do Eng ERP (0.8, ADR 0044). Só as ferramentas de
//! [`super::ferramentas::FERRAMENTAS`] têm tradução; o resto é recusado.

use super::ferramentas::{FERRAMENTAS, TELAS};
use eng_assistente::assistente::{
    conferir_obrigatorios, exigir_id, sobrepor, texto, Acao, Comando,
};
use eng_plataforma::erro::{Erro, Resultado};
use serde_json::{json, Map, Value};

/// Os campos que `editar_cliente` pode mudar (os mesmos nomes de `DadosParceiro`).
const CAMPOS_CLIENTE: &[&str] = &[
    "nome",
    "telefone",
    "email",
    "endereco",
    "cidade",
    "uf",
    "observacoes",
];

/// Traduz a ação no comando do ERP.
pub fn comando(a: &Acao) -> Resultado<Comando> {
    let g = &a.args;
    let f = FERRAMENTAS
        .iter()
        .find(|f| f.nome == a.ferramenta)
        .ok_or_else(|| {
            Erro::validacao(
                "ferramenta",
                format!("Ferramenta desconhecida: {}", a.ferramenta),
            )
        })?;
    conferir_obrigatorios(f, g)?;
    let ch = |cmd: &str, v: Value| Ok(Comando::Chamar(cmd.into(), v));
    let busca = || json!({ "busca": texto(g, "busca"), "status": texto(g, "status") });
    let um = |cmd: &str| -> Resultado<Comando> { ch(cmd, json!({ "id": exigir_id(g, "id")? })) };
    match f.nome {
        "buscar_clientes" => ch(
            "parceiro_listar",
            json!({ "busca": texto(g, "busca"), "papel": texto(g, "papel") }),
        ),
        "ver_cliente" => um("parceiro_ver"),
        "listar_orcamentos" => ch("orcamento_listar", busca()),
        "ver_orcamento" => um("orcamento_ver"),
        "listar_contratos" => ch("contrato_listar", busca()),
        "ver_contrato" => um("contrato_ver"),
        "resumo_contratos" => ch("contrato_painel", json!({})),
        "listar_os" => ch("os_listar", busca()),
        "ver_os" => um("os_ver"),
        "resumo_os" => ch("os_painel", json!({})),
        "listar_projetos" => ch(
            "projeto_listar",
            json!({ "busca": texto(g, "busca"), "status": texto(g, "status") }),
        ),
        "ver_projeto" => um("projeto_ver"),
        "projetos_atrasados" => ch("projeto_painel", json!({})),
        "listar_documentos" => ch(
            "documento_listar",
            json!({ "busca": texto(g, "busca"), "tipo": texto(g, "tipo"), "situacao": texto(g, "situacao") }),
        ),
        "documentos_vencendo" => ch("documento_painel", json!({})),
        "listar_servicos" => ch("servico_listar", json!({ "busca": texto(g, "busca") })),
        "pedidos_do_crm" => ch("integracao_ver", json!({})),
        "abrir_tela" => abrir_tela(g),
        "cadastrar_cliente" => ch("parceiro_salvar", json!({ "dados": novo_cliente(g) })),
        "editar_cliente" => Ok(Comando::Editar {
            ler: ("parceiro_ver".into(), json!({ "id": exigir_id(g, "id")? })),
            campos: CAMPOS_CLIENTE
                .iter()
                .copied()
                .filter(|k| texto(g, k).is_some())
                .collect(),
            gravar: "parceiro_salvar".into(),
            id: exigir_id(g, "id")?,
        }),
        "arquivar_cliente" => ch(
            "parceiro_arquivar",
            json!({ "id": exigir_id(g, "id")?, "arquivar": true }),
        ),
        "gerar_os_do_periodo" => ch("os_gerar", json!({})),
        "iniciar_os" => um("os_iniciar"),
        outro => Err(Erro::validacao(
            "ferramenta",
            format!("Ferramenta sem comando: {outro}"),
        )),
    }
}

/// A rota da tela pedida (com o id, quando a tela é de um registro).
fn abrir_tela(g: &Map<String, Value>) -> Resultado<Comando> {
    let tela = texto(g, "tela").unwrap_or_default();
    let rota = TELAS
        .iter()
        .find(|(n, _)| *n == tela)
        .map(|(_, r)| *r)
        .ok_or_else(|| Erro::validacao("tela", "Tela desconhecida"))?;
    Ok(Comando::Tela(if rota.contains("{id}") {
        rota.replace("{id}", &exigir_id(g, "id")?.to_string())
    } else {
        rota.to_string()
    }))
}

/// Os dados de um cliente novo (`DadosParceiro`): CPF (11 dígitos) é pessoa física; sem dizer, é
/// cliente; "só fornecedor" tira o cliente.
fn novo_cliente(g: &Map<String, Value>) -> Value {
    let documento = texto(g, "documento");
    let digitos = documento
        .as_deref()
        .map(|d| d.chars().filter(char::is_ascii_digit).count())
        .unwrap_or(0);
    let so_fornecedor = g.get("so_fornecedor").and_then(Value::as_bool) == Some(true);
    let fornecedor = so_fornecedor || g.get("fornecedor").and_then(Value::as_bool) == Some(true);
    json!({
        "tipo_pessoa": if digitos == 11 { "pf" } else { "pj" },
        "documento": documento,
        "nome": texto(g, "nome"),
        "nome_fantasia": null,
        "cliente": !so_fornecedor,
        "fornecedor": fornecedor,
        "telefone": texto(g, "telefone"),
        "email": texto(g, "email"),
        "endereco": null,
        "bairro": null,
        "cidade": texto(g, "cidade"),
        "uf": texto(g, "uf").map(|u| u.to_uppercase()),
        "cep": null,
        "observacoes": null,
        "situacao_receita": null,
        "contatos": [],
    })
}

/// A edição parcial: os `dados` do registro lido com os campos pedidos por cima.
pub fn mesclar(atual: &Value, args: &Map<String, Value>, campos: &[&str]) -> Value {
    let mut d = atual
        .get("dados")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    sobrepor(&mut d, args, campos);
    Value::Object(d)
}

#[cfg(test)]
mod testes {
    use super::*;
    use eng_assistente::assistente::Tipo;

    fn acao(f: &str, args: Value) -> Acao {
        Acao {
            ferramenta: f.into(),
            args: args.as_object().cloned().unwrap_or_default(),
        }
    }

    #[test]
    fn toda_ferramenta_vira_comando() {
        for f in FERRAMENTAS {
            let mut args = Map::new();
            for c in f.campos.iter().filter(|c| c.obrigatorio) {
                let v = match c.tipo {
                    Tipo::Texto => json!("x"),
                    Tipo::Id | Tipo::Numero => json!(1),
                    Tipo::Booleano => json!(true),
                    Tipo::Data => json!("2026-11-15"),
                    Tipo::Escolha(o) => json!(o[0]),
                };
                args.insert(c.nome.into(), v);
            }
            let r = comando(&Acao {
                ferramenta: f.nome.into(),
                args,
            });
            assert!(r.is_ok(), "{}: {:?}", f.nome, r);
        }
        assert!(
            comando(&acao("cadastrar_empresa", json!({}))).is_err(),
            "é do CRM"
        );
        assert!(
            comando(&acao("cadastrar_cliente", json!({}))).is_err(),
            "falta o nome"
        );
    }

    #[test]
    fn traducoes() {
        let Comando::Chamar(cmd, v) = comando(&acao(
            "cadastrar_cliente",
            json!({ "nome": "Condomínio Exemplo", "documento": "123.456.789-09", "uf": "mg" }),
        ))
        .unwrap() else {
            panic!()
        };
        assert_eq!(cmd, "parceiro_salvar");
        assert_eq!(
            (
                &v["dados"]["tipo_pessoa"],
                &v["dados"]["cliente"],
                &v["dados"]["uf"]
            ),
            (&json!("pf"), &json!(true), &json!("MG"))
        );
        assert_eq!(
            comando(&acao("abrir_tela", json!({ "tela": "contrato", "id": 7 }))).unwrap(),
            Comando::Tela("/contratos/7".into())
        );
        assert!(comando(&acao("abrir_tela", json!({ "tela": "contrato" }))).is_err());
        let Comando::Editar { campos, .. } = comando(&acao(
            "editar_cliente",
            json!({ "id": 3, "telefone": "32 99999-0000", "cidade": null }),
        ))
        .unwrap() else {
            panic!()
        };
        assert_eq!(campos, vec!["telefone"]);
        let atual =
            json!({ "id": 3, "dados": { "nome": "Alfa", "telefone": null, "contatos": [] } });
        let d = mesclar(
            &atual,
            json!({ "telefone": "32 99999-0000" }).as_object().unwrap(),
            &["telefone"],
        );
        assert_eq!(
            (d["nome"].as_str(), d["telefone"].as_str()),
            (Some("Alfa"), Some("32 99999-0000"))
        );
    }
}
