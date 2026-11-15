//! Instalação e manutenção do banco pela linha de comando: situação, conexão, componentes e `eng db`.
//!
//! O instalador chama `eng componentes instalar` e o desinstalador `eng db parar`.

use crate::saida::{self, mostrar};
use crate::{chamar, conectar};
use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use eng_core::api::App;
use eng_core::config::{Config, ConfigConexao};
use serde_json::json;

#[derive(Args)]
pub struct ArgsConfig {
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    #[arg(long, default_value_t = 5432)]
    porta: u16,
    #[arg(long, default_value = "postgres")]
    usuario: String,
    #[arg(long, default_value = "")]
    senha: String,
    #[arg(long, default_value = "eng")]
    banco: String,
    /// Pasta de arquivos (backups, anexos)
    #[arg(long)]
    pasta: Option<String>,
}

#[derive(Subcommand)]
pub enum CmdComponentes {
    /// Baixa e instala (ou atualiza) o PostgreSQL e o motor de IA. O modelo de IA não:
    /// esse é escolhido em Configurações → IA local.
    Instalar {
        /// Não mexe no PostgreSQL
        #[arg(long)]
        sem_postgres: bool,
        /// Não mexe no motor de IA (llama.cpp)
        #[arg(long)]
        sem_ia: bool,
        /// Versão CUDA do llama.cpp: sim, nao ou auto (só com placa NVIDIA)
        #[arg(long, default_value = "auto")]
        cuda: String,
    },
    /// Versões instaladas
    Status,
}

#[derive(Subcommand)]
pub enum CmdDb {
    /// Aplica migrations pendentes
    Migrar,
    /// Gera backup .sql com pg_dump
    Backup,
    /// Desliga o PostgreSQL embutido (usado pelo desinstalador)
    Parar,
}

/// `eng status`: versão, conexão e onde fica a configuração.
pub async fn status(app: &App, json: bool) -> Result<()> {
    app.iniciar().await;
    let s = chamar(app, "sistema_status", json!({})).await?;
    mostrar(json, &s, &|s| {
        println!("Eng v{}", s["versao"].as_str().unwrap_or(""));
        println!(
            "Configuração : {}",
            s["arquivo_config"].as_str().unwrap_or("")
        );
        match s["conexao"].as_object() {
            Some(c) => println!(
                "Banco        : {}@{}:{}/{} — {}",
                c["usuario"].as_str().unwrap_or(""),
                c["host"].as_str().unwrap_or(""),
                c["porta"],
                c["banco"].as_str().unwrap_or(""),
                if s["conectado"].as_bool() == Some(true) {
                    "conectado"
                } else {
                    "SEM CONEXÃO"
                }
            ),
            None => println!("Banco        : não configurado (use `eng config`)"),
        }
        if let Some(e) = s["erro"].as_str() {
            println!("Último erro  : {e}");
        }
        println!(
            "Arquivos     : {}",
            s["pasta_arquivos"].as_str().unwrap_or("")
        );
    });
    Ok(())
}

/// `eng config`: grava a conexão com o PostgreSQL (cria o banco e aplica as migrações).
pub async fn config(app: &App, a: ArgsConfig, json: bool) -> Result<()> {
    let s = chamar(
        app,
        "sistema_configurar",
        json!({
            "conexao": ConfigConexao { host: a.host, porta: a.porta, usuario: a.usuario, senha: a.senha, banco: a.banco },
            "pasta_arquivos": a.pasta,
        }),
    )
    .await?;
    mostrar(json, &s, &|_| {
        println!(
            "Conectado e banco preparado. Configuração salva em {}",
            eng_core::config::caminho_config().display()
        )
    });
    Ok(())
}

/// `eng componentes …`: PostgreSQL e motor de IA, sempre na versão mais nova (o modelo de IA não).
pub async fn componentes(acao: CmdComponentes) -> Result<()> {
    match acao {
        CmdComponentes::Status => {
            let s = eng_core::componentes::situacao();
            println!(
                "PostgreSQL   : {}",
                s.postgres.as_deref().unwrap_or("não instalado")
            );
            for (b, v) in s.llama {
                println!(
                    "llama.cpp {b:<6}: {}",
                    v.as_deref().unwrap_or("não instalado")
                );
            }
        }
        CmdComponentes::Instalar {
            sem_postgres,
            sem_ia,
            cuda,
        } => {
            let cuda = match cuda.as_str() {
                "sim" => Some(true),
                "nao" | "não" => Some(false),
                _ => None,
            };
            let mut falhas = 0;
            if !sem_postgres {
                let t = eng_core::progresso::Trabalho::default();
                match com_progresso(&t, eng_core::componentes::instalar_postgres(&t)).await {
                    Ok(v) => saida::linha(&format!("PostgreSQL {v}: pronto.")),
                    Err(e) => {
                        falhas += 1;
                        saida::linha(&format!(
                            "PostgreSQL: NÃO instalado agora ({e}). O Eng tenta de novo ao abrir."
                        ))
                    }
                }
            }
            if !sem_ia {
                let t = eng_core::progresso::Trabalho::default();
                let cfg = Config::carregar().ia;
                match com_progresso(&t, eng_core::componentes::instalar_motor_ia(&cfg, cuda, &t)).await {
            Ok(v) => saida::linha(&format!("Motor de IA (llama.cpp {v}): pronto. Escolha o modelo em Configurações → IA local.")),
            Err(e) => {
                falhas += 1;
                saida::linha(&format!("Motor de IA: NÃO instalado agora ({e}). Instale em Configurações → IA local."))
            }
        }
            }
            if falhas > 0 {
                std::process::exit(2);
            }
        }
    }
    Ok(())
}

/// `eng db …`: migrar, backup e desligar o PostgreSQL embutido.
pub async fn db(app: &App, acao: CmdDb, json: bool) -> Result<()> {
    match acao {
        CmdDb::Migrar => {
            let cfg = Config::carregar();
            let c = cfg
                .conexao
                .context("Eng não configurado (use `eng config`)")?;
            eng_core::db::conectar(&c)
                .await
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            println!("Migrations aplicadas.");
        }
        CmdDb::Parar => {
            let cfg = Config::carregar();
            match cfg.conexao.filter(|_| cfg.embutido) {
                Some(c) if eng_core::servidor_postgres::desligar_externo(&c).await => {
                    saida::linha("PostgreSQL embutido desligado.")
                }
                Some(_) => saida::linha("PostgreSQL embutido já estava desligado."),
                None => saida::linha("Este Eng não usa o PostgreSQL embutido."),
            }
        }
        CmdDb::Backup => {
            conectar(app).await?;
            let r = chamar(app, "sistema_backup", json!({})).await?;
            mostrar(json, &r, &|r| {
                println!("Backup salvo em {}", r["arquivo"].as_str().unwrap_or(""))
            });
        }
    }
    Ok(())
}

/// Roda `f` mostrando o andamento de `t` a cada 2 s (o instalador mostra estas linhas).
async fn com_progresso<T>(
    t: &eng_core::progresso::Trabalho,
    f: impl std::future::Future<Output = T>,
) -> T {
    let t2 = t.clone();
    let mostrar = tokio::spawn(async move {
        let mut ultima = String::new();
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let p = t2.ver();
            let linha = if p.total > 0 {
                format!("  {} — {}%", p.etapa, p.feito * 100 / p.total.max(1))
            } else {
                format!("  {}", p.etapa)
            };
            if linha != ultima && !p.etapa.is_empty() {
                saida::linha(&linha);
                ultima = linha;
            }
        }
    });
    let r = f.await;
    mostrar.abort();
    r
}
