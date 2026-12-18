//! Testes de integração com PostgreSQL real.
//!
//! Usam a conexão de `ENG_TEST_PG` (ex.: `postgres:senha@127.0.0.1:5432`); cada
//! teste cria um banco temporário e o apaga ao final. Sem a variável, são pulados.

use crate::api::App;
use crate::config::ConfigConexao;
use crate::crm::{self, DadosOportunidade, Estagio, MotivoPerda, NovaAtividade};
use crate::db::{self, Db};
use crate::empresa::DadosEmpresa;
use crate::erro::Erro;
use crate::proposta::{self, Aceite, DadosItem};
use crate::{agenda, catalogo, empresa, varredura, vendas};
use rust_decimal_macros::dec;
use serde_json::json;
use sqlx::Executor;
use std::sync::atomic::{AtomicU32, Ordering};

static CONTADOR: AtomicU32 = AtomicU32::new(0);

struct BancoTeste {
    db: Db,
    cfg: ConfigConexao,
}

impl BancoTeste {
    async fn novo() -> Option<BancoTeste> {
        crate::reacoes::instalar();
        let url = std::env::var("ENG_TEST_PG").ok()?;
        let (cred, host) = url.split_once('@')?;
        let (usuario, senha) = cred.split_once(':').unwrap_or((cred, ""));
        let (host, porta) = host.split_once(':').unwrap_or((host, "5432"));
        let n = CONTADOR.fetch_add(1, Ordering::SeqCst);
        let cfg = ConfigConexao {
            host: host.into(),
            porta: porta.parse().ok()?,
            usuario: usuario.into(),
            senha: senha.into(),
            banco: format!("eng_teste_{}_{n}", std::process::id()),
        };
        let db = db::conectar(&cfg)
            .await
            .expect("conectar no PostgreSQL de teste");
        Some(BancoTeste { db, cfg })
    }

    async fn fim(self) {
        use sqlx::ConnectOptions;
        let banco = self.cfg.banco.clone();
        self.db.close().await;
        if let Ok(opts) = self
            .cfg
            .url_manutencao()
            .parse::<sqlx::postgres::PgConnectOptions>()
        {
            if let Ok(mut c) = opts.connect().await {
                c.execute(format!("DROP DATABASE IF EXISTS \"{banco}\" WITH (FORCE)").as_str())
                    .await
                    .ok();
            }
        }
    }
}

macro_rules! banco {
    () => {
        match BancoTeste::novo().await {
            Some(b) => b,
            None => {
                eprintln!("ENG_TEST_PG não definido; teste pulado");
                return;
            }
        }
    };
}

async fn empresa(db: &Db, nome: &str) -> empresa::Empresa {
    empresa::empresa_criar(
        db,
        DadosEmpresa {
            razao_social: nome.into(),
            cidade: Some("Juiz de Fora".into()),
            uf: Some("mg".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap()
}

async fn id_servico(db: &Db, nome: &str) -> i64 {
    let (id,): (i64,) = sqlx::query_as("SELECT id FROM servico_catalogo WHERE nome=$1")
        .bind(nome)
        .fetch_one(db)
        .await
        .unwrap();
    id
}

#[tokio::test]
async fn codigos_sequenciais_e_auditoria() {
    let b = banco!();
    let e1 = empresa(&b.db, "Alfa Guindastes Ltda").await;
    let e2 = empresa(&b.db, "Beta Locações").await;
    let ano = chrono::Datelike::year(&db::hoje());
    assert_eq!(e1.codigo, format!("EMP-{ano}-0001"));
    assert_eq!(e2.codigo, format!("EMP-{ano}-0002"));
    assert_eq!(e1.uf.as_deref(), Some("MG"));
    let (n,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM auditoria WHERE entidade='empresa' AND acao='criar'")
            .fetch_one(&b.db)
            .await
            .unwrap();
    assert_eq!(n, 2);
    b.fim().await;
}

#[tokio::test]
async fn cnpj_invalido_e_duplicado() {
    let b = banco!();
    let r = empresa::empresa_criar(
        &b.db,
        DadosEmpresa {
            razao_social: "X".into(),
            cnpj: Some("11.222.333/0001-00".into()),
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(r, Err(Erro::Validacao { ref campo, .. }) if campo == "cnpj"));
    let d = DadosEmpresa {
        razao_social: "Com CNPJ".into(),
        cnpj: Some("11.222.333/0001-81".into()),
        ..Default::default()
    };
    empresa::empresa_criar(&b.db, d.clone()).await.unwrap();
    let r = empresa::empresa_criar(&b.db, d).await;
    assert!(matches!(r, Err(Erro::Validacao { ref campo, .. }) if campo == "cnpj"));
    b.fim().await;
}

#[tokio::test]
async fn funil_regras_de_estagio() {
    let b = banco!();
    let e = empresa(&b.db, "Gama").await;
    // serviço é obrigatório e do catálogo
    assert!(crm::op_criar(
        &b.db,
        DadosOportunidade {
            origem_comercial: Some(crate::crm::OrigemComercial::Indicacao),
            empresa_id: e.id,
            titulo: "Sem serviço".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap_err()
    .to_string()
    .contains("catálogo"));
    let rig = id_servico(&b.db, "Plano de rigging").await;
    let op = crm::op_criar(
        &b.db,
        DadosOportunidade {
            origem_comercial: Some(crate::crm::OrigemComercial::Indicacao),
            empresa_id: e.id,
            servico_id: Some(rig),
            titulo: "Plano de rigging — tanque".into(),
            valor_estimado: Some(dec!(4800)),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(op.estagio, "prospeccao");
    // perder exige motivo e não pode ser via mover
    assert!(crm::op_mover(&b.db, op.id, Estagio::Perdida).await.is_err());
    let o = crm::op_mover(&b.db, op.id, Estagio::Negociacao)
        .await
        .unwrap();
    assert_eq!(o.probabilidade, dec!(75));
    let o = crm::op_perder(&b.db, op.id, MotivoPerda::Preco)
        .await
        .unwrap();
    assert_eq!(o.estagio, "perdida");
    assert_eq!(o.motivo_perda.as_deref(), Some("preco"));
    // fechada não move; só reabre
    assert!(matches!(
        crm::op_mover(&b.db, op.id, Estagio::Proposta).await,
        Err(Erro::TransicaoInvalida { .. })
    ));
    let o = crm::op_reabrir(&b.db, op.id).await.unwrap();
    assert_eq!(o.estagio, "qualificacao");
    assert!(o.motivo_perda.is_none());

    // follow-up: atividade agendada define próxima atividade
    let amanha = db::hoje() + chrono::Duration::days(1);
    crm::atividade_registrar(
        &b.db,
        NovaAtividade {
            empresa_id: e.id,
            oportunidade_id: Some(op.id),
            descricao: "Ligar para confirmar escopo".into(),
            data: Some(amanha.and_hms_opt(9, 0, 0).unwrap()),
            concluida: Some(false),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let o = crm::op_buscar(&b.db, op.id).await.unwrap();
    assert_eq!(o.proxima_atividade_em, Some(amanha));
    let funil = crm::funil(&b.db).await.unwrap();
    let q = &funil[Estagio::Qualificacao.ordem() as usize];
    assert_eq!(q.quantidade, 1);
    assert_eq!(q.ponderado, dec!(1200));
    b.fim().await;
}

#[tokio::test]
async fn ciclo_comercial_proposta_revisao_e_aceite() {
    let b = banco!();
    let db = &b.db;
    let e = empresa(db, "Delta Indústria").await;
    let rig = id_servico(db, "Plano de rigging").await;
    let op = crm::op_criar(
        db,
        DadosOportunidade {
            origem_comercial: Some(crate::crm::OrigemComercial::Indicacao),
            empresa_id: e.id,
            titulo: "Içamento de trocador".into(),
            servico_id: Some(rig),
            valor_estimado: Some(dec!(6000)),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // proposta Rev.0 já vem com o item do serviço
    let pc = proposta::criar(db, op.id).await.unwrap();
    assert_eq!(pc.proposta.revisao, 0);
    assert_eq!(pc.itens.len(), 1);
    assert_eq!(pc.proposta.total, dec!(6000));
    let pid = pc.proposta.id;
    let pc = proposta::item_salvar(
        db,
        pid,
        None,
        DadosItem {
            servico_id: Some(rig),
            descricao: Some("Acompanhamento em campo".into()),
            qtd: Some(dec!(2.5)),
            valor_unitario: Some(dec!(333.33)),
            opcao: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(pc.proposta.total, dec!(6833.33)); // 2.5 × 333.33 = 833.325 → 833.33

    let pc = proposta::enviar(db, pid).await.unwrap();
    assert_eq!(pc.proposta.status, "enviada");
    assert_eq!(crm::op_buscar(db, op.id).await.unwrap().estagio, "proposta");
    // enviada não pode ser editada
    let r = proposta::item_remover(db, pid, pc.itens[0].id).await;
    assert!(matches!(r, Err(Erro::Regra(_))));

    // revisão copia itens e congela a anterior
    let rev1 = proposta::revisar(db, pid, None, None).await.unwrap();
    assert_eq!(rev1.proposta.revisao, 1);
    assert_eq!(rev1.itens.len(), 2);
    assert_eq!(
        proposta::buscar(db, pid).await.unwrap().status,
        "substituida"
    );
    let r1 = rev1.proposta.id;
    let rev1 = proposta::item_remover(db, r1, rev1.itens[1].id)
        .await
        .unwrap();
    assert_eq!(rev1.proposta.total, dec!(6000));
    proposta::enviar(db, r1).await.unwrap();
    let html = proposta::html(db, r1).await.unwrap();
    assert!(html.contains("Rev.1") && html.contains("R$ 6.000,00"));

    // o aceite fecha a venda: proposta aceita, oportunidade ganha (ADR 0025)
    proposta::aceitar(db, r1, Aceite::default()).await.unwrap();
    assert_eq!(crm::op_buscar(db, op.id).await.unwrap().estagio, "ganha");
    assert_eq!(proposta::buscar(db, r1).await.unwrap().status, "aceita");
    // aceita não aceita de novo
    assert!(proposta::aceitar(db, r1, Aceite::default()).await.is_err());
    b.fim().await;
}

#[tokio::test]
async fn api_painel_busca_e_importacao() {
    let b = banco!();
    let app = App::com_db(b.db.clone()).await;
    let r = app
        .chamar(
            "importar_empresas",
            json!({ "csv": "Razão Social;CNPJ;Cidade;UF\nÉpsilon Munck;11.222.333/0001-81;Juiz de Fora;MG\nZeta;;Matias Barbosa;MG\nDup;11222333000181;;\n" }),
        )
        .await
        .unwrap();
    assert_eq!(r["importadas"], 2);
    assert_eq!(r["ignoradas"], 1);
    let r = app
        .chamar("busca_global", json!({ "texto": "epsilon" }))
        .await
        .unwrap();
    assert_eq!(r[0]["tipo"], "empresa");
    let r = app
        .chamar("busca_global", json!({ "texto": "11222333" }))
        .await
        .unwrap();
    assert_eq!(r.as_array().unwrap().len(), 1);
    let p = app.chamar("painel_hoje", json!({})).await.unwrap();
    assert!(p["totais"]["funil_aberto"].is_string());
    let e = app.chamar("comando_inexistente", json!({})).await;
    assert!(matches!(e, Err(Erro::ComandoDesconhecido(_))));
    let e = app.chamar("empresa_ficha", json!({})).await;
    assert!(matches!(e, Err(Erro::Parametros(_))));
    let lista = app
        .chamar("empresa_listar", json!({ "filtro": { "texto": "matias" } }))
        .await
        .unwrap();
    assert_eq!(lista.as_array().unwrap().len(), 1);
    b.fim().await;
}

#[tokio::test]
async fn empresa_com_dados_da_receita() {
    let b = banco!();
    let e = empresa::empresa_criar(
        &b.db,
        DadosEmpresa {
            razao_social: "PETROLEO BRASILEIRO S A PETROBRAS".into(),
            cnpj: Some("33.000.167/0001-01".into()),
            endereco: Some("Avenida Republica do Chile, 65".into()),
            bairro: Some("Centro".into()),
            cep: Some("20031-912".into()),
            cnae: Some("0600-0/01 — Extração de petróleo e gás natural".into()),
            situacao_receita: Some("ATIVA".into()),
            data_abertura: chrono::NaiveDate::from_ymd_opt(1966, 9, 28),
            consultado_receita: true,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(e.cep.as_deref(), Some("20031912"));
    assert!(e.consultado_receita_em.is_some());
    assert_eq!(e.situacao_receita.as_deref(), Some("ATIVA"));
    let r = empresa::empresa_criar(
        &b.db,
        DadosEmpresa {
            razao_social: "X".into(),
            cep: Some("123".into()),
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(r, Err(Erro::Validacao { ref campo, .. }) if campo == "cep"));
    b.fim().await;
}

// ============================================================ campanhas

mod campanhas {
    use super::BancoTeste;
    use crate::campanha::{
        self, Canal, DadosCampanha, DadosContatoLead, EtapaLead, FiltroLead, Filtros,
    };
    use crate::config::Config;
    use crate::db;
    use crate::fila::{self, Fila};
    use crate::ia::Ia;
    use crate::pesquisa::Pesquisador;
    use crate::progresso::Trabalho;
    use crate::receita::{self, gerar_teste};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Setor cadastrado com esses CNAEs (o mesmo, se já existir).
    async fn setor_teste(db: &crate::db::Db, cnaes: &[i32]) -> i64 {
        if let Some(id) = crate::cadastros::setor_igual(db, cnaes, None, false)
            .await
            .unwrap()
        {
            return id;
        }
        crate::cadastros::setor_salvar(
            db,
            None,
            crate::cadastros::DadosSetor {
                nome: format!("Setor {:?}", cnaes),
                cnaes: cnaes.iter().map(|c| serde_json::json!(c)).collect(),
                ..Default::default()
            },
        )
        .await
        .unwrap()
        .s
        .id
    }

    async fn servico_teste(db: &crate::db::Db) -> i64 {
        super::id_servico(db, "Laudo NR-35 / Linha de vida").await
    }

    #[allow(clippy::too_many_arguments)]
    fn estab(
        basico: &str,
        ordem: &str,
        uf: &str,
        sit: &str,
        cnae: &str,
        fantasia: &str,
        tel: &str,
        email: &str,
    ) -> Vec<String> {
        let dv = {
            // calcula os dígitos verificadores para o CNPJ ser válido
            let base = format!("{basico}{ordem}");
            let n: Vec<u32> = base.chars().map(|c| c.to_digit(10).unwrap()).collect();
            let calc = |n: &[u32], pesos: &[u32]| {
                let s: u32 = n.iter().zip(pesos).map(|(a, b)| a * b).sum();
                if s % 11 < 2 {
                    0
                } else {
                    11 - s % 11
                }
            };
            let d1 = calc(&n, &[5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]);
            let mut n2 = n.clone();
            n2.push(d1);
            let d2 = calc(&n2, &[6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]);
            format!("{d1}{d2}")
        };
        let (ddd, num) = if tel.is_empty() {
            ("", "")
        } else {
            tel.split_at(2)
        };
        [
            basico,
            ordem,
            &dv,
            "1",
            fantasia,
            sit,
            "20150312",
            "00",
            "",
            "",
            "20100105",
            cnae,
            "",
            "RUA",
            "DAS FLORES",
            "100",
            "",
            "CENTRO",
            "30140071",
            uf,
            "4123",
            ddd,
            num,
            "",
            "",
            "",
            "",
            email,
            "",
            "",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }

    fn v(c: &[&str]) -> Vec<String> {
        c.iter().map(|s| s.to_string()).collect()
    }

    fn gerar_base(pasta: &std::path::Path) {
        std::fs::create_dir_all(pasta).unwrap();
        gerar_teste::zip(
            &pasta.join("Estabelecimentos0.zip"),
            "K3241.ESTABELE",
            &[
                estab(
                    "11111111",
                    "0001",
                    "MG",
                    "02",
                    "4120400",
                    "ALFA ENGENHARIA",
                    "31988887777",
                    "contato@alfaengenharia.com.br",
                ),
                estab(
                    "22222222",
                    "0001",
                    "MG",
                    "02",
                    "4120400",
                    "",
                    "3133334444",
                    "beta@gmail.com",
                ),
                estab(
                    "33333333",
                    "0001",
                    "MG",
                    "02",
                    "4120400",
                    "GAMA OBRAS",
                    "",
                    "",
                ),
                estab(
                    "44444444",
                    "0001",
                    "MG",
                    "08",
                    "4120400",
                    "DELTA BAIXADA",
                    "3133330000",
                    "",
                ),
                estab(
                    "55555555",
                    "0001",
                    "SP",
                    "02",
                    "4120400",
                    "EPSILON SP",
                    "1133330000",
                    "",
                ),
                estab(
                    "66666666",
                    "0001",
                    "MG",
                    "02",
                    "5611201",
                    "RESTAURANTE ZETA",
                    "3133331111",
                    "",
                ),
            ],
        );
        gerar_teste::zip(
            &pasta.join("Empresas0.zip"),
            "K3241.EMPRECSV",
            &[
                v(&[
                    "11111111",
                    "ALFA ENGENHARIA E CONSTRUCOES LTDA",
                    "2062",
                    "49",
                    "1500000,00",
                    "05",
                    "",
                ]),
                v(&[
                    "22222222",
                    "BETA CONSTRUTORA LTDA",
                    "2062",
                    "49",
                    "50000,00",
                    "03",
                    "",
                ]),
                v(&[
                    "33333333",
                    "JOSE DA SILVA",
                    "2135",
                    "50",
                    "1000,00",
                    "01",
                    "",
                ]),
                v(&[
                    "66666666",
                    "ZETA ALIMENTOS LTDA",
                    "2062",
                    "49",
                    "10000,00",
                    "01",
                    "",
                ]),
                v(&["99999999", "OUTRA", "2062", "49", "1,00", "01", ""]),
            ],
        );
        gerar_teste::zip(
            &pasta.join("Socios0.zip"),
            "K3241.SOCIOCSV",
            &[
                v(&[
                    "11111111",
                    "2",
                    "MARIA APARECIDA SOUZA",
                    "***123456**",
                    "49",
                    "20100105",
                    "",
                    "",
                    "",
                    "00",
                    "5",
                ]),
                v(&[
                    "11111111",
                    "2",
                    "JOAO PEREIRA",
                    "***654321**",
                    "22",
                    "20120105",
                    "",
                    "",
                    "",
                    "00",
                    "4",
                ]),
                v(&[
                    "99999999", "2", "NINGUEM", "***", "49", "20100105", "", "", "", "00", "4",
                ]),
            ],
        );
        gerar_teste::zip(
            &pasta.join("Cnaes.zip"),
            "F.K03200$Z.D60913.CNAECSV",
            &[
                v(&["4120400", "Construção de edifícios"]),
                v(&["5611201", "Restaurantes e similares"]),
            ],
        );
        gerar_teste::zip(
            &pasta.join("Municipios.zip"),
            "MUNICCSV",
            &[v(&["4123", "BELO HORIZONTE"])],
        );
    }

    /// Servidor HTTP mínimo: IA compatível com OpenAI + site e busca falsos.
    async fn servidor_falso() -> u16 {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            loop {
                let Ok((mut s, _)) = l.accept().await else {
                    break;
                };
                let porta = porta;
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut tmp = [0u8; 8192];
                    loop {
                        let n = s.read(&mut tmp).await.unwrap_or(0);
                        if n == 0 {
                            break;
                        }
                        buf.extend_from_slice(&tmp[..n]);
                        let txt = String::from_utf8_lossy(&buf).to_string();
                        if let Some(fim) = txt.find("\r\n\r\n") {
                            let len = txt[..fim]
                                .lines()
                                .find_map(|l| {
                                    l.to_lowercase()
                                        .strip_prefix("content-length:")
                                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                                })
                                .unwrap_or(0);
                            if buf.len() >= fim + 4 + len {
                                break;
                            }
                        }
                    }
                    let req = String::from_utf8_lossy(&buf).to_string();
                    let linha = req.lines().next().unwrap_or("").to_string();
                    let caminho = linha.split_whitespace().nth(1).unwrap_or("/").to_string();
                    let (tipo, corpo) = if caminho.starts_with("/v1/chat/completions") {
                        let conteudo = if req.contains("segmentos: até 4") {
                            r#"{"motivos":[{"tipo":"obrigacao_fiscalizada","descricao":"Obra precisa de linha de vida projetada com ART","referencia":"NR-35"},{"tipo":"evento","descricao":"Início de obra nova","referencia":""},{"tipo":"inventado","descricao":"curto","referencia":""}],"segmentos":[{"nome":"Construtoras","atividades":["construção de edifícios"],"porque":"Trabalham em altura em todas as obras."},{"nome":"Restaurantes","atividades":["restaurantes"],"porque":"Telhados e fachadas."}]}"#.to_string()
                        } else if req.contains("classifique") {
                            r#"{"classe":"retornar"}"#.to_string()
                        } else if req.contains("Reescreva o rascunho") {
                            r#"{"assunto":"Proposta","texto":"Olá Maria, conseguiu ver a proposta? Fico à disposição. Denys"}"#.to_string()
                        } else if req.contains("aderencia") {
                            if req.contains("RESTAURANTE") || req.contains("Restaurante") {
                                r#"{"resumo":"Restaurante, sem relação com obras.","pontos":[],"aderencia":5,"justificativa":"Não combina.","servicos":[],"decisor":""}"#.to_string()
                            } else {
                                r#"{"resumo":"Construtora de edifícios em BH [1].","pontos":["Faz obras residenciais [1]"],"aderencia":90,"justificativa":"Constrói edifícios.","servicos":["Laudo técnico","Inexistente"],"decisor":"Maria Souza (Sócia-Administradora)"}"#.to_string()
                            }
                        } else if req.contains("assunto:") {
                            r#"{"assunto":"Laudos para a Alfa","corpo":"Olá Maria, tudo bem?"}"#
                                .into()
                        } else if req.contains("cold call") {
                            r#"{"abertura":"Bom dia","perguntas":["P1"],"objecoes":[{"objecao":"Caro","resposta":"Parcelamos"}],"fechamento":"Visita"}"#.into()
                        } else if req.contains("visita presencial") {
                            r#"{"objetivo":"Conhecer","preparar":["a"],"abertura":"Oi","observar":["b"],"perguntas":["c"],"levar":["d"]}"#.into()
                        } else {
                            r#"{"texto":"Olá Maria! Posso enviar mais informações?"}"#.into()
                        };
                        ("application/json", serde_json::json!({
                            "choices": [{ "message": { "role": "assistant", "content": conteudo } }],
                            "usage": { "completion_tokens": 20 }
                        }).to_string())
                    } else if caminho.starts_with("/busca") {
                        (
                            "text/html",
                            format!(
                                r#"<div class="result"><a class="result__a" href="https://cnpj.biz/11111111000191">Alfa no cnpj.biz</a><a class="result__snippet">CNPJ</a></div>
                         <div class="result"><a class="result__a" href="http://alfaengenharia.com.br:{porta}/">Alfa Engenharia - Construtora em BH</a><a class="result__snippet">Edifícios residenciais</a></div>"#
                            ),
                        )
                    } else if caminho == "/robots.txt" {
                        (
                            "text/plain",
                            "User-agent: *\nDisallow: /privado\n".to_string(),
                        )
                    } else if caminho == "/" {
                        ("text/html", r#"<html><head><title>Alfa Engenharia</title></head><body><h1>Alfa Engenharia</h1><p>Construímos edifícios residenciais em BH desde 2010.</p>
                         <a href="/quem-somos">Quem somos</a> <a href="/privado/x">Área restrita</a> <a href="https://wa.me/5531977776666">WhatsApp</a>
                         <a href="https://www.instagram.com/alfaengenharia/">Instagram</a></body></html>"#.to_string())
                    } else if caminho == "/quem-somos" {
                        ("text/html", "<html><body><p>Somos 40 engenheiros. Fale: (31) 3222-1111 ou obras@alfaengenharia.com.br</p></body></html>".to_string())
                    } else {
                        ("text/html", "<html><body>404</body></html>".to_string())
                    };
                    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len());
                    let _ = s.write_all(resp.as_bytes()).await;
                });
            }
        });
        porta
    }

    #[tokio::test]
    async fn base_da_receita_campanha_e_fila() {
        let Some(b) = BancoTeste::novo().await else {
            return;
        };
        let db = &b.db;
        let pasta = std::env::temp_dir().join(format!("eng-teste-receita-{}", std::process::id()));
        gerar_base(&pasta);

        // ---- importação
        let t = Trabalho::default();
        assert!(t.comecar("teste"));
        let n = receita::importar_arquivos(db, &pasta, "2026-09", &["MG".into()], &t)
            .await
            .unwrap();
        assert_eq!(n, 4, "4 ativos em MG");
        let imp = receita::importadas(db).await.unwrap();
        assert_eq!((imp[0].uf.as_str(), imp[0].estabelecimentos), ("MG", 4));
        let (emp,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM receita_empresa")
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(emp, 4, "só empresas com estabelecimento importado");
        let (soc,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM receita_socio")
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(soc, 2);
        assert_eq!(
            receita::cnaes(db, "constru").await.unwrap()[0].codigo,
            4120400
        );
        assert_eq!(receita::cnaes(db, "4120").await.unwrap().len(), 1);
        let mun = receita::municipios(db, &["MG".into()], "belo")
            .await
            .unwrap();
        assert_eq!(mun[0].nome, "Belo Horizonte");
        // reimportar não duplica
        receita::importar_arquivos(db, &pasta, "2026-09", &["MG".into()], &t)
            .await
            .unwrap();
        let (n2,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM receita_estabelecimento")
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(n2, 4);

        // ---- contagem e campanha
        let filtros = Filtros {
            ufs: vec!["MG".into()],
            setores: vec![setor_teste(db, &[4120400, 5611201]).await],
            ..Default::default()
        };
        let c = campanha::contar(db, filtros.clone()).await.unwrap();
        assert_eq!((c.total, c.com_email, c.com_celular), (4, 2, 1));
        assert_eq!(
            c.amostra[0].nome, "Alfa Engenharia",
            "maior prioridade primeiro"
        );
        let so_email = campanha::contar(
            db,
            Filtros {
                contato: Some("email".into()),
                ..filtros.clone()
            },
        )
        .await
        .unwrap();
        assert_eq!(so_email.total, 2);
        let sem_mei = campanha::contar(
            db,
            Filtros {
                excluir_individual: true,
                ..filtros.clone()
            },
        )
        .await
        .unwrap();
        assert_eq!(sem_mei.total, 3);
        let sp = campanha::contar(
            db,
            Filtros {
                ufs: vec!["SP".into()],
                ..filtros.clone()
            },
        )
        .await
        .unwrap();
        assert_eq!(sp.ufs_faltando, vec!["SP"]);
        assert!(
            campanha::criar(
                db,
                DadosCampanha {
                    servico_id: Some(servico_teste(db).await),
                    nome: "SP".into(),
                    filtros: Filtros {
                        ufs: vec!["SP".into()],
                        ..filtros.clone()
                    },
                    oferta: Some("x".into()),
                    ..Default::default()
                }
            )
            .await
            .is_err(),
            "UF não importada"
        );

        let camp = campanha::criar(
            db,
            DadosCampanha {
                servico_id: Some(servico_teste(db).await),
                nome: "Construtoras BH".into(),
                filtros: filtros.clone(),
                oferta: Some("Laudos técnicos de estruturas e NR-12".into()),
                canais: vec![Canal::Whatsapp, Canal::Email, Canal::Ligacao, Canal::Visita],
                gancho: Some("Fiscalização mais rígida em 2026".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(camp.campanha.codigo.starts_with("CP-"));
        assert_eq!(camp.numeros.total, 4);
        assert_eq!(camp.numeros.novo, 4);
        // outra campanha com os mesmos filtros não repete leads
        let outra = campanha::criar(
            db,
            DadosCampanha {
                servico_id: Some(servico_teste(db).await),
                nome: "Repetida".into(),
                filtros: filtros.clone(),
                oferta: Some("x".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(outra.numeros.total, 0);

        let leads = campanha::leads_listar(
            db,
            FiltroLead {
                campanha_id: Some(camp.campanha.id),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(leads.total, 4);
        let alfa = &leads.itens[0];
        assert_eq!(alfa.nome_fantasia.as_deref(), Some("Alfa Engenharia"));
        let l = campanha::lead_buscar(db, alfa.id).await.unwrap();
        assert_eq!(l.decisor_receita().unwrap().0, "Maria Aparecida Souza");
        assert_eq!(l.cidade.as_deref(), Some("Belo Horizonte"));
        assert!(l.prioridade > leads.itens[3].prioridade);

        // ---- fila: IA falsa + site falso
        let porta = servidor_falso().await;
        std::env::set_var("ENG_TESTE_DNS", "alfaengenharia.com.br=127.0.0.1");
        let mut cfg = Config::default();
        cfg.ia.url_externa = Some(format!("http://127.0.0.1:{porta}"));
        cfg.campanhas.usar_navegador = false;
        cfg.campanhas.intervalo_site_s = 1;
        cfg.campanhas.url_busca = Some(format!("http://127.0.0.1:{porta}/busca?q={{q}}"));
        cfg.validacao.verificar_email_dominio = false;
        let ia = Ia::new();
        let fila = Fila::new();
        let mut pesq = Pesquisador::new(&cfg.campanhas).unwrap();
        sqlx::query("UPDATE campanha_lead SET email=NULL WHERE id=$1")
            .bind(alfa.id)
            .execute(db)
            .await
            .unwrap();
        // sem e-mail próprio, o site vem da busca (o diretório de CNPJ é ignorado)
        fila::processar(db, &cfg, &ia, &mut pesq, alfa.id, &fila)
            .await
            .unwrap();
        let l = campanha::lead_buscar(db, alfa.id).await.unwrap();
        assert_eq!(l.etapa(), EtapaLead::Mensagens, "nota alta gera mensagens");
        assert_eq!(l.aderencia_ia, Some(90));
        assert_eq!(
            l.servicos_sugeridos.as_ref().unwrap().0,
            Vec::<String>::new(),
            "serviço fora do catálogo é ignorado"
        );
        assert_eq!(
            l.site.as_deref(),
            Some(format!("http://alfaengenharia.com.br:{porta}/").as_str())
        );
        let ct = &l.contatos.as_ref().unwrap().0;
        assert_eq!(ct.whatsapp, vec!["31977776666"]);
        assert!(ct.telefones.contains(&"3132221111".to_string()));
        assert!(ct
            .emails
            .contains(&"obras@alfaengenharia.com.br".to_string()));
        assert_eq!(ct.redes, vec!["https://www.instagram.com/alfaengenharia"]);
        let lv = campanha::lead_ficha(db, alfa.id).await.unwrap();
        let tipos: Vec<&str> = lv.fontes.iter().map(|f| f.tipo.as_str()).collect();
        assert_eq!(
            tipos,
            vec!["busca", "site", "site", "rede_social"],
            "privado/ bloqueado pelo robots.txt"
        );
        // Raio-X: regras (Receita + site) + análise da IA, só com serviços do catálogo
        let rx = crate::raio_x::ver_lead(db, alfa.id)
            .await
            .unwrap()
            .expect("raio-x do lead");
        assert_eq!(rx.origem, "ia");
        assert_eq!(rx.dados.aderencia, Some(90));
        assert!(
            rx.dados.resumo.contains("Construtora"),
            "{}",
            rx.dados.resumo
        );
        assert!(
            rx.dados.temas.iter().any(|(c, _)| c == "obras"),
            "{:?}",
            rx.dados.temas
        );
        assert!(rx.dados.servicos.iter().all(|s| s.servico_id > 0));
        assert!(!rx.dados.perguntas.is_empty());
        assert!(rx.dados.presenca.site.is_some());
        let msgs = campanha::mensagens(db, alfa.id).await.unwrap();
        assert_eq!(msgs.len(), 4);
        let email = msgs.iter().find(|m| m.canal == "email").unwrap();
        assert_eq!(email.assunto.as_deref(), Some("Laudos para a Alfa"));
        assert!(email.conteudo.contains("não envio mais"));
        assert!(msgs
            .iter()
            .find(|m| m.canal == "ligacao")
            .unwrap()
            .conteudo
            .contains("Parcelamos"));

        // agora com o site no ar (lido pelo download simples, respeitando robots.txt)
        let site = format!("http://alfaengenharia.com.br:{porta}/");
        let mut pagina = pesq.ler(&site).await.unwrap();
        assert!(pagina.texto.contains("edifícios residenciais"));
        assert!(
            pesq.ler(&format!("{site}privado/x")).await.is_err(),
            "robots.txt"
        );
        pagina.links.retain(|(t, _)| t == "Quem somos");
        assert_eq!(pagina.links.len(), 1);

        // restaurante: nota baixa, sem mensagens; pedir manualmente gera
        let zeta = leads
            .itens
            .iter()
            .find(|i| i.cnpj.starts_with("66666666"))
            .unwrap();
        fila::processar(db, &cfg, &ia, &mut pesq, zeta.id, &fila)
            .await
            .unwrap();
        let z = campanha::lead_buscar(db, zeta.id).await.unwrap();
        assert_eq!(z.etapa(), EtapaLead::Pesquisado);
        assert!(z.nota.unwrap() < 50);
        assert!(campanha::mensagens(db, zeta.id).await.unwrap().is_empty());
        campanha::lead_pedir_mensagens(db, zeta.id).await.unwrap();
        fila::processar(db, &cfg, &ia, &mut pesq, zeta.id, &fila)
            .await
            .unwrap();
        assert_eq!(
            campanha::lead_buscar(db, zeta.id).await.unwrap().etapa(),
            EtapaLead::Mensagens
        );

        // ---- revisão, contato e conversão
        let msgs = campanha::mensagem_salvar(
            db,
            alfa.id,
            campanha::DadosMensagem {
                canal: Some(Canal::Whatsapp),
                assunto: None,
                conteudo: "Olá Maria, texto revisado".into(),
            },
        )
        .await
        .unwrap();
        assert!(msgs.iter().any(|m| m.canal == "whatsapp" && m.editada));
        let lv = campanha::lead_ficha(db, alfa.id).await.unwrap();
        assert!(
            lv.links
                .whatsapp
                .as_deref()
                .unwrap()
                .starts_with("https://wa.me/5531977776666?text=Ol%C3%A1%20Maria"),
            "WhatsApp do site tem preferência"
        );
        campanha::lead_aprovar(db, alfa.id).await.unwrap();
        campanha::lead_registrar_contato(
            db,
            alfa.id,
            DadosContatoLead {
                canal: Some(Canal::Whatsapp),
                resultado: Some("interessado".into()),
                descricao: Some("Pediu proposta".into()),
                retornar_em: None,
            },
        )
        .await
        .unwrap();
        let conv = campanha::lead_converter(db, alfa.id, Default::default())
            .await
            .unwrap();
        let ficha = crate::visoes::empresa_ficha(db, conv.empresa_id)
            .await
            .unwrap();
        let rx_emp = crate::raio_x::ver_empresa(db, conv.empresa_id)
            .await
            .unwrap()
            .expect("raio-x passa para a empresa");
        assert!(!rx_emp.fontes.is_empty(), "fontes do lead vão junto");
        assert_eq!(
            ficha.empresa.razao_social,
            "Alfa Engenharia e Construcoes Ltda"
        );
        assert_eq!(ficha.empresa.origem.as_deref(), Some("campanha"));
        assert_eq!(ficha.contatos.len(), 2, "sócios viram contatos");
        let op = crate::crm::op_buscar(db, conv.oportunidade_id)
            .await
            .unwrap();
        assert_eq!(op.estagio, "qualificacao");
        assert_eq!(
            campanha::lead_buscar(db, alfa.id).await.unwrap().etapa(),
            EtapaLead::Convertido
        );
        assert!(campanha::lead_converter(db, alfa.id, Default::default())
            .await
            .is_err());

        // ---- não contatar
        let beta = leads
            .itens
            .iter()
            .find(|i| i.cnpj.starts_with("22222222"))
            .unwrap();
        campanha::lead_descartar(db, beta.id, Some("Pediu para sair".into()), true)
            .await
            .unwrap();
        let c = campanha::contar(
            db,
            Filtros {
                excluir_outras_campanhas: false,
                excluir_clientes: false,
                ..filtros.clone()
            },
        )
        .await
        .unwrap();
        assert_eq!(c.total, 3, "beta está na lista de não contatar");
        let c = campanha::contar(
            db,
            Filtros {
                excluir_outras_campanhas: false,
                ..filtros.clone()
            },
        )
        .await
        .unwrap();
        assert_eq!(c.total, 2, "alfa agora é cliente");

        let ver = campanha::ver(db, camp.campanha.id).await.unwrap();
        assert_eq!(
            (
                ver.numeros.convertido,
                ver.numeros.descartado,
                ver.numeros.mensagens
            ),
            (1, 1, 1)
        );

        // ---- remover UF
        assert_eq!(receita::remover_uf(db, "MG", None).await.unwrap(), 4);
        let (emp,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM receita_empresa")
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(emp, 0);
        // a campanha continua com seus dados
        assert_eq!(
            campanha::lead_ficha(db, alfa.id).await.unwrap().nome,
            "Alfa Engenharia"
        );

        let _ = std::fs::remove_dir_all(&pasta);
        b.fim().await;
    }

    /// Servidor SMTP falso: guarda as mensagens recebidas.
    async fn smtp_falso() -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        let caixa = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let c2 = caixa.clone();
        tokio::spawn(async move {
            while let Ok((s, _)) = l.accept().await {
                let caixa = c2.clone();
                tokio::spawn(async move {
                    let (r, mut w) = s.into_split();
                    let mut r = tokio::io::BufReader::new(r);
                    use tokio::io::AsyncBufReadExt;
                    let _ = w.write_all(b"220 falso ESMTP\r\n").await;
                    let mut linha = String::new();
                    loop {
                        linha.clear();
                        if r.read_line(&mut linha).await.unwrap_or(0) == 0 {
                            break;
                        }
                        let cmd = linha.trim().to_uppercase();
                        let resp: &[u8] = if cmd.starts_with("EHLO") {
                            b"250-falso\r\n250 AUTH PLAIN LOGIN\r\n"
                        } else if cmd.starts_with("AUTH") {
                            b"235 2.7.0 ok\r\n"
                        } else if cmd.starts_with("DATA") {
                            let _ = w.write_all(b"354 manda\r\n").await;
                            let mut corpo = String::new();
                            loop {
                                let mut l2 = String::new();
                                if r.read_line(&mut l2).await.unwrap_or(0) == 0 || l2 == ".\r\n" {
                                    break;
                                }
                                corpo.push_str(&l2);
                            }
                            caixa.lock().unwrap().push(corpo);
                            b"250 2.0.0 ok\r\n"
                        } else if cmd.starts_with("QUIT") {
                            let _ = w.write_all(b"221 tchau\r\n").await;
                            break;
                        } else {
                            b"250 ok\r\n"
                        };
                        let _ = w.write_all(resp).await;
                    }
                });
            }
        });
        (porta, caixa)
    }

    /// Servidor IMAP falso com as mensagens dadas (uid, bytes).
    #[allow(clippy::type_complexity)]
    async fn imap_falso(msgs: std::sync::Arc<std::sync::Mutex<Vec<(u32, Vec<u8>)>>>) -> u16 {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((s, _)) = l.accept().await {
                let msgs = msgs.clone();
                tokio::spawn(async move {
                    let (r, mut w) = s.into_split();
                    let mut r = tokio::io::BufReader::new(r);
                    use tokio::io::AsyncBufReadExt;
                    let _ = w.write_all(b"* OK IMAP4rev1 falso\r\n").await;
                    let mut linha = String::new();
                    loop {
                        linha.clear();
                        if r.read_line(&mut linha).await.unwrap_or(0) == 0 {
                            break;
                        }
                        let partes: Vec<&str> = linha.trim().splitn(2, ' ').collect();
                        let (tag, resto) = (partes[0], partes.get(1).copied().unwrap_or(""));
                        let up = resto.to_uppercase();
                        let lista = msgs.lock().unwrap().clone();
                        let mut out: Vec<u8> = vec![];
                        if up.starts_with("SELECT") {
                            out.extend(format!("* {} EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n{tag} OK [READ-WRITE] SELECT ok\r\n", lista.len()).bytes());
                        } else if up.starts_with("UID SEARCH") {
                            let uids: Vec<String> = lista.iter().map(|m| m.0.to_string()).collect();
                            out.extend(
                                format!("* SEARCH {}\r\n{tag} OK SEARCH ok\r\n", uids.join(" "))
                                    .bytes(),
                            );
                        } else if up.starts_with("UID FETCH") {
                            let conjunto = resto.split_whitespace().nth(2).unwrap_or("");
                            let pedidos: Vec<u32> =
                                conjunto.split(',').filter_map(|x| x.parse().ok()).collect();
                            let so_cab = up.contains("HEADER");
                            for (i, (uid, bytes)) in lista.iter().enumerate() {
                                if !pedidos.is_empty() && !pedidos.contains(uid) {
                                    continue;
                                }
                                let txt = String::from_utf8_lossy(bytes).to_string();
                                let dados = if so_cab {
                                    txt.split("\r\n\r\n").next().unwrap_or("").to_string()
                                        + "\r\n\r\n"
                                } else {
                                    txt
                                };
                                let secao = if so_cab { "BODY[HEADER]" } else { "BODY[]" };
                                out.extend(
                                    format!(
                                        "* {} FETCH (UID {uid} {secao} {{{}}}\r\n",
                                        i + 1,
                                        dados.len()
                                    )
                                    .bytes(),
                                );
                                out.extend(dados.bytes());
                                out.extend(b")\r\n");
                            }
                            out.extend(format!("{tag} OK FETCH ok\r\n").bytes());
                        } else if up.starts_with("LOGOUT") {
                            out.extend(format!("* BYE\r\n{tag} OK LOGOUT ok\r\n").bytes());
                            let _ = w.write_all(&out).await;
                            break;
                        } else {
                            out.extend(format!("{tag} OK feito\r\n").bytes());
                        }
                        let _ = w.write_all(&out).await;
                    }
                });
            }
        });
        porta
    }

    fn resposta(
        uid: u32,
        de: &str,
        em_resposta: &str,
        assunto: &str,
        texto: &str,
    ) -> (u32, Vec<u8>) {
        (
            uid,
            format!(
                "From: {de}\r\nTo: denys@gmail.com\r\nMessage-ID: <r{uid}@mail.cliente.com.br>\r\nIn-Reply-To: {em_resposta}\r\nReferences: {em_resposta}\r\nSubject: {assunto}\r\nDate: Wed, 14 Oct 2026 10:00:00 -0300\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{texto}\r\n"
            )
            .into_bytes(),
        )
    }

    /// 1.4: fila de e-mail com ritmo, leitura de respostas, confirmação e mensagem pronta da tarefa.
    #[tokio::test]
    async fn email_ritmo_respostas_e_mensagens() {
        let Some(b) = BancoTeste::novo().await else {
            return;
        };
        let db = &b.db;
        let pasta = std::env::temp_dir().join(format!("eng-teste-email-{}", std::process::id()));
        gerar_base(&pasta);
        let t = Trabalho::default();
        assert!(t.comecar("teste"));
        receita::importar_arquivos(db, &pasta, "2026-09", &["MG".into()], &t)
            .await
            .unwrap();
        crate::escritorio::salvar(
            db,
            crate::escritorio::Escritorio {
                razao_social: "Denys Engenharia".into(),
                responsavel: Some("Denys".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let mut modelos = std::collections::BTreeMap::new();
        modelos.insert(
            "email".to_string(),
            campanha::ModeloMensagem {
                assunto: Some("Laudos para a {empresa}".into()),
                texto: "Olá {primeiro_nome}, aqui é {remetente}.".into(),
            },
        );
        let camp = campanha::criar(
            db,
            DadosCampanha {
                servico_id: Some(servico_teste(db).await),
                nome: "E-mail".into(),
                filtros: Filtros {
                    ufs: vec!["MG".into()],
                    setores: vec![setor_teste(db, &[4120400]).await],
                    ..Default::default()
                },
                oferta: Some("laudos NR-12".into()),
                canais: vec![Canal::Email],
                modelos: Some(modelos),
                usar_ia_pesquisa: Some(false),
                usar_ia_mensagens: Some(false),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let mut cfg = Config::default();
        cfg.campanhas.pesquisar_web = false;
        let ia = Ia::new();
        let fila_ = Fila::new();
        let mut pesq = Pesquisador::new(&cfg.campanhas).unwrap();
        let leads = campanha::leads_listar(
            db,
            FiltroLead {
                campanha_id: Some(camp.campanha.id),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        for l in &leads.itens {
            campanha::lead_pedir_mensagens(db, l.id).await.ok();
            sqlx::query("UPDATE campanha_lead SET etapa='novo' WHERE id=$1 AND etapa='pesquisado'")
                .bind(l.id)
                .execute(db)
                .await
                .unwrap();
            fila::processar(db, &cfg, &ia, &mut pesq, l.id, &fila_)
                .await
                .unwrap();
            let x = campanha::lead_buscar(db, l.id).await.unwrap();
            if x.etapa() == EtapaLead::Mensagens {
                campanha::lead_aprovar(db, l.id).await.unwrap();
            }
        }
        let alfa = leads
            .itens
            .iter()
            .find(|i| i.cnpj.starts_with("11111111"))
            .unwrap()
            .id;
        let beta = leads
            .itens
            .iter()
            .find(|i| i.cnpj.starts_with("22222222"))
            .unwrap()
            .id;

        let (p_smtp, caixa) = smtp_falso().await;
        let msgs = std::sync::Arc::new(std::sync::Mutex::new(Vec::<(u32, Vec<u8>)>::new()));
        let p_imap = imap_falso(msgs.clone()).await;
        let ce = crate::config::ConfigEmail {
            ativo: true,
            endereco: "denys@gmail.com".into(),
            senha_app: "abcd efgh ijkl mnop".into(),
            smtp_host: "127.0.0.1".into(),
            smtp_porta: p_smtp,
            imap_host: "127.0.0.1".into(),
            imap_porta: p_imap,
            seguranca: "nenhuma".into(),
            limite_inicial: 1,
            intervalo_min_s: 0,
            hora_inicio: 0,
            hora_fim: 24,
            ..Default::default()
        };
        crate::email::testar(&ce).await.unwrap();
        let lote = crate::email::enfileirar_campanha(db, &ce, camp.campanha.id)
            .await
            .unwrap();
        assert_eq!(lote.enfileirados, 2, "{lote:?}");
        assert_eq!(
            crate::email::enfileirar_campanha(db, &ce, camp.campanha.id)
                .await
                .unwrap()
                .ja_na_fila,
            2
        );
        let fila_envios = crate::email::listar(db, Default::default()).await.unwrap();
        assert!(fila_envios
            .iter()
            .all(|e| e.corpo.contains("responder SAIR")));

        // ritmo: 1 primeiro contato por dia (limite_inicial = 1), só em dia útil
        let cal = crate::calendario::Calendario::carregar(db).await.unwrap();
        let util = cal
            .proximo_util(db::hoje() + chrono::Duration::days(1))
            .and_hms_opt(10, 0, 0)
            .unwrap();
        let e1 = crate::email::proximo(db, &ce, util)
            .await
            .unwrap()
            .expect("primeiro envio");
        crate::email::enviar(db, &ce, &e1).await.unwrap();
        assert!(
            crate::email::proximo(db, &ce, util)
                .await
                .unwrap()
                .is_none(),
            "limite do dia"
        );
        let domingo = (0..7)
            .map(|d| db::hoje() + chrono::Duration::days(d))
            .find(|d| chrono::Datelike::weekday(d) == chrono::Weekday::Sun)
            .unwrap();
        assert!(
            crate::email::proximo(db, &ce, domingo.and_hms_opt(10, 0, 0).unwrap())
                .await
                .unwrap()
                .is_none()
        );
        let enviado = caixa.lock().unwrap()[0].clone();
        assert!(
            enviado.contains(&e1.message_id) && enviado.contains("Subject: Laudos para a"),
            "{enviado}"
        );
        let l1 = campanha::lead_buscar(db, e1.lead_id.unwrap())
            .await
            .unwrap();
        assert_eq!(l1.etapa(), EtapaLead::Contatado);

        // respostas: interessado (ao envio), resposta automática e um e-mail qualquer
        msgs.lock().unwrap().extend([
            resposta(
                1,
                "Fulano <fulano@outra.com>",
                "<nada@x>",
                "Promoção",
                "Compre já",
            ),
            resposta(
                2,
                &format!("Cliente <{}>", e1.para),
                &e1.message_id,
                "Resposta automática: Laudos",
                "Estou de férias até dia 20.",
            ),
            resposta(
                3,
                &format!("Maria Souza <{}>", e1.para),
                &e1.message_id,
                &format!("Re: {}", e1.assunto),
                "Pode me enviar uma proposta?\r\n\r\nEm qua., Denys escreveu:\r\n> Olá",
            ),
        ]);
        let r = crate::email::ler_respostas(db, &ce, None).await.unwrap();
        assert_eq!(
            (r.verificados, r.respostas, r.pendentes),
            (3, 2, 1),
            "{r:?}"
        );
        // lê de novo: nada novo
        assert_eq!(
            crate::email::ler_respostas(db, &ce, None)
                .await
                .unwrap()
                .verificados,
            0
        );
        let resp = crate::email::respostas(db, Some("pendente".into()))
            .await
            .unwrap();
        assert_eq!(resp.len(), 1);
        assert_eq!(resp[0].classificacao, "interessado");
        assert_eq!(
            resp[0].texto.as_deref(),
            Some("Pode me enviar uma proposta?")
        );
        let l1 = campanha::lead_buscar(db, e1.lead_id.unwrap())
            .await
            .unwrap();
        assert!(l1.respondeu);
        // a tarefa de responder já vem com o e-mail pronto, na mesma conversa
        let tarefa = crate::agenda::buscar(db, resp[0].tarefa_id.unwrap())
            .await
            .unwrap();
        let rasc = crate::mensagens::rascunho(db, &tarefa).await.unwrap();
        assert_eq!(rasc.para_email.as_deref(), Some(e1.para.as_str()));
        assert_eq!(
            rasc.em_resposta_a.as_deref(),
            Some("<r3@mail.cliente.com.br>")
        );
        assert!(
            rasc.assunto.starts_with("Re: ") && rasc.texto.starts_with("Olá Maria"),
            "{rasc:?}"
        );
        assert_eq!(rasc.tipo_envio, "resposta");
        crate::email::confirmar(db, resp[0].id, crate::email::Classificacao::Interessado)
            .await
            .unwrap();
        let (n,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM tarefa WHERE tipo='lead_interessado' AND lead_id=$1",
        )
        .bind(e1.lead_id)
        .fetch_one(db)
        .await
        .unwrap();
        assert_eq!(n, 1);

        // o outro lead responde SAIR: aplicado na hora, sem tarefa
        let outro = if e1.lead_id == Some(alfa) { beta } else { alfa };
        let e2: crate::email::Envio = sqlx::query_as(
            "SELECT id, tipo, lead_id, empresa_id, tarefa_id, para, nome_para, assunto, corpo, message_id, em_resposta_a, estado, tentativas, erro, agendado_para, enviado_em, criado_em FROM email_envio WHERE lead_id=$1",
        )
        .bind(outro)
        .fetch_one(db)
        .await
        .unwrap();
        crate::email::enviar(db, &ce, &e2).await.unwrap();
        msgs.lock()
            .unwrap()
            .push(resposta(4, &e2.para, &e2.message_id, "Re: x", "SAIR"));
        let r = crate::email::ler_respostas(db, &ce, None).await.unwrap();
        assert_eq!((r.respostas, r.pendentes), (1, 0));
        let l2 = campanha::lead_buscar(db, outro).await.unwrap();
        assert_eq!(l2.etapa(), EtapaLead::Descartado);
        assert!(
            crate::email::enfileirar(
                db,
                &ce,
                crate::email::NovoEnvio {
                    para: e2.para.clone(),
                    assunto: "x".into(),
                    corpo: "y".into(),
                    ..Default::default()
                }
            )
            .await
            .is_err(),
            "quem pediu SAIR não recebe mais"
        );

        // follow-up de lead sem resposta: gerado pela agenda com a mensagem pronta (Re: do primeiro e-mail)
        sqlx::query("UPDATE campanha_lead SET etapa='contatado', respondeu=FALSE, contatado_em=LOCALTIMESTAMP - INTERVAL '6 day' WHERE id=$1")
            .bind(e1.lead_id)
            .execute(db)
            .await
            .unwrap();
        let v = crate::varredura::varrer(db, &Default::default())
            .await
            .unwrap();
        assert_eq!(v.criadas.get("followup_lead"), Some(&1), "{v:?}");
        let fu = crate::agenda::listar(
            db,
            crate::agenda::FiltroTarefa {
                tipo: Some("followup_lead".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let rasc = crate::mensagens::rascunho(db, &fu[0]).await.unwrap();
        assert_eq!(rasc.em_resposta_a.as_deref(), Some(e1.message_id.as_str()));
        assert!(
            rasc.assunto.starts_with("Re: Laudos para a"),
            "{}",
            rasc.assunto
        );
        assert!(
            rasc.texto.to_lowercase().contains("nr-35"),
            "{}",
            rasc.texto
        );
        assert_eq!(rasc.tipo_envio, "followup");

        let _ = std::fs::remove_dir_all(&pasta);
        b.fim().await;
    }

    /// 1.4: mapa de mercado sugerido pela IA vira motivos, segmentos (CNAEs da base) e hipóteses medidas.
    #[tokio::test]
    async fn mapa_de_mercado_com_ia() {
        let Some(b) = BancoTeste::novo().await else {
            return;
        };
        let db = &b.db;
        let pasta = std::env::temp_dir().join(format!("eng-teste-mapa-{}", std::process::id()));
        gerar_base(&pasta);
        let t = Trabalho::default();
        assert!(t.comecar("teste"));
        receita::importar_arquivos(db, &pasta, "2026-09", &["MG".into()], &t)
            .await
            .unwrap();
        let porta = servidor_falso().await;
        let mut cfg = Config::default();
        cfg.ia.url_externa = Some(format!("http://127.0.0.1:{porta}"));
        let ia = Ia::new();
        let nr35 = super::id_servico(db, "Laudo NR-35 / Linha de vida").await;
        let t = Trabalho::default();
        assert!(t.comecar("mapa"));
        let r = crate::mercado_ia::sugerir(db, &ia, &cfg.ia, &cfg.vendas, &[nr35], &t)
            .await
            .unwrap();
        assert_eq!(
            (r.servicos, r.hipoteses_novas, r.segmentos_novos),
            (1, 2, 2),
            "{r:?}"
        );
        assert_eq!(
            r.motivos_novos, 1,
            "NR-35 já existia; o inventado/curto é ignorado: {r:?}"
        );
        let m = crate::vendas::mercado(db, &cfg.vendas, false)
            .await
            .unwrap();
        assert_eq!(m.len(), 2);
        assert!(m
            .iter()
            .all(|h| h.h.origem == "ia" && h.calculo.forca_max == 5));
        let constr = m
            .iter()
            .find(|h| h.h.segmento_nome.starts_with("Construtoras"))
            .unwrap();
        assert_eq!(
            constr.calculo.tamanho,
            Some(2),
            "construtoras com contato em MG, sem MEI"
        );
        let seg = crate::vendas::segmento_buscar(db, constr.h.segmento_id)
            .await
            .unwrap();
        // o segmento aponta para um setor cadastrado (origem IA) com o CNAE achado na tabela oficial
        assert_eq!(seg.filtros.0.setores.len(), 1);
        let st = crate::cadastros::setor(db, seg.filtros.0.setores[0])
            .await
            .unwrap();
        assert!(
            st.cnaes.iter().any(|c| c.codigo == 4120400),
            "{:?}",
            st.cnaes
        );
        assert_eq!(st.s.origem, "ia");
        // rodar de novo não duplica
        let t2 = Trabalho::default();
        t2.comecar("mapa");
        let r2 = crate::mercado_ia::sugerir(db, &ia, &cfg.ia, &cfg.vendas, &[nr35], &t2)
            .await
            .unwrap();
        assert_eq!(
            (r2.hipoteses_novas, r2.segmentos_novos, r2.motivos_novos),
            (0, 0, 0)
        );
        crate::mercado_ia::aceitar(db, constr.h.id).await.unwrap();
        assert_eq!(
            crate::vendas::hipotese_ver(db, &cfg.vendas, constr.h.id)
                .await
                .unwrap()
                .h
                .origem,
            "engenheiro"
        );
        // sem IA: erro claro (o caminho manual continua)
        let sem = Config::default();
        assert!(
            crate::mercado_ia::sugerir(db, &ia, &sem.ia, &sem.vendas, &[], &t2)
                .await
                .is_err()
        );
        let _ = std::fs::remove_dir_all(&pasta);
        b.fim().await;
    }

    /// Servidor falso do Google Maps (Places API New) e do DNS por HTTPS.
    async fn servidor_maps() -> u16 {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let porta = l.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut tmp = [0u8; 8192];
                    loop {
                        let n = s.read(&mut tmp).await.unwrap_or(0);
                        if n == 0 {
                            break;
                        }
                        buf.extend_from_slice(&tmp[..n]);
                        let txt = String::from_utf8_lossy(&buf).to_string();
                        if let Some(fim) = txt.find("\r\n\r\n") {
                            let len = txt[..fim]
                                .lines()
                                .find_map(|l| {
                                    l.to_lowercase()
                                        .strip_prefix("content-length:")
                                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                                })
                                .unwrap_or(0);
                            if buf.len() >= fim + 4 + len {
                                break;
                            }
                        }
                    }
                    let req = String::from_utf8_lossy(&buf).to_string();
                    let caminho = req.split_whitespace().nth(1).unwrap_or("/").to_string();
                    let (codigo, corpo) = if caminho.starts_with("/v1/places:searchText") {
                        if !req.to_lowercase().contains("x-goog-fieldmask: places.id") {
                            (400, r#"{"error":{"code":400,"message":"FieldMask is a required parameter"}}"#.to_string())
                        } else if req.contains("chave-errada") {
                            (400, r#"{"error":{"code":400,"message":"API key not valid. Please pass a valid API key.","status":"INVALID_ARGUMENT"}}"#.to_string())
                        } else if req.contains("Gama") {
                            (200, r#"{"places":[{"id":"PLACE_GAMA","displayName":{"text":"Gama Comércio"},"formattedAddress":"R. X, 10 - Centro, Belo Horizonte - MG","businessStatus":"CLOSED_PERMANENTLY"}]}"#.to_string())
                        } else if req.contains("Padaria Boa") {
                            (200, r#"{"places":[
                              {"id":"PLACE_OUTRA","displayName":{"text":"Padaria do Zé"},"formattedAddress":"Belo Horizonte - MG","nationalPhoneNumber":"(31) 3999-0000"},
                              {"id":"PLACE_BOA","displayName":{"text":"Padaria Boa"},"formattedAddress":"Rua das Flores, 100 - Centro, Belo Horizonte - MG, 30140-071","nationalPhoneNumber":"(31) 3333-4444","websiteUri":"https://padariaboa.com.br/","businessStatus":"OPERATIONAL"}]}"#.to_string())
                        } else {
                            (200, "{}".to_string())
                        }
                    } else if caminho.starts_with("/dns") {
                        if caminho.contains("naoexiste.com.br") {
                            (200, r#"{"Status":3}"#.to_string())
                        } else if caminho.contains("semmx.com.br") {
                            (200, r#"{"Status":0,"Answer":[]}"#.to_string())
                        } else if caminho.contains("type=MX") {
                            (200, r#"{"Status":0,"Answer":[{"name":"x.","type":15,"data":"10 mx.x."}]}"#.to_string())
                        } else {
                            (
                                200,
                                r#"{"Status":0,"Answer":[{"type":1,"data":"1.2.3.4"}]}"#
                                    .to_string(),
                            )
                        }
                    } else {
                        (404, "{}".to_string())
                    };
                    let resp = format!(
                        "HTTP/1.1 {codigo} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                        corpo.len()
                    );
                    let _ = s.write_all(resp.as_bytes()).await;
                });
            }
        });
        porta
    }

    async fn lead_cru(
        db: &crate::db::Db,
        camp: i64,
        cnpj: &str,
        nome: &str,
        tel1: &str,
        tel2: &str,
        email: &str,
    ) -> i64 {
        let r: i64 = sqlx::query_scalar(
            "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, nome_fantasia, cidade, uf, telefone1, telefone2, email, etapa, prioridade) \
             VALUES ($1, $2, $3, $4, 'Belo Horizonte', 'MG', NULLIF($5,''), NULLIF($6,''), NULLIF($7,''), 'aprovado', 50) RETURNING id",
        )
        .bind(camp)
        .bind(cnpj)
        .bind(format!("{} LTDA", nome.to_uppercase()))
        .bind(nome)
        .bind(tel1)
        .bind(tel2)
        .bind(email)
        .fetch_one(db)
        .await
        .unwrap();
        r
    }

    /// Validação dos contatos: Receita × site × busca × Maps × DNS, contador e decisão do engenheiro.
    #[tokio::test]
    async fn validacao_dos_contatos() {
        use crate::validacao::{self, Opcoes};
        let Some(b) = BancoTeste::novo().await else {
            return;
        };
        let db = &b.db;
        let porta = servidor_maps().await;
        let mut cfg = Config::default();
        cfg.validacao.maps_chave = "AIzaTESTE-chave-de-teste-123456".into();
        cfg.validacao.maps_url = format!("http://127.0.0.1:{porta}");
        cfg.validacao.dns_url = format!("http://127.0.0.1:{porta}/dns");
        let v = &cfg.validacao;

        // base da Receita: o telefone e o e-mail do contador aparecem em 6 outras empresas
        for i in 0..6 {
            sqlx::query(
                "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, cnae_principal, uf, municipio, telefone1, email) \
                 VALUES ($1, $2, 4721102, 'MG', 4123, $3, 'atendimento@escritoriox.com.br')",
            )
            .bind(format!("9000000{i}000100"))
            .bind(90000000 + i)
            .bind("3130001000")
            .execute(db)
            .await
            .unwrap();
        }
        sqlx::query("INSERT INTO campanha (codigo, nome, status, filtros, canais) VALUES ('CP-T', 'Teste', 'ativa', '{}', '[\"email\"]')")
            .execute(db)
            .await
            .unwrap();
        let (camp,): (i64,) = sqlx::query_as("SELECT id FROM campanha WHERE codigo='CP-T'")
            .fetch_one(db)
            .await
            .unwrap();
        let boa = lead_cru(
            db,
            camp,
            "12345678000190",
            "Padaria Boa",
            "3133334444",
            "3130001000",
            "atendimento@escritoriox.com.br",
        )
        .await;
        let gama = lead_cru(
            db,
            camp,
            "23456789000190",
            "Gama Comercio",
            "1033334444",
            "",
            "compras@naoexiste.com.br",
        )
        .await;
        let ze = lead_cru(
            db,
            camp,
            "34567890000190",
            "Ze Sem Nada",
            "3134445555",
            "",
            "ze@semmx.com.br",
        )
        .await;
        // o que a pesquisa guardou: site com celular e e-mail; diretório de CNPJ repetindo a Receita
        sqlx::query("UPDATE campanha_lead SET site='https://padariaboa.com.br/' WHERE id=$1")
            .bind(boa)
            .execute(db)
            .await
            .unwrap();
        for (ordem, tipo, url, texto) in [
            (1, "busca", "https://busca/?q=padaria", "Padaria Boa LTDA - CNPJ — https://cnpj.biz/12345678000190\nTelefone (31) 3000-1000\n\nPadaria Boa — https://padariaboa.com.br/\nPães artesanais"),
            (2, "site", "https://padariaboa.com.br/contato", "Fale conosco pelo (31) 9 8888-7777 ou vendas@padariaboa.com.br"),
        ] {
            sqlx::query("INSERT INTO lead_fonte (lead_id, ordem, tipo, url, titulo, texto) VALUES ($1, $2, $3, $4, 'x', $5)")
                .bind(boa)
                .bind(ordem)
                .bind(tipo)
                .bind(url)
                .bind(texto)
                .execute(db)
                .await
                .unwrap();
        }

        // ---- Padaria Boa: Receita confirmada pelo Maps, contador descartado, site acrescenta
        let r = validacao::validar(
            db,
            v,
            boa,
            Opcoes {
                maps: true,
                maps_de_novo: false,
            },
        )
        .await
        .unwrap();
        let st = |r: &validacao::Validacao, valor: &str| {
            r.contatos
                .iter()
                .find(|c| c.valor == valor)
                .map(|c| c.status.clone())
                .unwrap_or_default()
        };
        assert_eq!(r.situacao, "confirmado", "{}", r.resumo);
        assert_eq!(
            st(&r, "3133334444"),
            "confirmado",
            "Maps tem o mesmo número"
        );
        assert_eq!(
            st(&r, "3130001000"),
            "suspeito_contador",
            "diretório de CNPJ não confirma: {:?}",
            r.contatos
        );
        assert_eq!(st(&r, "31988887777"), "encontrado");
        assert_eq!(
            st(&r, "atendimento@escritoriox.com.br"),
            "suspeito_contador"
        );
        assert_eq!(st(&r, "vendas@padariaboa.com.br"), "encontrado");
        assert_eq!(r.escolhidos.telefone.as_deref(), Some("3133334444"));
        assert_eq!(r.escolhidos.whatsapp.as_deref(), Some("31988887777"));
        assert_eq!(
            r.escolhidos.email.as_deref(),
            Some("vendas@padariaboa.com.br")
        );
        assert_eq!(
            r.maps.as_ref().unwrap().place_id,
            "PLACE_BOA",
            "escolhe pelo nome e cidade"
        );
        let cnt = r.contatos.iter().find(|c| c.valor == "3130001000").unwrap();
        assert!(
            cnt.observacao
                .as_deref()
                .unwrap()
                .contains("mais 6 empresa"),
            "{:?}",
            cnt.observacao
        );
        assert_eq!(validacao::uso_maps(db).await.unwrap(), 1);
        let l = campanha::lead_buscar(db, boa).await.unwrap();
        assert_eq!(
            campanha::email_do_lead(&l).as_deref(),
            Some("vendas@padariaboa.com.br")
        );
        let lv = crate::comandos::campanhas::LeadVer::montar(db, boa)
            .await
            .unwrap();
        let fones: Vec<&str> = lv
            .ficha
            .links
            .telefones
            .iter()
            .map(String::as_str)
            .collect();
        assert_eq!(fones[0], "3133334444");
        assert!(
            !fones.contains(&"3130001000"),
            "contador fora da lista: {fones:?}"
        );
        assert_eq!(lv.validacao.situacao, "confirmado");
        // validar de novo não gasta outra consulta (Maps recente)
        validacao::validar(
            db,
            v,
            boa,
            Opcoes {
                maps: true,
                maps_de_novo: false,
            },
        )
        .await
        .unwrap();
        assert_eq!(validacao::uso_maps(db).await.unwrap(), 1);

        // ---- o engenheiro manda: o número "do contador" é mesmo da empresa
        let id_cnt = cnt.id;
        let r = validacao::marcar(db, v, id_cnt, Some(true)).await.unwrap();
        assert_eq!(st(&r, "3130001000"), "confirmado_engenheiro");
        assert_eq!(r.escolhidos.telefone.as_deref(), Some("3130001000"));
        // e continua valendo depois de validar de novo
        let r = validacao::validar(db, v, boa, Opcoes::default())
            .await
            .unwrap();
        assert_eq!(st(&r, "3130001000"), "confirmado_engenheiro");
        let id_cnt = r
            .contatos
            .iter()
            .find(|c| c.valor == "3130001000")
            .unwrap()
            .id;
        let r = validacao::marcar(db, v, id_cnt, None).await.unwrap();
        assert_eq!(
            st(&r, "3130001000"),
            "suspeito_contador",
            "devolvido à validação automática"
        );

        // ---- Gama: DDD que não existe, domínio inexistente, empresa fechada no Maps
        let r = validacao::validar(
            db,
            v,
            gama,
            Opcoes {
                maps: true,
                maps_de_novo: false,
            },
        )
        .await
        .unwrap();
        assert_eq!(r.situacao, "fechada", "{}", r.resumo);
        assert_eq!(st(&r, "1033334444"), "invalido");
        assert_eq!(st(&r, "compras@naoexiste.com.br"), "invalido");
        assert!(r.resumo.contains("FECHOU"));
        let err = crate::email::enfileirar_lead(db, &cfg.email, gama)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("validação dos contatos"), "{err}");
        // o engenheiro achou o WhatsApp certo
        let r = validacao::adicionar(db, gama, "whatsapp", "(31) 99999-1234")
            .await
            .unwrap();
        assert_eq!(r.escolhidos.whatsapp.as_deref(), Some("31999991234"));
        assert!(validacao::adicionar(db, gama, "email", "sem-arroba")
            .await
            .is_err());

        // ---- Zé: nada na internet, domínio sem e-mail; chave errada no Maps não derruba a validação
        let mut errada = v.clone();
        errada.maps_chave = "chave-errada-0000000000000000".into();
        let r = validacao::validar(
            db,
            &errada,
            ze,
            Opcoes {
                maps: true,
                maps_de_novo: false,
            },
        )
        .await
        .unwrap();
        assert_eq!(st(&r, "ze@semmx.com.br"), "invalido");
        assert_eq!(st(&r, "3134445555"), "so_receita");
        assert_eq!(r.situacao, "sem_confirmacao");
        assert!(
            r.avisos.iter().any(|a| a.contains("recusou a chave")),
            "{:?}",
            r.avisos
        );
        // limite do mês: não consulta
        let mut limitado = v.clone();
        limitado.maps_limite_mes = validacao::uso_maps(db).await.unwrap() as u32;
        let r = validacao::validar(
            db,
            &limitado,
            ze,
            Opcoes {
                maps: true,
                maps_de_novo: true,
            },
        )
        .await
        .unwrap();
        assert!(
            r.avisos.iter().any(|a| a.contains("Limite")),
            "{:?}",
            r.avisos
        );

        // ---- em lote e números da campanha
        let t = Trabalho::default();
        t.comecar("lote");
        let lote = validacao::validar_campanha(db, v, camp, false, &[], false, 50, &t)
            .await
            .unwrap();
        assert_eq!(lote.validados, 3);
        assert_eq!(lote.consultas_maps, 0);
        // Maps em lote só para quem vai ser abordado (nota mínima ou mensagens/aprovado)
        sqlx::query("UPDATE campanha_lead SET etapa='pesquisado', nota=10 WHERE id=$1")
            .bind(ze)
            .execute(db)
            .await
            .unwrap();
        let t = Trabalho::default();
        t.comecar("lote");
        let l2 = validacao::validar_campanha(db, v, camp, false, &[], true, 50, &t)
            .await
            .unwrap();
        assert_eq!(
            l2.consultas_maps, 0,
            "Boa e Gama recentes; Zé abaixo da nota"
        );
        sqlx::query("UPDATE campanha_lead SET nota=60 WHERE id=$1")
            .bind(ze)
            .execute(db)
            .await
            .unwrap();
        let t = Trabalho::default();
        t.comecar("lote");
        let l3 = validacao::validar_campanha(db, v, camp, false, &[], true, 50, &t)
            .await
            .unwrap();
        assert_eq!(l3.consultas_maps, 1, "agora o Zé passa da nota");
        sqlx::query("UPDATE campanha_lead SET etapa='aprovado' WHERE id=$1")
            .bind(ze)
            .execute(db)
            .await
            .unwrap();
        let ver = campanha::ver(db, camp).await.unwrap();
        assert_eq!(ver.numeros.validados, 3);
        assert_eq!(
            (ver.numeros.val_confirmado, ver.numeros.val_problema),
            (1, 1)
        );
        let pend = campanha::leads_listar(
            db,
            FiltroLead {
                campanha_id: Some(camp),
                validacao: Some("problema".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(pend.total, 1);
        // e-mails em lote: Gama fica de fora (sem e-mail válido)
        let lote = crate::email::enfileirar_campanha(db, &cfg.email, camp)
            .await
            .unwrap();
        assert_eq!(
            (lote.contato_invalido, lote.sem_mensagem),
            (2, 1),
            "{lote:?}"
        );

        // ---- dados do Maps não ficam mais de 30 dias
        sqlx::query(
            "UPDATE campanha_lead SET validado_em = LOCALTIMESTAMP - INTERVAL '31 day' WHERE id=$1",
        )
        .bind(boa)
        .execute(db)
        .await
        .unwrap();
        assert_eq!(validacao::limpar_maps_antigos(db).await.unwrap(), 1);
        assert!(validacao::ver(db, boa).await.unwrap().maps.is_none());
        let (m,): (String,) =
            sqlx::query_as("SELECT CAST(maps AS TEXT) FROM campanha_lead WHERE id=$1")
                .bind(boa)
                .fetch_one(db)
                .await
                .unwrap();
        assert!(m.contains("PLACE_BOA") && !m.contains("3333"), "{m}");
        b.fim().await;
    }

    /// Marco 0 e 2: campanha sem IA (modelos + pesquisa manual) e piloto de hipótese.
    #[tokio::test]
    async fn campanha_sem_ia_e_piloto() {
        let Some(b) = BancoTeste::novo().await else {
            return;
        };
        let db = &b.db;
        let pasta = std::env::temp_dir().join(format!("eng-teste-piloto-{}", std::process::id()));
        gerar_base(&pasta);
        let t = Trabalho::default();
        assert!(t.comecar("teste"));
        receita::importar_arquivos(db, &pasta, "2026-09", &["MG".into()], &t)
            .await
            .unwrap();
        crate::escritorio::salvar(
            db,
            crate::escritorio::Escritorio {
                razao_social: "Denys Engenharia".into(),
                responsavel: Some("Denys".into()),
                telefone: Some("31999990000".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let filtros = Filtros {
            ufs: vec!["MG".into()],
            setores: vec![setor_teste(db, &[4120400, 5611201]).await],
            ..Default::default()
        };
        let mut modelos = std::collections::BTreeMap::new();
        modelos.insert(
            "whatsapp".to_string(),
            campanha::ModeloMensagem {
                assunto: None,
                texto: "Olá {primeiro_nome}, aqui é {remetente}, da {escritorio}. Atendemos {empresa} em {cidade} com {servico}.".into(),
            },
        );
        let camp = campanha::criar(
            db,
            DadosCampanha {
                servico_id: Some(servico_teste(db).await),
                nome: "Sem IA".into(),
                filtros: filtros.clone(),
                oferta: Some("laudos NR-12".into()),
                canais: vec![Canal::Whatsapp, Canal::Email],
                modelos: Some(modelos),
                usar_ia_pesquisa: Some(false),
                usar_ia_mensagens: Some(false),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(!camp.campanha.usar_ia_pesquisa && camp.campanha.modelo(Canal::Whatsapp).is_some());
        let leads = campanha::leads_listar(
            db,
            FiltroLead {
                campanha_id: Some(camp.campanha.id),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let alfa = &leads.itens[0];
        // fila sem IA instalada: não para, usa a nota da Receita e o modelo
        let mut cfg = Config::default();
        cfg.campanhas.pesquisar_web = false;
        cfg.campanhas.usar_navegador = false;
        assert!(!crate::ia::disponivel(&cfg.ia));
        let ia = Ia::new();
        let fila_ = Fila::new();
        let mut pesq = Pesquisador::new(&cfg.campanhas).unwrap();
        fila::processar(db, &cfg, &ia, &mut pesq, alfa.id, &fila_)
            .await
            .unwrap();
        let l = campanha::lead_buscar(db, alfa.id).await.unwrap();
        assert_eq!(l.etapa(), EtapaLead::Mensagens);
        assert_eq!(l.nota, Some(l.prioridade));
        let msgs = campanha::mensagens(db, alfa.id).await.unwrap();
        assert_eq!(msgs.len(), 1, "só o canal com modelo");
        assert_eq!(
            msgs[0].conteudo,
            "Olá Maria, aqui é Denys, da Denys Engenharia. Atendemos Alfa Engenharia em Belo Horizonte com Laudo NR-35 / Linha de vida."
        );
        // sem modelo nem IA para um canal: o lead fica para o engenheiro escrever
        let gama = leads
            .itens
            .iter()
            .find(|i| i.cnpj.starts_with("33333333"))
            .unwrap();
        let p = campanha::lead_editar_pesquisa(
            db,
            gama.id,
            campanha::DadosPesquisaLead {
                site: Some("https://gamaobras.com.br".into()),
                resumo: Some("Pequena construtora de reformas".into()),
                notas: Some("Liguei, o dono atende à tarde".into()),
                nota: Some(70),
                telefones: Some(vec!["31 3333-2222".into()]),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(p.etapa(), EtapaLead::Pesquisado);
        assert_eq!(p.nota, Some(70));
        assert_eq!(p.notas.as_deref(), Some("Liguei, o dono atende à tarde"));
        assert_eq!(p.contatos.unwrap().0.telefones, vec!["31 3333-2222"]);
        // mensagem escrita à mão num lead novo
        let beta = leads
            .itens
            .iter()
            .find(|i| i.cnpj.starts_with("22222222"))
            .unwrap();
        campanha::mensagem_salvar(
            db,
            beta.id,
            campanha::DadosMensagem {
                canal: Some(Canal::Email),
                assunto: Some("Laudos".into()),
                conteudo: "Texto meu".into(),
            },
        )
        .await
        .unwrap();
        assert_eq!(
            campanha::lead_buscar(db, beta.id).await.unwrap().etapa(),
            EtapaLead::Mensagens
        );

        // ---- hipótese + piloto
        let cv = crate::config::ConfigVendas::default();
        let seg = crate::vendas::segmento_salvar(
            db,
            None,
            crate::vendas::DadosSegmento {
                nome: "Construtoras de MG".into(),
                filtros: filtros.clone(),
            },
        )
        .await
        .unwrap();
        let tam = crate::vendas::segmento_tamanho(db, &seg.filtros.0)
            .await
            .unwrap();
        assert_eq!(tam.total, 4);
        let nr12: (i64,) =
            sqlx::query_as("SELECT id FROM motivo_compra WHERE referencia LIKE 'NR-12 (%'")
                .fetch_one(db)
                .await
                .unwrap();
        let rig = super::id_servico(db, "Plano de rigging").await;
        let h = crate::vendas::hipotese_salvar(
            db,
            &cv,
            None,
            crate::vendas::DadosHipotese {
                servico_id: Some(rig),
                segmento_id: Some(seg.id),
                ticket: Some(rust_decimal::Decimal::from(2500)),
                motivos: vec![nr12.0],
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(h.h.codigo.starts_with("HP-"));
        assert_eq!(h.calculo.forca_max, 5);
        let h = crate::vendas::hipotese_medir(db, &cv, h.h.id)
            .await
            .unwrap();
        assert_eq!(h.calculo.tamanho, Some(4));
        // 4 × 3% × 2.500 = 300; confiança 20 → 60
        assert_eq!(h.calculo.potencial, rust_decimal::Decimal::from(300));
        assert_eq!(h.calculo.prioridade, rust_decimal::Decimal::from(60));

        let pil = campanha::criar(
            db,
            DadosCampanha {
                nome: "Piloto: rigging construtoras".into(),
                filtros: Filtros {
                    excluir_outras_campanhas: false,
                    ..filtros.clone()
                },
                servico_id: Some(rig),
                canais: vec![Canal::Whatsapp],
                piloto: true,
                hipotese_id: Some(h.h.id),
                segmento_id: Some(seg.id),
                amostra: Some(5),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(pil.campanha.piloto);
        assert_eq!(pil.numeros.total, 3, "só empresas com contato");
        assert_eq!(pil.campanha.meta_resposta_pct, Some(15));
        let h2 = crate::vendas::hipotese_ver(db, &cv, h.h.id).await.unwrap();
        assert_eq!(h2.h.situacao, "em_piloto");
        assert!(campanha::atualizar_leads(db, pil.campanha.id)
            .await
            .is_err());
        let pl = campanha::leads_listar(
            db,
            FiltroLead {
                campanha_id: Some(pil.campanha.id),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        for (i, l) in pl.itens.iter().enumerate() {
            campanha::lead_registrar_contato(
                db,
                l.id,
                DadosContatoLead {
                    canal: Some(Canal::Whatsapp),
                    resultado: Some(
                        if i == 0 {
                            "interessado"
                        } else {
                            "sem_resposta"
                        }
                        .into(),
                    ),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        }
        // interessado vira tarefa
        let tarefas = crate::agenda::listar(
            db,
            crate::agenda::FiltroTarefa {
                tipo: Some("lead_interessado".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(tarefas.len(), 1);
        let conv = campanha::lead_converter(db, pl.itens[0].id, Default::default())
            .await
            .unwrap();
        let op = crate::crm::op_buscar(db, conv.oportunidade_id)
            .await
            .unwrap();
        assert_eq!(op.origem_comercial.as_deref(), Some("campanha"));
        assert_eq!(op.campanha_id, Some(pil.campanha.id));
        assert_eq!(op.hipotese_id, Some(h.h.id));
        let pr = crate::proposta::criar(db, op.id).await.unwrap();
        crate::proposta::item_salvar(
            db,
            pr.proposta.id,
            Some(pr.itens[0].id),
            crate::proposta::DadosItem {
                descricao: Some("Plano de rigging".into()),
                valor_unitario: Some(rust_decimal::Decimal::from(2500)),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        crate::proposta::enviar(db, pr.proposta.id).await.unwrap();
        let p = crate::vendas::piloto(db, &cv, pil.campanha.id)
            .await
            .unwrap();
        assert_eq!(
            (p.placar.abordadas, p.placar.responderam, p.placar.propostas),
            (3, 1, 1)
        );
        assert_eq!(p.sugestao, "escalar", "{}", p.motivo_sugestao);
        // a tarefa de interesse fechou sozinha com a conversão
        crate::varredura::fechar_resolvidas(db).await.unwrap();
        assert_eq!(
            crate::agenda::buscar(db, tarefas[0].id)
                .await
                .unwrap()
                .estado,
            "concluida"
        );

        let r = crate::vendas::piloto_decidir(
            db,
            &cv,
            pil.campanha.id,
            crate::vendas::DecisaoPiloto::Escalar,
            None,
        )
        .await
        .unwrap();
        assert!(r.campanha_nova_id.is_some());
        assert_eq!(r.piloto.status, "concluida");
        let h3 = crate::vendas::hipotese_ver(db, &cv, h.h.id).await.unwrap();
        assert_eq!(h3.h.situacao, "validada");
        assert!(h3.calculo.taxa_e_real);
        assert!(h3.evidencias.iter().any(|e| e.tipo == "piloto_bom"));
        assert_eq!(h3.calculo.confianca, 45);
        assert!(crate::vendas::piloto_decidir(
            db,
            &cv,
            pil.campanha.id,
            crate::vendas::DecisaoPiloto::Abandonar,
            None
        )
        .await
        .is_err());

        let _ = std::fs::remove_dir_all(&pasta);
        b.fim().await;
    }
}

/// Marco 1: agenda gera as tarefas, respeita dias úteis e fecha sozinha o que se resolveu.
#[tokio::test]
async fn agenda_gera_e_fecha_tarefas() {
    let b = banco!();
    let db = &b.db;
    let cfg = crate::config::ConfigAgenda::default();
    let e = empresa(db, "Ômega Caldeiras").await;
    let nr13 = id_servico(db, "Inspeção NR-13").await;
    // cliente procurou: tarefa urgente na hora
    let op = crm::op_criar(
        db,
        DadosOportunidade {
            empresa_id: e.id,
            titulo: "Inspeção de 2 vasos".into(),
            servico_id: Some(nr13),
            valor_estimado: Some(dec!(4000)),
            origem_comercial: Some(crm::OrigemComercial::Procura),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let t = agenda::listar(
        db,
        agenda::FiltroTarefa {
            oportunidade_id: Some(op.id),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        (t.len(), t[0].tipo.as_str(), t[0].prioridade),
        (1, "responder_procura", 1)
    );
    // origem é obrigatória
    assert!(crm::op_criar(
        db,
        DadosOportunidade {
            empresa_id: e.id,
            titulo: "x".into(),
            ..Default::default()
        }
    )
    .await
    .is_err());

    // proposta enviada há 10 dias: follow-up do 7º dia (hoje) e do 15º (futuro), não o do 3º
    let pc = proposta::criar(db, op.id).await.unwrap();
    proposta::enviar(db, pc.proposta.id).await.unwrap();
    sqlx::query("UPDATE proposta SET enviada_em = LOCALTIMESTAMP - INTERVAL '10 day' WHERE id=$1")
        .bind(pc.proposta.id)
        .execute(db)
        .await
        .unwrap();
    let r = varredura::varrer(db, &cfg).await.unwrap();
    assert_eq!(r.criadas.get("followup_proposta"), Some(&2), "{r:?}");
    let fu = agenda::listar(
        db,
        agenda::FiltroTarefa {
            tipo: Some("followup_proposta".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let cal = crate::calendario::Calendario::carregar(db).await.unwrap();
    assert!(fu.iter().all(|t| cal.util(t.data)), "sempre em dia útil");
    assert!(fu.iter().any(|t| t.data == cal.proximo_util(db::hoje())));
    // idempotente
    let r2 = varredura::varrer(db, &cfg).await.unwrap();
    assert_eq!(r2.criadas.get("followup_proposta"), None);
    // revisão semanal e questionário existem uma vez só
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tarefa WHERE tipo='revisao_comercial'")
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(n, 1);

    // aceite → follow-ups fecham sozinhos
    proposta::aceitar(db, pc.proposta.id, Default::default())
        .await
        .unwrap();
    let r = varredura::varrer(db, &cfg).await.unwrap();
    assert!(r.fechadas >= 2, "follow-ups resolvidos: {r:?}");
    let abertas = agenda::listar(
        db,
        agenda::FiltroTarefa {
            estado: Some(agenda::EstadoTarefa::Pendente),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert!(
        !abertas.iter().any(|t| t.tipo == "followup_proposta"),
        "followup_proposta deveria ter fechado"
    );
    // o que saiu na 2.22 (ADR 0025) não gera mais tarefa
    for tipo in [
        "cobranca",
        "emitir_art",
        "emitir_nota",
        "renovacao",
        "pedir_indicacao",
    ] {
        assert!(!r.criadas.contains_key(tipo), "{tipo}: {r:?}");
    }

    // tarefa manual: concluir registra no histórico; adiar; descartar
    let m = agenda::criar(
        db,
        agenda::DadosTarefa {
            titulo: "Ligar para o Sr. Paulo".into(),
            oportunidade_id: Some(op.id),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(m.empresa_id, Some(e.id));
    let m = agenda::adiar(db, m.id, None).await.unwrap();
    assert!(m.data > db::hoje() && m.adiamentos == 1);
    agenda::concluir(db, m.id, Some("Fechou a renovação".into()))
        .await
        .unwrap();
    assert!(agenda::concluir(db, m.id, None).await.is_err());
    let ficha = crate::visoes::empresa_ficha(db, e.id).await.unwrap();
    assert!(serde_json::to_string(&ficha)
        .unwrap()
        .contains("Fechou a renovação"));
    let hoje = agenda::agenda_hoje(db).await.unwrap();
    assert!(!hoje.resumo.is_empty());

    // questionário de uso fecha a tarefa da semana
    crate::manutencao::uso_responder(
        db,
        crate::manutencao::DadosUso {
            horas_fora_engenharia: Some(dec!(12.5)),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    // (o comando `uso_responder` fecha as resolvidas logo depois de gravar)
    varredura::fechar_resolvidas(db).await.unwrap();
    let (q,): (String,) = sqlx::query_as("SELECT estado FROM tarefa WHERE tipo='questionario_uso'")
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(q, "concluida");
    assert!(
        crate::manutencao::uso_historico(db)
            .await
            .unwrap()
            .respondeu_esta_semana
    );

    // catálogo: pacotes e relacionados
    let rig = id_servico(db, "Plano de rigging").await;
    let s = catalogo::salvar(
        db,
        Some(nr13),
        catalogo::DadosServico {
            nome: "Inspeção NR-13".into(),
            exige_art: true,
            recorrente: true,
            validade_meses: Some(12),
            pacotes: Some(vec![
                catalogo::DadosPacote {
                    nome: "Básico".into(),
                    preco: dec!(1500),
                    ..Default::default()
                },
                catalogo::DadosPacote {
                    nome: "Completo".into(),
                    preco: dec!(3000),
                    prazo_dias: Some(10),
                    ..Default::default()
                },
            ]),
            relacionados: Some(vec![rig]),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        (s.pacotes.len(), s.relacionados.clone(), s.validade_meses),
        (2, vec![rig], Some(12))
    );
    assert_eq!(
        s.motivos.len(),
        2,
        "NR-13 e exigência contratual, da base inicial"
    );
    b.fim().await;
}

/// Marco 2: motivos, meta reversa, previsão e revisão comercial.
#[tokio::test]
async fn vendas_meta_previsao_e_revisao() {
    let b = banco!();
    let db = &b.db;
    let cv = crate::config::ConfigVendas::default();
    let m = vendas::motivo_salvar(
        db,
        None,
        vendas::DadosMotivo {
            tipo: Some(vendas::TipoMotivo::ObrigacaoFiscalizada),
            descricao: "Forno de padaria precisa de projeto".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(m.forca, 2, "sem referência");
    let m = vendas::motivo_salvar(
        db,
        Some(m.id),
        vendas::DadosMotivo {
            tipo: Some(vendas::TipoMotivo::ObrigacaoFiscalizada),
            descricao: "Forno de padaria precisa de projeto".into(),
            referencia: Some("NR-12 / NR-13".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(m.forca, 5);
    assert_eq!(vendas::motivos_listar(db, false).await.unwrap().len(), 17);

    let mes = format!("{}", db::hoje().format("%Y-%m"));
    vendas::meta_definir(db, &mes, dec!(20000)).await.unwrap();
    let e = empresa(db, "Padaria Pão Bom").await;
    let pmoc = id_servico(db, "PMOC").await;
    let op = crm::op_criar(
        db,
        DadosOportunidade {
            empresa_id: e.id,
            servico_id: Some(pmoc),
            titulo: "Projeto do forno".into(),
            valor_estimado: Some(dec!(5000)),
            origem_comercial: Some(crm::OrigemComercial::Indicacao),
            origem_detalhe: Some("Sr. João da Padaria X".into()),
            estagio: Some(Estagio::VisitaTecnica),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(op.probabilidade, dec!(35));
    crm::op_mover(db, op.id, Estagio::Ganha).await.unwrap();
    let mm = vendas::meta_mes(db, None).await.unwrap();
    assert_eq!((mm.vendido, mm.falta), (dec!(5000), dec!(15000)));
    assert!(mm.negocios_necessarios >= 1 && mm.abordagens_necessarias >= mm.propostas_necessarias);
    assert_eq!(mm.explicacao.len(), 4);
    // previsão: só o funil (a ganha já não conta); três janelas, crescentes
    let p = vendas::previsao(db).await.unwrap();
    assert_eq!(
        p.iter().map(|j| j.dias).collect::<Vec<_>>(),
        vec![30, 60, 90]
    );
    assert!(p.windows(2).all(|w| w[0].funil <= w[1].funil));
    // anúncio do mês sem venda pelo inbound (ADR 0036)
    sqlx::query("INSERT INTO custo_canal (mes, canal, valor) VALUES (date_trunc('month', CURRENT_DATE), 'google', 300)")
        .execute(db)
        .await
        .unwrap();
    let r = vendas::revisao(db, &cv).await.unwrap();
    assert_eq!(r.vendas_por_origem[0].chave.as_deref(), Some("indicacao"));
    assert!(
        r.acoes.iter().any(|a| a.contains("hipóteses")),
        "{:?}",
        r.acoes
    );
    // números por canal: a indicação vendeu tudo e leva a meta que falta; o inbound gastou sem vender
    let ind = r.canais.iter().find(|c| c.canal == "indicacao").unwrap();
    assert_eq!(
        (ind.ganhas, ind.valor, ind.participacao_pct),
        (1, dec!(5000), 100.0)
    );
    assert_eq!(ind.meta_mes, Some(dec!(15000)));
    let inb = r.canais.iter().find(|c| c.canal == "inbound").unwrap();
    assert_eq!((inb.custo, inb.ganhas), (Some(dec!(300)), 0));
    assert!(
        r.acoes.iter().any(|a| a.starts_with("Anúncios: R$ 300")),
        "{:?}",
        r.acoes
    );
    assert!(r
        .acoes
        .iter()
        .any(|a| a.starts_with("Indicação e parceiros trouxe 100")));
    assert_eq!(vendas::canais::por_canal(db, 30).await.unwrap().len(), 4);
    // renovação esperada na previsão, separada do funil: a venda entregue há 11 meses vence em ~30 dias
    let item: i64 = sqlx::query_scalar(
        "UPDATE carteira_item SET validade_meses=12 WHERE oportunidade_id=$1 RETURNING id",
    )
    .bind(op.id)
    .fetch_one(db)
    .await
    .unwrap();
    let entrega = db::hoje() - chrono::Months::new(11) + chrono::Duration::days(10);
    crate::carteira::entregar(db, &[item], entrega)
        .await
        .unwrap();
    let p = vendas::previsao(db).await.unwrap();
    assert_eq!(
        (p[0].renovacoes, p[2].renovacoes),
        (dec!(0), dec!(5000)),
        "vence em ~40 dias"
    );
    assert_eq!(
        vendas::meta_mes(db, None).await.unwrap().vendido_carteira,
        dec!(0)
    );
    // funil tem a coluna visita técnica
    let f = crm::funil(db).await.unwrap();
    assert_eq!(f[2].estagio, Estagio::VisitaTecnica);
    b.fim().await;
}

/// 1.6: tudo que tem cadastro é escolhido do cadastro (CNAE oficial, município, setor, tipos, categorias).
#[tokio::test]
async fn cadastros_validam_os_dados() {
    use crate::cadastros::{self, DadosSetor};
    let b = banco!();
    let db = &b.db;
    // CNAE: tabela oficial (sem base da Receita importada)
    let c = cadastros::buscar_cnaes(db, "construção de edifícios")
        .await
        .unwrap();
    assert_eq!(c[0].codigo, 4120400);
    assert!(cadastros::buscar_cnaes(db, "4120")
        .await
        .unwrap()
        .iter()
        .any(|x| x.codigo == 4120400));
    assert!(cadastros::buscar_cnaes(db, "padaria")
        .await
        .unwrap()
        .iter()
        .any(|x| x.codigo == 1091102));
    // setor: CNAE validado, nome sem duplicado
    let s = cadastros::setor_salvar(
        db,
        None,
        DadosSetor {
            nome: "Construtoras".into(),
            cnaes: vec![json!("4120-4/00"), json!(4120400), json!("4399-1/03")],
            palavras: Some("construtora, incorporadora".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(s.cnaes.len(), 2, "repetido conta uma vez");
    assert_eq!(s.lista_palavras(), vec!["construtora", "incorporadora"]);
    let e = cadastros::setor_salvar(
        db,
        None,
        DadosSetor {
            nome: "Usinagem".into(),
            cnaes: vec![json!("9999-9/99")],
            ..Default::default()
        },
    )
    .await
    .unwrap_err();
    assert!(
        e.to_string().contains("não existe na tabela oficial"),
        "{e}"
    );
    let e = cadastros::setor_salvar(
        db,
        None,
        DadosSetor {
            nome: "  construtoras ".into(),
            cnaes: vec![json!(4120400)],
            ..Default::default()
        },
    )
    .await
    .unwrap_err();
    assert!(
        e.to_string().contains("Já existe o setor \"Construtoras\""),
        "{e}"
    );
    assert!(cadastros::setor_salvar(
        db,
        None,
        DadosSetor {
            nome: "Vazio".into(),
            ..Default::default()
        }
    )
    .await
    .is_err());

    // empresa: cidade oficial (corrige maiúsculas), setor do cadastro, telefone e origem válidos
    let emp = empresa::empresa_criar(
        db,
        DadosEmpresa {
            razao_social: "Munck Forte Ltda".into(),
            cidade: Some("juiz de fora".into()),
            uf: Some("mg".into()),
            setor_id: Some(s.s.id),
            telefone: Some("(32) 3215-0000".into()),
            origem: Some("indicacao".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        (
            emp.cidade.as_deref(),
            emp.municipio_ibge,
            emp.segmento.as_deref()
        ),
        (Some("Juiz de Fora"), Some(3136702), Some("Construtoras"))
    );
    assert_eq!(emp.telefone.as_deref(), Some("3232150000"));
    for (dados, campo) in [
        (
            DadosEmpresa {
                razao_social: "A".into(),
                cidade: Some("Juiz de Forra".into()),
                uf: Some("MG".into()),
                ..Default::default()
            },
            "Quis dizer",
        ),
        (
            DadosEmpresa {
                razao_social: "B".into(),
                telefone: Some("(10) 3215-0000".into()),
                ..Default::default()
            },
            "DDD 10",
        ),
        (
            DadosEmpresa {
                razao_social: "C".into(),
                origem: Some("panfleto".into()),
                ..Default::default()
            },
            "Origem",
        ),
        (
            DadosEmpresa {
                razao_social: "munck  forte LTDA".into(),
                ..Default::default()
            },
            "Já existe a empresa",
        ),
    ] {
        let e = empresa::empresa_criar(db, dados).await.unwrap_err();
        assert!(e.to_string().contains(campo), "{e}");
    }

    // catálogo: sem serviço repetido
    let e = catalogo::salvar(
        db,
        None,
        catalogo::DadosServico {
            nome: "plano de RIGGING".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap_err();
    assert!(
        e.to_string()
            .contains("Já existe o serviço \"Plano de rigging\""),
        "{e}"
    );

    // campanhas antigas (CNAEs soltos) viram setor na atualização
    sqlx::query("DELETE FROM parametro WHERE chave='setores_migrados'")
        .execute(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO segmento (nome, filtros) VALUES ('Restaurantes — MG', '{\"ufs\":[\"MG\"],\"cnaes\":[5611201],\"palavras\":null}'), \
         ('Construtoras velhas', '{\"ufs\":[\"MG\"],\"cnaes\":[4120400,4399103],\"palavras\":\"construtora, incorporadora\"}')",
    )
    .execute(db)
    .await
    .unwrap();
    assert_eq!(
        crate::publico::migrar_filtros_para_setores(db)
            .await
            .unwrap(),
        1,
        "só os restaurantes viram setor novo"
    );
    let segs = vendas::segmentos_listar(db).await.unwrap();
    let rest = segs
        .iter()
        .find(|x| x.nome.starts_with("Restaurantes"))
        .unwrap();
    let st = cadastros::setor(db, rest.filtros.0.setores[0])
        .await
        .unwrap();
    assert_eq!(
        (st.s.nome.as_str(), st.cnaes[0].codigo),
        ("Restaurantes", 5611201)
    );
    let velhas = segs
        .iter()
        .find(|x| x.nome == "Construtoras velhas")
        .unwrap();
    assert_eq!(
        velhas.filtros.0.setores,
        vec![s.s.id],
        "aproveita o setor igual"
    );
    assert_eq!(
        crate::publico::migrar_filtros_para_setores(db)
            .await
            .unwrap(),
        0,
        "uma vez só"
    );
    b.fim().await;
}

/// 2.0: cada tabela está na área (schema) do módulo dono, e nada fica solto em `public`.
#[tokio::test]
async fn tabelas_na_area_do_dono() {
    let b = banco!();
    let linhas: Vec<(String, String)> = sqlx::query_as(
        "SELECT table_schema::text, table_name::text FROM information_schema.tables \
         WHERE table_type = 'BASE TABLE' AND table_schema NOT IN ('pg_catalog', 'information_schema')",
    )
    .fetch_all(&b.db)
    .await
    .unwrap();
    let mut erradas = vec![];
    for (schema, tabela) in &linhas {
        if schema == "public" && tabela == "_sqlx_migrations" {
            continue;
        }
        match crate::modulos::dono_da_tabela(tabela) {
            Some(m) if m.schema == schema => {}
            Some(m) => erradas.push(format!("{schema}.{tabela} (dono: {})", m.schema)),
            None => erradas.push(format!("{schema}.{tabela} (sem dono no registro)")),
        }
    }
    assert!(
        erradas.is_empty(),
        "tabelas fora da área do dono: {erradas:?}"
    );
    assert_eq!(
        linhas.len(),
        109,
        "108 tabelas do Eng (2.41: + crm.local_endereco; 2.44: + crm.contrato_erp; 2.47: + crm.obra_cno; 2.48: + 4 bases; \
         2.52: + 4 bases; 2.55: + crm.base_publica_falha) + _sqlx_migrations"
    );
    b.fim().await;
}

/// 2.0: abrir o mesmo banco de novo (toda vez que o Eng liga) não refaz as migrações.
#[tokio::test]
async fn abrir_o_banco_de_novo_mantem_as_migracoes() {
    let b = banco!();
    let e = empresa(&b.db, "Continua Aqui Ltda").await;
    for _ in 0..2 {
        let db2 = db::conectar(&b.cfg)
            .await
            .expect("segunda abertura do banco");
        let n: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM empresa WHERE id=$1")
            .bind(e.id)
            .fetch_one(&db2)
            .await
            .unwrap();
        assert_eq!(n.0, 1);
        db2.close().await;
    }
    let controles: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM information_schema.tables WHERE table_name = '_sqlx_migrations'",
    )
    .fetch_one(&b.db)
    .await
    .unwrap();
    assert_eq!(controles.0, 1, "uma tabela de controle só, em public");
    b.fim().await;
}

#[tokio::test]
async fn proposta_documento_e_aceite() {
    use crate::precificacao::{Composicao, Despesa, HorasEtapa};
    use crate::proposta::{DadosProposta, Demanda, ParcelaProposta, Secao};
    use rust_decimal::Decimal;
    let b = banco!();
    let db = &b.db;
    let e = empresa(db, "Metalúrgica Alfa").await;
    let rig = id_servico(db, "Plano de rigging").await;
    let op = crm::op_criar(
        db,
        DadosOportunidade {
            origem_comercial: Some(crate::crm::OrigemComercial::Procura),
            empresa_id: e.id,
            titulo: "Içamento de prensa".into(),
            servico_id: Some(rig),
            valor_estimado: Some(dec!(10000)),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    // nasce do modelo padrão: seções e parcelas prontas
    let pc = proposta::criar(db, op.id).await.unwrap();
    let pid = pc.proposta.id;
    assert!(pc
        .proposta
        .secoes
        .0
        .iter()
        .any(|s| s.titulo == "Não está incluso"));
    assert_eq!(pc.proposta.parcelas.0.len(), 2);

    // de onde veio
    let pc = proposta::demanda(
        db,
        pid,
        Demanda {
            canal: Some("whatsapp".into()),
            data: Some(db::hoje()),
            resumo: Some("Cliente pediu plano de rigging da prensa de 12 t".into()),
        },
    )
    .await
    .unwrap();
    assert_eq!(pc.proposta.demanda_canal.as_deref(), Some("whatsapp"));
    assert!(proposta::demanda(
        db,
        pid,
        Demanda {
            canal: Some("pombo".into()),
            ..Default::default()
        }
    )
    .await
    .is_err());

    // documento editável: seções próprias, parcelas livres, desconto, valor global
    let parcela = |d: &str, pct: Option<Decimal>, v: Option<Decimal>, q: &str| ParcelaProposta {
        descricao: d.into(),
        percentual: pct,
        valor: v,
        quando: Some(q.into()),
    };
    assert!(
        proposta::editar(
            db,
            pid,
            DadosProposta {
                parcelas: Some(vec![
                    parcela("A", Some(dec!(70)), None, ""),
                    parcela("B", Some(dec!(40)), None, "")
                ]),
                ..Default::default()
            }
        )
        .await
        .is_err(),
        "110% não"
    );
    let pc = proposta::editar(
        db,
        pid,
        DadosProposta {
            secoes: Some(vec![
                Secao {
                    titulo: "Escopo".into(),
                    texto: "Plano de rigging com memorial".into(),
                },
                Secao {
                    titulo: "Exclusões".into(),
                    texto: "Guindaste e operador".into(),
                },
            ]),
            parcelas: Some(vec![
                parcela("Sinal", Some(dec!(30)), None, "no aceite"),
                parcela(
                    "Entrega do plano",
                    Some(dec!(40)),
                    None,
                    "na entrega do plano",
                ),
                parcela("Acompanhamento", Some(dec!(30)), None, "no dia do içamento"),
            ]),
            desconto: Some(dec!(1000)),
            mostrar_itens: Some(false),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(pc.proposta.total, dec!(9000));
    assert!(proposta::editar(
        db,
        pid,
        DadosProposta {
            desconto: Some(dec!(20000)),
            ..Default::default()
        }
    )
    .await
    .is_err());

    // composição do preço
    let pc = proposta::composicao(
        db,
        pid,
        Some(Composicao {
            horas: vec![HorasEtapa {
                etapa: "Cálculo".into(),
                horas: dec!(20),
            }],
            custo_hora: Some(dec!(150)),
            despesas: vec![Despesa {
                descricao: "ART".into(),
                valor: dec!(100),
            }],
            impostos_pct: dec!(6),
            margem_pct: dec!(30),
        }),
    )
    .await
    .unwrap();
    let preco = pc.preco.unwrap();
    assert_eq!(preco.custo_total, dec!(3100));
    assert!(!preco.prejuizo);
    let html = proposta::html(db, pid).await.unwrap();
    assert!(
        html.contains("Exclusões")
            && html.contains("Valor global")
            && html.contains("no dia do içamento")
    );
    assert!(html.contains("De acordo"));

    // negociação: revisão com motivo
    proposta::enviar(db, pid).await.unwrap();
    assert!(proposta::revisar(db, pid, Some("chute".into()), None)
        .await
        .is_err());
    let r1 = proposta::revisar(
        db,
        pid,
        Some("desconto".into()),
        Some("cliente pediu 10%".into()),
    )
    .await
    .unwrap();
    assert_eq!(r1.proposta.motivo_revisao.as_deref(), Some("desconto"));
    assert_eq!(r1.proposta.secoes.0.len(), 2, "a revisão copia o documento");
    assert_eq!(r1.proposta.demanda_canal.as_deref(), Some("whatsapp"));
    let r1id = r1.proposta.id;
    proposta::enviar(db, r1id).await.unwrap();

    // aceite pelo WhatsApp, fechado em 8.500, com o print no cofre (plataforma.arquivo, ADR 0025)
    let pasta = std::env::temp_dir().join(format!("eng_teste_aceite_{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let print = pasta.join("aceite.png");
    std::fs::write(&print, b"\x89PNG aceite do Sr. Carlos").unwrap();
    proposta::aceitar(
        db,
        r1id,
        Aceite {
            canal: Some("whatsapp".into()),
            por: Some("Sr. Carlos".into()),
            valor: Some(dec!(8500)),
            arquivo: Some(print.display().to_string()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let pc = proposta::ver(db, r1id).await.unwrap();
    assert_eq!(pc.proposta.aceite_valor, Some(dec!(8500)));
    assert_eq!(pc.proposta.aceite_canal.as_deref(), Some("whatsapp"));
    let arq = pc
        .proposta
        .aceite_arquivo_id
        .expect("comprovante registrado");
    let (ext,): (String,) = sqlx::query_as("SELECT extensao FROM plataforma.arquivo WHERE id=$1")
        .bind(arq)
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(ext, "png");
    let op = crm::op_buscar(db, op.id).await.unwrap();
    assert_eq!(
        (op.estagio.as_str(), op.valor_estimado),
        ("ganha", dec!(8500))
    );
    let html = proposta::html(db, r1id).await.unwrap();
    assert!(html.contains("Proposta aceita em") && html.contains("WhatsApp, por Sr. Carlos"));
    // canal fora da lista e valor zerado não passam
    assert!(Aceite {
        canal: Some("pombo".into()),
        ..Default::default()
    }
    .conferir(db::hoje())
    .is_err());
    assert!(Aceite {
        valor: Some(dec!(0)),
        ..Default::default()
    }
    .conferir(db::hoje())
    .is_err());
    let _ = std::fs::remove_dir_all(&pasta);
    b.fim().await;
}

#[test]
fn radar_noticias_dados_aceite_e_descarte() {
    // o despacho de comandos em debug pede pilha maior (ver fluxos_evento_lista_e_sem_laco)
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(radar_noticias_dados_aceite_e_descarte_())
        })
        .unwrap()
        .join()
        .unwrap();
}

async fn radar_noticias_dados_aceite_e_descarte_() {
    use crate::radar::{self, ItemFeed};
    let b = banco!();
    let db = &b.db;
    let app = App::com_db(db.clone()).await;
    let jf = empresa(db, "Construtora Horizonte Ltda").await;
    // lead quente (Raio-X 82%) sem contato
    sqlx::query("INSERT INTO campanha (codigo, nome, status, filtros, canais) VALUES ('CP-R', 'Radar', 'ativa', '{}', '[\"email\"]')")
        .execute(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, cidade, etapa, aderencia_ia) \
         SELECT id, '11222333000181', 'Metalúrgica Paraibuna', 'Juiz de Fora', 'pesquisado', 82 FROM campanha WHERE codigo='CP-R'",
    )
    .execute(db)
    .await
    .unwrap();
    assert!(radar::vencido(db, 6).await.unwrap(), "nunca rodou");

    let item = |titulo: &str, url: &str, resumo: &str| ItemFeed {
        titulo: titulo.into(),
        url: url.into(),
        resumo: resumo.into(),
        veiculo: Some("Tribuna de Minas".into()),
        publicada: None,
    };
    let n1 = item(
        "Construtora Horizonte inicia obra de galpão em Juiz de Fora",
        "https://noticia.test/1",
        "A cobertura metálica terá linha de vida e ancoragens.",
    );
    assert!(radar::guardar(db, &n1, "teste").await.unwrap());
    assert!(
        !radar::guardar(db, &n1, "teste").await.unwrap(),
        "mesma URL não entra de novo"
    );
    let mut repetida = n1.clone();
    repetida.url = "https://outro.test/1".into();
    assert!(
        !radar::guardar(db, &repetida, "teste").await.unwrap(),
        "mesmo título de outro site também não"
    );
    radar::guardar(
        db,
        &item(
            "Horizonte instala caldeira nova na fábrica de Juiz de Fora",
            "https://noticia.test/2",
            "Vaso de pressão de 10 bar.",
        ),
        "teste",
    )
    .await
    .unwrap();
    radar::guardar(
        db,
        &item(
            "Festival de inverno tem shows gratuitos",
            "https://noticia.test/3",
            "Programação cultural.",
        ),
        "teste",
    )
    .await
    .unwrap();

    // rodada sem internet (só as notícias guardadas) e sem IA: regras
    let r = app
        .chamar("radar_atualizar", json!({ "noticias": false }))
        .await
        .unwrap();
    assert_eq!(r["analisadas"], 3, "{r}");
    assert!(!radar::vencido(db, 6).await.unwrap());
    let novas = app
        .chamar("radar_listar", json!({ "situacao": "nova" }))
        .await
        .unwrap();
    let novas = novas.as_array().unwrap();
    let de_noticia: Vec<_> = novas.iter().filter(|s| s["origem"] == "noticia").collect();
    assert_eq!(
        de_noticia.len(),
        2,
        "o festival não vira oportunidade: {novas:?}"
    );
    for s in &de_noticia {
        assert_eq!(s["empresa_id"], jf.id, "{s}");
        assert!(s["aderencia"].as_i64().unwrap() >= 45, "{s}");
        assert!(
            s["motivo"]
                .as_str()
                .unwrap()
                .contains("Cita Construtora Horizonte"),
            "{s}"
        );
    }
    let obra = de_noticia
        .iter()
        .find(|s| s["noticia_url"] == "https://noticia.test/1")
        .unwrap();
    assert_eq!(
        obra["servico_nome"], "Laudo NR-35 / Linha de vida",
        "{obra}"
    );
    let caldeira = de_noticia
        .iter()
        .find(|s| s["noticia_url"] == "https://noticia.test/2")
        .unwrap();
    assert_eq!(caldeira["servico_nome"], "Inspeção NR-13", "{caldeira}");
    let lead = novas
        .iter()
        .find(|s| s["origem"] == "dados" && !s["lead_id"].is_null())
        .expect("lead quente");
    assert_eq!(lead["aderencia"], 82);
    // rodar de novo não repete
    let r2 = app
        .chamar("radar_atualizar", json!({ "noticias": false }))
        .await
        .unwrap();
    assert_eq!(r2["sugestoes_novas"], 0, "{r2}");

    // aceitar → oportunidade no funil, com histórico; não aceita duas vezes
    let a = app
        .chamar(
            "radar_aceitar",
            json!({ "id": obra["id"], "acao": "oportunidade" }),
        )
        .await
        .unwrap();
    assert_eq!(a["situacao"], "aceita");
    let op_id = a["oportunidade_id"].as_i64().unwrap();
    let (detalhe, servico): (Option<String>, Option<i64>) =
        sqlx::query_as("SELECT origem_detalhe, servico_id FROM oportunidade WHERE id=$1")
            .bind(op_id)
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!(detalhe.as_deref(), Some("Raio-X de oportunidades"));
    assert_eq!(servico, obra["servico_id"].as_i64());
    assert!(app
        .chamar(
            "radar_aceitar",
            json!({ "id": obra["id"], "acao": "tarefa" })
        )
        .await
        .is_err());
    // lead não vira oportunidade direto (precisa da empresa) e a sugestão continua nova
    let e = app
        .chamar(
            "radar_aceitar",
            json!({ "id": lead["id"], "acao": "oportunidade" }),
        )
        .await
        .unwrap_err();
    assert!(e.to_string().contains("lead"), "{e}");
    let t = app
        .chamar(
            "radar_aceitar",
            json!({ "id": lead["id"], "acao": "tarefa" }),
        )
        .await
        .unwrap();
    let (titulo,): (String,) = sqlx::query_as("SELECT titulo FROM tarefa WHERE id=$1")
        .bind(t["tarefa_id"].as_i64().unwrap())
        .fetch_one(db)
        .await
        .unwrap();
    assert!(titulo.contains("Metalúrgica Paraibuna"), "{titulo}");

    // descartar ensina: o tema perde pontos nas próximas
    let d = app
        .chamar(
            "radar_descartar",
            json!({ "id": caldeira["id"], "motivo": "Já sabia" }),
        )
        .await
        .unwrap();
    assert_eq!(d["situacao"], "descartada");
    assert!(app
        .chamar("radar_descartar", json!({ "id": caldeira["id"] }))
        .await
        .is_err());
    let c = radar::contexto(db).await.unwrap();
    assert_eq!(c.descartes.get("vasos_pressao"), Some(&1));
    let antes = radar::analisar_texto("Horizonte instala caldeira em Juiz de Fora", &c).pontos;
    let mut sem = c.clone();
    sem.descartes.clear();
    assert_eq!(
        radar::analisar_texto("Horizonte instala caldeira em Juiz de Fora", &sem).pontos,
        antes + 5
    );

    let aceitas = app
        .chamar("radar_listar", json!({ "situacao": "aceita" }))
        .await
        .unwrap();
    assert_eq!(aceitas.as_array().unwrap().len(), 2);
    let (n,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM auditoria WHERE entidade='radar_sugestao'")
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!(n, 3, "aceite, aceite e descarte auditados");

    // fontes do engenheiro
    let ruim = app
        .chamar(
            "radar_fonte_salvar",
            json!({ "dados": { "nome": "Site", "tipo": "rss", "endereco": "site.com/feed" } }),
        )
        .await;
    assert!(ruim.is_err());
    let f = app
        .chamar("radar_fonte_salvar", json!({ "dados": { "nome": "Zona da Mata", "tipo": "busca", "endereco": "nova fábrica Zona da Mata" } }))
        .await
        .unwrap();
    let fid = f[0]["id"].clone();
    let cfg = app.chamar("radar_configuracao", json!({})).await.unwrap();
    let buscas = cfg["buscas"].as_array().unwrap();
    assert!(
        buscas
            .iter()
            .any(|b| b["texto"].as_str().unwrap().contains("Zona da Mata")),
        "{cfg}"
    );
    assert!(
        buscas
            .iter()
            .any(|b| b["texto"].as_str().unwrap().contains("Horizonte")),
        "clientes entram nas buscas: {cfg}"
    );
    assert_eq!(cfg["noticias"], 3);
    let f = app
        .chamar("radar_fonte_arquivar", json!({ "id": fid }))
        .await
        .unwrap();
    assert!(f.as_array().unwrap().is_empty());
    b.fim().await;
}

#[tokio::test]
async fn normalizar_igual_ao_banco() {
    // a busca compara eng_norm(coluna) do banco com o padrão normalizado no Rust: as duas regras
    // precisam dar o mesmo resultado para todo texto
    let b = banco!();
    let db = &b.db;
    for t in [
        "AÇÃO Única Ñandú",
        "Ýÿ Åå Ëë Ïï Öö Üü",
        "àèìòù âêîôû ãõ",
        "São José dos Campos - MG",
        "CNPJ 12.ABC.345/01DE-35",
    ] {
        let (n,): (String,) = sqlx::query_as("SELECT eng_norm($1)")
            .bind(t)
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(db::normalizar(t), n, "{t}");
    }
    b.fim().await;
}

#[tokio::test]
async fn parametro_contador_soma_numa_gravacao() {
    // o contador de consultas do Maps: começa do zero e soma na mesma gravação
    let b = banco!();
    let db = &b.db;
    use eng_sistema::parametros;
    assert_eq!(parametros::somar(db, "teste_contador", 1).await.unwrap(), 1);
    assert_eq!(parametros::somar(db, "teste_contador", 2).await.unwrap(), 3);
    assert_eq!(
        parametros::ler(db, "teste_contador")
            .await
            .unwrap()
            .as_deref(),
        Some("3")
    );
    b.fim().await;
}

#[test]
fn maquinas_de_estado_pelo_trait() {
    use crate::proposta::StatusProposta;
    use eng_plataforma::Estado;
    assert_eq!(
        StatusProposta::Rascunho.proximos(),
        vec![StatusProposta::Enviada]
    );
    assert!(StatusProposta::Aceita
        .conferir(StatusProposta::Rascunho)
        .is_err());
    let e = Estagio::Ganha.conferir(Estagio::Perdida).unwrap_err();
    assert!(e.to_string().contains("\"ganha\" para \"perdida\""), "{e}");
    assert!(
        Estagio::Ganha.conferir(Estagio::Negociacao).is_ok(),
        "reabrir"
    );
}

/// 2.15 (etapa 3): as tarefas de fundo esperam a partida, fazem a volta e registram a situação;
/// o agendador liga todas e para todas.
#[tokio::test(flavor = "multi_thread")]
async fn tarefas_de_fundo() {
    use crate::tarefas::{supervisor, TarefaDeFundo};
    let b = banco!();
    let app = std::sync::Arc::new(App::com_db(b.db.clone()).await);
    // revisão da agenda: grava a varredura no estado do supervisor
    supervisor::RevisarAgenda.volta(&app).await.unwrap();
    let sup = app.estado_supervisor().lock().unwrap().clone();
    assert!(sup.ultima_varredura.is_some() && sup.ultima_varredura_erro.is_none());
    // fila viva: liga a fila parada (a primeira vez não conta como "religada")
    assert!(!app.fila().rodando());
    supervisor::FilaViva::default().volta(&app).await.unwrap();
    assert!(app.fila().rodando());
    assert!(app
        .estado_supervisor()
        .lock()
        .unwrap()
        .fila_reiniciada_em
        .is_none());
    // Configurações → Sistema: o banco aparece no ar (até a 2.14 o `SELECT 1` era lido como BIGINT e
    // a tela dizia "Banco não responde" com o PostgreSQL funcionando)
    let s = app.supervisor_status().await.unwrap();
    let banco = s.itens.iter().find(|i| i.id == "banco").unwrap();
    assert!(banco.ok, "{}", banco.texto);
    // agendador: todas registradas, ligadas e paradas no encerrar
    App::ligar_tarefas(&app);
    let nomes: Vec<&str> = app.situacao_tarefas().iter().map(|s| s.nome).collect();
    assert_eq!(nomes.len(), 7, "{nomes:?}");
    assert!(nomes.contains(&"vigia do banco") && nomes.contains(&"correio"));
    assert!(!nomes.contains(&"fluxos") && nomes.contains(&"radar"));
    assert!(app.tarefas_ligadas());
    app.fila().pedir_parada();
    app.encerrar().await;
    assert!(!app.tarefas_ligadas());
    b.fim().await;
}

/// Dossiê (ADR 0026): o catálogo guarda os temas (só os do vocabulário) e o Raio-X indica o serviço
/// pela necessidade com evidência; a cópia local do CNES acha o estabelecimento pelo CNPJ.
#[tokio::test]
async fn dossie_catalogo_com_temas_e_cnes_local() {
    use eng_prospeccao::dossie::repositorio::{Cnes, EstabelecimentoCnes};
    let b = banco!();
    let id = id_servico(&b.db, "Laudo NR-35 / Linha de vida").await;
    let dados = eng_crm::catalogo::DadosServico {
        nome: "Laudo NR-35 / Linha de vida".into(),
        temas: Some(vec![
            "trabalho_altura".into(),
            "inventado".into(),
            "obras".into(),
        ]),
        ..Default::default()
    };
    let s = eng_crm::catalogo::salvar(&b.db, Some(id), dados)
        .await
        .unwrap();
    assert_eq!(
        s.temas,
        vec!["trabalho_altura", "obras"],
        "código fora do vocabulário é descartado"
    );
    // sem `temas` na gravação, os temas ficam como estavam
    let s = eng_crm::catalogo::salvar(
        &b.db,
        Some(id),
        eng_crm::catalogo::DadosServico {
            nome: s.nome.clone(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(s.temas.len(), 2);
    let cat = eng_prospeccao::raio_x::catalogo(&b.db).await.unwrap();
    let temas = vec![("obras".to_string(), "Obras e construção".to_string())];
    let ind: Vec<i64> = eng_prospeccao::raio_x::servicos_dos_temas(&temas, &cat)
        .iter()
        .map(|x| x.0)
        .collect();
    let rigging = id_servico(&b.db, "Plano de rigging").await;
    let pmoc = id_servico(&b.db, "PMOC").await;
    // o marcado pelo tema; o sem marcação, pelo nome de reserva (rigging atende obras); PMOC não
    assert!(
        ind.contains(&id) && ind.contains(&rigging) && !ind.contains(&pmoc),
        "{ind:?}"
    );

    let e = EstabelecimentoCnes {
        codigo_cnes: 9630341,
        cnpj: Some("03392351000183".into()),
        municipio_ibge: 313670,
        nome_fantasia: Some("BELA VISTA OFTALMOLOGIA".into()),
        tipo_unidade: Some(22),
        centro_cirurgico: true,
        ..Default::default()
    };
    Cnes::gravar(&b.db, &[e.clone(), e.clone()]).await.unwrap();
    assert!(Cnes::baixado_em(&b.db, 313670).await.unwrap().is_some());
    assert_eq!(
        Cnes::por_cnpj(&b.db, "03392351000183").await.unwrap(),
        vec![e]
    );
    b.fim().await;
}

/// As fontes públicas de verdade (rede): Google Maps, autocompletar e CNES de Juiz de Fora.
/// Fora da suíte (depende da internet e do Google); rodar com `cargo test -- --ignored dossie_rede`.
#[tokio::test]
#[ignore]
async fn dossie_rede_fontes_reais() {
    let b = banco!();
    // navegador: ENG_TESTE_NAVEGADOR (no Windows o Eng acha o Edge sozinho)
    let cfg = eng_sistema::config::ConfigCampanhas {
        usar_navegador: true,
        navegador: std::env::var("ENG_TESTE_NAVEGADOR").ok(),
        ..Default::default()
    };
    let mut p = eng_prospeccao::pesquisa::Pesquisador::new(&cfg).unwrap();
    let alvo = eng_prospeccao::dossie::Alvo {
        nome: "Hospital Monte Sinai".into(),
        razao_social: "Hospital Monte Sinai".into(),
        cnpj: Some("03392351000183".into()),
        cidade: Some("Juiz de Fora".into()),
        uf: Some("MG".into()),
        cnae: Some(8610101),
        ..Default::default()
    };
    let t = eng_plataforma::tarefa::Trabalho::default();
    let x = eng_prospeccao::dossie::coletar(&b.db, &mut p, &alvo, &t)
        .await
        .unwrap();
    p.fechar().await;
    for c in &x.consultas {
        eprintln!("{}: {} — {}", c.fonte, c.situacao, c.detalhe);
    }
    for e in &x.evidencias {
        eprintln!("[{}] {} {:?}", e.fonte, e.fato, e.tema);
    }
    let maps = x.consultas.iter().find(|c| c.fonte == "maps").unwrap();
    assert_eq!(maps.situacao, "ok", "{}", maps.detalhe);
    assert!(x
        .lugar
        .as_ref()
        .unwrap()
        .categorias
        .iter()
        .any(|c| c.contains("Hospital")));
    let cnes = x.consultas.iter().find(|c| c.fonte == "cnes").unwrap();
    assert_eq!(cnes.situacao, "ok", "{}", cnes.detalhe);
    assert!(!x.links.is_empty());
    b.fim().await;
}

/// As bases públicas em lote: gravar e achar pelo CNPJ (PGFN, SIF, Semad pelo prefixo e município)
/// e as evidências que viram (dívida é risco: vai para "atenção" e não indica serviço).
#[tokio::test]
async fn dossie_bases_em_lote_no_banco() {
    use eng_prospeccao::dossie::bases::repositorio::{
        Bases, Divida, EstabelecimentoSif, LicencaSemad, Pgfn, Semad, Sif,
    };
    use eng_prospeccao::dossie::{bases, Alvo, Extras};
    let b = banco!();
    let alvo = Alvo {
        nome: "Jupel".into(),
        razao_social: "JUPEL PETROLEO JUIZ DE FORA LTDA".into(),
        cnpj: Some("21443712000155".into()),
        cidade: Some("Juiz de Fora".into()),
        uf: Some("MG".into()),
        ..Default::default()
    };
    // sem importar: pula com o caminho para importar
    let mut x = Extras::default();
    bases::pgfn::coletar(&b.db, &alvo, &mut x).await;
    assert_eq!(x.consultas[0].situacao, "pulado");
    assert!(x.consultas[0].detalhe.contains("Bases públicas"));

    let d = Divida {
        cnpj: "21443712000155".into(),
        sistema: "fgts".into(),
        inscricoes: 2,
        valor: rust_decimal::Decimal::new(2949204, 2),
        ajuizadas: 1,
        situacao: Some("AJUIZ PARCELADA".into()),
        primeira_inscricao: chrono::NaiveDate::from_ymd_opt(2019, 12, 6),
    };
    Pgfn::substituir(&b.db, std::slice::from_ref(&d), "2026_trimestre_03 (fgts)")
        .await
        .unwrap();
    // importar de novo troca tudo (não soma)
    Pgfn::substituir(&b.db, std::slice::from_ref(&d), "2026_trimestre_03 (fgts)")
        .await
        .unwrap();
    assert_eq!(
        Pgfn::por_cnpj(&b.db, "21443712000155").await.unwrap(),
        vec![d]
    );
    let s = EstabelecimentoSif {
        numero_sif: 3609,
        cnpj: Some("21443712000236".into()),
        razao_social: Some("JUPEL".into()),
        nome_fantasia: None,
        municipio: Some("JUIZ DE FORA".into()),
        uf: Some("MG".into()),
        area: Some("LEITE".into()),
        categoria: Some("LATICINIO".into()),
        situacao: Some("A".into()),
    };
    Sif::substituir(&b.db, &[s], "MAPA").await.unwrap();
    let l = LicencaSemad {
        solicitacao: "2021.02.01.003.0003266".into(),
        cnpj_prefixo: "214437".into(),
        nome: Some("JUPEL PETROLEO JUIZ DE FORA LTDA".into()),
        municipio: Some("Juiz de Fora".into()),
        codigo_atividade: Some("F-06-01-7".into()),
        atividade: Some("Postos revendedores, postos ou pontos de abastecimento".into()),
        classe: Some(4),
        modalidade: Some("LAC1".into()),
        emissao: chrono::NaiveDate::from_ymd_opt(2021, 2, 24),
        validade: chrono::NaiveDate::from_ymd_opt(2031, 2, 23),
        link: None,
    };
    Semad::substituir(&b.db, &[l.clone(), l], "IDE-Sisema")
        .await
        .unwrap();
    let situacao = bases::situacao(&b.db).await.unwrap();
    // as três desta parte (as da fase 10 têm o teste delas: tests/bases_fase10.rs)
    assert!(situacao
        .iter()
        .filter(|x| ["pgfn", "sif", "semad"].contains(&x.fonte.as_str()))
        .all(|x| x.importado_em.is_some() && x.registros == 1));
    assert!(Bases::importada(&b.db, "semad").await.unwrap());

    let mut x = Extras::default();
    bases::pgfn::coletar(&b.db, &alvo, &mut x).await;
    bases::sif::coletar(&b.db, &alvo, &mut x).await;
    bases::semad::coletar(&b.db, &alvo, &mut x).await;
    let sit: Vec<&str> = x.consultas.iter().map(|c| c.situacao.as_str()).collect();
    assert_eq!(sit, vec!["ok", "ok", "ok"], "{:?}", x.consultas);
    assert!(x.evidencias[0].risco);
    assert!(x.evidencias[1]
        .fato
        .starts_with("Outra unidade da empresa tem SIF nº 3609"));
    assert!(x.evidencias[2].fato.contains("classe 4"));
    // outra cidade, mesmo prefixo: não é a empresa
    let mut fora = alvo.clone();
    fora.cidade = Some("Ubá".into());
    let mut y = Extras::default();
    bases::semad::coletar(&b.db, &fora, &mut y).await;
    assert_eq!(y.consultas[0].situacao, "nada");

    // no Raio-X: a dívida vai para atenção e não vira necessidade; o posto (combustíveis) vira
    let e = eng_prospeccao::raio_x::Entrada {
        extras: x.evidencias.clone(),
        ..Default::default()
    };
    let rx = eng_prospeccao::raio_x::regras(&e, &[], &[]);
    assert!(rx
        .atencao
        .iter()
        .any(|a| a.starts_with("Dívida ativa da União (FGTS)")));
    let temas: Vec<&str> = rx.necessidades.iter().map(|n| n.tema.as_str()).collect();
    assert!(
        temas.contains(&"alimentos") && temas.contains(&"inflamaveis"),
        "{temas:?}"
    );
    assert!(rx
        .necessidades
        .iter()
        .all(|n| !n.evidencias.contains(&x.evidencias[0].numero.max(1))));
    b.fim().await;
}

/// Licitações (PNCP pelo Compras.gov) e BNDES de verdade (rede). Rodar com
/// Pesquisa de um lead como a fila faz (2.35): Google pela página (com verificação, cai no
/// DuckDuckGo), os primeiros resultados e o Google Maps lido da página. Rodar com
/// `ENG_TESTE_NAVEGADOR=<chrome> cargo test -- --ignored pesquisa_rede_google`.
#[tokio::test]
#[ignore]
async fn pesquisa_rede_google_e_maps() {
    let b = banco!();
    let cfg = eng_sistema::config::ConfigCampanhas {
        usar_navegador: true,
        navegador: std::env::var("ENG_TESTE_NAVEGADOR").ok(),
        ..Default::default()
    };
    assert_eq!(cfg.buscador, "google");
    let mut p = eng_prospeccao::pesquisa::Pesquisador::new(&cfg).unwrap();
    let alvo = eng_prospeccao::pesquisa::Alvo {
        razao_social: "Hospital Monte Sinai".into(),
        nome_fantasia: None,
        cidade: Some("Juiz de Fora".into()),
        uf: Some("MG".into()),
        email: None,
        cnpj: "03392351000183".into(),
    };
    let c = p.pesquisar(&b.db, &alvo).await;
    eprintln!(
        "buscador: {} · verificação: {:?}",
        p.buscador_em_uso(),
        p.ultima_verificacao()
    );
    p.fechar().await;
    for f in &c.fontes {
        eprintln!("[{}] {} — {}", f.tipo, f.titulo, f.url);
    }
    eprintln!("avisos: {:?}\nmaps: {:?}", c.avisos, c.maps);
    assert!(!c.maps.is_empty(), "o Maps lido da página achou o lugar");
    assert!(c.maps[0]["nationalPhoneNumber"].is_string());
    b.fim().await;
}

/// `cargo test -- --ignored dossie_rede_licitacoes`.
#[tokio::test]
#[ignore]
async fn dossie_rede_licitacoes_bndes() {
    use eng_prospeccao::dossie::{bndes, licitacoes, Alvo, Extras};
    let p = eng_prospeccao::pesquisa::Pesquisador::new(&Default::default()).unwrap();
    let http = p.http().clone();
    // fornecedora com itens ganhos no PNCP em 2025 (STOKMETAL)
    let alvo = Alvo {
        razao_social: "STOKMETAL INDUSTRIA E COMERCIO LTDA".into(),
        cnpj: Some("32597474000159".into()),
        ..Default::default()
    };
    let mut x = Extras::default();
    licitacoes::coletar(&http, &alvo, &mut x).await;
    for e in &x.evidencias {
        eprintln!("[{}] {}", e.fonte, e.fato);
    }
    assert_eq!(x.consultas[0].situacao, "ok", "{}", x.consultas[0].detalhe);
    assert!(x.evidencias.len() >= 2, "resumo e ao menos um objeto");
    // financiamento não automático com CNPJ inteiro (DESTILARIA AGUA BONITA, Tarumã/SP)
    let alvo = Alvo {
        razao_social: "DESTILARIA AGUA BONITA LTDA".into(),
        cnpj: Some("50227255000160".into()),
        municipio_ibge: Some(3553955),
        ..Default::default()
    };
    let mut x = Extras::default();
    bndes::coletar(&http, &alvo, &mut x).await;
    for e in &x.evidencias {
        eprintln!("[{}] {}", e.fonte, e.fato);
    }
    assert_eq!(x.consultas[0].situacao, "ok", "{}", x.consultas[0].detalhe);
}

/// As bases em lote de verdade (rede, ~120 MB): SIF, Semad e PGFN (FGTS e previdenciária de MG).
/// Rodar com `cargo test -- --ignored dossie_rede_bases`.
#[tokio::test]
#[ignore]
async fn dossie_rede_bases_importar() {
    let b = banco!();
    let t = eng_plataforma::tarefa::Trabalho::default();
    let r = eng_prospeccao::dossie::bases::importar(
        &b.db,
        &["sif".into(), "semad".into(), "pgfn".into()],
        &["MG".into()],
        false,
        &t,
    )
    .await
    .unwrap();
    eprintln!("{r}");
    for x in eng_prospeccao::dossie::bases::situacao(&b.db)
        .await
        .unwrap()
    {
        eprintln!(
            "{} {:?} {} {:?}",
            x.fonte, x.importado_em, x.registros, x.referencia
        );
        assert!(x.registros > 1000, "{}", x.fonte);
    }
    b.fim().await;
}

/// Tabela de obrigações: as regras de partida da migração, editar e arquivar (auditado), e as
/// evidências da atividade (grau de risco da NR-4 e regras que casam com o CNAE).
#[tokio::test]
async fn tabela_de_obrigacoes_no_banco() {
    use eng_crm::catalogo::exigencias::{self, DadosExigencia};
    let b = banco!();
    let regras = exigencias::listar(&b.db, false).await.unwrap();
    assert_eq!(regras.len(), 42, "regras de partida");
    assert!(regras
        .iter()
        .all(|r| eng_crm::catalogo::temas::tema(&r.tema).is_some()));
    // posto de combustível (principal) e instaladora de ar-condicionado (secundário)
    let ev = eng_prospeccao::raio_x::obrigacoes::da_atividade(&b.db, Some(4731800), &[4322302])
        .await
        .unwrap();
    for e in &ev {
        eprintln!("[{}] {:?} {}", e.fonte, e.tema, e.fato);
    }
    assert!(ev[0]
        .fato
        .starts_with("Grau de risco 3 na NR-4 (classe 47.31-8)"));
    assert!(ev
        .iter()
        .any(|e| e.tema.as_deref() == Some("inflamaveis") && e.forca == "forte"));
    assert!(ev
        .iter()
        .any(|e| e.tema.as_deref() == Some("climatizacao") && e.forca == "media"));
    // editar e arquivar, auditados
    let nova = exigencias::salvar(
        &b.db,
        None,
        DadosExigencia {
            cnae_prefixo: "4731-8".into(),
            tema: "incendio".into(),
            exigencia: "Posto: AVCB e SPDA em dia".into(),
            norma: Some("AVCB, NBR 5419".into()),
            servico_codigo_erp: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(nova.cnae_prefixo, "47318");
    let ev = eng_prospeccao::raio_x::obrigacoes::da_atividade(&b.db, Some(4731800), &[])
        .await
        .unwrap();
    assert!(ev.iter().any(|e| e.tema.as_deref() == Some("incendio")));
    exigencias::arquivar(&b.db, nova.id).await.unwrap();
    assert!(
        exigencias::arquivar(&b.db, nova.id).await.is_err(),
        "já arquivada"
    );
    let ev = eng_prospeccao::raio_x::obrigacoes::da_atividade(&b.db, Some(4731800), &[])
        .await
        .unwrap();
    assert!(ev.iter().all(|e| e.tema.as_deref() != Some("incendio")));
    assert_eq!(
        exigencias::listar(&b.db, true).await.unwrap().len(),
        43,
        "nada é apagado"
    );
    let (n,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM auditoria WHERE entidade='exigencia_cnae' AND entidade_id=$1",
    )
    .bind(nova.id)
    .fetch_one(&b.db)
    .await
    .unwrap();
    assert_eq!(n, 2, "criar e arquivar");
    b.fim().await;
}

/// Filtros da lista de leads e o trabalho em lote: erros agrupados, repesquisar um grupo,
/// aprovar só quem pode, passar na frente, descartar a seleção e exportar.
#[tokio::test]
async fn campanha_filtros_e_lote() {
    use crate::campanha::{self, AcaoLote, DadosLote, FiltroLead};
    let b = banco!();
    let db = &b.db;
    sqlx::query("INSERT INTO campanha (codigo, nome, status, filtros, canais) VALUES ('CP-L', 'Lote', 'pausada', '{}', '[\"whatsapp\"]')")
        .execute(db)
        .await
        .unwrap();
    let camp: i64 = sqlx::query_scalar("SELECT id FROM campanha WHERE codigo='CP-L'")
        .fetch_one(db)
        .await
        .unwrap();
    // (cnpj, cidade, uf, porte, cnae, etapa, nota, tel1, site, erro, tentativas, dias da pesquisa)
    type Linha<'a> = (
        &'a str,
        &'a str,
        &'a str,
        &'a str,
        i32,
        &'a str,
        Option<i32>,
        &'a str,
        &'a str,
        &'a str,
        i32,
        i32,
    );
    let linhas: [Linha; 6] = [
        (
            "11000000000101",
            "Juiz de Fora",
            "MG",
            "01",
            4322302,
            "novo",
            None,
            "32999990001",
            "",
            "Tempo esgotado ao abrir https://a.com.br: 30 s",
            3,
            0,
        ),
        (
            "11000000000102",
            "Juiz de Fora",
            "MG",
            "03",
            4322302,
            "novo",
            None,
            "3232150000",
            "",
            "Tempo esgotado ao abrir https://b.com.br: 31 s",
            3,
            0,
        ),
        (
            "11000000000103",
            "Rio de Janeiro",
            "RJ",
            "05",
            1011201,
            "pesquisado",
            Some(40),
            "",
            "https://c.com.br",
            "IA sem resposta: modelo 2 parado",
            3,
            40,
        ),
        (
            "11000000000104",
            "Muriaé",
            "MG",
            "01",
            4731800,
            "mensagens",
            Some(80),
            "32988887777",
            "https://d.com.br",
            "",
            0,
            2,
        ),
        (
            "11000000000105",
            "Ubá",
            "MG",
            "01",
            4731800,
            "aprovado",
            Some(90),
            "3235310000",
            "",
            "",
            0,
            2,
        ),
        (
            "11000000000106",
            "Ubá",
            "MG",
            "03",
            4120400,
            "descartado",
            Some(10),
            "",
            "",
            "",
            0,
            50,
        ),
    ];
    let mut ids = Vec::new();
    for (cnpj, cidade, uf, porte, cnae, etapa, nota, tel, site, erro, tent, dias) in linhas {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, cidade, uf, porte, cnae, etapa, nota, telefone1, site, erro, tentativas, \
             pesquisado_em, prioridade) VALUES ($1, $2, 'EMPRESA ' || $2, $3, $4, $5, $6, $7, $8, NULLIF($9,''), NULLIF($10,''), NULLIF($11,''), $12, \
             CASE WHEN $7 IN ('novo') THEN NULL ELSE LOCALTIMESTAMP(3) - make_interval(days => $13) END, 50) RETURNING id",
        )
        .bind(camp).bind(cnpj).bind(cidade).bind(uf).bind(porte).bind(cnae).bind(etapa).bind(nota).bind(tel).bind(site).bind(erro).bind(tent).bind(dias)
        .fetch_one(db)
        .await
        .unwrap();
        ids.push(id);
    }
    sqlx::query("INSERT INTO lead_mensagem (lead_id, canal, conteudo, status) VALUES ($1, 'whatsapp', 'Olá', 'rascunho')")
        .bind(ids[3])
        .execute(db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO raio_x (lead_id, origem, dados) VALUES ($1, 'fila', $2::jsonb)")
        .bind(ids[3])
        .bind(r#"{"necessidades":[{"tema":"inflamaveis"}],"servicos":[{"servico_id":7}],"consultas":[{"fonte":"pncp","situacao":"falhou"}]}"#)
        .execute(db)
        .await
        .unwrap();
    let base = || FiltroLead {
        campanha_id: Some(camp),
        ..Default::default()
    };
    let quantos = |f: FiltroLead| async move { campanha::leads_listar(db, f).await.unwrap().total };

    // ---- filtros
    assert_eq!(
        quantos(FiltroLead {
            ufs: Some(vec!["rj".into()]),
            ..base()
        })
        .await,
        1
    );
    assert_eq!(
        quantos(FiltroLead {
            cidade: Some("juiz".into()),
            ..base()
        })
        .await,
        2
    );
    assert_eq!(
        quantos(FiltroLead {
            portes: Some(vec!["03".into(), "05".into()]),
            ..base()
        })
        .await,
        3
    );
    assert_eq!(
        quantos(FiltroLead {
            cnae: Some("47.31".into()),
            ..base()
        })
        .await,
        2
    );
    assert_eq!(
        quantos(FiltroLead {
            nota_min: Some(40),
            nota_max: Some(85),
            ..base()
        })
        .await,
        2
    );
    assert_eq!(
        quantos(FiltroLead {
            contato: Some("whatsapp".into()),
            ..base()
        })
        .await,
        2
    );
    assert_eq!(
        quantos(FiltroLead {
            contato: Some("nenhum".into()),
            ..base()
        })
        .await,
        2
    );
    assert_eq!(
        quantos(FiltroLead {
            com_site: Some(true),
            ..base()
        })
        .await,
        2
    );
    assert_eq!(
        quantos(FiltroLead {
            pesquisa_dias: Some(30),
            ..base()
        })
        .await,
        2
    );
    assert_eq!(
        quantos(FiltroLead {
            tema: Some("inflamaveis".into()),
            ..base()
        })
        .await,
        1
    );
    assert_eq!(
        quantos(FiltroLead {
            servico_id: Some(7),
            ..base()
        })
        .await,
        1
    );
    assert_eq!(
        quantos(FiltroLead {
            raio_x: Some("falhou".into()),
            ..base()
        })
        .await,
        1
    );
    assert_eq!(
        quantos(FiltroLead {
            raio_x: Some("sem".into()),
            ..base()
        })
        .await,
        5
    );
    assert_eq!(
        quantos(FiltroLead {
            ids: Some(vec![ids[0], ids[4]]),
            ..base()
        })
        .await,
        2
    );
    // "com erro": parados na pesquisa (novo) e nas mensagens (pesquisado)
    assert_eq!(
        quantos(FiltroLead {
            com_erro: true,
            ..base()
        })
        .await,
        3
    );
    let n = crate::campanha::Campanhas::numeros(db, camp, 50)
        .await
        .unwrap();
    assert_eq!(n.com_erro, 3);

    // ---- erros agrupados pelo motivo (sem os números)
    let grupos = campanha::grupos_de_erro(db, camp).await.unwrap();
    assert_eq!(grupos[0].grupo, "Tempo esgotado ao abrir (site)");
    assert_eq!((grupos[0].n, grupos[0].parados), (2, 2));
    assert_eq!(grupos[1].grupo, "IA sem resposta");
    let do_grupo = FiltroLead {
        erro_tipo: Some(grupos[0].grupo.clone()),
        ..base()
    };
    assert_eq!(quantos(do_grupo.clone()).await, 2);

    // ---- repesquisar o grupo: voltam para a fila, sem erro e na frente
    let r = campanha::executar_lote(
        db,
        do_grupo,
        DadosLote {
            acao: AcaoLote::Repesquisar,
            motivo: None,
            nao_contatar: None,
            contato: None,
        },
    )
    .await
    .unwrap();
    assert_eq!((r.total, r.feitos), (2, 2));
    assert!(r.usa_a_fila);
    let l = campanha::lead_buscar(db, ids[0]).await.unwrap();
    assert_eq!((l.erro, l.tentativas, l.urgente), (None, 0, true));
    assert_eq!(
        quantos(FiltroLead {
            com_erro: true,
            ..base()
        })
        .await,
        1
    );

    // ---- aprovar todos: só o que tem mensagens; o resto sai com o motivo
    let r = campanha::executar_lote(
        db,
        base(),
        DadosLote {
            acao: AcaoLote::Aprovar,
            motivo: None,
            nao_contatar: None,
            contato: None,
        },
    )
    .await
    .unwrap();
    assert_eq!((r.total, r.feitos), (6, 1));
    let fora: Vec<(&str, u32)> = r.pulados.iter().map(|p| (p.motivo.as_str(), p.n)).collect();
    assert_eq!(
        fora,
        vec![
            ("sem mensagens prontas", 3),
            ("já aprovado", 1),
            ("descartado", 1)
        ]
    );

    // ---- tirar da frente da fila e passar de novo
    let r = campanha::executar_lote(
        db,
        FiltroLead {
            urgente: Some(true),
            ..base()
        },
        DadosLote {
            acao: AcaoLote::TirarPrioridade,
            motivo: None,
            nao_contatar: None,
            contato: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(r.feitos, 2);
    let r = campanha::executar_lote(
        db,
        base(),
        DadosLote {
            acao: AcaoLote::Priorizar,
            motivo: None,
            nao_contatar: None,
            contato: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(r.feitos, 2, "só os que estão na fila: {:?}", r.pulados);

    // ---- descartar a seleção, com não contatar
    let r = campanha::executar_lote(
        db,
        FiltroLead {
            ids: Some(vec![ids[1], ids[5]]),
            ..base()
        },
        DadosLote {
            acao: AcaoLote::Descartar,
            motivo: Some("fora do perfil".into()),
            nao_contatar: Some(true),
            contato: None,
        },
    )
    .await
    .unwrap();
    assert_eq!((r.feitos, r.pulados.len()), (1, 1));
    let nc: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM nao_contatar WHERE cnpj='11000000000102'")
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!(nc, 1);
    let aud: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM auditoria WHERE entidade='campanha_lead' AND acao='descartar' AND entidade_id=$1")
        .bind(ids[1])
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(aud, 1);

    // ---- registrar contato precisa de canal; exportar em CSV
    assert!(campanha::executar_lote(
        db,
        base(),
        DadosLote {
            acao: AcaoLote::RegistrarContato,
            motivo: None,
            nao_contatar: None,
            contato: None
        }
    )
    .await
    .is_err());
    let (csv, n) = campanha::exportar_csv(
        db,
        &FiltroLead {
            ufs: Some(vec!["MG".into()]),
            ..base()
        },
    )
    .await
    .unwrap();
    assert_eq!(n, 5);
    let texto = String::from_utf8(csv[3..].to_vec()).unwrap();
    assert!(texto.starts_with("CNPJ;Razão social;"), "{texto}");
    assert!(texto.contains("4731-8/00"), "{texto}");
    assert_eq!(texto.lines().count(), 6);
    b.fim().await;
}

/// Carteira (ADR 0030): a venda ganha entra a entregar; entregar dá o vencimento pela validade;
/// abrir a renovação cria a oportunidade e, ganha, o item fica renovado; avaliação e indicação.
#[tokio::test]
async fn carteira_da_venda_a_renovacao() {
    use crate::carteira::{self, FiltroCarteira, SituacaoItem};
    let b = banco!();
    let db = &b.db;
    let emp = empresa(db, "Hotel Serra Azul").await;
    let pmoc = id_servico(db, "PMOC").await;
    sqlx::query("UPDATE servico_catalogo SET validade_meses=12, recorrente=TRUE WHERE id=$1")
        .bind(pmoc)
        .execute(db)
        .await
        .unwrap();
    let op = crm::op_criar(
        db,
        DadosOportunidade {
            empresa_id: emp.id,
            titulo: "PMOC do hotel".into(),
            servico_id: Some(pmoc),
            valor_estimado: Some(dec!(4800)),
            origem_comercial: Some(crm::OrigemComercial::Indicacao),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    crm::op_mover(db, op.id, Estagio::Ganha).await.unwrap();
    let todos = FiltroCarteira::default();
    let itens = carteira::listar(db, &todos).await.unwrap();
    assert_eq!(itens.len(), 1, "a venda entrou na carteira");
    let it = &itens[0];
    assert_eq!(
        (it.situacao.as_str(), it.recorrente, it.validade_meses),
        ("a_entregar", true, Some(12))
    );
    assert_eq!(it.valor, dec!(4800));

    // não dá para renovar o que não foi entregue; entregar dá o vencimento
    let r = carteira::renovar(db, &[it.id]).await.unwrap();
    assert_eq!((r.feitos, r.pulados.len()), (0, 1));
    let entrega = chrono::NaiveDate::from_ymd_opt(2025, 12, 10).unwrap();
    let r = carteira::entregar(db, &[it.id], entrega).await.unwrap();
    assert_eq!(r.feitos, 1);
    let it = carteira::buscar(db, it.id).await.unwrap();
    assert_eq!(it.vence_em, chrono::NaiveDate::from_ymd_opt(2026, 12, 10));
    assert_eq!(it.situacao, "entregue");
    let painel = carteira::painel(db, 90).await.unwrap();
    assert_eq!(painel.resumo.clientes, 1);
    assert_eq!(painel.resumo.pos_entrega, 1);

    // avaliação vira atividade na história da empresa; indicação pedida uma vez
    carteira::avaliar(db, it.id, 9, Some("Atendimento rápido".into()), true)
        .await
        .unwrap();
    assert!(carteira::avaliar(db, it.id, 11, None, false).await.is_err());
    assert!(
        carteira::avaliar(db, it.id, 8, None, true).await.is_err(),
        "depoimento sem texto"
    );
    let p = carteira::painel(db, 90).await.unwrap();
    assert_eq!(
        (p.resumo.avaliacoes, p.resumo.promotores, p.resumo.nps),
        (1, 1, Some(100))
    );
    assert_eq!(p.depoimentos.len(), 1);
    assert_eq!(p.depoimentos[0].texto, "Atendimento rápido");
    let ativ: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM atividade WHERE empresa_id=$1 AND descricao LIKE 'Avaliação de%9/10%'")
        .bind(emp.id)
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(ativ, 1);
    assert_eq!(
        carteira::indicacao_pedida(db, &[it.id])
            .await
            .unwrap()
            .feitos,
        1
    );
    assert_eq!(
        carteira::indicacao_pedida(db, &[it.id])
            .await
            .unwrap()
            .feitos,
        0
    );

    // tarefa de renovação aparece antes do vencimento (a data de hoje do teste é a real)
    let cfg = crate::config::ConfigAgenda::default();
    sqlx::query("UPDATE carteira_item SET vence_em=CURRENT_DATE + 20 WHERE id=$1")
        .bind(it.id)
        .execute(db)
        .await
        .unwrap();
    varredura::varrer(db, &cfg).await.unwrap();
    let tarefas: Vec<(String, String)> = sqlx::query_as(
        "SELECT tipo, titulo FROM tarefa WHERE origem_tipo='carteira' AND origem_id=$1",
    )
    .bind(it.id)
    .fetch_all(db)
    .await
    .unwrap();
    assert!(
        tarefas
            .iter()
            .any(|(t, titulo)| t == "renovacao" && titulo.starts_with("Renovar PMOC do hotel")),
        "{tarefas:?}"
    );

    // abrir a renovação: oportunidade no funil com origem renovação; ganha → item renovado e item novo
    let r = carteira::renovar(db, &[it.id]).await.unwrap();
    assert_eq!(r.feitos, 1);
    let ren = crm::op_buscar(db, r.oportunidades[0]).await.unwrap();
    assert_eq!(ren.origem_comercial.as_deref(), Some("renovacao"));
    assert_eq!(ren.valor_estimado, dec!(4800));
    let fechou = varredura::fechar_resolvidas(db).await.unwrap();
    assert!(fechou >= 1, "a tarefa de renovação fecha sozinha");
    crm::op_mover(db, ren.id, Estagio::Ganha).await.unwrap();
    let it = carteira::buscar(db, it.id).await.unwrap();
    assert_eq!(it.situacao().unwrap(), SituacaoItem::Renovado);
    assert_eq!(carteira::listar(db, &todos).await.unwrap().len(), 2);
    // ganhar de novo a mesma venda não repete o item
    crm::op_reabrir(db, ren.id).await.unwrap();
    crm::op_mover(db, ren.id, Estagio::Ganha).await.unwrap();
    assert_eq!(carteira::listar(db, &todos).await.unwrap().len(), 2);

    // não renova (com motivo) e volta; serviço relacionado vira oferta
    let novo = carteira::listar(
        db,
        &FiltroCarteira {
            visao: Some("a_entregar".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    carteira::entregar(db, &[novo[0].id], crate::db::hoje())
        .await
        .unwrap();
    let r = carteira::nao_renova(db, &[novo[0].id], Some("Vendeu o hotel".into()))
        .await
        .unwrap();
    assert_eq!(r.feitos, 1);
    let x = carteira::voltar_para_entregue(db, novo[0].id)
        .await
        .unwrap();
    assert_eq!(x.situacao, "entregue");
    let laudo = id_servico(db, "Inspeção NR-13").await;
    sqlx::query("INSERT INTO servico_relacionado (servico_id, relacionado_id) VALUES ($1, $2)")
        .bind(pmoc)
        .bind(laudo)
        .execute(db)
        .await
        .unwrap();
    let ofertas = carteira::ofertas(db, Some(emp.id)).await.unwrap();
    assert_eq!(ofertas.len(), 1);
    assert_eq!(ofertas[0].servico_id, laudo);
    b.fim().await;
}

/// Entradas (ADR 0031): o e-mail do formulário do site vira contato (uma vez só), com a tarefa de
/// responder; concluir a tarefa marca respondido; vira oportunidade (empresa e contato
/// cadastrados, origem "procura" com o canal); números por canal com o custo dos anúncios.
#[tokio::test]
async fn entradas_do_site_a_oportunidade() {
    use crate::entrada::{self, CanalEntrada, CustoCanal, DadosConversaoEntrada, DadosEntrada};
    let b = banco!();
    let db = &b.db;
    let pmoc = id_servico(db, "PMOC").await;
    let cfg = crate::config::ConfigEmail {
        formulario_remetentes: vec!["WordPress@meusite.com.br".into()],
        formulario_assunto: "novo contato".into(),
        ..Default::default()
    };
    // a data do e-mail é a de hoje: o painel conta os últimos 30 dias (com a data fixa, o teste vencia com o tempo)
    let data = crate::db::hoje().format("%a, %d %b %Y");
    let bruto = format!("From: WordPress <wordpress@meusite.com.br>\r\nTo: denys@gmail.com\r\nSubject: [Site] Novo contato pelo site\r\n\
        Message-ID: <form-1@meusite.com.br>\r\nDate: {data} 09:15:00 -0300\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n\
        Nome: Maria Souza\r\nE-mail: maria@padariaboa.com.br\r\nTelefone: (32) 99988-7766\r\nEmpresa: Padaria Boa\r\n\
        Mensagem: Preciso do PMOC da loja.\r\nutm_campaign: pmoc-jf\r\n");
    let m = crate::email::ler_mensagem(bruto.as_bytes(), Some(7)).unwrap();
    assert!(cfg.eh_formulario(&m.de, &m.assunto));
    assert!(!cfg.eh_formulario("joao@cliente.com.br", &m.assunto));
    assert!(crate::email::registrar_formulario(db, &m).await.unwrap());
    assert!(
        !crate::email::registrar_formulario(db, &m).await.unwrap(),
        "o mesmo e-mail não entra duas vezes"
    );
    let lista = entrada::listar(db, &Default::default()).await.unwrap();
    assert_eq!(lista.len(), 1);
    let e = &lista[0];
    assert_eq!((e.canal.as_str(), e.situacao.as_str()), ("site", "nova"));
    assert_eq!(e.anuncio.as_deref(), Some("pmoc-jf"));
    assert_eq!(e.telefone.as_deref(), Some("32999887766"));

    // a tarefa de responder tem a mensagem pronta; concluir marca respondido
    let t = e.tarefa_id.expect("tarefa de responder");
    let r = crate::mensagens::rascunho_da_tarefa(db, t).await.unwrap();
    assert_eq!(r.whatsapp.as_deref(), Some("32999887766"));
    assert!(r.texto.starts_with("Olá Maria, tudo bem?"), "{}", r.texto);
    agenda::concluir(db, t, Some("Mensagem enviada".into()))
        .await
        .unwrap();
    let e = entrada::buscar(db, e.id).await.unwrap();
    assert_eq!(e.situacao, "respondida");
    assert!(e.minutos_resposta.is_some());

    // vira oportunidade: empresa e contato cadastrados, origem procura com o canal e o anúncio
    let op = entrada::converter(
        db,
        e.id,
        DadosConversaoEntrada {
            servico_id: Some(pmoc),
            valor_estimado: Some(dec!(3600)),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(op.origem_comercial.as_deref(), Some("procura"));
    assert_eq!(
        op.origem_detalhe.as_deref(),
        Some("Formulário do site · pmoc-jf")
    );
    let contatos = crate::empresa::contato_listar(db, op.empresa_id)
        .await
        .unwrap();
    assert_eq!(contatos[0].nome, "Maria Souza");
    assert!(
        entrada::converter(db, e.id, Default::default())
            .await
            .is_err(),
        "já virou"
    );
    // a tarefa de responder em 2 horas da oportunidade se resolve (o contato já foi respondido)
    crate::varredura::fechar_resolvidas(db).await.unwrap();
    let pendentes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tarefa WHERE tipo='responder_procura' AND estado='pendente' AND oportunidade_id=$1")
        .bind(op.id)
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(pendentes, 0);

    // registrar à mão (WhatsApp), descartar e reabrir; o número pede DDD
    assert!(entrada::registrar(
        db,
        DadosEntrada {
            canal: Some(CanalEntrada::Whatsapp),
            telefone: Some("9999".into()),
            ..Default::default()
        }
    )
    .await
    .is_err());
    let w = entrada::registrar(
        db,
        DadosEntrada {
            canal: Some(CanalEntrada::Whatsapp),
            nome: Some("João".into()),
            telefone: Some("32 98888-1111".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap()
    .unwrap();
    let r = entrada::descartar(db, &[w.id], Some("engano".into()))
        .await
        .unwrap();
    assert_eq!(r.feitos, 1);
    assert_eq!(entrada::reabrir(db, w.id).await.unwrap().situacao, "nova");

    // números por canal com o custo
    crate::crm::op_mover(db, op.id, Estagio::Ganha)
        .await
        .unwrap();
    entrada::salvar_custo(
        db,
        CustoCanal {
            mes: crate::db::hoje(),
            canal: "site".into(),
            anuncio: "pmoc-jf".into(),
            valor: dec!(450),
        },
    )
    .await
    .unwrap();
    let p = entrada::painel(db, 30).await.unwrap();
    assert_eq!(p.sem_resposta, 1);
    let site = p.canais.iter().find(|c| c.canal == "site").unwrap();
    assert_eq!(
        (
            site.entradas,
            site.respondidas,
            site.oportunidades,
            site.ganhas
        ),
        (1, 1, 1, 1)
    );
    assert_eq!((site.valor_ganho, site.custo), (dec!(3600), dec!(450)));
    b.fim().await;
}

/// Qualificação (ADR 0032): ficha vazia com o roteiro do catálogo, nota pelo que se sabe, roteiro
/// marcado, objeção na ficha e na história da empresa; a margem mínima é conferida.
#[tokio::test]
async fn qualificacao_da_oportunidade() {
    use crate::qualificacao::{self, DadosQualificacao, MotivoCompra, TipoObjecao, Verba};
    let b = banco!();
    let db = &b.db;
    let emp = empresa(db, "Laticínio Serra").await;
    let nr13 = id_servico(db, "Inspeção NR-13").await;
    let op = crm::op_criar(
        db,
        DadosOportunidade {
            empresa_id: emp.id,
            titulo: "NR-13 da caldeira".into(),
            servico_id: Some(nr13),
            origem_comercial: Some(crm::OrigemComercial::Procura),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let f = qualificacao::ver(db, op.id).await.unwrap();
    assert_eq!(f.nota, 0);
    assert_eq!(f.falta.len(), 4);
    assert!(
        f.ficha.roteiro.0.len() >= 3,
        "roteiro vem do checklist do serviço"
    );
    assert_eq!(f.respostas.len(), 8);
    let mut roteiro = f.ficha.roteiro.0.clone();
    roteiro[0].feito = true;
    roteiro[0].obs = Some("  prontuário completo ".into());
    let f = qualificacao::salvar(
        db,
        op.id,
        DadosQualificacao {
            motivo_compra: Some(MotivoCompra::Fiscalizacao),
            motivo_detalhe: Some("Notificação do MTE".into()),
            prazo: chrono::NaiveDate::from_ymd_opt(2026, 12, 15),
            decisor: Some("Sr. Paulo, diretor".into()),
            falou_com_decisor: true,
            verba: Some(Verba::PrecisaAprovar),
            roteiro: Some(roteiro),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(f.nota, 75);
    assert_eq!(f.falta, vec!["se tem verba aprovada".to_string()]);
    assert!(f.ficha.roteiro.0[0].feito);
    assert_eq!(
        f.ficha.roteiro.0[0].obs.as_deref(),
        Some("prontuário completo")
    );
    let f = qualificacao::objecao(db, op.id, TipoObjecao::Preco, Some("Achou caro".into()))
        .await
        .unwrap();
    assert_eq!(f.ficha.objecoes.0.len(), 1);
    let ativ: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM atividade WHERE oportunidade_id=$1 AND descricao='Objeção: Achou caro — Achou caro'")
        .bind(op.id)
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(ativ, 1);
    let aud: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM auditoria WHERE entidade='qualificacao' AND entidade_id=$1",
    )
    .bind(op.id)
    .fetch_one(db)
    .await
    .unwrap();
    assert_eq!(aud, 2);
    let ruim = crate::config::ConfigVendas {
        margem_minima_pct: 95.0,
        ..Default::default()
    };
    assert!(ruim.conferir().is_err());
    b.fim().await;
}

/// Parceiros e editais (ADR 0033): a indicação liga a oportunidade ao parceiro, os números somam
/// e a venda gera a tarefa de agradecer com a mensagem para o parceiro; o edital achado vira
/// oportunidade de licitação com o órgão cadastrado, e a decisão não se perde na busca seguinte.
#[tokio::test]
async fn parceiros_e_editais() {
    use crate::editais::{self, repositorio::EditalNovo, ConfigEditais, DadosInteresse};
    use crate::parceiro::{self, DadosParceiro, TipoParceiro};
    let b = banco!();
    let db = &b.db;
    let pmoc = id_servico(db, "PMOC").await;
    let p = parceiro::salvar(
        db,
        None,
        DadosParceiro {
            nome: "Refrigeração Mantiqueira".into(),
            tipo: Some(TipoParceiro::Instalador),
            contato: Some("Joaquim Silva".into()),
            telefone: Some("(32) 99911-2233".into()),
            comissao_pct: Some(dec!(10)),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let emp = empresa(db, "Hotel Central").await;
    let dados = DadosOportunidade {
        empresa_id: emp.id,
        titulo: "PMOC do hotel".into(),
        servico_id: Some(pmoc),
        valor_estimado: Some(dec!(6000)),
        origem_comercial: Some(crm::OrigemComercial::Indicacao),
        parceiro_id: Some(p.id),
        ..Default::default()
    };
    assert!(crm::op_criar(
        db,
        DadosOportunidade {
            parceiro_id: Some(999),
            ..dados.clone()
        }
    )
    .await
    .is_err());
    let op = crm::op_criar(db, dados).await.unwrap();
    assert_eq!(
        op.parceiro_nome.as_deref(),
        Some("Refrigeração Mantiqueira")
    );
    crm::op_mover(db, op.id, Estagio::Ganha).await.unwrap();
    let lista = parceiro::listar(db, false).await.unwrap();
    assert_eq!(
        (lista[0].indicacoes, lista[0].ganhas, lista[0].valor_ganho),
        (1, 1, dec!(6000))
    );
    assert_eq!(lista[0].comissao(), dec!(600));
    varredura::varrer(db, &crate::config::ConfigAgenda::default())
        .await
        .unwrap();
    let t: i64 = sqlx::query_scalar(
        "SELECT id FROM tarefa WHERE tipo='agradecer_parceiro' AND oportunidade_id=$1",
    )
    .bind(op.id)
    .fetch_one(db)
    .await
    .unwrap();
    let r = crate::mensagens::rascunho_da_tarefa(db, t).await.unwrap();
    assert_eq!(r.whatsapp.as_deref(), Some("32999112233"));
    assert!(r.texto.starts_with("Olá Joaquim"), "{}", r.texto);
    assert!(r.texto.contains("Hotel Central"), "{}", r.texto);

    // editais: configuração, achado, interesse, e a busca seguinte não apaga a decisão
    let cfg = editais::salvar_config(
        db,
        ConfigEditais {
            ufs: vec!["mg".into()],
            palavras: vec!["PMOC".into(), "x".into()],
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        (cfg.ufs.clone(), cfg.palavras.clone()),
        (vec!["MG".to_string()], vec!["pmoc".to_string()])
    );
    let palavras = vec!["pmoc".to_string()];
    let novo = EditalNovo {
        numero: "18338145000162-1-000006/2026",
        orgao_cnpj: "18338145000162",
        orgao: "MUNICIPIO DE CHIADOR",
        municipio: Some("Chiador"),
        uf: Some("MG"),
        modalidade: "Pregão - Eletrônico",
        objeto: "Manutenção de ar-condicionado com PMOC",
        valor: Some(dec!(58182.34)),
        encerra_em: chrono::NaiveDate::from_ymd_opt(2099, 1, 10)
            .and_then(|d| d.and_hms_opt(9, 0, 0)),
        link: None,
        palavras: &palavras,
    };
    assert!(editais::repositorio::Editais::gravar(db, &novo)
        .await
        .unwrap());
    assert!(
        !editais::repositorio::Editais::gravar(db, &novo)
            .await
            .unwrap(),
        "o mesmo edital não é novo de novo"
    );
    let op = editais::interesse(
        db,
        novo.numero,
        DadosInteresse {
            servico_id: Some(pmoc),
            valor_estimado: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(op.origem_comercial.as_deref(), Some("licitacao"));
    assert_eq!(op.valor_estimado, dec!(58182.34));
    assert!(op.empresa_nome.unwrap().contains("Chiador"));
    assert!(editais::interesse(
        db,
        novo.numero,
        DadosInteresse {
            servico_id: Some(pmoc),
            valor_estimado: None
        }
    )
    .await
    .is_err());
    editais::repositorio::Editais::gravar(db, &novo)
        .await
        .unwrap();
    let e = editais::listar(db, &Default::default()).await.unwrap();
    assert_eq!(
        (e[0].situacao.as_str(), e[0].oportunidade_id),
        ("interesse", Some(op.id))
    );
    b.fim().await;
}

/// A busca de editais abertos no PNCP de verdade (rede): MG, pregão eletrônico.
#[tokio::test]
#[ignore]
async fn editais_rede_pncp() {
    let b = banco!();
    let t = eng_plataforma::tarefa::Trabalho::default();
    t.comecar("editais");
    let r = crate::editais::buscar(&b.db, &t).await.unwrap();
    eprintln!("{}", r.texto());
    assert!(r.olhados > 0, "{r:?}");
    b.fim().await;
}

/// Opções na proposta e checklist de início (ADR 0034): os pacotes viram opções, o total é o da
/// recomendada, a revisão copia as opções, o aceite exige a escolha e fecha pelo total dela, a
/// carteira leva só os itens da opção escolhida e o checklist gera a tarefa até ficar pronto.
#[tokio::test]
async fn opcoes_e_inicio_da_proposta() {
    use crate::proposta::{opcoes::OpcaoProposta, DadosProposta, PassoInicio};
    let b = banco!();
    let db = &b.db;
    let emp = empresa(db, "Caldeiraria Vale").await;
    let nr13 = id_servico(db, "Inspeção NR-13").await;
    let pmoc = id_servico(db, "PMOC").await;
    sqlx::query(
        "INSERT INTO servico_pacote (servico_id, nome, escopo, prazo_dias, preco, ordem) VALUES \
         ($1,'Básico','Inspeção visual',7,1500,0), ($1,'Completo','Inspeção e teste hidrostático',15,2800,1)",
    )
    .bind(nr13)
    .execute(db)
    .await
    .unwrap();
    let op = crm::op_criar(
        db,
        DadosOportunidade {
            empresa_id: emp.id,
            titulo: "NR-13 da caldeira".into(),
            servico_id: Some(nr13),
            valor_estimado: Some(dec!(2000)),
            origem_comercial: Some(crm::OrigemComercial::Procura),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let pc = proposta::criar(db, op.id).await.unwrap();
    let pid = pc.proposta.id;
    let item = |s: i64, v, opcao| DadosItem {
        servico_id: Some(s),
        descricao: Some("Item".into()),
        qtd: Some(dec!(1)),
        valor_unitario: Some(v),
        opcao,
    };
    proposta::item_salvar(db, pid, None, item(pmoc, dec!(500), None))
        .await
        .unwrap();
    // sem opções, o item não pode ser de uma opção
    assert!(
        proposta::item_salvar(db, pid, None, item(pmoc, dec!(1), Some(1)))
            .await
            .is_err()
    );
    let pc = proposta::opcoes::dos_pacotes(db, pid, nr13).await.unwrap();
    assert_eq!(pc.opcoes.len(), 2);
    assert!(pc.opcoes[1].recomendada, "a segunda fica recomendada");
    assert_eq!(pc.itens.len(), 3, "o item comum do NR-13 foi arquivado");
    assert_eq!(
        (pc.opcoes[0].total, pc.opcoes[1].total, pc.proposta.total),
        (dec!(2000), dec!(3300), dec!(3300))
    );
    // desconto vale para todas; uma opção só não pode
    let pc = proposta::editar(
        db,
        pid,
        DadosProposta {
            desconto: Some(dec!(100)),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        (pc.opcoes[0].total, pc.proposta.total),
        (dec!(1900), dec!(3200))
    );
    let uma = DadosProposta {
        opcoes: Some(vec![OpcaoProposta {
            nome: "Só".into(),
            ..Default::default()
        }]),
        ..Default::default()
    };
    assert!(proposta::editar(db, pid, uma).await.is_err());
    assert!(
        proposta::item_salvar(db, pid, None, item(pmoc, dec!(1), Some(3)))
            .await
            .is_err()
    );
    proposta::enviar(db, pid).await.unwrap();
    let html = proposta::html(db, pid).await.unwrap();
    assert!(html.contains("Opção 1 — Básico") && html.contains("recomendada"));
    assert!(html.contains("Total da opção 2"));

    // a revisão copia as opções e a opção de cada item
    let rev = proposta::revisar(db, pid, Some("escopo".into()), None)
        .await
        .unwrap();
    let r1 = rev.proposta.id;
    assert_eq!(rev.opcoes.len(), 2);
    assert_eq!(rev.itens.iter().filter(|i| i.opcao.is_some()).count(), 2);
    assert_eq!(rev.proposta.total, dec!(3200));
    proposta::enviar(db, r1).await.unwrap();

    // aceite: escolher a opção é obrigatório; fecha pelo total dela
    assert!(proposta::aceitar(db, r1, Aceite::default()).await.is_err());
    proposta::aceitar(
        db,
        r1,
        Aceite {
            opcao: Some(1),
            canal: Some("verbal".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let pc = proposta::ver(db, r1).await.unwrap();
    assert_eq!(
        (pc.proposta.aceite_opcao, pc.proposta.aceite_valor),
        (Some(1), Some(dec!(1900)))
    );
    let op2 = crm::op_buscar(db, op.id).await.unwrap();
    assert_eq!(
        (op2.estagio.as_str(), op2.valor_estimado),
        ("ganha", dec!(1900))
    );
    let (n, completo): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE descricao LIKE '%Completo%') FROM carteira_item WHERE oportunidade_id=$1",
    )
    .bind(op.id)
    .fetch_one(db)
    .await
    .unwrap();
    assert_eq!(
        (n, completo),
        (2, 0),
        "carteira: o comum e o da opção escolhida"
    );
    assert!(proposta::html(db, r1)
        .await
        .unwrap()
        .contains("opção escolhida: Básico"));

    // checklist de início: nasce no aceite, gera a tarefa e fecha quando tudo fica feito
    let passos: Vec<PassoInicio> = pc.inicio.clone().expect("checklist");
    assert!(pc.proposta.inicio.is_some(), "gravado no aceite");
    assert!(passos.iter().any(|p| p.item == "Registrar a ART no CREA"));
    let r = varredura::varrer(db, &Default::default()).await.unwrap();
    assert_eq!(r.criadas.get("inicio_venda"), Some(&1), "{r:?}");
    let (ctx,): (serde_json::Value,) =
        sqlx::query_as("SELECT contexto FROM tarefa WHERE tipo='inicio_venda' AND origem_id=$1")
            .bind(r1)
            .fetch_one(db)
            .await
            .unwrap();
    let pend = ctx["pendencias"].as_str().unwrap_or("");
    assert!(
        pend.contains("dados para a nota") && !pend.contains("ART"),
        "{pend}"
    );
    assert!(
        proposta::inicio::salvar(db, pid, passos.clone())
            .await
            .is_err(),
        "só na aceita"
    );
    let feitos: Vec<PassoInicio> = passos
        .into_iter()
        .map(|p| PassoInicio { feito: true, ..p })
        .collect();
    proposta::inicio::salvar(db, r1, feitos).await.unwrap();
    varredura::fechar_resolvidas(db).await.unwrap();
    let (estado,): (String,) =
        sqlx::query_as("SELECT estado FROM tarefa WHERE tipo='inicio_venda' AND origem_id=$1")
            .bind(r1)
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!(estado, "concluida");
    let aud: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM auditoria WHERE entidade='proposta' AND acao IN ('inicio','opcoes_dos_pacotes')",
    )
    .fetch_one(db)
    .await
    .unwrap();
    assert_eq!(aud, 2);
    b.fim().await;
}

/// O mapa dos clientes (2.41): o cliente no centro da cidade enquanto o endereço não foi procurado,
/// no ponto guardado depois; os contatos da campanha só quando ela é escolhida, sem repetir quem já
/// virou empresa; sem cidade, na lista dos sem endereço. A busca na internet fica fora (guardado direto).
#[tokio::test]
async fn mapa_dos_clientes() {
    use eng_prospeccao::mapa;
    let b = banco!();
    let db = &b.db;
    let cli = empresa(db, "Condomínio Mapa").await;
    sqlx::query("UPDATE empresa SET endereco='Rua Exemplo, 10' WHERE id=$1")
        .bind(cli.id)
        .execute(db)
        .await
        .unwrap();
    empresa::empresa_criar(
        db,
        DadosEmpresa {
            razao_social: "Sem Cidade".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    sqlx::query("INSERT INTO campanha (codigo, nome, status, filtros, canais) VALUES ('CP-M', 'Mapa', 'ativa', '{}', '[\"email\"]')")
        .execute(db)
        .await
        .unwrap();
    let (camp,): (i64,) = sqlx::query_as("SELECT id FROM campanha WHERE codigo='CP-M'")
        .fetch_one(db)
        .await
        .unwrap();
    for (cnpj, nome, empresa_id) in [
        ("11111111000111", "Lead Solto", None),
        ("22222222000122", "Lead Convertido", Some(cli.id)),
    ] {
        sqlx::query("INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, cidade, uf, etapa, empresa_id) VALUES ($1,$2,$3,'Matias Barbosa','MG','fila',$4)")
            .bind(camp).bind(cnpj).bind(nome).bind(empresa_id)
            .execute(db)
            .await
            .unwrap();
    }
    let m = mapa::mapa(db, false, None).await.unwrap();
    assert_eq!(
        (m.marcadores.len(), m.a_procurar),
        (1, 1),
        "o cliente sem cidade fica fora do mapa"
    );
    let todos = mapa::mapa(db, true, Some(camp)).await.unwrap();
    let nomes: Vec<&str> = todos.marcadores.iter().map(|x| x.nome.as_str()).collect();
    assert!(
        nomes.contains(&"Lead Solto") && !nomes.contains(&"Lead Convertido"),
        "{nomes:?}"
    );
    assert!(todos.sem_endereco.contains(&"Sem Cidade".to_string()));
    let lead = todos
        .marcadores
        .iter()
        .find(|x| x.nome == "Lead Solto")
        .unwrap();
    assert_eq!(
        (lead.grupo.as_str(), lead.rota.starts_with("/leads/")),
        ("campanha", true)
    );
    let chave = eng_geo::chave(&eng_geo::Endereco {
        logradouro: Some("Rua Exemplo, 10"),
        cidade: Some("Juiz de Fora"),
        uf: Some("MG"),
        ..Default::default()
    })
    .unwrap();
    sqlx::query(
        "INSERT INTO local_endereco (chave, achado, lat, lon) VALUES ($1, true, -21.76, -43.35)",
    )
    .bind(&chave)
    .execute(db)
    .await
    .unwrap();
    let m = mapa::mapa(db, false, None).await.unwrap();
    assert_eq!(
        (m.marcadores[0].precisao, m.a_procurar),
        (eng_geo::Precisao::Endereco, 0)
    );
}

/// Integração com o Eng ERP (ADR 0039), com um ERP simulado: a fila de avisos sai da auditoria
/// (cliente, venda com itens e aceite, perda), o ERP confirma até onde leu; os avisos do ERP entram
/// uma vez só (repetido é ignorado), a OS concluída entrega os itens da carteira, o contrato ativo
/// leva o vencimento ao fim do contrato, a fatura atrasada vira cobrança e a paga a fecha; cliente
/// desconhecido fica com erro até ser cadastrado e o aviso ser refeito.
#[tokio::test]
async fn integracao_com_o_erp() {
    use eng_crm::integracao::{self as integ, entrada, AvisoErpV1};
    let b = banco!();
    let db = &b.db;
    let envelhecer = || async {
        // a fila só mostra o que tem mais de 3 s (transação aberta não pula a fila)
        sqlx::query("UPDATE auditoria SET criado_em = criado_em - INTERVAL '10 seconds'")
            .execute(db)
            .await
            .unwrap();
    };
    let inicio = integ::info(db, "teste").await.unwrap().ultimo_seq;
    // 2.40: os dados do escritório para o "Trazer do Eng CRM" do ERP (dados fictícios)
    let mut esc = eng_base::escritorio::ver(db).await.unwrap();
    esc.razao_social = "Engenharia Exemplo Ltda".into();
    esc.crea = Some("MG-000000".into());
    esc.dados_bancarios = Some("PIX: exemplo@exemplo.com".into());
    eng_base::escritorio::salvar(db, esc).await.unwrap();
    let ex = integ::escritorio(db).await.unwrap();
    assert_eq!(
        (
            ex.razao_social.as_str(),
            ex.crea.as_deref(),
            ex.dados_bancarios.as_deref()
        ),
        (
            "Engenharia Exemplo Ltda",
            Some("MG-000000"),
            Some("PIX: exemplo@exemplo.com")
        )
    );
    let e = empresa(db, "Laticínio Serra").await;
    sqlx::query("UPDATE empresa SET cnpj='22333444000181' WHERE id=$1")
        .bind(e.id)
        .execute(db)
        .await
        .unwrap();
    let pmoc = id_servico(db, "Plano de rigging").await;
    sqlx::query("UPDATE servico_catalogo SET recorrente=TRUE, validade_meses=12 WHERE id=$1")
        .bind(pmoc)
        .execute(db)
        .await
        .unwrap();
    let op = crm::op_criar(
        db,
        DadosOportunidade {
            origem_comercial: Some(crate::crm::OrigemComercial::Indicacao),
            empresa_id: e.id,
            titulo: "PMOC da fábrica".into(),
            servico_id: Some(pmoc),
            valor_estimado: Some(dec!(1500)),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let pc = proposta::criar(db, op.id).await.unwrap();
    proposta::enviar(db, pc.proposta.id).await.unwrap();
    proposta::aceitar(
        db,
        pc.proposta.id,
        Aceite {
            por: Some("Maria Souza".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    envelhecer().await;

    // o ERP busca: o cliente e a venda (uma vez cada), com o estado atual
    let ev = integ::eventos(db, inicio, 200).await.unwrap();
    let tipos: Vec<&str> = ev.eventos.iter().map(|x| x.tipo.as_str()).collect();
    assert!(
        tipos.contains(&"cliente") && tipos.contains(&"venda"),
        "{tipos:?}"
    );
    assert_eq!(tipos.iter().filter(|t| **t == "cliente").count(), 1);
    let venda: integ::VendaV1 = serde_json::from_value(
        ev.eventos
            .iter()
            .find(|x| x.tipo == "venda")
            .unwrap()
            .dados
            .clone()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(venda.oportunidade_id_eng, op.id);
    assert_eq!(venda.cliente.cnpj.as_deref(), Some("22333444000181"));
    assert_eq!(venda.itens.len(), 1);
    assert!(venda.itens[0].recorrente);
    assert_eq!(
        venda.aceite.as_ref().unwrap().por.as_deref(),
        Some("Maria Souza")
    );
    assert!(!ev.mais);
    // confirma; nada novo depois
    integ::confirmar(db, ev.ate_seq).await.unwrap();
    let s = integ::situacao(db).await.unwrap();
    assert_eq!((s.confirmado_ate, s.pendentes), (ev.ate_seq, 0));
    assert!(s.ultimo_contato.is_some());
    assert!(integ::eventos(db, ev.ate_seq, 200)
        .await
        .unwrap()
        .eventos
        .is_empty());
    // carga inicial
    assert!(integ::clientes(db, 0, 100)
        .await
        .unwrap()
        .iter()
        .any(|c| c.id_eng == e.id));
    assert_eq!(integ::vendas_desde(db, db::hoje()).await.unwrap().len(), 1);

    // o ERP avisa: OS concluída (entrega os itens), contrato ativo (vencimento no fim), fatura
    let aviso = |id: &str, tipo: &str, dados: serde_json::Value| AvisoErpV1 {
        id: id.into(),
        tipo: tipo.into(),
        ocorrido_em: None,
        dados,
    };
    let r = entrada::receber(
        db,
        vec![
            aviso("os-1", "os", json!({"id_erp": "1", "numero": "OS-0001", "cliente_id_eng": e.id, "oportunidade_id_eng": op.id, "status": "concluida", "concluida_em": "2026-11-10"})),
            aviso("ct-1", "contrato", json!({"id_erp": "7", "numero": "CT-0007", "cliente_cnpj": "22.333.444/0001-81", "oportunidade_id_eng": op.id, "status": "ativo", "inicio": "2026-11-10", "fim": "2027-11-09"})),
            aviso("ft-1", "fatura", json!({"id_erp": "9", "numero": "NF 123", "cliente_id_eng": e.id, "status": "atrasada", "valor": "1500.00", "vencimento": "2026-11-01"})),
            aviso("ft-1", "fatura", json!({})),
            aviso("x-1", "nota_fiscal", json!({})),
            aviso("os-2", "os", json!({"id_erp": "2", "numero": "OS-0002", "cliente_cnpj": "99888777000100", "status": "aberta"})),
        ],
    )
    .await
    .unwrap();
    let sit: Vec<&str> = r.iter().map(|x| x.situacao.as_str()).collect();
    assert_eq!(
        sit,
        vec!["recebido", "recebido", "recebido", "repetido", "recebido", "erro"],
        "{r:?}"
    );
    assert!(
        r[0].texto.contains("1 item(ns) da carteira entregues"),
        "{}",
        r[0].texto
    );
    assert!(
        r[1].texto.contains("vencem no fim do contrato"),
        "{}",
        r[1].texto
    );
    assert!(r[2].texto.contains("cobrança na agenda"));
    assert!(r[5].texto.contains("99888777000100"));
    let (entregue, vence): (Option<chrono::NaiveDate>, Option<chrono::NaiveDate>) =
        sqlx::query_as("SELECT entregue_em, vence_em FROM carteira_item WHERE oportunidade_id=$1")
            .bind(op.id)
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!(vence, chrono::NaiveDate::from_ymd_opt(2027, 11, 9));
    assert!(entregue.is_some());
    let cobrancas = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM tarefa WHERE tipo='cobranca' AND estado='pendente' AND empresa_id=$1")
            .bind(e.id)
            .fetch_one(db)
            .await
            .unwrap()
    };
    assert_eq!(cobrancas().await, 1);
    let r = entrada::receber(db, vec![aviso("ft-2", "fatura", json!({"id_erp": "9", "numero": "NF 123", "cliente_id_eng": e.id, "status": "paga", "valor": "1500.00"}))])
        .await
        .unwrap();
    assert!(r[0].texto.contains("cobrança fechada"), "{r:?}");
    assert_eq!(cobrancas().await, 0);
    let notas: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM atividade WHERE empresa_id=$1 AND descricao LIKE 'Eng ERP:%'",
    )
    .bind(e.id)
    .fetch_one(db)
    .await
    .unwrap();
    assert_eq!(notas, 4);

    // o cliente desconhecido: cadastra e refaz
    let s = integ::situacao(db).await.unwrap();
    assert_eq!(s.avisos_com_erro, 1);
    let com_erro = s.avisos.iter().find(|a| a.erro.is_some()).unwrap().id;
    let novo = empresa(db, "Cliente do ERP").await;
    sqlx::query("UPDATE empresa SET cnpj='99888777000100' WHERE id=$1")
        .bind(novo.id)
        .execute(db)
        .await
        .unwrap();
    let a = entrada::refazer(db, com_erro).await.unwrap();
    assert!(a.processado_em.is_some() && a.erro.is_none());
    assert_eq!(a.empresa_id, Some(novo.id));
    assert!(entrada::refazer(db, com_erro).await.is_err(), "já aplicado");
    // a perda também vira aviso
    let op2 = crm::op_criar(
        db,
        DadosOportunidade {
            origem_comercial: Some(crate::crm::OrigemComercial::Indicacao),
            empresa_id: e.id,
            titulo: "Linha de vida".into(),
            servico_id: Some(pmoc),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    crm::op_perder(db, op2.id, MotivoPerda::Preco)
        .await
        .unwrap();
    envelhecer().await;
    let ev = integ::eventos(db, s.confirmado_ate, 200).await.unwrap();
    let perda = ev
        .eventos
        .iter()
        .find(|x| x.tipo == "oportunidade_perdida")
        .unwrap();
    assert_eq!(perda.id_eng, op2.id);
    b.fim().await;
}

/// Persona e treino da IA de vendas (ADR 0038): a persona se cadastra e liga à campanha (o
/// roteiro usa o cargo, as dores e as objeções dela); salvar uma mensagem que a IA escreveu registra
/// a correção (uma por mensagem: as correções seguintes trocam a versão corrigida), que vira
/// exemplo para o canal; esquecer tira dos exemplos; mensagem que não veio da IA não ensina nada.
#[tokio::test]
async fn persona_e_correcoes_das_mensagens() {
    use crate::campanha::{self, cadencia, Canal, DadosMensagem};
    use eng_prospeccao::{persona, roteiro, treino};
    let b = banco!();
    let db = &b.db;
    assert!(persona::salvar(
        db,
        None,
        persona::DadosPersona {
            nome: "Sem dor".into(),
            ..Default::default()
        }
    )
    .await
    .is_err());
    let p = persona::salvar(
        db,
        None,
        persona::DadosPersona {
            nome: "Gestor de manutenção da indústria".into(),
            cargo: Some("Gerente de manutenção".into()),
            dores: Some("Máquina parada\nFiscalização da NR-13".into()),
            objecoes: Some(
                "Já tenho quem faça\nA caldeira é nova: a NR-13 vale desde a instalação".into(),
            ),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    sqlx::query("INSERT INTO campanha (codigo, nome, status, filtros, canais) VALUES ('CP-P', 'Persona', 'ativa', '{}', '[\"email\",\"whatsapp\"]')")
        .execute(db)
        .await
        .unwrap();
    let camp: i64 = sqlx::query_scalar("SELECT id FROM campanha WHERE codigo='CP-P'")
        .fetch_one(db)
        .await
        .unwrap();
    let v = cadencia::definir_persona(db, camp, Some(p.id))
        .await
        .unwrap();
    assert_eq!(
        v.campanha.persona_nome.as_deref(),
        Some("Gestor de manutenção da indústria")
    );
    assert_eq!(persona::listar(db, false).await.unwrap()[0].campanhas, 1);
    let lead: i64 = sqlx::query_scalar(
        "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, cidade, uf, etapa) \
         VALUES ($1, '22333444000181', 'LATICINIO SERRA LTDA', 'JUIZ DE FORA', 'MG', 'mensagens') RETURNING id",
    )
    .bind(camp)
    .fetch_one(db)
    .await
    .unwrap();
    let r = roteiro::roteiro(db, lead).await.unwrap();
    assert!(
        r.abertura.contains("quem é gerente de manutenção"),
        "{}",
        r.abertura
    );
    assert_eq!(
        r.motivos,
        vec![
            "Dor provável: Máquina parada",
            "Dor provável: Fiscalização da NR-13"
        ]
    );
    assert_eq!(r.perguntas[0], "Hoje, como vocês lidam com máquina parada?");
    assert_eq!(r.objecoes[0].rotulo, "Já tenho quem faça");
    assert_eq!(r.objecoes[1].resposta, "a NR-13 vale desde a instalação");
    assert_eq!(
        r.persona.as_deref(),
        Some("Gestor de manutenção da indústria")
    );

    // a IA escreveu; o engenheiro corrige duas vezes: uma correção, com a versão da segunda vez
    campanha::Leads::gravar_mensagem_gerada(
        db,
        lead,
        Canal::Whatsapp,
        None,
        "Prezado senhor, venho por meio desta apresentar",
        true,
    )
    .await
    .unwrap();
    let salvar = |t: &'static str| {
        campanha::mensagem_salvar(
            db,
            lead,
            DadosMensagem {
                canal: Some(Canal::Whatsapp),
                assunto: None,
                conteudo: t.into(),
            },
        )
    };
    salvar("Bom dia! Vi que o laticínio tem caldeira.")
        .await
        .unwrap();
    salvar("Bom dia! Vi que o laticínio tem caldeira. Posso mandar o checklist da NR-13?")
        .await
        .unwrap();
    let l = treino::listar(db).await.unwrap();
    assert_eq!(l.len(), 1);
    assert_eq!(
        l[0].antes,
        "Prezado senhor, venho por meio desta apresentar"
    );
    assert!(l[0].depois.ends_with("checklist da NR-13?"));
    assert_eq!(l[0].campanha_nome.as_deref(), Some("Persona"));
    let ex = treino::exemplos(db, "whatsapp", Some(camp)).await.unwrap();
    assert_eq!(ex.len(), 1);
    assert!(treino::exemplos(db, "email", Some(camp))
        .await
        .unwrap()
        .is_empty());
    // mensagem escrita sem IA (modelo do engenheiro): corrigir não ensina
    campanha::Leads::gravar_mensagem_gerada(
        db,
        lead,
        Canal::Email,
        Some("Laudo"),
        "Texto do modelo",
        false,
    )
    .await
    .unwrap();
    campanha::mensagem_salvar(
        db,
        lead,
        DadosMensagem {
            canal: Some(Canal::Email),
            assunto: Some("Laudo".into()),
            conteudo: "Outro texto".into(),
        },
    )
    .await
    .unwrap();
    assert_eq!(treino::listar(db).await.unwrap().len(), 1);
    // esquecer tira dos exemplos (nada é apagado)
    treino::esquecer(db, l[0].id).await.unwrap();
    assert!(treino::exemplos(db, "whatsapp", Some(camp))
        .await
        .unwrap()
        .is_empty());
    let guardadas: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mensagem_correcao")
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(guardadas, 1);
    // o manual: editado e de volta ao padrão
    assert!(treino::manual(db).await.unwrap().padrao);
    let m = treino::salvar_manual(db, Some("## Regra\nSeja breve.".into()))
        .await
        .unwrap();
    assert!(!m.padrao && m.texto.contains("Seja breve"));
    assert!(treino::salvar_manual(db, None).await.unwrap().padrao);
    // persona arquivada não liga a campanha nova
    persona::arquivar(db, p.id).await.unwrap();
    assert!(cadencia::definir_persona(db, camp, Some(p.id))
        .await
        .is_err());
    assert!(cadencia::definir_persona(db, camp, None)
        .await
        .unwrap()
        .campanha
        .persona_id
        .is_none());
    b.fim().await;
}

/// Cadência e roteiro de ligação (ADR 0035): o toque do dia vira tarefa (ligação com roteiro,
/// WhatsApp ou e-mail com mensagem), o toque anterior fecha quando o seguinte nasce, a resposta
/// fecha tudo, e a cadência da campanha se edita com validação.
#[tokio::test]
async fn cadencia_e_roteiro_de_ligacao() {
    use crate::campanha::{self, cadencia, Canal, DadosContatoLead};
    use eng_prospeccao::roteiro;
    let b = banco!();
    let db = &b.db;
    sqlx::query("INSERT INTO campanha (codigo, nome, status, filtros, canais, gancho) VALUES ('CP-C', 'Cadência', 'ativa', '{}', '[\"email\",\"whatsapp\",\"ligacao\"]', 'a NR-13 exige a inspeção das caldeiras')")
        .execute(db)
        .await
        .unwrap();
    let camp: i64 = sqlx::query_scalar("SELECT id FROM campanha WHERE codigo='CP-C'")
        .fetch_one(db)
        .await
        .unwrap();
    let c = campanha::buscar(db, camp).await.unwrap();
    assert_eq!(
        c.cadencia.0,
        cadencia::padrao(),
        "campanha nasce com a cadência padrão"
    );
    let lead: i64 = sqlx::query_scalar(
        "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, cidade, uf, telefone1, etapa, contatado_em, decisor) \
         VALUES ($1, '22333444000181', 'LATICINIO SERRA LTDA', 'JUIZ DE FORA', 'MG', '3232150000', 'contatado', \
         LOCALTIMESTAMP - INTERVAL '8 day', 'MARIA SOUZA') RETURNING id",
    )
    .bind(camp)
    .fetch_one(db)
    .await
    .unwrap();
    let qtd = |tipo: &'static str, estado: &'static str| async move {
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM tarefa WHERE lead_id=$1 AND tipo=$2 AND estado=$3",
        )
        .bind(lead)
        .bind(tipo)
        .bind(estado)
        .fetch_one(db)
        .await
        .unwrap()
    };
    // dia 8: o toque que vale é a ligação do dia 7 (o WhatsApp do dia 3 já passou)
    let v = crate::varredura::varrer(db, &Default::default())
        .await
        .unwrap();
    assert_eq!(v.criadas.get("ligar_lead"), Some(&1), "{v:?}");
    assert_eq!(v.criadas.get("followup_lead"), None);

    let r = roteiro::roteiro(db, lead).await.unwrap();
    assert!(r.sem_raio_x);
    assert!(r.abertura.contains("Falo com Maria?"), "{}", r.abertura);
    assert!(r
        .abertura
        .contains("a NR-13 exige a inspeção das caldeiras"));
    assert_eq!(r.telefone.as_deref(), Some("3232150000"));
    assert_eq!(r.objecoes.len(), 5);

    // não atendeu: registra a ligação; o lead segue sem resposta
    campanha::lead_registrar_contato(
        db,
        lead,
        DadosContatoLead {
            canal: Some(Canal::Ligacao),
            resultado: Some("sem_resposta".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    // dia 15: nasce o e-mail do dia 14 e a ligação antiga fecha sozinha
    sqlx::query(
        "UPDATE campanha_lead SET contatado_em = LOCALTIMESTAMP - INTERVAL '15 day' WHERE id=$1",
    )
    .bind(lead)
    .execute(db)
    .await
    .unwrap();
    let v = crate::varredura::varrer(db, &Default::default())
        .await
        .unwrap();
    assert_eq!(v.criadas.get("followup_lead"), Some(&1), "{v:?}");
    crate::varredura::fechar_resolvidas(db).await.unwrap();
    assert_eq!(qtd("ligar_lead", "concluida").await, 1);
    let fu = crate::agenda::listar(
        db,
        crate::agenda::FiltroTarefa {
            tipo: Some("followup_lead".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert!(fu[0].titulo.contains("E-mail para") && fu[0].titulo.contains("3º toque"));

    // respondeu: tudo fecha
    campanha::lead_registrar_contato(
        db,
        lead,
        DadosContatoLead {
            canal: Some(Canal::Ligacao),
            resultado: Some("interessado".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    crate::varredura::fechar_resolvidas(db).await.unwrap();
    assert_eq!(qtd("followup_lead", "pendente").await, 0);

    // a cadência se edita (e se valida)
    let ruim = vec![cadencia::PassoCadencia {
        dia: 5,
        canal: Canal::Visita,
    }];
    assert!(cadencia::salvar(db, camp, ruim).await.is_err());
    let nova = vec![
        cadencia::PassoCadencia {
            dia: 2,
            canal: Canal::Ligacao,
        },
        cadencia::PassoCadencia {
            dia: 10,
            canal: Canal::Email,
        },
    ];
    let cv = cadencia::salvar(db, camp, nova.clone()).await.unwrap();
    assert_eq!(cv.campanha.cadencia.0, nova);
    // campanha pausada não puxa toques
    sqlx::query("UPDATE campanha SET status='pausada' WHERE id=$1")
        .bind(camp)
        .execute(db)
        .await
        .unwrap();
    let outro: i64 = sqlx::query_scalar(
        "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, etapa, contatado_em) \
         VALUES ($1, '22333444000262', 'OUTRA LTDA', 'contatado', LOCALTIMESTAMP - INTERVAL '3 day') RETURNING id",
    )
    .bind(camp)
    .fetch_one(db)
    .await
    .unwrap();
    crate::varredura::varrer(db, &Default::default())
        .await
        .unwrap();
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tarefa WHERE lead_id=$1")
        .bind(outro)
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(n, 0);
    b.fim().await;
}

/// Comercial 2.38 (ADR 0043): "Orçar no ERP" vira o aviso `orcar` com o cliente, o serviço e as
/// notas; a proposta feita no ERP move a oportunidade (enviada → estágio Proposta com o valor;
/// aceita → ganha; recusada → perdida); o Gestão antigo é lido sem erro.
#[tokio::test]
async fn integracao_com_o_erp_proposta_no_erp() {
    use eng_crm::integracao::{self as integ, entrada, AvisoErpV1};
    let b = banco!();
    let db = &b.db;
    let inicio = integ::info(db, "teste").await.unwrap().ultimo_seq;
    let e = empresa(db, "Condomínio Exemplo").await;
    let pmoc = id_servico(db, "Plano de rigging").await;
    let nova = |titulo: &'static str| async move {
        crm::op_criar(
            db,
            DadosOportunidade {
                origem_comercial: Some(crate::crm::OrigemComercial::Indicacao),
                empresa_id: e.id,
                titulo: titulo.into(),
                servico_id: Some(pmoc),
                valor_estimado: Some(dec!(1000)),
                ..Default::default()
            },
        )
        .await
        .unwrap()
    };
    let op = nova("PMOC do bloco B").await;
    integ::pedir_orcamento(db, op.id).await.unwrap();
    sqlx::query("UPDATE auditoria SET criado_em = criado_em - INTERVAL '10 seconds'")
        .execute(db)
        .await
        .unwrap();
    let ev = integ::eventos(db, inicio, 200).await.unwrap();
    let orcar = ev
        .eventos
        .iter()
        .find(|x| x.tipo == "orcar")
        .expect("aviso orcar");
    let o: integ::OportunidadeV1 = serde_json::from_value(orcar.dados.clone().unwrap()).unwrap();
    assert_eq!(
        (o.oportunidade_id_eng, o.cliente.id_eng, o.servico_id_eng),
        (op.id, e.id, Some(pmoc))
    );
    let aviso = |id: &str, status: &str, op: i64, valor: Option<&str>| AvisoErpV1 {
        id: id.into(),
        tipo: "proposta".into(),
        ocorrido_em: None,
        dados: serde_json::json!({ "id_erp": "1", "numero": "ORC-2026-0001 rev. 1", "cliente_id_eng": e.id,
            "oportunidade_id_eng": op, "status": status, "valor": valor, "motivo": "preço" }),
    };
    let r = entrada::receber(db, vec![aviso("p1", "enviada", op.id, Some("1850.00"))])
        .await
        .unwrap();
    assert_eq!(r[0].situacao, "recebido", "{}", r[0].texto);
    let agora = crm::op_buscar(db, op.id).await.unwrap();
    assert_eq!(
        (agora.estagio.as_str(), agora.valor_estimado),
        ("proposta", dec!(1850.00))
    );
    entrada::receber(db, vec![aviso("p2", "aceita", op.id, Some("1850.00"))])
        .await
        .unwrap();
    assert_eq!(crm::op_buscar(db, op.id).await.unwrap().estagio, "ganha");
    let outra = nova("Laudo da caldeira").await;
    entrada::receber(db, vec![aviso("p3", "recusada", outra.id, None)])
        .await
        .unwrap();
    assert_eq!(
        crm::op_buscar(db, outra.id).await.unwrap().estagio,
        "perdida"
    );
    assert!(
        integ::pedir_orcamento(db, outra.id).await.is_err(),
        "perdida não se orça"
    );
    let l = integ::legado(db).await.unwrap();
    assert!(l.contratos.is_empty() && l.titulos.is_empty());
}

// 2.44 (fase 5 do acabamento): o Eng ERP dono do catálogo e do preço
mod v2 {
    // Testes da fase 5 do acabamento no CRM (2.44, `docs/acabamento/fase-5.md`): o Eng ERP dono do
    // catálogo e do preço. Mesmo banco temporário dos outros testes de integração (`ENG_TEST_PG`). Dados
    // fictícios. Os testes do lado do ERP ficam em `erp/crates/nucleo/tests/fase5.rs`.

    use super::{empresa, id_servico, BancoTeste};
    use crate::crm::{self, DadosOportunidade};
    use eng_crm::catalogo::{self as cat, erp};
    use eng_crm::integracao::{self as integ, entrada, v2, AvisoErpV1};
    use eng_protocolo::integracao_v1::OrigemErpV1;
    use eng_protocolo::integracao_v2::{CatalogoV2, ContratoAtivoV2, ContratosV2, ServicoErpV2};
    use rust_decimal_macros::dec;
    use serde_json::json;

    /// Um serviço do ERP (fictício).
    fn servico(id_erp: i64, nome: &str, id_eng: Option<i64>) -> ServicoErpV2 {
        ServicoErpV2 {
            id_erp,
            codigo: format!("SRV-{id_erp:03}"),
            nome: nome.into(),
            unidade: "serviço".into(),
            preco_base: dec!(1200),
            exige_art: true,
            recorrente: false,
            validade_meses: Some(12),
            descricao: Some(format!("{nome} conforme a norma")),
            checklist: json!(["Visita", "Relatório"]),
            documentos: json!(["ART"]),
            id_eng,
        }
    }

    /// [F5-R02] O CRM guarda a cópia do catálogo do ERP; com a integração ligada, salvar aqui é recusado.
    #[tokio::test]
    async fn f5_r02_o_crm_recebe_o_catalogo_do_erp() {
        let b = banco!();
        let db = &b.db;
        let rigging = id_servico(db, "Plano de rigging").await;
        let c = CatalogoV2 {
            servicos: vec![
                servico(10, "Plano de rigging", Some(rigging)),
                servico(11, "Laudo de vaso de pressão", None),
            ],
        };
        let r = erp::receber(db, c.clone()).await.unwrap();
        assert_eq!((r.recebidos, r.mudaram, r.arquivados), (2, 2, 0));
        // o serviço do CRM de onde o do ERP veio virou a cópia (não repete); o outro é cópia nova
        let lista = cat::listar(db, false).await.unwrap();
        let copia = lista.iter().find(|s| s.id == rigging).unwrap();
        assert_eq!(
            (copia.id_erp, copia.codigo_erp.as_deref(), copia.preco_base),
            (Some(10), Some("SRV-010"), dec!(1200))
        );
        let nova = lista.iter().find(|s| s.id_erp == Some(11)).unwrap();
        assert_eq!(
            nova.checklist_padrao.0,
            vec!["Visita".to_string(), "Relatório".to_string()]
        );
        assert!(
            r.ligacoes
                .iter()
                .any(|l| l.id_erp == 11 && l.id_eng == nova.id),
            "{:?}",
            r.ligacoes
        );
        // de novo, igual: nada muda
        assert_eq!(erp::receber(db, c).await.unwrap().mudaram, 0);
        // com a integração ligada, o ERP é o dono: salvar aqui é recusado
        assert!(erp::erp_e_dono(db, true).await.unwrap());
        assert!(erp::conferir_edicao(db, true).await.is_err());
        // o que some do catálogo do ERP fica arquivado (nada é apagado)
        let r = erp::receber(
            db,
            CatalogoV2 {
                servicos: vec![servico(10, "Plano de rigging", Some(rigging))],
            },
        )
        .await
        .unwrap();
        assert_eq!(r.arquivados, 1);
        assert!(cat::buscar(db, nova.id)
            .await
            .unwrap()
            .arquivado_em
            .is_some());
        // a cópia não volta para o ERP como serviço do CRM
        let v1 = integ::Integracao::servicos(db).await.unwrap();
        assert!(
            v1.iter().all(|s| s.id_eng != rigging),
            "a cópia não sai pelo v1"
        );
        b.fim().await;
    }

    /// [F5-R01] A conferência mostra os pares de mesmo nome e só junta com a confirmação.
    #[tokio::test]
    async fn f5_r01_conferencia_junta_os_pares_com_confirmacao() {
        let b = banco!();
        let db = &b.db;
        let pmoc = id_servico(db, "PMOC").await;
        erp::receber(
            db,
            CatalogoV2 {
                servicos: vec![servico(20, "PMOC", None)],
            },
        )
        .await
        .unwrap();
        let copia = cat::listar(db, false)
            .await
            .unwrap()
            .into_iter()
            .find(|s| s.id_erp == Some(20))
            .unwrap();
        // o par aparece; nada é juntado sem a confirmação
        let c = erp::conferencia(db, true).await.unwrap();
        assert!(c.erp_e_dono);
        assert_eq!(c.pares.len(), 1);
        assert_eq!((c.pares[0].crm.id, c.pares[0].erp.id), (pmoc, copia.id));
        assert!(
            c.sem_par.iter().all(|s| s.id != pmoc),
            "o do par não fica em sem par"
        );
        assert!(cat::buscar(db, pmoc).await.unwrap().arquivado_em.is_none());
        // confirmado: o do CRM fica arquivado com a ligação, e a cópia herda os temas
        sqlx::query("UPDATE servico_catalogo SET temas=ARRAY['climatizacao'] WHERE id=$1")
            .bind(pmoc)
            .execute(db)
            .await
            .unwrap();
        let c = erp::juntar(db, true, pmoc, copia.id).await.unwrap();
        assert!(c.pares.is_empty());
        let antigo = cat::buscar(db, pmoc).await.unwrap();
        assert_eq!(
            (antigo.arquivado_em.is_some(), antigo.substituido_por),
            (true, Some(copia.id))
        );
        assert!(cat::buscar(db, copia.id)
            .await
            .unwrap()
            .temas
            .contains(&"climatizacao".to_string()));
        // um par que não está na conferência é recusado
        assert!(erp::juntar(db, true, pmoc, copia.id).await.is_err());
        b.fim().await;
    }

    /// [F5-R03] A obrigação aponta para o serviço do ERP pelo código.
    #[tokio::test]
    async fn f5_r03_obrigacao_aponta_para_o_servico_do_erp() {
        let b = banco!();
        let db = &b.db;
        erp::receber(
            db,
            CatalogoV2 {
                servicos: vec![servico(30, "Inspeção de caldeira", None)],
            },
        )
        .await
        .unwrap();
        let regra = cat::exigencias::salvar(
            db,
            None,
            cat::exigencias::DadosExigencia {
                cnae_prefixo: "1052".into(),
                tema: "vasos_pressao".into(),
                exigencia: "Laticínio com caldeira: inspeção periódica e prontuário".into(),
                norma: Some("NR-13".into()),
                servico_codigo_erp: Some("SRV-030".into()),
            },
        )
        .await
        .unwrap();
        assert_eq!(regra.servico_codigo_erp.as_deref(), Some("SRV-030"));
        // o Raio-X vê o tema da obrigação no serviço do ERP, mesmo sem o tema marcado nele
        let lista = erp::com_obrigacoes(db).await.unwrap();
        let s = lista
            .iter()
            .find(|s| s.codigo_erp.as_deref() == Some("SRV-030"))
            .unwrap();
        assert!(s.temas.contains(&"vasos_pressao".to_string()));
        // a ligação antiga (o tema) continua valendo nos outros serviços
        assert!(lista.iter().any(|s| s.id_erp.is_none()));
        b.fim().await;
    }

    /// [F5-R04] A oportunidade mostra o valor e a situação do orçamento do ERP.
    #[tokio::test]
    async fn f5_r04_a_oportunidade_mostra_o_orcamento_do_erp() {
        let b = banco!();
        let db = &b.db;
        let e = empresa(db, "Condomínio Exemplo").await;
        let op = crm::op_criar(
            db,
            DadosOportunidade {
                origem_comercial: Some(crate::crm::OrigemComercial::Indicacao),
                empresa_id: e.id,
                titulo: "Laudo da caldeira".into(),
                servico_id: Some(id_servico(db, "Inspeção NR-13").await),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(v2::orcamento(db, op.id).await.unwrap().is_none());
        let aviso = |id: &str, status: &str, valor: &str| AvisoErpV1 {
            id: id.into(),
            tipo: "proposta".into(),
            ocorrido_em: None,
            dados: json!({ "id_erp": "7", "numero": "ORC-2026-0007", "cliente_id_eng": e.id,
                "oportunidade_id_eng": op.id, "status": status, "valor": valor }),
        };
        entrada::receber(db, vec![aviso("p1", "enviada", "1800.00")])
            .await
            .unwrap();
        entrada::receber(db, vec![aviso("p2", "aceita", "1750.00")])
            .await
            .unwrap();
        let o = v2::orcamento(db, op.id).await.unwrap().unwrap();
        assert_eq!(
            (o.numero.as_str(), o.status.as_str(), o.valor),
            ("ORC-2026-0007", "aceita", Some(dec!(1750.00)))
        );
        b.fim().await;
    }

    /// [F5-R05] A carteira mostra os contratos ativos do ERP.
    #[tokio::test]
    async fn f5_r05_a_carteira_mostra_os_contratos_do_erp() {
        let b = banco!();
        let db = &b.db;
        let e = empresa(db, "Laticínio Exemplo").await;
        sqlx::query("UPDATE empresa SET cnpj='22333444000181' WHERE id=$1")
            .bind(e.id)
            .execute(db)
            .await
            .unwrap();
        let contrato = |id_erp: i64, origem: OrigemErpV1| ContratoAtivoV2 {
            id_erp,
            numero: format!("CT-2026-{id_erp:04}"),
            origem,
            descricao: Some("PMOC mensal".into()),
            inicio: chrono::NaiveDate::from_ymd_opt(2026, 1, 1),
            fim: chrono::NaiveDate::from_ymd_opt(2026, 12, 31),
            valor_mensal: Some(dec!(900)),
            valor_total: Some(dec!(10800)),
        };
        let pelo_cnpj = OrigemErpV1 {
            cliente_cnpj: Some("22.333.444/0001-81".into()),
            ..Default::default()
        };
        let sem_cliente = OrigemErpV1 {
            cliente_cnpj: Some("11222333000181".into()),
            ..Default::default()
        };
        let r = v2::receber_contratos(
            db,
            ContratosV2 {
                contratos: vec![contrato(1, pelo_cnpj.clone()), contrato(2, sem_cliente)],
            },
        )
        .await
        .unwrap();
        assert_eq!((r.recebidos, r.mudaram), (2, 2));
        let da_empresa = v2::contratos(db, Some(e.id)).await.unwrap();
        assert_eq!(da_empresa.len(), 1);
        assert_eq!(
            (da_empresa[0].numero.as_str(), da_empresa[0].valor_mensal),
            ("CT-2026-0001", Some(dec!(900)))
        );
        assert_eq!(
            v2::contratos(db, None).await.unwrap().len(),
            2,
            "o sem cliente aqui entra assim mesmo"
        );
        // o contrato que deixa de vir (encerrado no ERP) sai da carteira, arquivado
        let r = v2::receber_contratos(
            db,
            ContratosV2 {
                contratos: vec![contrato(1, pelo_cnpj)],
            },
        )
        .await
        .unwrap();
        assert_eq!((r.mudaram, r.arquivados), (0, 1));
        assert_eq!(v2::contratos(db, None).await.unwrap().len(), 1);
        b.fim().await;
    }

    /// [F5-R08] Com a integração desligada, o CRM continua dono do catálogo.
    #[tokio::test]
    async fn f5_r08_sem_o_erp_o_crm_continua_dono() {
        let b = banco!();
        let db = &b.db;
        // mesmo com uma cópia guardada de antes, a integração desligada devolve o catálogo ao CRM
        erp::receber(
            db,
            CatalogoV2 {
                servicos: vec![servico(40, "Laudo de ponte rolante", None)],
            },
        )
        .await
        .unwrap();
        assert!(!erp::erp_e_dono(db, false).await.unwrap());
        assert!(erp::conferir_edicao(db, false).await.is_ok());
        let s = cat::salvar(
            db,
            None,
            cat::DadosServico {
                nome: "Projeto de linha de vida".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(s.id_erp.is_none());
        // o serviço novo do CRM sai para o ERP pelo v1, como antes
        assert!(integ::Integracao::servicos(db)
            .await
            .unwrap()
            .iter()
            .any(|x| x.id_eng == s.id));
        let c = erp::conferencia(db, false).await.unwrap();
        assert!(!c.erp_e_dono);
        b.fim().await;
    }
}
