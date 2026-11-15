//! Cadastros pela linha de comando: empresas, oportunidades, funil, painel, busca, CNPJ e importação de CSV.

use crate::saida::mostrar;
use crate::tabela::{dinheiro, imprimir, Coluna};
use crate::{chamar, conectar, decimal_br};
use anyhow::{bail, Context, Result};
use clap::{Args, Subcommand};
use eng_core::api::App;
use serde_json::json;

/// `eng empresa …`
#[derive(Subcommand)]
pub enum CmdEmpresa {
    /// Lista empresas
    Listar {
        #[arg(long)]
        texto: Option<String>,
    },
    /// Cadastra empresa. Só com --cnpj, o resto vem da Receita Federal.
    Novo(ArgsEmpresa),
    /// Ficha da empresa
    Ver { id: i64 },
}

/// Dados da empresa nova (`eng empresa novo`).
#[derive(Args)]
pub struct ArgsEmpresa {
    /// Razão social (sem ela, vem da Receita pelo CNPJ)
    #[arg(long)]
    pub razao: Option<String>,
    /// Nome fantasia
    #[arg(long)]
    pub fantasia: Option<String>,
    /// CNPJ
    #[arg(long)]
    pub cnpj: Option<String>,
    /// Cidade
    #[arg(long)]
    pub cidade: Option<String>,
    /// UF
    #[arg(long)]
    pub uf: Option<String>,
    /// Telefone
    #[arg(long)]
    pub telefone: Option<String>,
    /// E-mail
    #[arg(long)]
    pub email: Option<String>,
    /// De onde veio o cliente
    #[arg(long)]
    pub origem: Option<String>,
}

/// `eng op …`
#[derive(Subcommand)]
pub enum CmdOp {
    /// Lista oportunidades abertas
    Listar,
    /// Cria oportunidade
    Novo {
        #[arg(long)]
        empresa: i64,
        #[arg(long)]
        titulo: String,
        #[arg(long)]
        valor: Option<String>,
        #[arg(long)]
        servico: Option<i64>,
        /// De onde veio: campanha, indicacao, parceiro, procura, cliente_antigo, renovacao, recorrente, outro
        #[arg(long, default_value = "outro")]
        origem: String,
        /// Quem indicou, qual parceiro…
        #[arg(long)]
        origem_detalhe: Option<String>,
    },
    /// Move de estágio: prospeccao, qualificacao, visita_tecnica, proposta, negociacao, ganha
    Mover { id: i64, estagio: String },
}

/// `eng empresa …`: lista, cadastra (pelo CNPJ, com a Receita) e mostra a ficha.
pub async fn empresa(app: &App, acao: CmdEmpresa, json: bool) -> Result<()> {
    conectar(app).await?;
    match acao {
        CmdEmpresa::Listar { texto } => {
            let r = chamar(
                app,
                "empresa_listar",
                json!({ "filtro": { "texto": texto, "limite": 1000 } }),
            )
            .await?;
            mostrar(json, &r, &|r| {
                imprimir(
                    r,
                    &[
                        Coluna::texto("Código", "codigo"),
                        Coluna::texto("Razão social", "razao_social"),
                        Coluna::texto("CNPJ", "cnpj"),
                        Coluna::texto("Cidade", "cidade"),
                        Coluna::texto("UF", "uf"),
                        Coluna::texto("Contato", "contato_principal"),
                        Coluna::texto("Oport.", "oportunidades_abertas"),
                    ],
                )
            });
        }
        CmdEmpresa::Novo(a) => empresa_nova(app, a, json).await?,
        CmdEmpresa::Ver { id } => {
            let r = chamar(app, "empresa_ficha", json!({ "id": id })).await?;
            mostrar(json, &r, &|r| {
                let e = &r["empresa"];
                println!(
                    "{} — {}",
                    e["codigo"].as_str().unwrap_or(""),
                    e["razao_social"].as_str().unwrap_or("")
                );
                println!(
                    "Contatos: {} · Oportunidades: {} · Propostas: {}",
                    r["contatos"].as_array().map_or(0, |v| v.len()),
                    r["oportunidades"].as_array().map_or(0, |v| v.len()),
                    r["propostas"].as_array().map_or(0, |v| v.len()),
                );
            });
        }
    }
    Ok(())
}

/// Cadastra a empresa; sem razão social, completa pela Receita e cadastra os sócios como contatos.
async fn empresa_nova(app: &App, a: ArgsEmpresa, json: bool) -> Result<()> {
    let ArgsEmpresa {
        razao,
        fantasia,
        cnpj,
        cidade,
        uf,
        telefone,
        email,
        origem,
    } = a;
    let mut dados = json!({
        "razao_social": razao, "nome_fantasia": fantasia, "cnpj": cnpj, "cidade": cidade,
        "uf": uf, "telefone": telefone, "email": email, "origem": origem
    });
    let mut socios = vec![];
    // sem razão social: completa pela Receita
    if razao.is_none() {
        let c = cnpj.clone().context("informe --razao ou --cnpj")?;
        let r = chamar(app, "cnpj_consultar", json!({ "cnpj": c })).await?;
        if let Some(e) = r["empresa_existente"].as_object() {
            bail!(
                "CNPJ já cadastrado: {} (id {})",
                e["nome"].as_str().unwrap_or(""),
                e["id"]
            );
        }
        let rd = &r["dados"];
        for (k, campo) in [
            ("razao_social", "razao_social"),
            ("nome_fantasia", "nome_fantasia"),
            ("cidade", "cidade"),
            ("uf", "uf"),
            ("telefone", "telefone"),
            ("email", "email"),
            ("endereco", "endereco"),
            ("bairro", "bairro"),
            ("cep", "cep"),
            ("cnae", "cnae"),
            ("porte", "porte"),
            ("data_abertura", "data_abertura"),
            ("situacao_receita", "situacao"),
        ] {
            if dados[k].is_null() {
                dados[k] = rd[campo].clone();
            }
        }
        dados["consultado_receita"] = json!(true);
        socios = rd["socios"].as_array().cloned().unwrap_or_default();
        if !json {
            println!(
                "Receita ({}): {} — {}",
                rd["fonte"].as_str().unwrap_or(""),
                rd["razao_social"].as_str().unwrap_or(""),
                rd["situacao"].as_str().unwrap_or("situação não informada")
            );
        }
    }
    let r = chamar(app, "empresa_criar", json!({ "dados": dados })).await?;
    for s in &socios {
        let _ = chamar(
            app,
            "contato_salvar",
            json!({ "dados": { "empresa_id": r["id"], "nome": s["nome"], "cargo": s["qualificacao"] } }),
        )
        .await;
    }
    mostrar(json, &r, &|r| {
        println!(
            "Empresa {} cadastrada (id {})",
            r["codigo"].as_str().unwrap_or(""),
            r["id"]
        )
    });
    Ok(())
}

/// `eng op …`: lista, cria e move oportunidades.
pub async fn op(app: &App, acao: CmdOp, json: bool) -> Result<()> {
    conectar(app).await?;
    match acao {
        CmdOp::Listar => {
            let r = chamar(
                app,
                "oportunidade_listar",
                json!({ "filtro": { "abertas": true } }),
            )
            .await?;
            mostrar(json, &r, &|r| {
                imprimir(
                    r,
                    &[
                        Coluna::texto("Código", "codigo"),
                        Coluna::texto("Título", "titulo"),
                        Coluna::texto("Empresa", "empresa_nome"),
                        Coluna::texto("Estágio", "estagio"),
                        Coluna::dinheiro("Valor", "valor_estimado"),
                        Coluna::texto("Próx. ativ.", "proxima_atividade_em"),
                    ],
                )
            });
        }
        CmdOp::Novo {
            empresa,
            titulo,
            valor,
            servico,
            origem,
            origem_detalhe,
        } => {
            let valor = valor.map(|v| decimal_br(&v));
            let r = chamar(
                app,
                "oportunidade_criar",
                json!({ "dados": { "empresa_id": empresa, "titulo": titulo, "valor_estimado": valor, "servico_id": servico,
                                   "origem_comercial": origem, "origem_detalhe": origem_detalhe } }),
            )
            .await?;
            mostrar(json, &r, &|r| {
                println!("Oportunidade {} criada", r["codigo"].as_str().unwrap_or(""))
            });
        }
        CmdOp::Mover { id, estagio } => {
            let r = chamar(
                app,
                "oportunidade_mover",
                json!({ "id": id, "estagio": estagio }),
            )
            .await?;
            mostrar(json, &r, &|r| {
                println!(
                    "{} → {}",
                    r["codigo"].as_str().unwrap_or(""),
                    r["estagio"].as_str().unwrap_or("")
                )
            });
        }
    }
    Ok(())
}

/// `eng funil`: funil por estágio com o valor ponderado.
pub async fn funil(app: &App, json: bool) -> Result<()> {
    conectar(app).await?;
    let r = chamar(app, "funil", json!({})).await?;
    mostrar(json, &r, &|r| {
        println!(
            "{:<14} {:>5} {:>16} {:>16}",
            "Estágio", "Qtd", "Total", "Ponderado"
        );
        for c in r.as_array().into_iter().flatten() {
            println!(
                "{:<14} {:>5} {:>16} {:>16}",
                c["estagio"].as_str().unwrap_or(""),
                c["quantidade"].as_u64().unwrap_or(0),
                dinheiro(&c["total"]),
                dinheiro(&c["ponderado"])
            );
        }
    });
    Ok(())
}

/// `eng painel`: o painel do dia.
pub async fn painel(app: &App, json: bool) -> Result<()> {
    conectar(app).await?;
    let p = chamar(app, "painel_hoje", json!({})).await?;
    mostrar(json, &p, &|p| {
        let t = &p["totais"];
        println!("Painel de {}", p["hoje"].as_str().unwrap_or(""));
        println!(
            "Funil aberto {} (ponderado {}) · {} oportunidade(s) em aberto",
            dinheiro(&t["funil_aberto"]),
            dinheiro(&t["funil_ponderado"]),
            t["oportunidades_abertas"].as_u64().unwrap_or(0)
        );
        println!("\nAtividades pendentes:");
        for a in p["atividades"].as_array().into_iter().flatten() {
            println!(
                "  [ ] {} — {} ({})",
                a["data"].as_str().unwrap_or("").replace('T', " "),
                a["descricao"].as_str().unwrap_or(""),
                a["empresa_nome"].as_str().unwrap_or("")
            );
        }
        println!("\nFollow-ups vencendo:");
        for o in p["followups"].as_array().into_iter().flatten() {
            println!(
                "  {} {} — {}",
                o["codigo"].as_str().unwrap_or(""),
                o["titulo"].as_str().unwrap_or(""),
                o["proxima_atividade_em"].as_str().unwrap_or("")
            );
        }
        println!("\nE-mails de clientes para conferir:");
        for e in p["emails_pendentes"].as_array().into_iter().flatten() {
            println!(
                "  {} — {} ({})",
                e["recebido_em"].as_str().unwrap_or("").replace('T', " "),
                e["assunto"].as_str().unwrap_or(""),
                e["de"].as_str().unwrap_or("")
            );
        }
    });
    Ok(())
}

/// `eng busca …`: busca global.
pub async fn busca(app: &App, texto: Vec<String>, json: bool) -> Result<()> {
    conectar(app).await?;
    let r = chamar(app, "busca_global", json!({ "texto": texto.join(" ") })).await?;
    mostrar(json, &r, &|r| {
        imprimir(
            r,
            &[
                Coluna::texto("Tipo", "tipo"),
                Coluna::texto("Id", "id"),
                Coluna::texto("Título", "titulo"),
                Coluna::texto("Detalhe", "subtitulo"),
            ],
        )
    });
    Ok(())
}

/// `eng cnpj …`: consulta um CNPJ na base da Receita.
pub async fn cnpj(app: &App, cnpj: String, json: bool) -> Result<()> {
    conectar(app).await?;
    let r = chamar(app, "cnpj_consultar", json!({ "cnpj": cnpj })).await?;
    mostrar(json, &r, &|r| {
        let d = &r["dados"];
        let t = |k: &str| d[k].as_str().unwrap_or("-").to_string();
        println!("{}  [{}]", t("razao_social"), t("situacao"));
        println!("Fantasia : {}", t("nome_fantasia"));
        println!(
            "Endereço : {} — {} · {}/{} · CEP {}",
            t("endereco"),
            t("bairro"),
            t("cidade"),
            t("uf"),
            t("cep")
        );
        println!("Atividade: {}", t("cnae"));
        println!(
            "Abertura : {} · {} · {}",
            t("data_abertura"),
            t("porte"),
            t("natureza_juridica")
        );
        println!("Contato  : {} · {}", t("telefone"), t("email"));
        for s in d["socios"].as_array().into_iter().flatten() {
            println!(
                "Sócio    : {} ({})",
                s["nome"].as_str().unwrap_or(""),
                s["qualificacao"].as_str().unwrap_or("")
            );
        }
        println!("Fonte    : {}", t("fonte"));
        if let Some(e) = r["empresa_existente"].as_object() {
            println!(
                "Já cadastrada no Eng: {} (id {})",
                e["nome"].as_str().unwrap_or(""),
                e["id"]
            );
        }
    });
    Ok(())
}

/// `eng importar …`: importa empresas de um CSV (UTF-8 ou Windows-1252).
pub async fn importar(app: &App, arquivo: String, json: bool) -> Result<()> {
    conectar(app).await?;
    let bytes = std::fs::read(&arquivo).with_context(|| format!("lendo {arquivo}"))?;
    let csv = match String::from_utf8(bytes.clone()) {
        Ok(s) => s,
        // CSV do Excel em Windows-1252: converte byte a byte (Latin-1 cobre os acentos)
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    };
    let r = chamar(app, "importar_empresas", json!({ "csv": csv })).await?;
    mostrar(json, &r, &|r| {
        println!(
            "Importadas: {} · já existiam: {}",
            r["importadas"], r["ignoradas"]
        );
        for e in r["erros"].as_array().into_iter().flatten() {
            println!("  {}", e.as_str().unwrap_or(""));
        }
    });
    Ok(())
}
