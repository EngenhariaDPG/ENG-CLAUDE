//! Testes das regras das mudanças do celular (sem banco). Dados fictícios.

use super::*;
use serde_json::json;

fn obra(nome: &str) -> DadosObra {
    serde_json::from_value(
        json!({ "nome": nome, "endereco": null, "cidade": null, "uf": null, "construtora": null,
        "contato_nome": null, "contato_telefone": null, "observacoes": null }),
    )
    .unwrap()
}

fn equipamento_novo(local_id: i64, cliente: i64) -> Mudanca {
    Mudanca::EquipamentoNovo {
        local_id,
        equipamento: EquipamentoDoCelular {
            cliente,
            tipo_id: 1,
            identificacao: "Elevador 7".into(),
            fabricante: None,
            modelo: None,
            numero_serie: Some("SN-7".into()),
            capacidade: None,
            observacoes: None,
            modelo_pronto: None,
        },
    }
}

fn ida(equipamento: i64, obra: i64) -> Mudanca {
    Mudanca::Ida {
        equipamento,
        obra,
        liberacao_inicial: NaiveDate::from_ymd_opt(2026, 11, 27).unwrap(),
        entrada: None,
        periodicidade: None,
    }
}

/// [F8-R13] o formato do JSON do celular: `{"tipo": …, "dados": {…}}`.
#[test]
fn f8_r13_formato_do_json() {
    let m: Mudanca = serde_json::from_value(
        json!({ "tipo": "cliente_novo", "dados": { "local_id": -10, "nome": "Locadora Nova" } }),
    )
    .unwrap();
    assert_eq!(
        m,
        Mudanca::ClienteNovo {
            local_id: -10,
            nome: "Locadora Nova".into(),
            contato: ContatoDoCliente::default(),
        }
    );
    assert_eq!(m.tipo(), "cliente_novo");
    assert_eq!(serde_json::to_value(&m).unwrap()["tipo"], "cliente_novo");
}

/// [F8-R13] a conferência: id provisório negativo, nomes e o arquivo no cofre.
#[test]
fn f8_r13_conferencia() {
    assert!(
        Mudanca::ClienteNovo {
            local_id: 3,
            nome: "X".into(),
            contato: ContatoDoCliente::default(),
        }
        .conferir()
        .is_err(),
        "provisório positivo"
    );
    assert!(
        Mudanca::ObraNova {
            local_id: -1,
            obra: obra(" ")
        }
        .conferir()
        .is_err(),
        "obra sem nome"
    );
    assert!(Mudanca::ObraNova {
        local_id: -1,
        obra: obra("Residencial Exemplo")
    }
    .conferir()
    .is_ok());
}

/// [F13-R03] [F16-R03] o equipamento do celular com modelo pronto só entra com um pronto conhecido; sem tipo, não entra.
#[test]
fn f13_r03_tipo_do_modelo_pronto() {
    let com = |tipo_id: i64, pronto: Option<&str>| {
        let Mudanca::EquipamentoNovo {
            local_id,
            mut equipamento,
        } = equipamento_novo(-3, -1)
        else {
            unreachable!()
        };
        equipamento.tipo_id = tipo_id;
        equipamento.modelo_pronto = pronto.map(String::from);
        Mudanca::EquipamentoNovo {
            local_id,
            equipamento,
        }
        .conferir()
    };
    assert!(com(-104, Some("elevador_cremalheira")).is_ok());
    // desde a fase 16 (F16-R03) o id negativo sem pronto é um tipo novo do celular: espera a mudança tipo_novo
    assert!(com(-104, None).is_ok(), "o tipo novo do celular");
    assert!(com(0, None).is_err(), "sem tipo");
    assert!(com(-104, Some("nada")).is_err(), "pronto que não existe");
    assert!(com(5, None).is_ok(), "o tipo do ERP");
}

/// [F8-R13] as dependências: a obra e o equipamento novos antes da ida; a ida antes da inspeção do mesmo
/// equipamento; a recusa do equipamento novo leva junto a ida (e o que depende dela).
#[test]
fn f8_r13_dependencias_e_recusa() {
    let cliente = Mudanca::ClienteNovo {
        local_id: -1,
        nome: "Locadora Nova".into(),
        contato: ContatoDoCliente::default(),
    };
    let nova_obra = Mudanca::ObraNova {
        local_id: -2,
        obra: obra("Residencial Exemplo"),
    };
    let novo = equipamento_novo(-3, -1);
    let vai = ida(-3, -2);
    let outra_ida = ida(15, -2); // um equipamento do ERP para a obra nova
    let saida = Mudanca::Saida {
        equipamento: 15,
        saida: NaiveDate::from_ymd_opt(2026, 11, 28).unwrap(),
    };
    let lista = [&cliente, &nova_obra, &novo, &vai, &outra_ida, &saida];
    let espera: Vec<Guardada> = lista
        .iter()
        .enumerate()
        .map(|(i, m)| Guardada {
            id: i as i64 + 1,
            mudanca: m,
        })
        .collect();
    assert!(
        dependencias(&espera[0], &espera).is_empty(),
        "o cliente novo não espera nada"
    );
    assert_eq!(
        dependencias(&espera[2], &espera),
        [1],
        "o equipamento novo espera o cliente novo"
    );
    assert_eq!(
        dependencias(&espera[3], &espera),
        [2, 3],
        "a ida espera a obra e o equipamento novos"
    );
    assert_eq!(
        dependencias(&espera[4], &espera),
        [2],
        "o equipamento do ERP espera só a obra nova"
    );
    assert_eq!(
        dependencias(&espera[5], &espera),
        [5],
        "a saída espera a ida anterior do mesmo equipamento"
    );
    assert_eq!(
        recusadas_junto(3, &espera),
        [3, 4],
        "recusar o equipamento novo recusa a ida dele"
    );
    assert_eq!(
        recusadas_junto(2, &espera),
        [2, 4, 5, 6],
        "recusar a obra nova recusa as idas e o que vem depois"
    );
    assert_eq!(
        recusadas_junto(1, &espera),
        [1, 3, 4],
        "recusar o cliente novo recusa o equipamento dele"
    );
}

/// [F8-R13] a ordem do "Aceitar tudo".
#[test]
fn f8_r13_ordem() {
    let mut l = [
        ida(1, 2),
        equipamento_novo(-3, 4),
        Mudanca::ClienteNovo {
            local_id: -1,
            nome: "X".into(),
            contato: ContatoDoCliente::default(),
        },
    ];
    l.sort_by_key(Mudanca::ordem);
    assert_eq!(
        l.iter().map(Mudanca::tipo).collect::<Vec<_>>(),
        ["cliente_novo", "equipamento_novo", "ida"]
    );
}

/// [F15-R02] o contato do cliente do celular: o CNPJ com 14 números, o e-mail com @ e a UF com duas letras; o JSON
/// do celular antigo (sem o contato) continua valendo.
#[test]
fn f15_r02_contato_do_cliente() {
    let com = |c: ContatoDoCliente| {
        Mudanca::ClienteEditado {
            cliente: 5,
            nome: "Locadora".into(),
            contato: c,
        }
        .conferir()
    };
    let certo = ContatoDoCliente {
        cnpj: Some("11222333000181".into()),
        telefone: Some("(32) 99999-0000".into()),
        email: Some("contato@exemplo.com.br".into()),
        cidade: Some("Juiz de Fora".into()),
        uf: Some("MG".into()),
    };
    assert!(com(certo.clone()).is_ok());
    for errado in [
        ContatoDoCliente {
            cnpj: Some("123".into()),
            ..certo.clone()
        },
        ContatoDoCliente {
            email: Some("sem-arroba".into()),
            ..certo.clone()
        },
        ContatoDoCliente {
            uf: Some("MGS".into()),
            ..certo.clone()
        },
    ] {
        assert!(com(errado).is_err());
    }
    let antigo: Mudanca = serde_json::from_value(
        json!({ "tipo": "cliente_novo", "dados": { "local_id": -1, "nome": "X" } }),
    )
    .unwrap();
    assert!(
        matches!(antigo, Mudanca::ClienteNovo { contato, .. } if contato == ContatoDoCliente::default())
    );
}

/// [F15-R04] [F15-R05] a troca do dono para um cliente novo do celular espera o cliente; a correção da inspeção
/// vem depois das inspeções e espera as mudanças anteriores do mesmo equipamento.
#[test]
fn f15_r04_r05_dependencias_das_correcoes() {
    let correcao = Mudanca::EquipamentoEditado {
        equipamento: 7,
        dados: CorrecaoEquipamento {
            identificacao: "Elevador 7".into(),
            fabricante: None,
            modelo: None,
            numero_serie: None,
            capacidade: None,
            observacoes: None,
            cliente: Some(-2),
        },
    };
    assert_eq!(correcao.provisorias(), vec![-2]);
    let insp: NovaInspecao = serde_json::from_value(json!({ "uuid": "u-1", "equipamento_id": 7,
        "data": "2026-12-01", "itens": [], "pendencias": [] }))
    .unwrap();
    let corrigida = Mudanca::InspecaoCorrigida {
        equipamento: 7,
        inspecao: insp.clone(),
    };
    assert!(
        corrigida.ordem()
            > Mudanca::Inspecao {
                equipamento: 7,
                inspecao: insp.clone()
            }
            .ordem()
    );
    assert_eq!(corrigida.equipamento(), Some(7));
    let sem_uuid = Mudanca::InspecaoCorrigida {
        equipamento: 7,
        inspecao: NovaInspecao {
            uuid: " ".into(),
            ..insp
        },
    };
    assert!(sem_uuid.conferir().is_err());
}

/// Um modelo de checklist do celular, de uma pergunta.
fn modelo(nome: &str) -> DadosModelo {
    serde_json::from_value(
        json!({ "nome": nome, "itens": [{ "id": "a", "texto": "Cabo de aço" }] }),
    )
    .unwrap()
}

/// [F16-R03] o modelo novo vem antes do tipo novo, que vem antes do equipamento; o tipo novo espera o modelo
/// provisório, e o equipamento novo espera o tipo provisório.
#[test]
fn f16_r03_ordem_e_dependencias_dos_modelos() {
    let novo = Mudanca::ModeloNovo {
        local_id: -3,
        dados: modelo("Elevador de obra"),
        pronto: None,
    };
    let tipo: DadosTipo = serde_json::from_value(json!({ "nome": "Elevador de obra", "campos": [],
        "checklist": [], "periodicidade": { "numero": 1, "unidade": "meses" }, "modelo_id": -3 }))
    .unwrap();
    let tipo = Mudanca::TipoNovo {
        local_id: -4,
        dados: tipo,
    };
    let mut equip = equipamento_novo(-5, 2);
    if let Mudanca::EquipamentoNovo { equipamento, .. } = &mut equip {
        equipamento.tipo_id = -4;
    }
    assert!(novo.ordem() < tipo.ordem() && tipo.ordem() < equip.ordem());
    assert_eq!(novo.local_id(), Some(-3));
    assert_eq!(tipo.local_id(), Some(-4));
    assert_eq!(tipo.provisorias(), vec![-3]);
    assert!(equip.provisorias().contains(&-4));
    assert!(equip.conferir().is_ok(), "o tipo provisório vale");
    let editado = Mudanca::ModeloEditado {
        modelo: -3,
        dados: modelo("Elevador de obra"),
    };
    assert_eq!(editado.provisorias(), vec![-3]);
    assert!(editado.ordem() > novo.ordem());
    let sem_nome = Mudanca::ModeloNovo {
        local_id: -6,
        dados: modelo(" "),
        pronto: None,
    };
    assert!(sem_nome.conferir().is_err());
}

/// [F16-R02] o laudo do celular vem depois da inspeção do mesmo equipamento e precisa do uuid dela.
#[test]
fn f16_r02_laudo_depois_da_inspecao() {
    let dados: crate::laudos::DadosLaudo = serde_json::from_value(
        json!({ "conclusao": "apto", "parecer": "Em condições de uso.", "recomendacoes": [] }),
    )
    .unwrap();
    let laudo = Mudanca::Laudo {
        equipamento: 7,
        inspecao_uuid: "u-1".into(),
        dados: dados.clone(),
    };
    let insp: NovaInspecao = serde_json::from_value(json!({ "uuid": "u-1", "equipamento_id": 7,
        "data": "2026-12-01", "itens": [], "pendencias": [] }))
    .unwrap();
    assert!(
        laudo.ordem()
            > Mudanca::Inspecao {
                equipamento: 7,
                inspecao: insp
            }
            .ordem()
    );
    assert_eq!(laudo.equipamento(), Some(7));
    assert_eq!(laudo.tipo(), "laudo");
    let sem_uuid = Mudanca::Laudo {
        equipamento: 7,
        inspecao_uuid: "".into(),
        dados,
    };
    assert!(sem_uuid.conferir().is_err());
}
