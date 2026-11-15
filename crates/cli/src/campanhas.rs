//! Comandos de campanhas, base da Receita e IA local.

use crate::saida::mostrar;
use crate::tabela::{imprimir, Coluna};
use crate::{chamar, conectar};
use anyhow::{bail, Result};
use clap::Subcommand;
use eng_core::api::App;
use serde_json::{json, Value};
use std::io::Write;
use std::time::Duration;

#[derive(Subcommand)]
pub enum CmdReceita {
    /// UFs importadas e espaço ocupado
    Status,
    /// Mostra tamanho do download e espaço estimado antes de importar
    Previa {
        /// UFs separadas por vírgula (ex.: MG,SP)
        #[arg(long)]
        uf: String,
    },
    /// Baixa os dados abertos da Receita e importa as UFs
    Importar {
        #[arg(long)]
        uf: String,
        /// Importa de zips já baixados nesta pasta (sem internet)
        #[arg(long)]
        pasta: Option<String>,
        /// Mês dos arquivos da pasta (AAAA-MM)
        #[arg(long)]
        mes: Option<String>,
    },
    /// Remove uma UF da base local
    Remover {
        #[arg(long)]
        uf: String,
    },
    /// Procura atividades (CNAE) por código ou texto
    Cnae { texto: Vec<String> },
}

#[derive(Subcommand)]
pub enum CmdIa {
    /// Hardware, modelo recomendado e situação da instalação
    Status,
    /// Baixa e instala o motor de IA e o modelo
    Instalar {
        /// Usa o modelo recomendado para este computador e não falha a instalação do Eng
        #[arg(long)]
        auto: bool,
        /// llama-3.2-1b, llama-3.2-3b ou llama-3.1-8b
        #[arg(long)]
        modelo: Option<String>,
        /// cpu, vulkan ou cuda
        #[arg(long)]
        backend: Option<String>,
    },
    /// Gera um texto curto e mede a velocidade
    Testar,
}

#[derive(Subcommand)]
pub enum CmdCampanha {
    /// Lista campanhas
    Listar,
    /// Números da campanha
    Ver { campanha: String },
    /// Leads da campanha (ordem de prioridade)
    Leads {
        campanha: String,
        /// novo, pesquisado, mensagens, aprovado, contatado, convertido, descartado
        #[arg(long)]
        etapa: Option<String>,
        #[arg(long, default_value_t = 50)]
        limite: i64,
    },
    /// Quantas empresas os filtros encontram
    Contar {
        #[command(flatten)]
        filtros: ArgsFiltros,
    },
    /// Cria campanha (os leads saem da base local da Receita)
    Nova {
        #[arg(long)]
        nome: String,
        #[command(flatten)]
        filtros: ArgsFiltros,
        /// O que vai oferecer
        #[arg(long)]
        oferta: Option<String>,
        /// Id do serviço do catálogo
        #[arg(long)]
        servico: Option<i64>,
        /// whatsapp,email,ligacao,visita
        #[arg(long)]
        canais: Option<String>,
        /// consultivo, direto, formal, amigavel
        #[arg(long)]
        tom: Option<String>,
        #[arg(long)]
        gancho: Option<String>,
    },
    /// Pausa a campanha
    Pausar { campanha: String },
    /// Retoma a campanha
    Retomar { campanha: String },
    /// Processa a fila agora (pesquisa + IA), mostrando o andamento
    Processar {
        /// Para quando a fila esvaziar
        #[arg(long)]
        uma_vez: bool,
    },
}

#[derive(clap::Args)]
pub struct ArgsFiltros {
    /// UFs separadas por vírgula
    #[arg(long)]
    uf: String,
    /// CNAEs separados por vírgula (ex.: 4120400,7112000)
    #[arg(long)]
    cnae: Option<String>,
    /// Códigos de município da Receita
    #[arg(long)]
    municipio: Option<String>,
    /// Palavras no nome
    #[arg(long)]
    palavras: Option<String>,
    /// telefone, celular, email ou qualquer
    #[arg(long)]
    contato: Option<String>,
    /// Inclui CNAEs secundários
    #[arg(long)]
    secundarios: bool,
}

fn lista<T: std::str::FromStr>(s: &Option<String>) -> Vec<T> {
    s.as_deref()
        .unwrap_or("")
        .split(',')
        .filter_map(|x| x.trim().replace(['-', '/', '.'], "").parse().ok())
        .collect()
}

fn ufs(s: &str) -> Vec<String> {
    s.split(',')
        .map(|u| u.trim().to_uppercase())
        .filter(|u| !u.is_empty())
        .collect()
}

impl ArgsFiltros {
    fn json(&self) -> Value {
        json!({
            "ufs": ufs(&self.uf),
            "cnaes": lista::<i32>(&self.cnae),
            "municipios": lista::<i32>(&self.municipio),
            "palavras": self.palavras,
            "contato": self.contato,
            "incluir_secundarios": self.secundarios,
        })
    }
}

fn gb(b: &Value) -> String {
    eng_core::disco::gb(b.as_u64().unwrap_or(0))
}

/// Mostra a barra de progresso de uma tarefa até terminar.
async fn acompanhar(app: &App, cmd: &str) -> Result<Value> {
    let mut ultimo = String::new();
    loop {
        let s = chamar(app, cmd, json!({})).await?;
        let t = &s["tarefa"];
        let total = t["total"].as_u64().unwrap_or(0);
        let feito = t["feito"].as_u64().unwrap_or(0);
        let etapa = t["etapa"].as_str().unwrap_or("");
        let linha = if total > 0 {
            let pct = feito as f64 * 100.0 / total as f64;
            if t["unidade"] == "bytes" {
                format!(
                    "{etapa} — {pct:.0}% ({} de {})",
                    gb(&json!(feito)),
                    gb(&json!(total))
                )
            } else {
                format!("{etapa} — {pct:.0}%")
            }
        } else {
            etapa.to_string()
        };
        if linha != ultimo {
            // \r + espaços: funciona em qualquer console do Windows (sem códigos ANSI)
            let largura = ultimo.chars().count().max(linha.chars().count());
            print!("\r{linha:<largura$}");
            let _ = std::io::stdout().flush();
            ultimo = linha;
        }
        if t["ativo"] != true {
            println!();
            if let Some(e) = t["erro"].as_str() {
                bail!("{e}");
            }
            if let Some(r) = t["resultado"].as_str() {
                println!("{r}");
            }
            return Ok(s);
        }
        tokio::time::sleep(Duration::from_millis(700)).await;
    }
}

/// `eng receita status`: tamanho da base local e as UFs importadas.
async fn receita_status(app: &App, json_saida: bool) -> Result<()> {
    let s = chamar(app, "receita_status", json!({})).await?;
    if json_saida {
        println!("{}", serde_json::to_string_pretty(&s)?);
        return Ok(());
    }
    println!(
        "Base local: {} de {} permitidos (disco livre: {})",
        gb(&s["tamanho_banco_bytes"]),
        gb(&s["limite_bytes"]),
        gb(&s["disco_livre_bytes"])
    );
    imprimir(
        &s["importadas"],
        &[
            Coluna::texto("UF", "uf"),
            Coluna::texto("Mês", "mes"),
            Coluna::texto("Ativos", "estabelecimentos"),
            Coluna::texto("Importado em", "importado_em"),
        ],
    );
    Ok(())
}

/// `eng receita previa`: tamanho do download e espaço estimado antes de importar.
async fn receita_previa(app: &App, uf: String, json_saida: bool) -> Result<()> {
    let p = chamar(app, "receita_previa", json!({ "ufs": ufs(&uf) })).await?;
    if json_saida {
        println!("{}", serde_json::to_string_pretty(&p)?);
        return Ok(());
    }
    println!(
        "Mês dos dados : {}",
        p["mes"].as_str().unwrap_or("(sem acesso à Receita agora)")
    );
    println!(
        "Download      : {} em {} arquivos (temporário)",
        gb(&p["download_bytes"]),
        p["arquivos"]
    );
    println!(
        "Base local    : {} hoje, +{} estimados",
        gb(&p["banco_atual_bytes"]),
        gb(&p["banco_estimado_bytes"])
    );
    for u in p["ufs"].as_array().into_iter().flatten() {
        println!(
            "  {} — {} estabelecimentos ativos{}",
            u["uf"].as_str().unwrap_or(""),
            eng_plataforma::dinheiro::milhar(u["estabelecimentos"].as_u64().unwrap_or(0)),
            if u["importada"] == true {
                " (já importada)"
            } else {
                " (estimativa)"
            }
        );
    }
    match p["motivo"].as_str() {
        Some(m) => println!("NÃO CABE: {m}"),
        None => println!("Cabe no limite configurado."),
    }
    Ok(())
}

/// `eng receita`: importar, ver e remover a base da Receita.
pub async fn receita(app: &App, acao: CmdReceita, json_saida: bool) -> Result<()> {
    conectar(app).await?;
    match acao {
        CmdReceita::Status => receita_status(app, json_saida).await?,
        CmdReceita::Previa { uf } => receita_previa(app, uf, json_saida).await?,
        CmdReceita::Importar { uf, pasta, mes } => match pasta {
            Some(p) => {
                let db = app.db().await.map_err(|e| anyhow::anyhow!(e.to_string()))?;
                let t = app.tarefa_receita();
                t.comecar("Importando de arquivos locais");
                let mes = mes.unwrap_or_else(|| "local".into());
                let r = eng_core::receita::importar_arquivos(
                    &db,
                    std::path::Path::new(&p),
                    &mes,
                    &ufs(&uf),
                    &t,
                )
                .await;
                t.terminar(Ok(String::new()));
                let n = r.map_err(|e| anyhow::anyhow!(e.to_string()))?;
                println!(
                    "{} estabelecimentos ativos importados.",
                    eng_plataforma::dinheiro::milhar(n)
                );
            }
            None => {
                chamar(app, "receita_importar", json!({ "ufs": ufs(&uf) })).await?;
                acompanhar(app, "receita_status").await?;
            }
        },
        CmdReceita::Remover { uf } => {
            let r = chamar(app, "receita_remover", json!({ "uf": uf })).await?;
            println!("{} estabelecimentos removidos.", r["removidos"]);
        }
        CmdReceita::Cnae { texto } => {
            let r = chamar(app, "cnae_buscar", json!({ "texto": texto.join(" ") })).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                imprimir(
                    &r,
                    &[
                        Coluna::texto("CNAE", "codigo"),
                        Coluna::texto("Descrição", "descricao"),
                    ],
                );
            }
        }
    }
    Ok(())
}

/// `eng ia status`: hardware, modelo recomendado e o que está instalado.
async fn ia_status(app: &App, json_saida: bool) -> Result<()> {
    let s = chamar(app, "ia_status", json!({})).await?;
    if json_saida {
        println!("{}", serde_json::to_string_pretty(&s)?);
        return Ok(());
    }
    let h = &s["hardware"];
    println!(
        "Computador : {} · {} GB RAM · {} núcleos · AVX2 {}",
        h["sistema"].as_str().unwrap_or(""),
        h["ram_gb"],
        h["nucleos"],
        if h["avx2"] == true { "sim" } else { "não" }
    );
    for g in h["gpus"].as_array().into_iter().flatten() {
        println!(
            "Placa      : {} ({} MB)",
            g["nome"].as_str().unwrap_or(""),
            g["vram_mb"]
        );
    }
    let r = &s["recomendacao"];
    println!(
        "Recomendado: {} em {} — {}",
        r["modelo"].as_str().unwrap_or(""),
        r["backend"].as_str().unwrap_or(""),
        r["motivo"].as_str().unwrap_or("")
    );
    let i = &s["instalacao"];
    if i["instalado"] == true {
        println!(
            "Instalado  : {} ({})",
            i["modelo"]["nome"].as_str().unwrap_or("servidor externo"),
            i["backend"].as_str().unwrap_or("")
        );
    } else {
        println!(
            "Instalado  : não — {}",
            i["problema"].as_str().unwrap_or("")
        );
    }
    Ok(())
}

/// `eng ia`: situação, instalação e teste da IA local.
pub async fn ia(app: &App, acao: CmdIa, json_saida: bool) -> Result<()> {
    match acao {
        CmdIa::Status => ia_status(app, json_saida).await?,
        CmdIa::Instalar {
            auto,
            modelo,
            backend,
        } => {
            if auto && modelo.is_none() {
                let s = chamar(app, "ia_status", json!({})).await?;
                if s["instalacao"]["instalado"] == true {
                    println!("A IA já está instalada.");
                    return Ok(());
                }
                let r = &s["recomendacao"];
                println!(
                    "Este computador: {}\nInstalando {} ({}).",
                    r["motivo"].as_str().unwrap_or(""),
                    r["modelo"].as_str().unwrap_or(""),
                    r["backend"].as_str().unwrap_or("")
                );
            }
            chamar(
                app,
                "ia_instalar",
                json!({ "modelo": modelo, "backend": backend }),
            )
            .await?;
            match acompanhar(app, "ia_status").await {
                Ok(_) => {}
                Err(e) if auto => {
                    println!("\nNão foi possível instalar a IA agora: {e}");
                    println!("Você pode instalar depois em Configurações → IA.");
                    tokio::time::sleep(Duration::from_secs(6)).await;
                }
                Err(e) => return Err(e),
            }
        }
        CmdIa::Testar => {
            println!("Ligando a IA e gerando um texto de teste…");
            let r = chamar(app, "ia_testar", json!({})).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                println!("Exemplo   : {}", r["exemplo"].as_str().unwrap_or(""));
                println!(
                    "Velocidade: {} tokens/s ({} s)",
                    r["tokens_por_segundo"], r["segundos"]
                );
            }
        }
    }
    Ok(())
}

async fn id_campanha(app: &App, c: &str) -> Result<i64> {
    if let Ok(n) = c.parse() {
        return Ok(n);
    }
    let l = chamar(
        app,
        "campanha_listar",
        json!({ "filtro": { "incluir_arquivadas": true } }),
    )
    .await?;
    l.as_array()
        .into_iter()
        .flatten()
        .find(|x| {
            x["codigo"]
                .as_str()
                .is_some_and(|k| k.eq_ignore_ascii_case(c))
        })
        .and_then(|x| x["id"].as_i64())
        .ok_or_else(|| anyhow::anyhow!("campanha {c} não encontrada"))
}

fn imprimir_numeros(c: &Value) {
    let n = &c["numeros"];
    println!(
        "{} · {} · {} — {} leads",
        c["codigo"].as_str().unwrap_or(""),
        c["nome"].as_str().unwrap_or(""),
        c["status"].as_str().unwrap_or(""),
        n["total"]
    );
    println!(
        "  na fila {} · pesquisados {} (abaixo da nota {}: {}) · mensagens prontas {} · aprovados {} · contatados {} · convertidos {} · descartados {} · com erro {}",
        n["novo"], n["pesquisado"], c["nota_minima_efetiva"], n["abaixo_nota"], n["mensagens"], n["aprovado"],
        n["contatado"], n["convertido"], n["descartado"], n["com_erro"]
    );
}

/// `eng campanha leads`: leads da campanha em ordem de prioridade.
async fn campanha_leads(
    app: &App,
    campanha: String,
    etapa: Option<String>,
    limite: i64,
    json_saida: bool,
) -> Result<()> {
    let id = id_campanha(app, &campanha).await?;
    let r = chamar(
        app,
        "campanha_leads",
        json!({ "filtro": { "campanha_id": id, "etapa": etapa, "limite": limite } }),
    )
    .await?;
    mostrar(json_saida, &r, &|r| {
        imprimir(
            &r["itens"],
            &[
                Coluna::texto("Id", "id"),
                Coluna::texto("Empresa", "razao_social"),
                Coluna::texto("Cidade", "cidade"),
                Coluna::texto("Prior.", "prioridade"),
                Coluna::texto("Etapa", "etapa"),
                Coluna::texto("Nota", "nota"),
                Coluna::texto("Site", "site"),
            ],
        );
        println!("{} lead(s) no total", r["total"]);
    });
    Ok(())
}

/// `eng campanha contar`: quantas empresas os filtros encontram, com uma amostra.
async fn campanha_contar(app: &App, filtros: ArgsFiltros, json_saida: bool) -> Result<()> {
    let r = chamar(app, "campanha_contar", json!({ "filtros": filtros.json() })).await?;
    mostrar(json_saida, &r, &|r| {
        println!(
            "{} empresas · {} com telefone · {} com celular · {} com e-mail",
            r["total"], r["com_telefone"], r["com_celular"], r["com_email"]
        );
        if let Some(f) = r["ufs_faltando"].as_array().filter(|a| !a.is_empty()) {
            println!("Atenção: UFs ainda não importadas: {f:?} (eng receita importar --uf ...)");
        }
        for a in r["amostra"].as_array().into_iter().flatten() {
            println!(
                "  · {} — {} ({})",
                a["nome"].as_str().unwrap_or(""),
                a["cidade"].as_str().unwrap_or(""),
                a["prioridade"]
            );
        }
    });
    Ok(())
}

/// `eng campanha processar`: roda a fila no terminal mostrando o andamento (Ctrl+C para).
async fn campanha_processar(app: &App, uma_vez: bool) -> Result<()> {
    app.ligar_fila().await;
    println!("Processando a fila (Ctrl+C para parar)…");
    let mut ultimo = String::new();
    let mut ociosas = 0;
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => { println!(); break; }
            _ = tokio::time::sleep(Duration::from_secs(2)) => {}
        }
        let s = chamar(app, "fila_status", json!({})).await?;
        let situacao = s["situacao"].as_str().unwrap_or("");
        let linha = match situacao {
            "trabalhando" => format!(
                "{} — {} ({}) · {} na fila · {} feitos",
                s["lead_nome"].as_str().unwrap_or(""),
                s["passo"].as_str().unwrap_or("…"),
                s["campanha"].as_str().unwrap_or(""),
                s["pendentes"],
                s["processados"]
            ),
            _ => format!("{situacao}: {}", s["mensagem"].as_str().unwrap_or("")),
        };
        if linha != ultimo {
            println!("{linha}");
            ultimo = linha;
        }
        if situacao == "sem_ia" {
            bail!("instale a IA primeiro: eng ia instalar");
        }
        if uma_vez && s["pendentes"] == 0 && situacao != "trabalhando" {
            ociosas += 1;
            if ociosas >= 2 {
                break;
            }
        }
    }
    app.fila().pedir_parada();
    Ok(())
}

/// `eng campanha`: criar, ver e controlar campanhas.
pub async fn campanha(app: &App, acao: CmdCampanha, json_saida: bool) -> Result<()> {
    conectar(app).await?;
    match acao {
        CmdCampanha::Listar => {
            let l = chamar(app, "campanha_listar", json!({})).await?;
            mostrar(json_saida, &l, &|l| {
                for c in l.as_array().into_iter().flatten() {
                    imprimir_numeros(c);
                }
                if l.as_array().is_none_or(|a| a.is_empty()) {
                    println!("Nenhuma campanha. Crie com: eng campanha nova --nome ... --uf MG --cnae 4120400 --oferta ...");
                }
            });
        }
        CmdCampanha::Ver { campanha } => {
            let id = id_campanha(app, &campanha).await?;
            let c = chamar(app, "campanha_ver", json!({ "id": id })).await?;
            mostrar(json_saida, &c, &imprimir_numeros);
        }
        CmdCampanha::Leads {
            campanha,
            etapa,
            limite,
        } => campanha_leads(app, campanha, etapa, limite, json_saida).await?,
        CmdCampanha::Contar { filtros } => campanha_contar(app, filtros, json_saida).await?,
        CmdCampanha::Nova {
            nome,
            filtros,
            oferta,
            servico,
            canais,
            tom,
            gancho,
        } => {
            let canais: Vec<String> = canais
                .unwrap_or_default()
                .split(',')
                .map(|c| c.trim().to_lowercase())
                .filter(|c| !c.is_empty())
                .collect();
            let c = chamar(
                app,
                "campanha_criar",
                json!({ "dados": {
                    "nome": nome, "filtros": filtros.json(), "oferta": oferta, "servico_id": servico,
                    "canais": canais, "tom": tom, "gancho": gancho,
                }}),
            )
            .await?;
            mostrar(json_saida, &c, &|c| {
                imprimir_numeros(c);
                println!("A fila processa os leads enquanto o Eng estiver aberto (ou rode: eng campanha processar).");
            });
        }
        CmdCampanha::Pausar { campanha } => {
            let id = id_campanha(app, &campanha).await?;
            let c = chamar(
                app,
                "campanha_status",
                json!({ "id": id, "status": "pausada" }),
            )
            .await?;
            mostrar(json_saida, &c, &imprimir_numeros);
        }
        CmdCampanha::Retomar { campanha } => {
            let id = id_campanha(app, &campanha).await?;
            let c = chamar(
                app,
                "campanha_status",
                json!({ "id": id, "status": "ativa" }),
            )
            .await?;
            mostrar(json_saida, &c, &imprimir_numeros);
        }
        CmdCampanha::Processar { uma_vez } => campanha_processar(app, uma_vez).await?,
    }
    Ok(())
}

#[derive(Subcommand)]
pub enum CmdLead {
    /// Pesquisa e mensagens do lead
    Ver { id: i64 },
}

/// `eng lead`: ver, pesquisar e decidir um lead.
pub async fn lead(app: &App, acao: CmdLead, json_saida: bool) -> Result<()> {
    conectar(app).await?;
    match acao {
        CmdLead::Ver { id } => {
            let l = chamar(app, "lead_ver", json!({ "id": id })).await?;
            if json_saida {
                println!("{}", serde_json::to_string_pretty(&l)?);
                return Ok(());
            }
            let d = &l["lead"];
            println!(
                "{} — {} ({})",
                l["nome"].as_str().unwrap_or(""),
                d["cnpj"].as_str().unwrap_or(""),
                d["etapa"].as_str().unwrap_or("")
            );
            println!(
                "{} · {}/{}",
                d["cnae_descricao"].as_str().unwrap_or(""),
                d["cidade"].as_str().unwrap_or(""),
                d["uf"].as_str().unwrap_or("")
            );
            println!(
                "Nota {} (IA {}, prioridade {}) · site {}",
                d["nota"],
                d["aderencia_ia"],
                d["prioridade"],
                d["site"].as_str().unwrap_or("-")
            );
            if let Some(r) = d["resumo"].as_str() {
                println!("\nResumo: {r}");
            }
            for p in d["pontos"].as_array().into_iter().flatten() {
                println!("  · {}", p.as_str().unwrap_or(""));
            }
            for m in l["mensagens"].as_array().into_iter().flatten() {
                println!(
                    "\n=== {} ({}) ===",
                    m["canal"].as_str().unwrap_or("").to_uppercase(),
                    m["status"].as_str().unwrap_or("")
                );
                if let Some(a) = m["assunto"].as_str() {
                    println!("Assunto: {a}");
                }
                println!("{}", m["conteudo"].as_str().unwrap_or(""));
            }
        }
    }
    Ok(())
}
