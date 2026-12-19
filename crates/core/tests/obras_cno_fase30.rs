//! Teste da fase 30 com PostgreSQL de verdade (`ENG_TEST_PG`, um banco novo apagado no fim; sem a variável, pula):
//!   [F30-R01] a configuração gravada com 24 meses passa a qualquer início; a aba "Todas" conta todas as obras.
//!   [F30-R02] a lista em páginas de 200, com o total do filtro (antes parava em 1000).
//!   [F30-R03] o Raio-X da empresa da obra pela base da Receita e pelas bases importadas; a filial que falta usa a
//!             matriz; o CNPJ fora da base dá `None`; a pessoa física dá erro; "Raio-X completo" cadastra a empresa.
//! Dados fictícios.

use eng_core::config::ConfigConexao;
use eng_core::db::{self, Db};
use eng_prospeccao::obras_cno::{self, FiltroObrasCno, POR_PAGINA};

/// Um banco novo, só deste teste (o nome leva o processo); `None` sem `ENG_TEST_PG`.
async fn banco() -> Option<(Db, ConfigConexao)> {
    eng_core::reacoes::instalar();
    let url = std::env::var("ENG_TEST_PG").ok()?;
    let (cred, host) = url.split_once('@')?;
    let (usuario, senha) = cred.split_once(':').unwrap_or((cred, ""));
    let (host, porta) = host.split_once(':').unwrap_or((host, "5432"));
    let cfg = ConfigConexao {
        host: host.into(),
        porta: porta.parse().ok()?,
        usuario: usuario.into(),
        senha: senha.into(),
        banco: format!("eng_teste_f30_{}", std::process::id()),
    };
    Some((db::conectar(&cfg).await.expect("conectar no PostgreSQL de teste"), cfg))
}

/// Apaga o banco do teste.
async fn apagar(db: Db, cfg: &ConfigConexao) {
    use sqlx::{ConnectOptions, Executor};
    db.close().await;
    if let Ok(mut c) = cfg.url_manutencao().parse::<sqlx::postgres::PgConnectOptions>().unwrap().connect().await {
        c.execute(format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", cfg.banco).as_str()).await.ok();
    }
}

/// Roda um SQL de teste.
async fn sql(db: &Db, s: &str) {
    sqlx::query(s).execute(db).await.unwrap_or_else(|e| panic!("{s}: {e}"));
}

/// [F30-R01] a migração 0033 troca só o padrão antigo (24 meses); outro número fica.
async fn f30_r01_configuracao_gravada(db: &Db) {
    let migracao = include_str!("../../../migrations/0033_obras_cno_qualquer_inicio.sql");
    sql(db, r#"INSERT INTO parametro (chave, valor) VALUES ('obras_cno_config', '{"cidades":[],"situacoes":["ativa"],"meses":24}')"#).await;
    sql(db, migracao).await;
    assert_eq!(obras_cno::config(db).await.unwrap().meses, 0, "24 meses (o padrão antigo) vira qualquer início");
    sql(db, r#"UPDATE parametro SET valor = '{"cidades":[],"situacoes":["ativa"],"meses":12}' WHERE chave = 'obras_cno_config'"#).await;
    sql(db, migracao).await;
    assert_eq!(obras_cno::config(db).await.unwrap().meses, 12, "o número escolhido fica");
    sql(db, "DELETE FROM parametro WHERE chave = 'obras_cno_config'").await;
    assert_eq!(obras_cno::config(db).await.unwrap().meses, 0, "o padrão novo");
}

/// 450 obras (de pessoa física, sem área): 445 novas, 3 com interesse e 2 descartadas; a 1 é da construtora.
async fn obras(db: &Db) {
    sql(
        db,
        "INSERT INTO crm.obra_cno (cno, nome, situacao, inicio, municipio, uf, marcacao) \
         SELECT '1' || lpad(n::text, 11, '0'), 'Obra ' || n, 'ativa', DATE '2020-01-01' + n, 'Juiz de Fora', 'MG', \
           CASE WHEN n <= 3 THEN 'interesse' WHEN n <= 5 THEN 'descartada' ELSE 'nova' END \
         FROM generate_series(1, 450) n",
    )
    .await;
    sql(
        db,
        "UPDATE crm.obra_cno SET cnpj_responsavel = '11222333000262', nome_empresarial = 'CONSTRUTORA EXEMPLO LTDA', \
         qualificacao = '53' WHERE cno = '100000000006'",
    )
    .await;
}

/// [F30-R01] a aba "Todas"; [F30-R02] as páginas de 200 com o total, sem obra repetida.
async fn f30_r02_paginas(db: &Db) {
    let pagina = |marcacao: Option<&str>, n: i64| {
        let f = FiltroObrasCno { marcacao: marcacao.map(str::to_string), pagina: Some(n), ..Default::default() };
        async move { obras_cno::painel(db, &f).await.unwrap() }
    };
    let p1 = pagina(None, 1).await;
    assert_eq!((p1.todas, p1.total, p1.pagina, p1.por_pagina, p1.obras.len()), (450, 450, 1, POR_PAGINA, 200));
    assert_eq!((p1.novas, p1.interesse, p1.descartadas), (445, 3, 2));
    let p3 = pagina(None, 3).await;
    assert_eq!(p3.obras.len(), 50, "a última página");
    let mut vistas: Vec<String> = Vec::new();
    for n in 1..=3 {
        vistas.extend(pagina(None, n).await.obras.into_iter().map(|o| o.cno));
    }
    vistas.sort();
    vistas.dedup();
    assert_eq!(vistas.len(), 450, "as páginas não repetem nem pulam obra");
    let novas = pagina(Some("nova"), 1).await;
    assert_eq!((novas.total, novas.todas), (445, 450));
    let zero = pagina(None, 0).await;
    assert_eq!(zero.pagina, 1, "a página 0 vira a primeira");
}

/// A construtora na base da Receita: só a matriz (0001) está na base; a obra é da filial (0002).
async fn construtora(db: &Db) {
    for s in [
        "INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) \
         VALUES (11222333, 'CONSTRUTORA EXEMPLO LTDA', 2062, 250000, '03')",
        "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, nome_fantasia, data_inicio, cnae_principal, \
           logradouro, numero, bairro, cep, uf, municipio, telefone1, email) \
         VALUES ('11222333000181', 11222333, true, 'EXEMPLO OBRAS', DATE '2010-05-03', 4120400, 'RUA DAS FLORES', '10', \
           'CENTRO', '36010000', 'MG', 4733, '3232150000', 'contato@construtoraexemplo.com.br')",
        "INSERT INTO receita_socio (cnpj_basico, nome, tipo, qualificacao) VALUES \
           (11222333, 'MARIA EXEMPLO', 2, 49), (11222333, 'JOAO EXEMPLO', 2, 22)",
        "INSERT INTO pgfn_divida (cnpj, sistema, inscricoes, valor, ajuizadas) VALUES ('11222333000181', 'fgts', 2, 85000, 1)",
        "INSERT INTO base_publica (fonte, referencia, registros) VALUES ('pgfn', 'teste', 1)",
    ] {
        sql(db, s).await;
    }
}

/// [F30-R03] o Raio-X da empresa da obra e o cadastro para o Raio-X completo.
async fn f30_r03_empresa_da_obra(db: &Db) {
    let cno = "100000000006";
    let r = obras_cno::raio_x(db, cno).await.unwrap().expect("a raiz está na base");
    let p = &r.dados.perfil;
    assert_eq!((p.nome.as_str(), p.razao_social.as_str()), ("Exemplo Obras", "Construtora Exemplo Ltda"));
    assert_eq!(p.cnpj.as_deref(), Some("11222333000181"), "a matriz no lugar da filial");
    assert_eq!(p.decisor.as_deref(), Some("Maria Exemplo (Sócio-Administrador)"), "{p:?}");
    assert_eq!(p.socios.len(), 2);
    assert!(p.capital_social.is_some() && p.abertura.is_some() && p.atividade.is_some(), "{p:?}");
    assert_eq!(r.dados.presenca.telefone.as_deref(), Some("3232150000"));
    assert!(r.dados.atencao.iter().any(|a| a.contains("11.222.333/0001-81")), "{:?}", r.dados.atencao);
    assert!(r.dados.evidencias.iter().any(|e| e.fonte == "pgfn"), "a base importada: {:?}", r.dados.evidencias);
    assert_eq!(r.origem, "regras");

    // fora da base: None; pessoa física: erro
    sql(db, "UPDATE crm.obra_cno SET cnpj_responsavel = '99888777000166' WHERE cno = '100000000007'").await;
    assert!(obras_cno::raio_x(db, "100000000007").await.unwrap().is_none());
    let pf = obras_cno::raio_x(db, "100000000008").await;
    assert!(format!("{pf:?}").contains("pessoa física"), "{pf:?}");

    // "Raio-X completo": cadastra a empresa uma vez
    let id = obras_cno::empresa(db, cno).await.unwrap();
    assert_eq!(obras_cno::empresa(db, cno).await.unwrap(), id, "a segunda vez acha a mesma");
    let lista = obras_cno::painel(db, &FiltroObrasCno { texto: Some("construtora exemplo".into()), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(lista.obras[0].empresa_id, Some(id), "a lista mostra que já está nas empresas");
}

#[tokio::test]
async fn f30_obras_do_cno_e_a_empresa_da_obra() {
    let Some((db, cfg)) = banco().await else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    f30_r01_configuracao_gravada(&db).await;
    obras(&db).await;
    f30_r02_paginas(&db).await;
    construtora(&db).await;
    f30_r03_empresa_da_obra(&db).await;
    apagar(db, &cfg).await;
}
