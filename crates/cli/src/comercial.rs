//! Comandos da agenda, do sistema de vendas e da manutenção (backup, diagnóstico, atualização).

use crate::saida::mostrar;
use crate::tabela::{dinheiro, imprimir, Coluna};
use crate::{chamar, conectar};
use anyhow::Result;
use clap::Subcommand;
use eng_core::api::App;
use serde_json::{json, Value};

#[derive(Subcommand)]
pub enum CmdAgenda {
    /// O que fazer hoje (atrasadas, hoje e próximos 7 dias)
    Hoje,
    /// Revisa propostas, oportunidades, leads e campanhas e cria as tarefas que faltam
    Varrer,
    /// Lista tarefas
    Listar {
        /// pendente, concluida ou descartada
        #[arg(long)]
        estado: Option<String>,
        #[arg(long)]
        tipo: Option<String>,
    },
    /// Cria tarefa
    Nova {
        titulo: String,
        /// AAAA-MM-DD (padrão: hoje)
        #[arg(long)]
        data: Option<String>,
        /// 1 urgente, 2 normal, 3 baixa
        #[arg(long)]
        prioridade: Option<i8>,
        #[arg(long)]
        empresa: Option<i64>,
        #[arg(long)]
        oportunidade: Option<i64>,
    },
    /// Conclui tarefa
    Concluir {
        id: i64,
        /// O que aconteceu
        #[arg(long)]
        resultado: Option<String>,
    },
    /// Adia tarefa (padrão: próximo dia útil)
    Adiar {
        id: i64,
        #[arg(long)]
        data: Option<String>,
    },
    /// Descarta tarefa
    Descartar {
        id: i64,
        #[arg(long)]
        motivo: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum CmdVendas {
    /// Hipóteses (serviço × segmento) por prioridade
    Mercado,
    /// Revisão comercial da semana (meta, previsão, ritmo, pilotos)
    Revisao,
    /// Define a meta de vendas do mês: eng vendas meta 2026-10 30000
    Meta { mes: String, valor: String },
    /// Previsão de entrada em 30, 60 e 90 dias
    Previsao,
    /// Motivos de compra cadastrados
    Motivos,
    /// Placar de um piloto (id da campanha)
    Piloto { campanha: i64 },
    /// Decide o piloto: escalar, ajustar ou abandonar
    Decidir {
        campanha: i64,
        decisao: String,
        #[arg(long)]
        notas: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum CmdEmail {
    /// Situação: fila, enviados hoje, limite, respostas a conferir
    Status,
    /// Testa login no Gmail (envio e leitura)
    Testar,
    /// Põe na fila os leads aprovados da campanha (id)
    Campanha { campanha: i64 },
    /// Lê as respostas agora
    Ler,
    /// Lista respostas (pendente, confirmado, ignorado)
    Respostas {
        #[arg(long)]
        estado: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum CmdValidar {
    /// Consultas ao Google Maps no mês e configuração
    Status,
    /// Valida os contatos de um lead (Receita × site × busca × Maps)
    Lead {
        id: i64,
        /// Não consultar o Google Maps
        #[arg(long)]
        sem_maps: bool,
    },
    /// Valida os leads da campanha (id) ainda não validados
    Campanha {
        campanha: i64,
        /// Valida de novo também os já validados
        #[arg(long)]
        todos: bool,
        /// Consulta o Google Maps (padrão: o que estiver em Configurações)
        #[arg(long)]
        maps: Option<bool>,
    },
    /// Marca um contato (id) como certo ou errado
    Marcar {
        contato: i64,
        /// certo, errado ou auto
        decisao: String,
    },
}

#[derive(Subcommand)]
pub enum CmdSistema {
    /// Situação de banco, fila, IA, backup e agenda
    Supervisor,
    /// Gera o pacote de diagnóstico (.zip, sem senhas) para suporte
    Diagnostico,
    /// Procura versão nova
    Atualizacao,
    /// Lista os backups
    Backups,
    /// Questionário da semana: horas gastas fora da engenharia
    Uso {
        horas_fora: String,
        #[arg(long)]
        horas_engenharia: Option<String>,
        #[arg(long)]
        dor: Option<String>,
    },
}

fn tarefas(titulo: &str, v: &Value) {
    let Some(l) = v.as_array().filter(|l| !l.is_empty()) else {
        return;
    };
    println!("\n{titulo}");
    for t in l {
        println!(
            "  #{:<5} {} {}{}",
            t["id"],
            if t["prioridade"] == 1 { "!" } else { " " },
            t["titulo"].as_str().unwrap_or(""),
            t["data"]
                .as_str()
                .map(|d| format!("  ({d})"))
                .unwrap_or_default()
        );
    }
}

/// `eng agenda hoje`: resumo, atrasadas, de hoje e dos próximos 7 dias.
async fn agenda_hoje(app: &App, json_saida: bool) -> Result<()> {
    let r = chamar(app, "agenda_hoje", json!({})).await?;
    mostrar(json_saida, &r, &|r| {
        for l in r["resumo"].as_array().into_iter().flatten() {
            println!("{}", l.as_str().unwrap_or(""));
        }
        tarefas("Atrasadas", &r["atrasadas"]);
        tarefas("Hoje", &r["de_hoje"]);
        tarefas("Próximos 7 dias", &r["proximas"]);
    });
    Ok(())
}

/// `eng agenda varrer`: cria as tarefas que faltam e fecha as resolvidas.
async fn agenda_varrer(app: &App, json_saida: bool) -> Result<()> {
    let r = chamar(app, "agenda_varrer", json!({})).await?;
    mostrar(json_saida, &r, &|r| {
        let n: u64 = r["criadas"]
            .as_object()
            .map(|o| o.values().filter_map(|v| v.as_u64()).sum())
            .unwrap_or(0);
        println!(
            "{n} tarefa(s) nova(s), {} fechada(s) sozinha(s)",
            r["fechadas"]
        );
    });
    Ok(())
}

/// `eng agenda`: tarefas de hoje e varredura.
pub async fn agenda(app: &App, acao: CmdAgenda, json_saida: bool) -> Result<()> {
    conectar(app).await?;
    match acao {
        CmdAgenda::Hoje => agenda_hoje(app, json_saida).await?,
        CmdAgenda::Varrer => agenda_varrer(app, json_saida).await?,
        CmdAgenda::Listar { estado, tipo } => {
            let r = chamar(
                app,
                "tarefa_listar",
                json!({ "filtro": { "estado": estado, "tipo": tipo } }),
            )
            .await?;
            mostrar(json_saida, &r, &|r| {
                imprimir(
                    r,
                    &[
                        Coluna::texto("Id", "id"),
                        Coluna::texto("Data", "data"),
                        Coluna::texto("Tarefa", "titulo"),
                        Coluna::texto("Estado", "estado"),
                    ],
                )
            });
        }
        CmdAgenda::Nova {
            titulo,
            data,
            prioridade,
            empresa,
            oportunidade,
        } => {
            let r = chamar(
                app,
                "tarefa_criar",
                json!({ "dados": { "titulo": titulo, "data": data, "prioridade": prioridade, "empresa_id": empresa, "oportunidade_id": oportunidade } }),
            )
            .await?;
            mostrar(json_saida, &r, &|r| {
                println!(
                    "Tarefa #{} para {}",
                    r["id"],
                    r["data"].as_str().unwrap_or("")
                )
            });
        }
        CmdAgenda::Concluir { id, resultado } => {
            let r = chamar(
                app,
                "tarefa_concluir",
                json!({ "id": id, "resultado": resultado }),
            )
            .await?;
            mostrar(json_saida, &r, &|_| println!("Tarefa #{id} concluída"));
        }
        CmdAgenda::Adiar { id, data } => {
            let r = chamar(app, "tarefa_adiar", json!({ "id": id, "data": data })).await?;
            mostrar(json_saida, &r, &|r| {
                println!(
                    "Tarefa #{id} adiada para {}",
                    r["data"].as_str().unwrap_or("")
                )
            });
        }
        CmdAgenda::Descartar { id, motivo } => {
            let r = chamar(
                app,
                "tarefa_descartar",
                json!({ "id": id, "motivo": motivo }),
            )
            .await?;
            mostrar(json_saida, &r, &|_| println!("Tarefa #{id} descartada"));
        }
    }
    Ok(())
}

fn imprimir_piloto(p: &Value) {
    let pl = &p["placar"];
    println!(
        "{} {} — {} abordadas de {}, {}% de resposta (meta {}%), {} proposta(s) (meta {}), {} fechada(s)",
        p["codigo"].as_str().unwrap_or(""),
        p["nome"].as_str().unwrap_or(""),
        pl["abordadas"],
        p["amostra"],
        pl["taxa_resposta_pct"],
        p["meta_resposta_pct"],
        pl["propostas"],
        p["meta_propostas"],
        pl["fechadas"],
    );
    println!(
        "  Sugestão: {} — {}",
        p["sugestao"].as_str().unwrap_or(""),
        p["motivo_sugestao"].as_str().unwrap_or("")
    );
}

/// `eng vendas mercado`: hipóteses por prioridade.
async fn vendas_mercado(app: &App, json_saida: bool) -> Result<()> {
    let r = chamar(app, "mercado", json!({})).await?;
    mostrar(json_saida, &r, &|r| {
        for h in r.as_array().into_iter().flatten() {
            let c = &h["calculo"];
            println!(
                "{} {} [{}] — potencial {} · confiança {} · prioridade {}",
                h["codigo"].as_str().unwrap_or(""),
                h["nome"].as_str().unwrap_or(""),
                h["situacao"].as_str().unwrap_or(""),
                dinheiro(&c["potencial"]),
                c["confianca"],
                dinheiro(&c["prioridade"]),
            );
        }
        if r.as_array().is_none_or(|a| a.is_empty()) {
            println!("Nenhuma hipótese. Cadastre em Resultados → Mercado ou: eng chamar hipotese_salvar '{{\"dados\":{{...}}}}'");
        }
    });
    Ok(())
}

/// `eng vendas revisao`: a revisão da semana (meta, ritmo, previsão, pilotos e o que fazer).
async fn vendas_revisao(app: &App, json_saida: bool) -> Result<()> {
    let r = chamar(app, "revisao_comercial", json!({})).await?;
    mostrar(json_saida, &r, &|r| {
        let m = &r["meta"];
        match m["meta"].is_null() {
            true => println!("Meta do mês: não definida"),
            false => println!(
                "Meta {}: {} · vendido {} ({}%) · faltam {}",
                m["mes"].as_str().unwrap_or(""),
                dinheiro(&m["meta"]),
                dinheiro(&m["vendido"]),
                m["pct"],
                dinheiro(&m["falta"])
            ),
        }
        for e in m["explicacao"].as_array().into_iter().flatten() {
            println!("  {}", e.as_str().unwrap_or(""));
        }
        for j in r["previsao"].as_array().into_iter().flatten() {
            println!(
                "Previsão do funil em {} dias: {}",
                j["dias"],
                dinheiro(&j["funil"])
            );
        }
        let rt = &r["ritmo"];
        println!(
            "Semana: {} abordagens (precisa {}), {} propostas (precisa {}), {} venda(s)",
            rt["abordagens"],
            rt["abordagens_meta"],
            rt["propostas"],
            rt["propostas_meta"],
            rt["vendas"]
        );
        for p in r["pilotos"].as_array().into_iter().flatten() {
            imprimir_piloto(p);
        }
        for a in r["acoes"].as_array().into_iter().flatten() {
            println!("→ {}", a.as_str().unwrap_or(""));
        }
    });
    Ok(())
}

/// `eng vendas`: metas, previsão e revisão.
pub async fn vendas(app: &App, acao: CmdVendas, json_saida: bool) -> Result<()> {
    conectar(app).await?;
    match acao {
        CmdVendas::Mercado => vendas_mercado(app, json_saida).await?,
        CmdVendas::Revisao => vendas_revisao(app, json_saida).await?,
        CmdVendas::Meta { mes, valor } => {
            let valor = crate::decimal_br(&valor);
            let r = chamar(app, "meta_definir", json!({ "mes": mes, "valor": valor })).await?;
            mostrar(json_saida, &r, &|r| {
                println!(
                    "Meta de {} definida: {}",
                    r["mes"].as_str().unwrap_or(""),
                    dinheiro(&r["meta"])
                );
                for e in r["explicacao"].as_array().into_iter().flatten() {
                    println!("  {}", e.as_str().unwrap_or(""));
                }
            });
        }
        CmdVendas::Previsao => {
            let r = chamar(app, "previsao", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                imprimir(
                    r,
                    &[
                        Coluna::texto("Dias", "dias"),
                        Coluna::dinheiro("Funil", "funil"),
                    ],
                )
            });
        }
        CmdVendas::Motivos => {
            let r = chamar(app, "motivo_listar", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                imprimir(
                    r,
                    &[
                        Coluna::texto("Id", "id"),
                        Coluna::texto("Força", "forca"),
                        Coluna::texto("Tipo", "tipo"),
                        Coluna::texto("Motivo", "descricao"),
                        Coluna::texto("Referência", "referencia"),
                    ],
                )
            });
        }
        CmdVendas::Piloto { campanha } => {
            let r = chamar(app, "piloto_ver", json!({ "id": campanha })).await?;
            mostrar(json_saida, &r, &imprimir_piloto);
        }
        CmdVendas::Decidir {
            campanha,
            decisao,
            notas,
        } => {
            let r = chamar(
                app,
                "piloto_decidir",
                json!({ "id": campanha, "decisao": decisao, "notas": notas }),
            )
            .await?;
            mostrar(json_saida, &r, &|r| {
                println!("Piloto decidido: {decisao}");
                if let Some(n) = r["campanha_nova_id"].as_i64() {
                    println!("Campanha completa criada (id {n})");
                }
            });
        }
    }
    Ok(())
}

/// `eng sistema`: situação, backup e atualização.
pub async fn sistema(app: &App, acao: CmdSistema, json_saida: bool) -> Result<()> {
    match acao {
        CmdSistema::Supervisor => {
            app.iniciar().await;
            let r = chamar(app, "sistema_supervisor", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                for i in r["itens"].as_array().into_iter().flatten() {
                    println!(
                        "{} {:<24} {}",
                        if i["ok"] == true { "ok " } else { "!! " },
                        i["nome"].as_str().unwrap_or(""),
                        i["texto"].as_str().unwrap_or("")
                    );
                }
            });
        }
        CmdSistema::Diagnostico => {
            app.iniciar().await;
            let r = chamar(app, "sistema_diagnostico", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                println!("Diagnóstico: {}", r["arquivo"].as_str().unwrap_or(""))
            });
        }
        CmdSistema::Atualizacao => {
            let r = chamar(app, "atualizacao_verificar", json!({})).await?;
            mostrar(json_saida, &r, &|r| match r["disponivel"].as_object() {
                Some(m) => println!(
                    "Versão nova: {} (atual {}). Atualize pelo app em Configurações → Sistema.",
                    m["versao"].as_str().unwrap_or(""),
                    r["versao_atual"].as_str().unwrap_or("")
                ),
                None => println!(
                    "Você está na versão mais recente ({}).",
                    r["versao_atual"].as_str().unwrap_or("")
                ),
            });
        }
        CmdSistema::Backups => {
            let r = chamar(app, "sistema_backups", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                println!("Pasta: {}", r["pasta"].as_str().unwrap_or(""));
                for b in r["arquivos"].as_array().into_iter().flatten() {
                    println!(
                        "  {} ({} KB){}",
                        b["nome"].as_str().unwrap_or(""),
                        b["bytes"].as_u64().unwrap_or(0) / 1024,
                        if b["automatico"] == true {
                            " · automático"
                        } else {
                            ""
                        }
                    );
                }
            });
        }
        CmdSistema::Uso {
            horas_fora,
            horas_engenharia,
            dor,
        } => {
            conectar(app).await?;
            let r = chamar(
                app,
                "uso_responder",
                json!({ "dados": {
                    "horas_fora_engenharia": crate::decimal_br(&horas_fora),
                    "horas_engenharia": horas_engenharia.map(|h| crate::decimal_br(&h)),
                    "maior_dor": dor,
                } }),
            )
            .await?;
            mostrar(json_saida, &r, &|_| {
                println!("Obrigado! Resposta registrada.")
            });
        }
    }
    Ok(())
}

/// `eng email`: fila, envio e leitura de respostas.
pub async fn email(app: &App, acao: CmdEmail, json_saida: bool) -> Result<()> {
    if !matches!(acao, CmdEmail::Testar) {
        conectar(app).await?;
    }
    match acao {
        CmdEmail::Status => {
            let r = chamar(app, "email_status", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                let c = &r["contagem"];
                println!(
                    "E-mail {} ({}) · primeiros contatos hoje {}/{} · enviados hoje {} · na fila {} · erros {} · respostas a conferir {}",
                    if r["config"]["ativo"] == true { "ligado" } else { "desligado" },
                    r["config"]["endereco"].as_str().unwrap_or(""),
                    c["primeiros_hoje"], c["limite_hoje"], c["enviados_hoje"], c["fila"], c["erros"], c["respostas_pendentes"]
                );
            });
        }
        CmdEmail::Testar => {
            let r = chamar(app, "email_testar", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                println!("{}", r["mensagem"].as_str().unwrap_or("ok"))
            });
        }
        CmdEmail::Campanha { campanha } => {
            let r = chamar(app, "email_enfileirar_campanha", json!({ "id": campanha })).await?;
            mostrar(json_saida, &r, &|r| {
                println!(
                    "{} na fila · {} sem e-mail · {} sem mensagem · {} já enviados · {} bloqueados · {} com e-mail descartado na validação",
                    r["enfileirados"],
                    r["sem_email"],
                    r["sem_mensagem"],
                    r["ja_na_fila"],
                    r["bloqueados"],
                    r["contato_invalido"]
                )
            });
        }
        CmdEmail::Ler => {
            let r = chamar(app, "email_ler_agora", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                println!(
                    "{} mensagem(ns) verificadas, {} resposta(s), {} para conferir",
                    r["verificados"], r["respostas"], r["pendentes"]
                )
            });
        }
        CmdEmail::Respostas { estado } => {
            let r = chamar(app, "email_respostas", json!({ "estado": estado })).await?;
            mostrar(json_saida, &r, &|r| {
                imprimir(
                    r,
                    &[
                        Coluna::texto("Id", "id"),
                        Coluna::texto("De", "de"),
                        Coluna::texto("Classe", "classificacao"),
                        Coluna::texto("Estado", "estado"),
                        Coluna::texto("Assunto", "assunto"),
                    ],
                )
            });
        }
    }
    Ok(())
}

fn imprimir_validacao(r: &Value) {
    println!(
        "Situação: {} — {}",
        r["situacao"].as_str().unwrap_or(""),
        r["resumo"].as_str().unwrap_or("")
    );
    for c in r["contatos"].as_array().cloned().unwrap_or_default() {
        let fontes: Vec<String> = c["fontes"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|f| {
                eng_core::validacao::rotulo_fonte(f["tipo"].as_str().unwrap_or("")).to_string()
            })
            .collect();
        let valor = c["valor"].as_str().unwrap_or("");
        println!(
            "  #{:<5} {:<9} {:<32} {:<22} {}{}",
            c["id"],
            c["tipo"].as_str().unwrap_or(""),
            if c["tipo"] == "email" {
                valor.to_string()
            } else {
                eng_core::contato::formatar_telefone(valor)
            },
            c["status"].as_str().unwrap_or(""),
            fontes.join(", "),
            c["observacao"]
                .as_str()
                .map(|o| format!(" ({o})"))
                .unwrap_or_default()
        );
    }
    let e = &r["escolhidos"];
    println!(
        "Usar: telefone {} · WhatsApp {} · e-mail {}",
        e["telefone"]
            .as_str()
            .map(eng_core::contato::formatar_telefone)
            .unwrap_or("—".into()),
        e["whatsapp"]
            .as_str()
            .map(eng_core::contato::formatar_telefone)
            .unwrap_or("—".into()),
        e["email"].as_str().unwrap_or("—")
    );
    for a in r["avisos"].as_array().cloned().unwrap_or_default() {
        println!("Aviso: {}", a.as_str().unwrap_or(""));
    }
}

/// `eng validar`: validação dos contatos dos leads.
pub async fn validar(app: &App, acao: CmdValidar, json_saida: bool) -> Result<()> {
    conectar(app).await?;
    match acao {
        CmdValidar::Status => {
            let r = chamar(app, "validacao_status", json!({})).await?;
            mostrar(json_saida, &r, &|r| {
                println!(
                    "Google Maps {} · {} de {} consultas neste mês · automático {}",
                    if r["maps_configurado"] == true {
                        "configurado"
                    } else {
                        "sem chave (valida sem o Maps)"
                    },
                    r["maps_uso_mes"],
                    r["maps_limite_mes"],
                    if r["maps_automatico"] == true {
                        "sim"
                    } else {
                        "não"
                    }
                )
            });
        }
        CmdValidar::Lead { id, sem_maps } => {
            let r = chamar(app, "lead_validar", json!({ "id": id, "maps": !sem_maps })).await?;
            mostrar(json_saida, &r, &imprimir_validacao);
        }
        CmdValidar::Campanha {
            campanha,
            todos,
            maps,
        } => {
            let mut r = chamar(
                app,
                "campanha_validar",
                json!({ "id": campanha, "todos": todos, "maps": maps }),
            )
            .await?;
            while r["ativo"] == true {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                r = chamar(app, "campanha_validar_status", json!({})).await?;
                if !json_saida {
                    eprint!("\r{}/{} leads   ", r["feito"], r["total"]);
                }
            }
            if !json_saida {
                eprintln!();
            }
            if let Some(e) = r["erro"].as_str() {
                return Err(anyhow::anyhow!("{e}"));
            }
            mostrar(json_saida, &r, &|r| {
                println!("{}", r["resultado"].as_str().unwrap_or(""))
            });
        }
        CmdValidar::Marcar { contato, decisao } => {
            let certo = match decisao.as_str() {
                "certo" => Some(true),
                "errado" => Some(false),
                "auto" => None,
                _ => return Err(anyhow::anyhow!("Use certo, errado ou auto")),
            };
            let r = chamar(
                app,
                "lead_contato_marcar",
                json!({ "id": contato, "certo": certo }),
            )
            .await?;
            mostrar(json_saida, &r, &imprimir_validacao);
        }
    }
    Ok(())
}

/// `eng raiox`: o Raio-X de um lead.
pub async fn raiox(app: &App, lead: i64, gerar: bool, json_saida: bool) -> Result<()> {
    conectar(app).await?;
    let r = if gerar {
        chamar(app, "raio_x_lead_gerar", json!({ "id": lead, "ia": true })).await?
    } else {
        chamar(app, "raio_x_lead", json!({ "id": lead })).await?
    };
    if r.is_null() {
        println!("Este lead ainda não tem Raio-X (use --gerar)");
        return Ok(());
    }
    mostrar(json_saida, &r, &|r| {
        let d = &r["dados"];
        println!(
            "RAIO-X — {} ({})
",
            d["perfil"]["nome"].as_str().unwrap_or(""),
            r["origem"].as_str().unwrap_or("")
        );
        println!(
            "{}
",
            d["resumo"].as_str().unwrap_or("")
        );
        if let Some(a) = d["aderencia"].as_i64() {
            println!("Aderência: {a}/100");
        }
        for s in d["servicos"].as_array().cloned().unwrap_or_default() {
            println!(
                "Serviço: {} — {}",
                s["nome"].as_str().unwrap_or(""),
                s["motivos"]
                    .as_array()
                    .map(|m| m
                        .iter()
                        .filter_map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join("; "))
                    .unwrap_or_default()
            );
        }
        for s in d["atencao"].as_array().cloned().unwrap_or_default() {
            println!("Atenção: {}", s.as_str().unwrap_or(""));
        }
        for (i, p) in d["perguntas"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            println!("{}. {}", i + 1, p.as_str().unwrap_or(""));
        }
        println!("Como abordar: {}", d["abordagem"].as_str().unwrap_or(""));
    });
    Ok(())
}
