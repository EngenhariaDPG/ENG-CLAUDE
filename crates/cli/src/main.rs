//! `eng` — linha de comando do Eng.
//!
//! Gramática: `eng <módulo> <verbo> [opções]`. Saída em tabela; `--json` para scripts.
//! `eng serve` sobe o mesmo app no navegador (http://127.0.0.1:8787).

mod cadastros;
mod campanhas;
mod comercial;
mod instalacao;
mod saida;
mod servidor;
mod tabela;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use eng_core::api::App;
use serde_json::{json, Value};
use std::sync::Arc;

#[derive(Parser)]
#[command(
    name = "eng",
    version,
    about = "Eng — clientes, vendas e prospecção para engenharia (CLI)"
)]
struct Cli {
    /// Saída em JSON (para scripts)
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Mostra conexão, versão e onde fica a configuração
    Status,
    /// Configura a conexão com o PostgreSQL (cria o banco e aplica migrations)
    Config(instalacao::ArgsConfig),
    /// Componentes baixados na instalação (PostgreSQL, motor de IA), sempre na versão mais nova
    Componentes {
        #[command(subcommand)]
        acao: instalacao::CmdComponentes,
    },
    /// Banco de dados: migrar, backup
    Db {
        #[command(subcommand)]
        acao: instalacao::CmdDb,
    },
    /// Empresas
    Empresa {
        #[command(subcommand)]
        acao: cadastros::CmdEmpresa,
    },
    /// Oportunidades
    Op {
        #[command(subcommand)]
        acao: cadastros::CmdOp,
    },
    /// Funil por estágio com valor ponderado
    Funil,
    /// Painel do dia (agenda, vendas e e-mails de clientes)
    Painel,
    /// Busca global
    Busca { texto: Vec<String> },
    /// Consulta um CNPJ na base da Receita Federal (dados abertos)
    Cnpj { cnpj: String },
    /// Importa empresas de um CSV (; ou ,)
    Importar { arquivo: String },
    /// Base da Receita local (para campanhas): importar UFs, prévia de espaço
    Receita {
        #[command(subcommand)]
        acao: campanhas::CmdReceita,
    },
    /// IA local: status do hardware, instalar, testar
    Ia {
        #[command(subcommand)]
        acao: campanhas::CmdIa,
    },
    /// Campanhas de prospecção
    Campanha {
        #[command(subcommand)]
        acao: campanhas::CmdCampanha,
    },
    /// Leads das campanhas
    Lead {
        #[command(subcommand)]
        acao: campanhas::CmdLead,
    },
    /// Agenda: tarefas do dia (follow-ups, retornos, e-mails a responder…)
    Agenda {
        #[command(subcommand)]
        acao: comercial::CmdAgenda,
    },
    /// Sistema de vendas: mercado, revisão, meta, previsão, pilotos
    Vendas {
        #[command(subcommand)]
        acao: comercial::CmdVendas,
    },
    /// E-mail (Gmail): status, testar, enviar aprovados da campanha, ler respostas
    Email {
        #[command(subcommand)]
        acao: comercial::CmdEmail,
    },
    /// Validação dos contatos da Receita (site, busca, Google Maps, DNS)
    Validar {
        #[command(subcommand)]
        acao: comercial::CmdValidar,
    },
    /// Raio-X do cliente de um lead (gera de novo se --gerar)
    Raiox {
        lead: i64,
        #[arg(long)]
        gerar: bool,
    },
    /// Manutenção: situação, diagnóstico, backups, atualização, questionário
    Sistema {
        #[command(subcommand)]
        acao: comercial::CmdSistema,
    },
    /// Executa qualquer comando do núcleo: eng chamar empresa_ficha '{"id":1}'
    Chamar {
        comando: String,
        args: Option<String>,
    },
    /// Sobe o Eng no navegador em http://127.0.0.1:<porta>
    Serve {
        #[arg(long, default_value_t = 8787)]
        porta: u16,
        /// Abre o navegador automaticamente
        #[arg(long)]
        abrir: bool,
    },
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("ENG_LOG")
                .unwrap_or_else(|_| "warn".into()),
        )
        .with_writer(std::io::stderr)
        .init();
    let cli = Cli::parse();
    let app = Arc::new(App::new());
    let r = executar(cli, app.clone()).await;
    // desliga o PostgreSQL embutido se foi este comando que o ligou
    app.encerrar().await;
    if let Err(e) = r {
        eprintln!("erro: {e:#}");
        std::process::exit(1);
    }
}

async fn chamar(app: &App, cmd: &str, args: Value) -> Result<Value> {
    app.chamar(cmd, args).await.map_err(|e| {
        let api = eng_core::ErroApi::from(&e);
        anyhow::anyhow!(api.mensagem)
    })
}

async fn conectar(app: &App) -> Result<()> {
    let cfg = app.config().await;
    if cfg.conexao.is_none() && !cfg.embutido && eng_core::servidor_postgres::pasta_pg().is_none() {
        bail!(
            "Eng não configurado. Rode: eng config --senha <senha> (ou abra o app e conecte ao PostgreSQL)"
        );
    }
    app.iniciar().await;
    if app.db().await.is_err() {
        let s = app
            .chamar("sistema_status", json!({}))
            .await
            .unwrap_or_default();
        bail!(
            "sem conexão com o PostgreSQL: {}",
            s["erro"]
                .as_str()
                .unwrap_or("confira com `eng status` e `eng config`")
        );
    }
    Ok(())
}

async fn executar(cli: Cli, app: Arc<App>) -> Result<()> {
    let json = cli.json;
    match cli.cmd {
        Cmd::Status => instalacao::status(&app, json).await?,
        Cmd::Config(a) => instalacao::config(&app, a, json).await?,
        Cmd::Componentes { acao } => instalacao::componentes(acao).await?,
        Cmd::Db { acao } => instalacao::db(&app, acao, json).await?,
        Cmd::Empresa { acao } => cadastros::empresa(&app, acao, json).await?,
        Cmd::Op { acao } => cadastros::op(&app, acao, json).await?,
        Cmd::Funil => cadastros::funil(&app, json).await?,
        Cmd::Painel => cadastros::painel(&app, json).await?,
        Cmd::Busca { texto } => cadastros::busca(&app, texto, json).await?,
        Cmd::Cnpj { cnpj } => cadastros::cnpj(&app, cnpj, json).await?,
        Cmd::Importar { arquivo } => cadastros::importar(&app, arquivo, json).await?,
        Cmd::Chamar { comando, args } => {
            app.iniciar().await;
            let args: Value = match args {
                Some(a) => serde_json::from_str(&a).context("args deve ser JSON")?,
                None => json!({}),
            };
            let r = chamar(&app, &comando, args).await?;
            println!("{}", serde_json::to_string_pretty(&r)?);
        }
        Cmd::Receita { acao } => campanhas::receita(&app, acao, json).await?,
        Cmd::Ia { acao } => campanhas::ia(&app, acao, json).await?,
        Cmd::Campanha { acao } => campanhas::campanha(&app, acao, json).await?,
        Cmd::Lead { acao } => campanhas::lead(&app, acao, json).await?,
        Cmd::Agenda { acao } => comercial::agenda(&app, acao, json).await?,
        Cmd::Vendas { acao } => comercial::vendas(&app, acao, json).await?,
        Cmd::Sistema { acao } => comercial::sistema(&app, acao, json).await?,
        Cmd::Email { acao } => comercial::email(&app, acao, json).await?,
        Cmd::Validar { acao } => comercial::validar(&app, acao, json).await?,
        Cmd::Raiox { lead, gerar } => comercial::raiox(&app, lead, gerar, json).await?,
        Cmd::Serve { porta, abrir } => {
            // como no app desktop: o banco liga em segundo plano e a tela mostra o andamento
            let a = app.clone();
            tokio::spawn(async move { a.iniciar().await });
            servidor::servir(app.clone(), porta, abrir).await?;
        }
    }
    Ok(())
}

/// "1.234,56" → "1234.56"; "1234.56" fica igual.
/// "4.500,00" → "4500.00"; "20.000" e "1.234.567" são milhares (padrão brasileiro); "12.5" fica.
pub(crate) fn decimal_br(v: &str) -> String {
    let v = v.trim().trim_start_matches("R$").trim();
    if v.contains(',') {
        return v.replace('.', "").replace(',', ".");
    }
    let partes: Vec<&str> = v.split('.').collect();
    let milhares = partes.len() > 1
        && partes[0].len() <= 3
        && partes[1..]
            .iter()
            .all(|p| p.len() == 3 && p.chars().all(|c| c.is_ascii_digit()));
    if milhares {
        v.replace('.', "")
    } else {
        v.to_string()
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn decimal_brasileiro() {
        assert_eq!(super::decimal_br("4.500,00"), "4500.00");
        assert_eq!(super::decimal_br("20.000"), "20000");
        assert_eq!(super::decimal_br("1.234.567"), "1234567");
        assert_eq!(super::decimal_br("12.5"), "12.5");
        assert_eq!(super::decimal_br("R$ 300"), "300");
    }
}
