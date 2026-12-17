//! Teste das obras do Cadastro Nacional de Obras no Eng CRM (fase 9) com PostgreSQL de verdade (`ENG_TEST_PG`,
//! um banco novo apagado no fim; sem a variável, pula) e um servidor falso no lugar da Receita, que manda o
//! `cno.zip` de exemplo:
//!   [F9-R03] as escolhas (cidades, situações, meses); só as obras das cidades escolhidas são guardadas, com o
//!            responsável, a área e os CNAEs; a obra que some do arquivo fica marcada, nunca apagada.
//!   [F9-R04] a lista com o contato da base da Receita; "Tenho interesse" cria a empresa e a oportunidade
//!            (origem "Obra nova (CNO)"); "Descartar" com o motivo e "Reabrir"; a atualização seguinte não desfaz
//!            o que o Denys decidiu; o Hoje conta as novas até a lista ser aberta.
//! Dados fictícios.

use eng_cno::exemplo::{self, ObraExemplo};
use eng_cno::Situacao;
use eng_core::config::ConfigConexao;
use eng_core::db::{self, Db};
use eng_plataforma::tarefa::Trabalho;
use eng_prospeccao::obras_cno::{
    self, CidadeCno, ConfigObrasCno, DadosInteresseObra, FiltroObrasCno,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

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
        banco: format!("eng_teste_cno_{}", std::process::id()),
    };
    Some((
        db::conectar(&cfg)
            .await
            .expect("conectar no PostgreSQL de teste"),
        cfg,
    ))
}

/// Apaga o banco do teste.
async fn apagar(db: Db, cfg: &ConfigConexao) {
    use sqlx::{ConnectOptions, Executor};
    db.close().await;
    if let Ok(mut c) = cfg
        .url_manutencao()
        .parse::<sqlx::postgres::PgConnectOptions>()
        .unwrap()
        .connect()
        .await
    {
        c.execute(format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", cfg.banco).as_str())
            .await
            .ok();
    }
}

/// O id de um serviço do catálogo inicial.
async fn id_servico(db: &Db, nome: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM servico_catalogo WHERE nome=$1")
        .bind(nome)
        .fetch_one(db)
        .await
        .unwrap()
}

/// A "Receita": `HEAD` com a versão e `GET` com o zip. Devolve a URL.
async fn receita(corpo: Vec<u8>, versao: &'static str) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/cno.zip", l.local_addr().unwrap());
    let corpo = std::sync::Arc::new(corpo);
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            let corpo = corpo.clone();
            tokio::spawn(async move {
                let mut b = vec![0u8; 4096];
                let n = s.read(&mut b).await.unwrap_or(0);
                let cab = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nLast-Modified: {versao}\r\nConnection: close\r\n\r\n",
                    corpo.len()
                );
                let _ = s.write_all(cab.as_bytes()).await;
                if !b[..n].starts_with(b"HEAD") {
                    let _ = s.write_all(&corpo).await;
                }
            });
        }
    });
    url
}

/// Põe no ar a "Receita" com estas obras (as variáveis do `eng-cno` apontam para ela, numa pasta nova).
async fn ligar_receita(obras: &[ObraExemplo], versao: &'static str, rodada: &str) {
    let pasta = std::env::temp_dir().join(format!("eng-crm-cno-{}-{rodada}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let zip = pasta.join("receita.zip");
    exemplo::gravar(&zip, obras).unwrap();
    let url = receita(std::fs::read(&zip).unwrap(), versao).await;
    std::env::set_var("ENG_CNO_URL", url);
    std::env::set_var("ENG_CNO_DIR", pasta.join("copia"));
    std::env::set_var("ENG_CNO_ESPERA_MS", "5");
}

/// A construtora da obra 1 na base da Receita (CNPJ), com o telefone e o e-mail.
async fn construtora_na_receita(db: &Db) {
    sqlx::query(
        "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, cnae_principal, uf, municipio, telefone1, email) \
         VALUES ('11222333000181', 11222333, 4120400, 'MG', 4733, '3232150000', 'contato@construtoraexemplo.com.br')",
    )
    .execute(db)
    .await
    .unwrap();
}

/// [F9-R03] as escolhas: sem cidade não atualiza; a cidade repetida (sem acento) entra uma vez.
async fn escolhas(db: &Db) {
    let r = obras_cno::atualizar(db, "x", &Trabalho::default()).await;
    assert!(format!("{r:?}").contains("Escolha as cidades"), "{r:?}");
    let cidade = |uf: &str, nome: &str| CidadeCno {
        uf: uf.into(),
        nome: nome.into(),
    };
    let c = obras_cno::salvar_config(
        db,
        ConfigObrasCno {
            cidades: vec![cidade("mg", "Juiz de Fora"), cidade("MG", "JUIZ DE FORA")],
            situacoes: vec![Situacao::Ativa, Situacao::Paralisada, Situacao::Encerrada],
            meses: 24,
            faixas: obras_cno::faixas::faixas_padrao(),
        },
    )
    .await
    .unwrap();
    assert_eq!(c.cidades, [cidade("MG", "Juiz de Fora")]);
    assert_eq!(obras_cno::config(db).await.unwrap(), c);
}

/// A lista de uma aba (números do CNO).
async fn aba(db: &Db, marcacao: &str) -> Vec<String> {
    let f = FiltroObrasCno {
        marcacao: Some(marcacao.into()),
        ..Default::default()
    };
    let p = obras_cno::painel(db, &f).await.unwrap();
    p.obras.into_iter().map(|o| o.cno).collect()
}

/// [F25-R01] o tamanho (m²), a pessoa e a ordem: todas as obras de exemplo têm 1.500,5 m²; a casa é de pessoa física.
async fn f25_r01_tamanho_pessoa_e_ordem(db: &Db) {
    let lista = |f: FiltroObrasCno| async move {
        obras_cno::painel(db, &f).await.unwrap().obras.into_iter().map(|o| o.cno).collect::<Vec<_>>()
    };
    let todas = lista(FiltroObrasCno::default()).await;
    assert!(todas.len() >= 3, "{todas:?}");
    let pf = lista(FiltroObrasCno { pessoa: Some("fisica".into()), ..Default::default() }).await;
    assert_eq!(pf, ["900000000003"]);
    let pj = lista(FiltroObrasCno { pessoa: Some("juridica".into()), ..Default::default() }).await;
    assert_eq!(pj.len(), todas.len() - 1);
    let media = lista(FiltroObrasCno { acima_de: Some(500.0), ate: Some(2000.0), ..Default::default() }).await;
    assert_eq!(media.len(), todas.len());
    let grande = lista(FiltroObrasCno { acima_de: Some(2000.0), ..Default::default() }).await;
    assert!(grande.is_empty(), "{grande:?}");
    let pf_primeiro = lista(FiltroObrasCno { ordem: Some("fisica_primeiro".into()), ..Default::default() }).await;
    assert_eq!(pf_primeiro[0], "900000000003");
}

/// [F9-R04] interesse, descarte e reabrir.
async fn decisoes(db: &Db) {
    let servico = id_servico(db, "Laudo NR-35 / Linha de vida").await;
    let dados = || DadosInteresseObra {
        servico_id: Some(servico),
        valor_estimado: None,
    };
    let pf = obras_cno::interesse(db, "900000000003", dados()).await;
    assert!(format!("{pf:?}").contains("pessoa física"), "{pf:?}");
    let op = obras_cno::interesse(db, "900000000001", dados())
        .await
        .unwrap();
    assert_eq!(op.origem_comercial.as_deref(), Some("obra_cno"));
    assert!(
        op.origem_detalhe
            .as_deref()
            .unwrap()
            .starts_with("CNO 90.000.00000/01"),
        "{op:?}"
    );
    let empresa: (String, Option<String>, Option<String>) =
        sqlx::query_as("SELECT cnpj, telefone, email FROM empresa WHERE id = $1")
            .bind(op.empresa_id)
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!(empresa.0, "11222333000181");
    assert_eq!(
        empresa.2.as_deref(),
        Some("contato@construtoraexemplo.com.br"),
        "o contato da base da Receita"
    );
    let de_novo = obras_cno::interesse(db, "900000000001", dados()).await;
    assert!(de_novo.is_err(), "a obra já virou oportunidade");

    let n = obras_cno::descartar(
        db,
        &["900000000002".into(), "900000000001".into()],
        Some("Obra pequena".into()),
    )
    .await
    .unwrap();
    assert_eq!(n, 1, "a com interesse não é descartada");
    obras_cno::descartar(db, &["900000000003".into()], None)
        .await
        .unwrap();
    obras_cno::reabrir(db, "900000000003").await.unwrap();
    assert_eq!(aba(db, "interesse").await, ["900000000001"]);
    assert_eq!(aba(db, "descartada").await, ["900000000002"]);
    assert_eq!(aba(db, "nova").await, ["900000000003"]);
}

/// [F9-R03] a primeira atualização: só Juiz de Fora, nas situações e no início escolhidos; [F9-R04] a lista com
/// o contato da base da Receita e o Hoje.
async fn primeira_atualizacao(db: &Db) {
    ligar_receita(
        &exemplo::obras_padrao(),
        "Fri, 27 Nov 2026 06:00:00 GMT",
        "1",
    )
    .await;
    let r = obras_cno::atualizar(db, "x", &Trabalho::default())
        .await
        .unwrap();
    assert_eq!(
        (r.lidas, r.guardadas, r.novas, r.sumidas),
        (5, 3, 3, 0),
        "BH fica de fora; a de 2019 também"
    );
    let hoje = eng_core::painel::hoje_painel(db).await.unwrap();
    assert_eq!(hoje.obras_cno_novas, 3, "o Hoje conta as novas");

    let f = FiltroObrasCno {
        marcacao: Some("nova".into()),
        texto: Some("torre a".into()),
        ..Default::default()
    };
    let p = obras_cno::painel(db, &f).await.unwrap();
    assert_eq!((p.novas, p.obras.len()), (3, 1));
    let o = &p.obras[0];
    assert_eq!(
        (o.cno.as_str(), o.situacao.as_str(), o.uf.as_deref()),
        ("900000000001", "ativa", Some("MG"))
    );
    assert_eq!(
        o.nome_empresarial.as_deref(),
        Some("CONSTRUTORA EXEMPLO LTDA")
    );
    assert_eq!(
        (o.area, o.cnaes.0.clone()),
        (Some(1500.5), vec!["4120400".to_string()])
    );
    assert_eq!(
        o.telefone1.as_deref(),
        Some("3232150000"),
        "o contato da base da Receita (CNPJ)"
    );
    assert!(p.atualizado_em.is_some());
    assert_eq!(
        obras_cno::novas_para_ver(db).await.unwrap(),
        0,
        "a lista foi aberta"
    );
}

/// [F9-R03] a Receita trocou o arquivo: a obra 3 sumiu e a 2 voltou a andar; nada do que o Denys decidiu é desfeito.
async fn receita_mudou(db: &Db) {
    let mut outra = exemplo::obras_padrao();
    outra.retain(|o| o.cno != "900000000003");
    outra
        .iter_mut()
        .filter(|o| o.cno == "900000000002")
        .for_each(|o| o.situacao = "02");
    ligar_receita(&outra, "Sat, 28 Nov 2026 06:00:00 GMT", "2").await;
    let r = obras_cno::atualizar(db, "x", &Trabalho::default())
        .await
        .unwrap();
    assert_eq!((r.guardadas, r.novas, r.sumidas), (2, 0, 1));
    let todas = obras_cno::painel(db, &FiltroObrasCno::default())
        .await
        .unwrap();
    let ver = |cno: &str| todas.obras.iter().find(|o| o.cno == cno).unwrap().clone();
    assert!(ver("900000000003").fora_do_arquivo, "marcada, não apagada");
    let dois = ver("900000000002");
    assert_eq!(
        (dois.situacao.as_str(), dois.marcacao.as_str()),
        ("ativa", "descartada")
    );
    assert_eq!(dois.motivo.as_deref(), Some("Obra pequena"));
    assert_eq!(ver("900000000001").marcacao, "interesse");
}

#[tokio::test]
async fn f9_r03_f9_r04_obras_do_cno() {
    let Some((db, cfg)) = banco().await else {
        eprintln!("ENG_TEST_PG não definido; teste pulado");
        return;
    };
    construtora_na_receita(&db).await;
    escolhas(&db).await;
    primeira_atualizacao(&db).await;
    f25_r01_tamanho_pessoa_e_ordem(&db).await;
    decisoes(&db).await;
    receita_mudou(&db).await;
    let sql = "SELECT count(*) FROM auditoria WHERE entidade = 'obra_cno'";
    let auditoria: i64 = sqlx::query_scalar(sql).fetch_one(&db).await.unwrap();
    assert_eq!(
        auditoria, 6,
        "2 atualizações, 1 interesse, 2 descartes (a com interesse não conta) e 1 reabertura"
    );
    apagar(db, &cfg).await;
}
