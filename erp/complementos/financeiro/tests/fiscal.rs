//! O Financeiro 1.1 com o PostgreSQL de `ENG_TEST_PG` (sem a variável, pula), num banco novo apagado
//! no fim: o DAS pelas tabelas e a lei nova como linha nova (sem programa novo), os impostos lançados
//! a pagar sem duplicar, as retenções, a conciliação do OFX, o DRE, a cobrança, a nota anexada e o
//! pacote do contador. Só dados fictícios.

use base64::Engine;
use chrono::NaiveDate;
use eng_erp_financeiro::banco;
use eng_erp_financeiro::conciliacao::servico as conc;
use eng_erp_financeiro::fiscal::modelo::{DadosReceitaAnterior, DadosRegime, DadosTributo};
use eng_erp_financeiro::fiscal::servico as fiscal;
use eng_erp_financeiro::modelo::{DadosConta, DadosTitulo, Motivo, TipoTitulo};
use eng_erp_financeiro::relatorios::servico::{self as rel, NovoContato};
use eng_erp_financeiro::{anexos, cadastros, contador, servico};
use eng_plataforma::banco::Db;
use eng_sistema::config::ConfigConexao;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::process::Command;

fn d(a: i32, m: u32, dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, dia).unwrap()
}

/// A conexão de `ENG_TEST_PG` num banco novo com o schema `financeiro` (e o psql para criar).
fn banco_de_teste(nome: &str) -> Option<(ConfigConexao, String)> {
    let url = std::env::var("ENG_TEST_PG").ok()?;
    let (cred, host) = url.split_once('@')?;
    let (usuario, senha) = cred.split_once(':').unwrap_or((cred, ""));
    let (host, porta) = host.split_once(':').unwrap_or((host, "5432"));
    let cfg = ConfigConexao {
        host: host.into(),
        porta: porta.parse().ok()?,
        usuario: usuario.into(),
        senha: senha.into(),
        banco: nome.into(),
    };
    for (sql, db) in [
        (format!("CREATE DATABASE {nome}"), "postgres"),
        ("CREATE SCHEMA financeiro".into(), nome),
    ] {
        psql(&cfg, &sql, db);
    }
    Some((cfg, nome.to_string()))
}

fn psql(c: &ConfigConexao, sql: &str, db: &str) {
    let ok = Command::new("psql")
        .args([
            "-h",
            &c.host,
            "-p",
            &c.porta.to_string(),
            "-U",
            &c.usuario,
            "-d",
            db,
            "-qc",
            sql,
        ])
        .env("PGPASSWORD", &c.senha)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(ok, "psql: {sql}");
}

/// Um título lançado à mão.
async fn titulo(db: &Db, tipo: TipoTitulo, pessoa: &str, venc: NaiveDate, valor: Decimal) -> i64 {
    let t = servico::salvar(
        db,
        None,
        DadosTitulo {
            tipo,
            pessoa: pessoa.into(),
            descricao: format!("Serviço para {pessoa}"),
            vencimento: Some(venc),
            valor,
            ..Default::default()
        },
        d(2026, 11, 14),
    )
    .await
    .unwrap();
    t.titulo.id
}

/// Simples, Anexo III, com 12 meses de 20 mil antes de novembro e 25 mil em novembro.
async fn simples_com_historico(db: &Db) -> i64 {
    fiscal::salvar_regime(
        db,
        None,
        DadosRegime {
            vigente_desde: Some(d(2026, 1, 1)),
            anexo: Some("III".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    for i in 0..12 {
        let m = d(2025, 11, 1)
            .checked_add_months(chrono::Months::new(i))
            .unwrap();
        let r = DadosReceitaAnterior {
            mes: Some(m),
            receita: dec!(20000),
            folha: dec!(0),
        };
        fiscal::salvar_receita_anterior(db, r).await.unwrap();
    }
    titulo(
        db,
        TipoTitulo::Receber,
        "Condomínio Exemplo",
        d(2026, 11, 10),
        dec!(25000),
    )
    .await
}

/// O DAS pela faixa; a lei nova entra como linha nova e vale só dali em diante; lançar não duplica.
async fn impostos_como_dados(db: &Db, rec: i64) {
    let a = fiscal::apurar(db, d(2026, 11, 1)).await.unwrap();
    assert_eq!(
        (a.rbt12, a.total),
        (Some(dec!(240000.00)), dec!(1825.00)),
        "{:?}",
        a.avisos
    );
    let cbs = DadosTributo {
        codigo: "cbs_teste".into(),
        nome: "CBS (exemplo de lei nova)".into(),
        regime: "todos".into(),
        periodo: "mensal".into(),
        aliquota: dec!(1),
        presuncao: dec!(100),
        vence_dia: 25,
        vigente_desde: Some(d(2026, 11, 1)),
        ..Default::default()
    };
    fiscal::salvar_tributo(db, None, cbs).await.unwrap();
    assert_eq!(
        fiscal::apurar(db, d(2026, 11, 1)).await.unwrap().total,
        dec!(2075.00),
        "+ 1 % de 25 mil"
    );
    assert_eq!(
        fiscal::apurar(db, d(2026, 10, 1))
            .await
            .unwrap()
            .impostos
            .len(),
        1,
        "outubro sem a lei nova"
    );
    let l = fiscal::lancar(db, d(2026, 11, 1)).await.unwrap();
    assert_eq!((l.criados, l.atualizados), (2, 0));
    let l = fiscal::lancar(db, d(2026, 11, 1)).await.unwrap();
    assert_eq!((l.criados, l.atualizados), (0, 0), "de novo não duplica");
    let mut dados = servico::ver(db, rec, d(2026, 11, 14))
        .await
        .unwrap()
        .titulo
        .dados()
        .unwrap();
    dados.valor = dec!(30000);
    servico::salvar(db, Some(rec), dados, d(2026, 11, 14))
        .await
        .unwrap();
    let l = fiscal::lancar(db, d(2026, 11, 1)).await.unwrap();
    assert_eq!(
        (l.criados, l.atualizados, l.apuracao.impostos[0].valor),
        (0, 2, dec!(2190.00))
    );
    let r = fiscal::calcular_retencoes(
        db,
        dec!(1000),
        d(2026, 11, 1),
        &["iss".into(), "irrf".into(), "pcc".into()],
    )
    .await
    .unwrap();
    assert_eq!(r.total, dec!(50.00), "no Simples, só o ISS");
}

const OFX: &str = "OFXHEADER:100\nDATA:OFXSGML\nCHARSET:1252\n\n<OFX><BANKMSGSRSV1><STMTTRNRS><STMTRS><BANKTRANLIST>\
    <DTSTART>20261101<DTEND>20261113\
    <STMTTRN><TRNTYPE>CREDIT<DTPOSTED>20261110<TRNAMT>30000.00<FITID>F1<MEMO>PIX CONDOMINIO EXEMPLO</STMTTRN>\
    <STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20261112<TRNAMT>-12.90<FITID>F2<MEMO>TARIFA PACOTE</STMTTRN>\
    <STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20261113<TRNAMT>-500.00<FITID>F3<MEMO>TRANSF ENTRE CONTAS</STMTTRN>\
    </BANKTRANLIST><LEDGERBAL><BALAMT>34487.10</LEDGERBAL></STMTRS></STMTTRNRS></BANKMSGSRSV1></OFX>";

/// O OFX entra, cada lançamento se resolve com um clique, importar de novo não repete, estornar solta.
async fn conciliacao(db: &Db, rec: i64) -> i64 {
    let conta = DadosConta {
        nome: "Banco Exemplo".into(),
        saldo_inicial: dec!(5000),
        saldo_em: Some(d(2026, 11, 1)),
        ..Default::default()
    };
    let conta = cadastros::salvar_conta(db, None, conta, d(2026, 11, 14))
        .await
        .unwrap()[0]
        .id;
    let b64 = base64::engine::general_purpose::STANDARD.encode(OFX);
    let i = conc::importar(db, conta, "extrato.ofx", &b64)
        .await
        .unwrap();
    assert_eq!(
        (i.novos, i.repetidos, i.saldo_final),
        (3, 0, Some(dec!(34487.10)))
    );
    assert_eq!(
        conc::importar(db, conta, "extrato.ofx", &b64)
            .await
            .unwrap()
            .repetidos,
        3
    );
    let c = conc::conciliacao(db, conta).await.unwrap();
    let pix = &c.pendentes[0];
    assert_eq!(
        pix.titulos.first().map(|t| t.id),
        Some(rec),
        "sugere o título de 30 mil"
    );
    let (pix, tarifa, transf) = (pix.item.id, c.pendentes[1].item.id, c.pendentes[2].item.id);
    conc::com_titulo(db, pix, rec, d(2026, 11, 14))
        .await
        .unwrap();
    assert_eq!(
        servico::ver(db, rec, d(2026, 11, 14))
            .await
            .unwrap()
            .titulo
            .status,
        "pago"
    );
    let novo = conc::NovoDoExtrato {
        pessoa: Some("Banco Exemplo".into()),
        ..Default::default()
    };
    conc::com_novo(db, tarifa, novo, d(2026, 11, 14))
        .await
        .unwrap();
    let m = Motivo {
        motivo: "Transferência para a poupança".into(),
        em: None,
    };
    let c = conc::ignorar(db, transf, m, d(2026, 11, 14)).await.unwrap();
    assert!(c.pendentes.is_empty());
    assert_eq!(
        c.conta.saldo,
        dec!(34987.10),
        "5.000 + 30.000 − 12,90 (a transferência não é despesa)"
    );
    assert_eq!(conc::desfazer(db, transf).await.unwrap().pendentes.len(), 1);
    let baixa = servico::ver(db, rec, d(2026, 11, 14)).await.unwrap().baixas[0].id;
    let m = Motivo {
        motivo: "Baixa de teste".into(),
        em: None,
    };
    servico::estornar(db, baixa, m, d(2026, 11, 14))
        .await
        .unwrap();
    let c = conc::conciliacao(db, conta).await.unwrap();
    assert_eq!(c.pendentes.len(), 2, "o PIX voltou a pendente");
    conc::com_titulo(db, pix, rec, d(2026, 11, 14))
        .await
        .unwrap();
    conta
}

/// O DRE, a cobrança, a nota anexada e o pacote do contador.
async fn relatorios(db: &Db, rec: i64) {
    let dre = rel::dre(db, d(2026, 11, 1), "competencia").await.unwrap();
    let linha = |r: &str| {
        dre.linhas
            .iter()
            .find(|l| l.rotulo == r)
            .map(|l| l.mes)
            .unwrap()
    };
    // 30.000 − impostos (DAS 2.190 + CBS 300) − tarifa sem categoria 12,90
    assert_eq!(linha("= Receita líquida"), dec!(27510.00));
    assert_eq!(linha("= Resultado do período"), dec!(27497.10));
    let atrasado = titulo(
        db,
        TipoTitulo::Receber,
        "Indústria Exemplo",
        d(2026, 10, 5),
        dec!(1800),
    )
    .await;
    let l = rel::cobranca(db, d(2026, 11, 14)).await.unwrap();
    assert!(
        l[0].cobrar_hoje && l[0].mensagem.contains("R$ 1.800,00"),
        "{:?}",
        l[0]
    );
    let contato = NovoContato {
        titulos: vec![atrasado],
        canal: "whatsapp".into(),
        proximo_contato: Some(d(2026, 11, 20)),
        ..Default::default()
    };
    let l = rel::registrar(db, contato, d(2026, 11, 14)).await.unwrap();
    assert!(!l[0].cobrar_hoje, "o próximo contato é no dia 20");
    let pdf = base64::engine::general_purpose::STANDARD.encode(b"%PDF-1.4 nota fiscal de exemplo");
    let a = anexos::anexar(db, rec, "NF 123.pdf", "", &pdf)
        .await
        .unwrap();
    assert_eq!((a.len(), a[0].tipo.as_str()), (1, "application/pdf"));
    assert_eq!(anexos::abrir(db, a[0].id).await.unwrap().conteudo, pdf);
    assert!(
        anexos::anexar(db, rec, "planilha.xlsx", "", &pdf)
            .await
            .is_err(),
        "só PDF, XML e imagem"
    );
    let pasta = std::env::temp_dir().join(format!("eng-pacote-{}", std::process::id()));
    std::env::set_var("ENG_PACOTE_DIR", &pasta);
    let p = contador::gerar(db, d(2026, 11, 1)).await.unwrap();
    assert!(
        p.arquivos
            .iter()
            .any(|n| n.starts_with("notas") && n.ends_with("NF 123.pdf")),
        "{:?}",
        p.arquivos
    );
    let receitas =
        std::fs::read_to_string(std::path::Path::new(&p.pasta).join("receitas.csv")).unwrap();
    assert!(receitas.contains("Condomínio Exemplo") && receitas.contains("30000,00"));
    assert!(std::fs::metadata(&p.zip).unwrap().len() > 200);
    let _ = std::fs::remove_dir_all(&pasta);
}

#[tokio::test]
async fn financeiro_1_1_com_o_banco() {
    let nome = format!("eng_fin_teste_fiscal_{}", std::process::id());
    let Some((cfg, nome)) = banco_de_teste(&nome) else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    let db = banco::conectar(&cfg).await.unwrap();
    let rec = simples_com_historico(&db).await;
    impostos_como_dados(&db, rec).await;
    conciliacao(&db, rec).await;
    relatorios(&db, rec).await;
    let auditadas: i64 = sqlx::query_scalar("SELECT count(*) FROM auditoria WHERE entidade IN ('regime', 'tributo', 'extrato_item', 'cobranca', 'anexo')")
        .fetch_one(&db)
        .await
        .unwrap();
    assert!(auditadas >= 8, "toda gravação auditada ({auditadas})");
    db.close().await;
    psql(
        &cfg,
        &format!("DROP DATABASE {nome} WITH (FORCE)"),
        "postgres",
    );
}
