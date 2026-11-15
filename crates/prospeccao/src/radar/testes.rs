//! Testes do radar (feeds, regras e buscas; sem banco).

use super::*;

const RSS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel><title>Busca</title>
<item><title>Construtora Horizonte inicia obra de galpão em Juiz de Fora - Tribuna de Minas</title>
<link>https://news.example/a1</link>
<pubDate>Tue, 20 Oct 2026 10:00:00 GMT</pubDate>
<description>&lt;a href="x"&gt;Construtora Horizonte inicia obra&lt;/a&gt;&amp;nbsp;com caldeira e &lt;b&gt;linha de vida&lt;/b&gt;</description>
<source url="https://tribunademinas.com.br">Tribuna de Minas</source></item>
<item><title>Sem link</title></item>
</channel></rss>"#;

const ATOM: &str = r#"<feed xmlns="http://www.w3.org/2005/Atom"><entry><title>Nova fábrica em Ubá</title>
<link href="https://exemplo.com/n2"/><updated>2026-10-21T08:00:00-03:00</updated><summary>Ampliação da unidade.</summary></entry></feed>"#;

#[test]
fn le_rss_e_atom() {
    let r = ler_feed(RSS);
    assert_eq!(r.len(), 1, "item sem link fica de fora");
    assert_eq!(
        r[0].titulo,
        "Construtora Horizonte inicia obra de galpão em Juiz de Fora"
    );
    assert_eq!(r[0].veiculo.as_deref(), Some("Tribuna de Minas"));
    assert!(
        r[0].resumo.contains("linha de vida") && !r[0].resumo.contains('<'),
        "{}",
        r[0].resumo
    );
    assert!(r[0].publicada.is_some());
    let a = ler_feed(ATOM);
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].url, "https://exemplo.com/n2");
    assert_eq!(a[0].resumo, "Ampliação da unidade.");
    assert!(a[0].publicada.is_some());
    assert!(url_busca("\"obra\" \"Juiz de Fora\"")
        .starts_with("https://news.google.com/rss/search?q=%22obra%22"));
}

#[test]
fn chaves_dos_nomes() {
    assert_eq!(
        chave_nome("USINAS SIDERURGICAS DE MINAS GERAIS S/A - USIMINAS"),
        "usiminas"
    );
    assert_eq!(chave_nome("Usinas Siderúrgicas Reunidas"), "reunidas");
    assert_eq!(chave_nome("Usiminas"), "usiminas");
    assert_eq!(chave_nome("Laticínios Serra Verde Ltda"), "serra verde");
    assert_eq!(
        nome_sem_sufixo("Construtora Horizonte Ltda."),
        "Construtora Horizonte"
    );
    assert_eq!(
        nome_sem_sufixo("USINAS SIDERURGICAS DE MINAS GERAIS S/A - USIMINAS"),
        "USINAS SIDERURGICAS DE MINAS GERAIS"
    );
    assert_eq!(
        nome_sem_sufixo("Silva & Filhos Engenharia EIRELI ME"),
        "Silva & Filhos Engenharia"
    );
    assert_eq!(chave_nome("Construtora Horizonte Ltda"), "horizonte");
    assert_eq!(chave_nome("Hospital São Lucas"), "sao lucas");
    assert!(contem_palavra("a usiminas abriu", "usiminas"));
    assert!(!contem_palavra("ausiminasx", "usiminas"));
}

fn sc(id: i64, nome: &str) -> crate::raio_x::ServicoCatalogo {
    crate::raio_x::ServicoCatalogo {
        id,
        nome: nome.into(),
        temas: vec![],
    }
}

fn ctx() -> Contexto {
    Contexto {
        escritorio: "Denys Engenharia".into(),
        cidade: "Juiz de Fora".into(),
        uf: "MG".into(),
        catalogo: vec![
            sc(1, "Plano de rigging"),
            sc(4, "Inspeção NR-13"),
            sc(5, "Laudo NR-35 / Linha de vida"),
        ],
        alvos: vec![
            Alvo {
                empresa_id: Some(10),
                lead_id: None,
                nome: "Construtora Horizonte".into(),
                chaves: vec!["horizonte".into()],
                nome_completo: "construtora horizonte".into(),
                cidade: "juiz de fora".into(),
                temas: vec![],
                servicos: vec![],
                resumo: String::new(),
            },
            Alvo {
                empresa_id: None,
                lead_id: Some(7),
                nome: "Laticínios Serra Verde".into(),
                chaves: vec!["serra verde".into()],
                nome_completo: "laticinios serra verde".into(),
                cidade: "juiz de fora".into(),
                temas: vec!["vasos_pressao".into()],
                servicos: vec![],
                resumo: "fábrica com caldeira".into(),
            },
        ],
        cidades: vec!["juiz de fora".into()],
        outras_cidades: vec![
            "Itabira".into(),
            "Aracaju".into(),
            "Horizonte".into(),
            "Central".into(),
        ],
        ..Default::default()
    }
}

#[test]
fn regras_acham_tema_cliente_cidade_e_servico() {
    let c = ctx();
    let a = analisar_texto(
        "Construtora Horizonte inicia obra de galpão em Juiz de Fora com caldeira",
        &c,
    );
    assert!(
        a.temas.contains(&"obras".to_string()) && a.temas.contains(&"vasos_pressao".to_string()),
        "{:?}",
        a.temas
    );
    assert_eq!(a.citados, vec![0]);
    assert_eq!(a.afins, vec![1], "o lead tem o mesmo tema no Raio-X");
    assert_eq!(a.cidade.as_deref(), Some("juiz de fora"));
    assert!(a.servicos.contains(&4) && a.servicos.contains(&5));
    assert!(a.pontos >= 90);
    let n = Noticia {
        id: 3,
        url: "u".into(),
        titulo: "t".into(),
        resumo: None,
        veiculo: None,
        origem: None,
        publicada_em: None,
        coletada_em: eng_sistema::db::agora(),
        analisada_em: None,
        temas: Json(vec![]),
        pontos: a.pontos,
    };
    let s = sugestao_regras(&n, &a, &c).unwrap();
    assert_eq!(s.empresa_id, Some(10));
    assert!(
        s.motivo.contains("Cita Construtora Horizonte"),
        "{}",
        s.motivo
    );
    // notícia sem nada a ver
    let b = analisar_texto("Time de futebol vence campeonato estadual", &c);
    assert!(b.pontos < 35 && sugestao_regras(&n, &b, &c).is_none());
    // descartes do tema pesam contra
    let mut c2 = ctx();
    c2.descartes.insert("obras".into(), 6);
    let d = analisar_texto("Nova obra de construção em Juiz de Fora", &c2);
    let e = analisar_texto("Nova obra de construção em Juiz de Fora", &c);
    assert!(d.pontos < e.pontos);
}

#[test]
fn regras_nao_caem_em_noticia_comum() {
    // casos reais do Google Notícias que viravam sugestão antes
    let c = ctx();
    for t in [
        "Após briga em bar, homem tenta fugir pelo telhado e cai em Juiz de Fora",
        "Segundo turno terá frota de dias úteis e linhas especiais em Juiz de Fora",
        "Juiz de Fora registra a criação de mais de 600 vagas de emprego em agosto",
        "Prefeitura de Belo Horizonte anuncia obra de contenção",
        "Construtora Vale Verde inicia obra com linha de vida em Itabira",
        "Construtora Horizonte inicia obra com linha de vida em Itabira",
    ] {
        let a = analisar_texto(t, &c);
        assert!(!a.relevante(), "{t}: {a:?}");
    }
    assert!(
        analisar_texto("Prefeitura de Belo Horizonte anuncia obra", &c)
            .citados
            .is_empty()
    );
    // lead citado com investimento: vira
    let a = analisar_texto(
        "Laticínios Serra Verde anuncia nova unidade em Juiz de Fora",
        &c,
    );
    assert_eq!(a.citados, vec![1]);
    assert_eq!(a.sinais, vec!["investimento".to_string()]);
    assert!(a.relevante() && a.pontos >= 70, "{a:?}");
    // cliente citado com palavra comum do tema: vale
    let b = analisar_texto(
        "Construtora Horizonte começa reforma do telhado da sede em Juiz de Fora",
        &c,
    );
    assert!(b.relevante() && b.servicos.contains(&5), "{b:?}");
}
