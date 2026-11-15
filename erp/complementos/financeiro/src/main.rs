//! `eng-erp-financeiro`: o complemento Financeiro do Eng ERP (ADR 0041). Não tem janela: o ERP o
//! liga e conversa pela entrada e saída padrão, uma linha JSON por mensagem. O primeiro pedido é o
//! `iniciar` (com a conexão do banco); depois, os comandos `fin_*`. O log vai para o erro padrão.
//! Sai quando a entrada fecha (o ERP fechou).
//!
//! `eng-erp-financeiro --version` mostra a versão.

use eng_erp_complemento::mensagem::{Iniciado, Iniciar, Pedido, Resposta, INICIAR};
use eng_erp_complemento::CONTRATO;
use eng_erp_financeiro::comandos::{atender, Financeiro};
use eng_erp_financeiro::{banco, VERSAO};
use eng_plataforma::erro::{Erro, Resultado};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[tokio::main]
async fn main() {
    if std::env::args().any(|a| a == "--version") {
        println!("eng-erp-financeiro {VERSAO}");
        return;
    }
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("ENG_LOG")
                .unwrap_or_else(|_| "info".into()),
        )
        .init();
    let mut linhas = BufReader::new(tokio::io::stdin()).lines();
    let mut saida = tokio::io::stdout();
    let mut financeiro: Option<Financeiro> = None;
    while let Ok(Some(linha)) = linhas.next_line().await {
        let resposta = match serde_json::from_str::<Pedido>(&linha) {
            Err(e) => Resposta::de(0, Err(Erro::Parametros(format!("pedido inválido: {e}")))),
            Ok(p) if p.cmd == INICIAR => {
                let id = p.id;
                let r = iniciar(p).await.map(|(f, i)| {
                    financeiro = Some(f);
                    serde_json::to_value(i).unwrap_or_default()
                });
                Resposta::de(id, r)
            }
            Ok(p) => match &financeiro {
                Some(f) => atender(f, p).await,
                None => Resposta::de(p.id, Err(Erro::SemConexao)),
            },
        };
        let mut texto = serde_json::to_string(&resposta).unwrap_or_default();
        texto.push('\n');
        if saida.write_all(texto.as_bytes()).await.is_err() || saida.flush().await.is_err() {
            break;
        }
    }
}

/// Liga no banco (aplicando as migrações) e confere a versão do contrato.
async fn iniciar(p: Pedido) -> Resultado<(Financeiro, Iniciado)> {
    let i: Iniciar = serde_json::from_value(p.args).map_err(|e| Erro::Parametros(e.to_string()))?;
    if i.contrato != CONTRATO {
        return Err(Erro::Regra(format!(
            "O ERP fala a versão {} do contrato; este complemento, a {CONTRATO}",
            i.contrato
        )));
    }
    let db = banco::conectar(&i.conexao).await?;
    tracing::info!("Financeiro {VERSAO} ligado (ERP {})", i.versao_erp);
    Ok((
        Financeiro { db },
        Iniciado {
            versao: VERSAO.into(),
            contrato: CONTRATO,
        },
    ))
}
