//! A situação das obras no Cadastro Nacional de Obras (CNO) da Receita (fase 9, F9-R02).
//!
//! O ERP baixa o `cno.zip` aberto da Receita (o crate `eng-cno`; a cópia do computador serve se a Receita não
//! mudou o arquivo), lê só as linhas das obras que têm o número e grava na obra a situação, a data da
//! situação, o início e o responsável. A obra cujo número não está no arquivo fica "Não encontrado no CNO".
//! Cada obra que mudou é auditada; tudo numa transação. Se a Receita não responde, o erro fica anotado e a
//! última conferência boa continua valendo.
//!
//! Roda pela ação "Conferir no CNO" ou sozinha uma vez por semana ([`precisa_conferir`], chamado pelo núcleo).
//! O Hoje mostra cada obra com equipamento que parou, acabou ou não está no CNO ([`avisos`]).

use crate::cno_repositorio::Cnos;
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::{Progresso, Trabalho};
use eng_sistema::db::Db;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use ts_rs::TS;

/// O que a última conferência achou de uma obra no CNO.
#[derive(Debug, Clone, Serialize, TS, PartialEq, Default, sqlx::FromRow)]
pub struct NoCno {
    /// `false` = o número não está no CNO (vazio = ainda não conferido).
    #[sqlx(rename = "cno_achado")]
    #[ts(optional = nullable)]
    pub achado: Option<bool>,
    /// ativa, suspensa, paralisada, encerrada, nula ou outra.
    #[sqlx(rename = "cno_situacao")]
    #[ts(optional = nullable)]
    pub situacao: Option<String>,
    /// Desde quando está nesta situação.
    #[sqlx(rename = "cno_situacao_data")]
    #[ts(optional = nullable)]
    pub situacao_data: Option<NaiveDate>,
    /// O início da obra no CNO.
    #[sqlx(rename = "cno_inicio")]
    #[ts(optional = nullable)]
    pub inicio: Option<NaiveDate>,
    /// O nome empresarial do responsável (vazio quando é pessoa física).
    #[sqlx(rename = "cno_responsavel")]
    #[ts(optional = nullable)]
    pub responsavel: Option<String>,
    /// O CNPJ do responsável.
    #[sqlx(rename = "cno_responsavel_cnpj")]
    #[ts(optional = nullable)]
    pub responsavel_cnpj: Option<String>,
    /// Quando o ERP leu esta obra no arquivo da Receita.
    #[sqlx(rename = "cno_conferido_em")]
    #[ts(optional = nullable)]
    pub conferido_em: Option<NaiveDateTime>,
}

/// A conferência para a tela: o andamento (enquanto roda) e o resultado da última.
#[derive(Debug, Clone, Serialize, TS)]
pub struct EstadoCno {
    /// O andamento do trabalho (baixando, lendo).
    pub progresso: Progresso,
    /// Quantas obras em andamento têm o número do CNO.
    pub obras_com_numero: i64,
    /// A última conferência que deu certo.
    #[ts(optional = nullable)]
    pub conferido_em: Option<NaiveDateTime>,
    /// A versão do arquivo da Receita usada nela.
    #[ts(optional = nullable)]
    pub versao: Option<String>,
    /// O erro da última tentativa (some quando uma dá certo).
    #[ts(optional = nullable)]
    pub erro: Option<String>,
}

/// Uma obra com equipamento que parou, acabou ou não está no CNO (o aviso do Hoje).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct AvisoCno {
    /// A obra.
    pub obra_id: i64,
    /// O nome.
    pub nome: String,
    /// O número, como a Receita mostra (00.000.00000/00).
    pub cno: String,
    /// "Paralisada", "Encerrada", "Não encontrado no CNO"…
    pub situacao: String,
    /// Desde quando.
    #[ts(optional = nullable)]
    pub desde: Option<NaiveDate>,
    /// Quantos equipamentos estão nela agora.
    pub equipamentos: i64,
}

/// O trabalho da conferência (um por vez no ERP).
static TRABALHO: LazyLock<Trabalho> = LazyLock::new(Trabalho::default);

/// O que a obra fica tendo, pela linha do CNO (ou "não encontrado").
fn no_cno(o: Option<&eng_cno::ObraCno>, agora: NaiveDateTime) -> NoCno {
    match o {
        None => NoCno {
            achado: Some(false),
            conferido_em: Some(agora),
            ..Default::default()
        },
        Some(o) => NoCno {
            achado: Some(true),
            situacao: Some(
                serde_json::to_value(o.situacao)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default(),
            ),
            situacao_data: o.data_situacao,
            inicio: o.data_inicio,
            responsavel: o.nome_empresarial.clone(),
            responsavel_cnpj: o.cnpj_responsavel.clone(),
            conferido_em: Some(agora),
        },
    }
}

/// Lê no zip as linhas das obras pedidas (fora do laço do tokio: são milhões de linhas).
async fn ler(
    zip: std::path::PathBuf,
    numeros: HashSet<String>,
    t: &Trabalho,
) -> Resultado<HashMap<String, eng_cno::ObraCno>> {
    let parar = Arc::new(AtomicBool::new(false));
    let (p, t2) = (parar.clone(), t.clone());
    tokio::task::spawn_blocking(move || {
        let mut achadas = HashMap::new();
        eng_cno::ler_obras(
            &zip,
            |l| l.cno().is_some_and(|c| numeros.contains(&c)),
            |o| {
                achadas.insert(o.cno.clone(), o);
                Ok(())
            },
            &|| p.load(Ordering::SeqCst) || t2.cancelado(),
        )?;
        Ok(achadas)
    })
    .await
    .map_err(|e| Erro::Regra(e.to_string()))?
}

/// O resultado de uma conferência, para o resumo do trabalho.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ResultadoCno {
    /// Quantas obras com número foram conferidas.
    pub obras: i64,
    /// Quantas não estão no CNO.
    pub nao_encontradas: i64,
    /// Quantas mudaram desde a conferência anterior.
    pub mudaram: i64,
}

/// Confere agora (F9-R02): baixa (ou reaproveita) o arquivo, lê as obras com número e grava, com a auditoria.
/// `token`: o código de compartilhamento da pasta da Receita (`ConfigReceita.token`).
pub async fn conferir(db: &Db, token: &str, t: &Trabalho) -> Resultado<ResultadoCno> {
    let obras = Cnos::com_numero(db).await?;
    if obras.is_empty() {
        return Ok(ResultadoCno {
            obras: 0,
            nao_encontradas: 0,
            mudaram: 0,
        });
    }
    let resultado = async {
        t.etapa(
            "Baixando o Cadastro Nacional de Obras da Receita",
            0,
            "bytes",
        );
        let (t2, comecou) = (t.clone(), AtomicBool::new(false));
        let progresso = move |feito: u64, total: u64| {
            if !comecou.swap(true, Ordering::SeqCst) {
                t2.etapa(
                    "Baixando o Cadastro Nacional de Obras da Receita",
                    total,
                    "bytes",
                );
            }
            t2.avancar(feito);
        };
        let t3 = t.clone();
        let b = eng_cno::baixar(
            &eng_cno::url(token),
            &eng_cno::pasta_compartilhada(),
            &progresso,
            &move || t3.cancelado(),
        )
        .await?;
        t.etapa("Lendo o cadastro (milhões de obras)", 0, "linhas");
        let achadas = ler(
            b.caminho.clone(),
            obras.iter().map(|(_, c)| c.clone()).collect(),
            t,
        )
        .await?;
        gravar(db, &obras, &achadas, b.versao.as_deref()).await
    }
    .await;
    if let Err(e) = &resultado {
        Cnos::deu_erro(db, &e.to_string()).await?;
    }
    resultado
}

/// Grava o que a leitura achou, numa transação: cada obra que mudou com a auditoria, e a conferência.
async fn gravar(
    db: &Db,
    obras: &[(i64, String)],
    achadas: &HashMap<String, eng_cno::ObraCno>,
    versao: Option<&str>,
) -> Resultado<ResultadoCno> {
    let agora = eng_plataforma::tempo::agora();
    let mut tx = db.begin().await?;
    let (mut nao_encontradas, mut mudaram) = (0, 0);
    for (id, numero) in obras {
        let antes = Cnos::travar(&mut tx, *id).await?;
        let depois = no_cno(achadas.get(numero), agora);
        nao_encontradas += i64::from(depois.achado == Some(false));
        let mudou = (antes.achado, &antes.situacao, antes.situacao_data)
            != (depois.achado, &depois.situacao, depois.situacao_data);
        Cnos::gravar(&mut tx, *id, &depois).await?;
        if mudou {
            mudaram += 1;
            auditar(
                &mut tx,
                "obra",
                *id,
                "conferir_cno",
                Some(&antes),
                Some(&depois),
            )
            .await?;
        }
    }
    Cnos::deu_certo(&mut tx, versao).await?;
    tx.commit().await?;
    Ok(ResultadoCno {
        obras: obras.len() as i64,
        nao_encontradas,
        mudaram,
    })
}

/// Começa a conferência em segundo plano (a ação "Conferir no CNO"). Erro se já há uma rodando.
pub fn comecar(db: Db, token: String) -> Resultado<()> {
    TRABALHO.rodar(
        "Conferindo as obras no CNO",
        "A conferência no CNO já está rodando",
        move |t| async move {
            match conferir(&db, &token, &t).await {
                Ok(r) if r.obras == 0 => Ok("Nenhuma obra com o número do CNO".into()),
                Ok(r) => Ok(format!(
                    "{} obra(s) conferida(s); {} mudaram; {} não estão no CNO",
                    r.obras, r.mudaram, r.nao_encontradas
                )),
                Err(e) => Err(e.to_string()),
            }
        },
    )
}

/// Para a conferência que está rodando.
pub fn parar() {
    TRABALHO.pedir_cancelamento();
}

/// O estado da conferência, para a tela.
pub async fn estado(db: &Db) -> Resultado<EstadoCno> {
    let c = Cnos::conferencia(db).await?;
    Ok(EstadoCno {
        progresso: TRABALHO.ver(),
        obras_com_numero: Cnos::com_numero(db).await?.len() as i64,
        conferido_em: c.cno_conferido_em,
        versao: c.cno_versao,
        erro: c.cno_erro,
    })
}

/// Está na hora da conferência semanal? Há obra com número, a última boa tem mais de 7 dias e a última
/// tentativa com erro tem mais de 6 horas (a Receita fora do ar não vira uma tentativa por minuto).
pub async fn precisa_conferir(db: &Db) -> Resultado<bool> {
    if TRABALHO.ativa() || Cnos::com_numero(db).await?.is_empty() {
        return Ok(false);
    }
    let c = Cnos::conferencia(db).await?;
    let agora = eng_plataforma::tempo::agora();
    let velha = c
        .cno_conferido_em
        .is_none_or(|d| agora - d > chrono::Duration::days(7));
    let pode = c
        .cno_erro_em
        .is_none_or(|d| agora - d > chrono::Duration::hours(6));
    Ok(velha && pode)
}

/// As obras com equipamento que pararam, acabaram ou não estão no CNO (F9-R02 passos 5 e 6, o Hoje).
pub async fn avisos(db: &Db) -> Resultado<Vec<AvisoCno>> {
    Ok(Cnos::paradas_com_equipamento(db)
        .await?
        .into_iter()
        .map(|l| AvisoCno {
            obra_id: l.id,
            nome: l.nome,
            cno: eng_cno::formatar(&l.cno),
            situacao: match (l.no_cno.achado, l.no_cno.situacao.as_deref()) {
                (Some(false), _) => "Não encontrado no CNO".into(),
                (_, Some(s)) => eng_cno::Situacao::do_codigo(s).texto().to_string(),
                _ => "Outra".into(),
            },
            desde: l.no_cno.situacao_data,
            equipamentos: l.equipamentos,
        })
        .collect())
}
