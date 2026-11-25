//! Testes da inspeção sem banco: as conferências [F8-R04] e o plano das pendências [F8-R05].

use super::*;

fn dia(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
}

fn item(id: &str, resposta: Resposta) -> ItemRespondido {
    ItemRespondido {
        id: id.into(),
        texto: format!("Item {id}"),
        resposta,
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
    }
}

fn resposta(id: i64, corrigida: bool) -> RespostaPendencia {
    RespostaPendencia {
        pendencia_id: id,
        corrigida,
        observacao: None,
        fotos: vec![],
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
