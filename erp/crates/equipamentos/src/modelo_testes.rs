//! Testes das conferências das fichas [F8-R01] e da personalização [F8-R09]: os campos próprios
//! (texto, número, data, escolha), o checklist com ids, a ida para a obra e os ajustes.

use super::*;
use crate::periodicidade::Unidade;

fn campo(id: &str, tipo: TipoCampo, opcoes: &[&str]) -> CampoTipo {
    CampoTipo {
        id: id.into(),
        rotulo: format!("Campo {id}"),
        tipo,
        opcoes: opcoes.iter().map(|o| o.to_string()).collect(),
    }
}

fn item(id: &str, texto: &str) -> ItemChecklist {
    ItemChecklist::simples(id, texto)
}

fn equipamento(campos: &[(&str, &str)]) -> DadosEquipamento {
    DadosEquipamento {
        parceiro_id: 1,
        tipo_id: 1,
        identificacao: "  Elevador 3 ".into(),
        fabricante: Some(" ".into()),
        modelo: None,
        numero_serie: Some("SN-0001".into()),
        capacidade: None,
        campos: campos
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        observacoes: None,
    }
}

/// [F8-R09] o tipo: nome obrigatório, escolha pede opções, ids únicos, itens vazios fora.
#[test]
fn f8_r09_tipo_com_campos_e_checklist() {
    let d = DadosTipo {
        nome: "  Balancim ".into(),
        campos: vec![
            campo("", TipoCampo::Texto, &["x"]),
            campo("", TipoCampo::Numero, &[]),
            campo("", TipoCampo::Texto, &[]),
        ],
        checklist: vec![
            item("", "Cabo"),
            item("", "  "),
            item("c1", "Trava"),
            item("c1", "Freio"),
        ],
        periodicidade: Periodicidade {
            numero: 2,
            unidade: Unidade::Semanas,
        },
        modelo_id: None,
    };
    let d = conferir_tipo(d).unwrap();
    assert_eq!(d.nome, "Balancim");
    let ids: Vec<_> = d.campos.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["campo1", "campo2", "campo3"]);
    assert!(d.campos[0].opcoes.is_empty(), "só a escolha guarda opções");
    let ids: Vec<_> = d.checklist.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(
        ids,
        ["c1", "c2", "c3"],
        "o vazio sai e o repetido ganha id novo"
    );
    let sem_opcoes = DadosTipo {
        campos: vec![campo("cab", TipoCampo::Escolha, &[" "])],
        ..d.clone()
    };
    assert!(conferir_tipo(sem_opcoes).is_err());
    assert!(conferir_tipo(DadosTipo {
        nome: " ".into(),
        ..d
    })
    .is_err());
}

/// [F8-R09] os valores dos campos do equipamento seguem o tipo do campo; o que não é do tipo sai.
#[test]
fn f8_r09_valores_dos_campos() {
    let campos = [
        campo("altura", TipoCampo::Numero, &[]),
        campo("laudo", TipoCampo::Data, &[]),
        campo("cabine", TipoCampo::Escolha, &["Simples", "Dupla"]),
        campo("obs", TipoCampo::Texto, &[]),
    ];
    let d = conferir_equipamento(
        equipamento(&[
            ("altura", "1.250,5"),
            ("laudo", "2026-11-10"),
            ("cabine", "Dupla"),
            ("outro", "x"),
            ("obs", " "),
        ]),
        &campos,
    )
    .unwrap();
    assert_eq!(d.identificacao, "Elevador 3");
    assert_eq!(d.fabricante, None);
    assert_eq!(d.campos.get("altura").map(String::as_str), Some("1250.5"));
    assert_eq!(
        d.campos.get("laudo").map(String::as_str),
        Some("2026-11-10")
    );
    assert_eq!(d.campos.get("cabine").map(String::as_str), Some("Dupla"));
    assert!(!d.campos.contains_key("outro") && !d.campos.contains_key("obs"));
    assert!(conferir_equipamento(equipamento(&[("altura", "alto")]), &campos).is_err());
    assert!(conferir_equipamento(equipamento(&[("laudo", "10/11/2026")]), &campos).is_err());
    assert!(conferir_equipamento(equipamento(&[("cabine", "Tripla")]), &campos).is_err());
    let sem_nome = DadosEquipamento {
        identificacao: " ".into(),
        ..equipamento(&[])
    };
    assert!(conferir_equipamento(sem_nome, &campos).is_err());
}

/// [F8-R01] a ida para a obra: a entrada vazia é a liberação; a liberação não vem antes da entrada;
/// sem periodicidade, vale a do tipo.
#[test]
fn f8_r01_ida_para_a_obra() {
    let dia = |d| NaiveDate::from_ymd_opt(2026, 11, d).unwrap();
    let padrao = Periodicidade {
        numero: 15,
        unidade: Unidade::Dias,
    };
    let ida = IdaParaObra {
        obra_id: 1,
        entrada: None,
        liberacao_inicial: dia(10),
        periodicidade: None,
    };
    assert_eq!(conferir_ida(&ida, padrao).unwrap(), (dia(10), padrao));
    let antes = IdaParaObra {
        entrada: Some(dia(12)),
        ..ida.clone()
    };
    assert!(conferir_ida(&antes, padrao).is_err());
    let propria = IdaParaObra {
        entrada: Some(dia(3)),
        periodicidade: Some(Periodicidade::default()),
        ..ida
    };
    assert_eq!(
        conferir_ida(&propria, padrao).unwrap(),
        (dia(3), Periodicidade::default())
    );
}

/// [F8-R09] os ajustes: o aviso de 0 a 90 dias e o título do relatório obrigatório.
#[test]
fn f8_r09_ajustes() {
    let a = Ajustes {
        aviso_dias: 7,
        relatorio_titulo: " Relatório ".into(),
        relatorio_rodape: Some("".into()),
        relatorio_logo: None,
    };
    let ok = conferir_ajustes(a.clone()).unwrap();
    assert_eq!(
        (ok.relatorio_titulo.as_str(), ok.relatorio_rodape),
        ("Relatório", None)
    );
    assert!(conferir_ajustes(Ajustes {
        aviso_dias: 91,
        ..a.clone()
    })
    .is_err());
    assert!(conferir_ajustes(Ajustes {
        relatorio_titulo: "".into(),
        ..a
    })
    .is_err());
}

/// A obra: nome obrigatório, UF em maiúsculas.
#[test]
fn f8_r01_obra() {
    let o = DadosObra {
        nome: " Residencial Exemplo ".into(),
        endereco: None,
        cidade: Some("Belo Horizonte".into()),
        uf: Some("mg".into()),
        construtora: Some("Construtora Exemplo".into()),
        contato_nome: None,
        contato_telefone: None,
        observacoes: None,
        cno: None,
        latitude: None,
        longitude: None,
        relatorio_so_da_obra: false,
    };
    let o = conferir_obra(o).unwrap();
    assert_eq!(
        (o.nome.as_str(), o.uf.as_deref()),
        ("Residencial Exemplo", Some("MG"))
    );
    assert!(conferir_obra(DadosObra {
        nome: "".into(),
        ..o
    })
    .is_err());
}

/// [F9-R01] o número do CNO: com ou sem a máscara vira 12 algarismos; o curto é recusado; vazio fica sem número.
#[test]
fn f9_r01_numero_do_cno() {
    let obra = |cno: &str| DadosObra {
        nome: "Obra Exemplo".into(),
        endereco: None,
        cidade: None,
        uf: None,
        construtora: None,
        contato_nome: None,
        contato_telefone: None,
        observacoes: None,
        cno: Some(cno.into()),
        latitude: None,
        longitude: None,
        relatorio_so_da_obra: false,
    };
    assert_eq!(
        conferir_obra(obra("90.000.00000/01"))
            .unwrap()
            .cno
            .as_deref(),
        Some("900000000001")
    );
    assert_eq!(
        conferir_obra(obra("900000000001")).unwrap().cno.as_deref(),
        Some("900000000001")
    );
    assert_eq!(conferir_obra(obra("  ")).unwrap().cno, None);
    assert!(format!("{:?}", conferir_obra(obra("90.000.0000/01"))).contains("12 algarismos"));
}

/// [F15-R03] o ponto do GPS da obra: os dois números dentro do globo, ou nenhum.
#[test]
fn f15_r03_ponto_do_gps() {
    let obra = |la: Option<f64>, lo: Option<f64>| DadosObra {
        nome: "Obra Exemplo".into(),
        endereco: None,
        cidade: None,
        uf: None,
        construtora: None,
        contato_nome: None,
        contato_telefone: None,
        observacoes: None,
        cno: None,
        latitude: la,
        longitude: lo,
        relatorio_so_da_obra: false,
    };
    assert!(conferir_obra(obra(Some(-21.7642), Some(-43.3496))).is_ok());
    assert!(conferir_obra(obra(None, None)).is_ok());
    assert!(
        conferir_obra(obra(Some(-21.7), None)).is_err(),
        "só a latitude"
    );
    assert!(
        conferir_obra(obra(Some(-121.7), Some(-43.3))).is_err(),
        "fora do globo"
    );
}
