//! Testes da inspeção sem banco: as conferências [F8-R04] e o plano das pendências [F8-R05].

use super::*;
use crate::checklist::{DefinicaoItem, Formato};

fn dia(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
}

fn item(id: &str, resposta: Resposta) -> ItemRespondido {
    ItemRespondido {
        id: id.into(),
        texto: format!("Item {id}"),
        resposta,
        valor: None,
        definicao: Default::default(),
        observacao: None,
        fotos: vec![],
    }
}

fn inspecao(itens: Vec<ItemRespondido>, pendencias: Vec<RespostaPendencia>) -> NovaInspecao {
    NovaInspecao {
        uuid: "a1b2".into(),
        equipamento_id: 1,
        data: dia(22),
        itens,
        pendencias,
        observacoes: None,
        assinaturas: vec![],
        modelo_id: None,
        fora_do_checklist: vec![],
    }
}

fn resposta(id: i64, corrigida: bool) -> RespostaPendencia {
    RespostaPendencia {
        pendencia_id: id,
        corrigida,
        observacao: None,
        fotos: vec![],
        responsavel: None,
    }
}

fn aberta(id: i64, item: &str) -> Aberta {
    Aberta {
        id,
        item_id: item.into(),
    }
}

/// [F8-R04] os itens ganham id, o texto é obrigatório, a data não vem do futuro, a foto tem SHA-256.
#[test]
fn f8_r04_conferir() {
    let n = inspecao(
        vec![
            item("", Resposta::Conforme),
            item("c1", Resposta::NaoSeAplica),
        ],
        vec![],
    );
    let n = conferir(n, dia(22)).unwrap();
    let ids: Vec<_> = n.itens.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids, ["c1", "c2"], "o item sem id ganha um que não repete");
    assert_eq!(checklist_de(&n.itens)[1].texto, "Item c1");
    assert!(
        conferir(
            NovaInspecao {
                data: dia(24),
                ..n.clone()
            },
            dia(22)
        )
        .is_err(),
        "futuro"
    );
    assert!(
        conferir(
            NovaInspecao {
                data: dia(23),
                ..n.clone()
            },
            dia(22)
        )
        .is_ok(),
        "amanhã passa (fuso)"
    );
    assert!(conferir(
        NovaInspecao {
            itens: vec![],
            ..n.clone()
        },
        dia(22)
    )
    .is_err());
    assert!(conferir(
        NovaInspecao {
            uuid: " ".into(),
            ..n.clone()
        },
        dia(22)
    )
    .is_err());
    let mut sem_texto = n.clone();
    sem_texto.itens[0].texto = " ".into();
    assert!(conferir(sem_texto, dia(22)).is_err());
    let mut foto_ruim = n;
    foto_ruim.itens[0].fotos = vec![Foto {
        sha256: "../segredo".into(),
        extensao: "jpg".into(),
    }];
    assert!(conferir(foto_ruim, dia(22)).is_err());
}

/// [F8-R05] o item não conforme abre uma pendência; o conforme não.
#[test]
fn f8_r05_nao_conforme_abre() {
    let n = inspecao(
        vec![
            item("c1", Resposta::Conforme),
            item("c2", Resposta::NaoConforme),
        ],
        vec![],
    );
    let p = planejar(&n, &[]).unwrap();
    assert_eq!(p.novas, [1]);
    assert!(p.corrigidas.is_empty() && p.continuam.is_empty());
}

/// [F8-R05] a pendência aberta volta: "corrigido" fecha, "ainda pendente" continua, sem resposta continua.
#[test]
fn f8_r05_respostas() {
    let abertas = [aberta(10, "c1"), aberta(11, "c2"), aberta(12, "c3")];
    let mut c3 = item("c3", Resposta::NaoConforme);
    c3.observacao = Some("Continua sem lubrificar".into());
    let n = inspecao(
        vec![
            item("c1", Resposta::Conforme),
            item("c2", Resposta::NaoConforme),
            c3,
        ],
        vec![resposta(10, true), resposta(11, false)],
    );
    let p = planejar(&n, &abertas).unwrap();
    assert_eq!(
        p.corrigidas
            .iter()
            .map(|r| r.pendencia_id)
            .collect::<Vec<_>>(),
        [10]
    );
    assert_eq!(
        p.continuam
            .iter()
            .map(|r| r.pendencia_id)
            .collect::<Vec<_>>(),
        [11, 12]
    );
    assert_eq!(
        p.continuam[1].observacao.as_deref(),
        Some("Continua sem lubrificar"),
        "a nota do item vai junto"
    );
    assert!(
        p.novas.is_empty(),
        "c2 e c3 já têm pendência aberta: não duplicam"
    );
}

/// [F8-R05] corrigida agora e de novo não conforme: fecha a antiga e abre outra.
#[test]
fn f8_r05_corrigida_e_de_novo_errada() {
    let n = inspecao(
        vec![item("c1", Resposta::NaoConforme)],
        vec![resposta(10, true)],
    );
    let p = planejar(&n, &[aberta(10, "c1")]).unwrap();
    assert_eq!((p.corrigidas.len(), p.novas.clone()), (1, vec![0]));
}

/// [F8-R05] resposta a pendência que não está aberta (ou repetida) é recusada.
#[test]
fn f8_r05_resposta_invalida() {
    let n = inspecao(
        vec![item("c1", Resposta::Conforme)],
        vec![resposta(99, true)],
    );
    assert!(planejar(&n, &[aberta(10, "c1")]).is_err());
    let n = inspecao(
        vec![item("c1", Resposta::Conforme)],
        vec![resposta(10, true), resposta(10, false)],
    );
    assert!(planejar(&n, &[aberta(10, "c1")]).is_err());
}

/// Uma pergunta com formato e o valor escrito.
fn com_valor(
    id: &str,
    d: DefinicaoItem,
    valor: Option<&str>,
    resposta: Resposta,
) -> ItemRespondido {
    ItemRespondido {
        valor: valor.map(String::from),
        definicao: d,
        ..item(id, resposta)
    }
}

/// [F11-R01] a conferência pelo formato: a medição fora da faixa vira não conforme (e abre pendência), o valor que
/// falta é recusado, "não se aplica" vale sem valor, a foto obrigatória e a assinatura sem nome.
#[test]
fn f11_r01_conferir_pelo_formato() {
    let med = DefinicaoItem {
        formato: Formato::Medicao,
        unidade: Some("Ω".into()),
        maximo: Some(10.0),
        ..Default::default()
    };
    let foto = DefinicaoItem {
        foto_obrigatoria: true,
        ..Default::default()
    };
    let n = inspecao(
        vec![
            com_valor("c1", med.clone(), Some("12,4"), Resposta::Conforme),
            com_valor("c2", med.clone(), None, Resposta::NaoSeAplica),
        ],
        vec![],
    );
    let n = conferir(n, dia(22)).unwrap();
    assert_eq!(
        n.itens[0].resposta,
        Resposta::NaoConforme,
        "12,4 Ω passa do máximo"
    );
    assert_eq!(
        planejar(&n, &[]).unwrap().novas,
        vec![0],
        "a medição fora da faixa abre pendência"
    );
    let sem_valor = inspecao(vec![com_valor("c1", med, None, Resposta::Conforme)], vec![]);
    assert!(format!("{:?}", conferir(sem_valor, dia(22))).contains("sem resposta"));
    let sem_foto = inspecao(
        vec![com_valor("c1", foto, None, Resposta::Conforme)],
        vec![],
    );
    assert!(format!("{:?}", conferir(sem_foto, dia(22))).contains("pede foto"));
    let informado = inspecao(vec![item("c1", Resposta::Informado)], vec![]);
    assert!(
        conferir(informado, dia(22)).is_err(),
        "conformidade não aceita 'informado'"
    );
    let mut assinada = inspecao(vec![item("c1", Resposta::Conforme)], vec![]);
    let png = Foto {
        sha256: "a".repeat(64),
        extensao: "png".into(),
    };
    assinada.assinaturas = vec![Assinatura {
        papel: "Responsável na obra".into(),
        nome: " ".into(),
        cargo: None,
        imagem: png,
    }];
    assert!(format!("{:?}", conferir(assinada, dia(22))).contains("sem o nome"));
}

/// [F14-R02] a pendência fora do checklist: o texto é obrigatório, a categoria vazia some e vai antes do texto.
#[test]
fn f14_r02_pendencia_fora_do_checklist() {
    let fora = |texto: &str, categoria: Option<&str>| PendenciaForaDoChecklist {
        texto: texto.into(),
        categoria: categoria.map(String::from),
        observacao: None,
        fotos: vec![],
        responsavel: Default::default(),
    };
    let base = inspecao(vec![item("c1", Resposta::Conforme)], vec![]);
    let com = |f| {
        conferir(
            NovaInspecao {
                fora_do_checklist: vec![f],
                ..base.clone()
            },
            dia(22),
        )
    };
    assert!(com(fora("  ", Some("Estrutura"))).is_err(), "sem texto");
    let n = com(fora(" Corrimão solto ", Some("  "))).unwrap();
    assert_eq!(n.fora_do_checklist[0].categoria, None);
    assert_eq!(
        n.fora_do_checklist[0].texto_da_pendencia(),
        "Corrimão solto"
    );
    let n = com(fora("Corrimão solto", Some("Guarda-corpo"))).unwrap();
    assert_eq!(
        n.fora_do_checklist[0].texto_da_pendencia(),
        "Guarda-corpo: Corrimão solto"
    );
    // o JSON do celular antigo, sem o campo, continua valendo
    let mut json = serde_json::to_value(&base).unwrap();
    json.as_object_mut().unwrap().remove("fora_do_checklist");
    assert!(serde_json::from_value::<NovaInspecao>(json)
        .unwrap()
        .fora_do_checklist
        .is_empty());
}
