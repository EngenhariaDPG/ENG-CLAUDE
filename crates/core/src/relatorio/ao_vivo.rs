//! [F26-R06] O teste ao vivo das fontes: com a opção marcada, o relatório consulta agora cada fonte da internet que o
//! Eng CRM usa, para uma empresa de teste (a CEMIG, ou o CNPJ digitado), sem gravar Raio-X, lead nem empresa. Cada
//! teste tem um prazo; o que passa do prazo vira falha com o motivo.
//!
//! | Teste | O quê |
//! | --- | --- |
//! | Fontes do Raio-X | `dossie::coletar` inteiro para a empresa de teste: um item por fonte |
//! | Busca na internet | o site da empresa e o buscador (o pesquisador das campanhas) |
//! | Receita e CNO | o mês mais novo da base do CNPJ e a versão do `cno.zip`, sem baixar |
//! | Bases públicas | o arquivo mais novo de cada base no portal de origem, sem baixar |
//! | Licitações, radar, mapa, endereços e IA | uma consulta pequena de cada |
//!
//! O CNES guarda os estabelecimentos do município da empresa no cache dele (é como o Raio-X funciona); nada mais é
//! gravado.

use super::repositorio::{EmpresaDeTeste, Relatorios};
use super::uso::nome_da_fonte;
use super::{item, sem_identificacao, ItemRelatorio};
use eng_plataforma::erro::Resultado;
use eng_plataforma::tarefa::Trabalho;
use eng_prospeccao::{dossie, editais, pesquisa, radar};
use eng_sistema::config::Config;
use eng_sistema::db::Db;
use eng_sistema::ia::Ia;
use std::future::Future;
use std::time::{Duration, Instant};

/// A empresa de teste padrão: a CEMIG (Belo Horizonte/MG), com licitações, financiamentos, processos e licenças.
pub const CNPJ_PADRAO: &str = "17155730000164";
/// Prazo de cada teste simples.
const PRAZO: Duration = Duration::from_secs(60);
/// Prazo das fontes do Raio-X juntas.
const PRAZO_DOSSIE: Duration = Duration::from_secs(300);
/// Prazo da busca na internet.
const PRAZO_BUSCA: Duration = Duration::from_secs(180);

/// Roda um teste com prazo e mede o tempo. O erro e o prazo estourado viram texto.
async fn medir<T>(prazo: Duration, f: impl Future<Output = Resultado<T>>) -> (Result<T, String>, f64) {
    let inicio = Instant::now();
    let r = match tokio::time::timeout(prazo, f).await {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(e)) => Err(sem_identificacao(&e.to_string())),
        Err(_) => Err(format!("passou de {} s sem resposta", prazo.as_secs())),
    };
    (r, inicio.elapsed().as_secs_f64())
}

/// O item de um teste simples: ok com a frase, ou falha com o erro.
fn item_teste(nome: &str, r: Result<String, String>, segundos: f64) -> ItemRelatorio {
    match r {
        Ok(frase) => item(nome, "ok", frase, format!("{segundos:.1} s")),
        Err(e) => item(nome, "falha", "não respondeu", format!("{e} ({segundos:.1} s)")),
    }
}

/// O CNPJ só com os algarismos; o padrão quando vazio ou inválido.
pub fn cnpj_de_teste(digitado: Option<&str>) -> String {
    let d: String = digitado.unwrap_or("").chars().filter(char::is_ascii_digit).collect();
    if d.len() == 14 {
        d
    } else {
        CNPJ_PADRAO.into()
    }
}

/// Os alvos do dossiê e da busca. A empresa vem da base da Receita; sem ela, os dados fixos da CEMIG.
fn alvos(cnpj: &str, e: Option<EmpresaDeTeste>, cfg: &Config) -> (dossie::Alvo, pesquisa::Alvo) {
    let e = e.unwrap_or_else(|| EmpresaDeTeste {
        razao_social: "COMPANHIA ENERGETICA DE MINAS GERAIS-CEMIG".into(),
        nome_fantasia: Some("CEMIG".into()),
        cidade: Some("Belo Horizonte".into()),
        uf: Some("MG".into()),
        cnae: None,
        endereco: Some("Avenida Barbacena 1200".into()),
        bairro: Some("Santo Agostinho".into()),
        cep: Some("30190924".into()),
    });
    let nome = e.nome_fantasia.clone().filter(|n| !n.trim().is_empty()).unwrap_or(e.razao_social.clone());
    let d = dossie::Alvo {
        nome: nome.clone(),
        razao_social: e.razao_social.clone(),
        cnpj: Some(cnpj.into()),
        cidade: e.cidade.clone(),
        uf: e.uf.clone(),
        cnae: e.cnae,
        endereco: e.endereco.clone(),
        bairro: e.bairro.clone(),
        cep: e.cep.clone(),
        transparencia_chave: Some(cfg.validacao.transparencia_chave.clone()).filter(|k| !k.trim().is_empty()),
        ..Default::default()
    };
    let p = pesquisa::Alvo {
        razao_social: e.razao_social,
        nome_fantasia: e.nome_fantasia,
        cidade: e.cidade,
        uf: e.uf,
        cnpj: cnpj.into(),
        ..Default::default()
    };
    (d, p)
}

/// O detalhe sem o nome da empresa de teste quando ela é a do CNPJ digitado (pode ser um cliente): o nome vira
/// "[empresa de teste]". A CEMIG, padrão, fica como está.
pub fn sem_o_nome(texto: &str, alvo: &dossie::Alvo) -> String {
    let mut t = sem_identificacao(texto);
    if alvo.cnpj.as_deref() != Some(CNPJ_PADRAO) {
        for nome in [&alvo.razao_social, &alvo.nome] {
            if nome.trim().len() >= 3 {
                t = substituir_sem_caixa(&t, nome.trim(), "[empresa de teste]");
            }
        }
    }
    t
}

/// Troca `de` por `para` sem olhar maiúsculas e minúsculas.
fn substituir_sem_caixa(texto: &str, de: &str, para: &str) -> String {
    let (baixo, de_baixo) = (texto.to_lowercase(), de.to_lowercase());
    // a troca só é segura quando minúsculas não mudam o tamanho do texto (sem letras especiais)
    if baixo.len() != texto.len() {
        return texto.replace(de, para);
    }
    let mut saida = String::new();
    let mut resto = 0;
    for (i, _) in baixo.match_indices(&de_baixo) {
        if i >= resto {
            saida.push_str(&texto[resto..i]);
            saida.push_str(para);
            resto = i + de.len();
        }
    }
    saida.push_str(&texto[resto..]);
    saida
}

/// O estado de uma consulta do dossiê: falhou é falha, bloqueado é atenção, o resto informa.
fn estado_da_consulta(situacao: &str) -> &'static str {
    match situacao {
        "ok" => "ok",
        "falhou" => "falha",
        "bloqueado" => "atencao",
        _ => "info",
    }
}

/// [F26-R06] Os itens do teste ao vivo.
pub async fn itens_ao_vivo(db: &Db, cfg: &Config, ia: &Ia, cnpj: Option<&str>, t: &Trabalho) -> Vec<ItemRelatorio> {
    let cnpj = cnpj_de_teste(cnpj);
    let empresa = Relatorios::empresa_de_teste(db, &cnpj).await.ok().flatten();
    let na_receita = empresa.is_some();
    let (alvo, alvo_busca) = alvos(&cnpj, empresa, cfg);
    let mut v = vec![item(
        "Empresa de teste",
        "info",
        if cnpj == CNPJ_PADRAO { "CEMIG (padrão)".to_string() } else { "o CNPJ digitado".to_string() },
        if na_receita { "achada na base da Receita" } else { "fora da base da Receita: dados fixos" },
    )];
    t.texto("Teste ao vivo: as fontes do Raio-X");
    v.extend(itens_do_raio_x(db, cfg, &alvo, &alvo_busca, t).await);
    t.texto("Teste ao vivo: a Receita, o CNO e as bases públicas");
    v.extend(itens_das_origens(db, cfg).await);
    t.texto("Teste ao vivo: licitações, radar, endereços, mapa e IA");
    v.extend(itens_dos_servicos(db, cfg, ia).await);
    v
}

/// As fontes do Raio-X (o dossiê inteiro) e a busca na internet, com o mesmo pesquisador das campanhas.
async fn itens_do_raio_x(
    db: &Db,
    cfg: &Config,
    alvo: &dossie::Alvo,
    alvo_busca: &pesquisa::Alvo,
    t: &Trabalho,
) -> Vec<ItemRelatorio> {
    let mut p = match pesquisa::Pesquisador::new(&cfg.campanhas) {
        Ok(p) => p,
        Err(e) => {
            return vec![item("Pesquisador (navegador e internet)", "falha", "não abriu", sem_identificacao(&e.to_string()))]
        }
    };
    let mut v = Vec::new();
    let (r, s) = medir(PRAZO_DOSSIE, dossie::coletar(db, &mut p, alvo, t)).await;
    match r {
        Ok(x) => {
            v.push(item(
                "Fontes do Raio-X (todas)",
                "info",
                format!("{} consultas, {} evidências", x.consultas.len(), x.evidencias.len()),
                format!("{s:.0} s"),
            ));
            v.extend(x.consultas.iter().map(|c| {
                item(
                    format!("Ao vivo: {}", nome_da_fonte(&c.fonte)),
                    estado_da_consulta(&c.situacao),
                    c.situacao.clone(),
                    sem_o_nome(&c.detalhe, alvo),
                )
            }));
        }
        Err(e) => v.push(item("Fontes do Raio-X (todas)", "falha", "não terminou", e)),
    }
    t.texto("Teste ao vivo: a busca na internet");
    let (r, s) = medir(PRAZO_BUSCA, async { Ok(p.pesquisar(db, alvo_busca).await) }).await;
    v.push(match r {
        Ok(c) => {
            let site = c.fontes.iter().filter(|f| f.tipo == "site").count();
            let busca = c.fontes.iter().filter(|f| f.tipo != "site").count();
            item(
                "Busca na internet (site e buscador)",
                if c.busca_bloqueada || c.fontes.is_empty() { "falha" } else if c.site.is_none() { "atencao" } else { "ok" },
                format!("site {}; {site} página(s) do site; {busca} da busca", if c.site.is_some() { "achado" } else { "não achado" }),
                format!(
                    "{}{}{s:.0} s",
                    if c.busca_bloqueada { "o buscador pediu verificação (captcha); " } else { "" },
                    c.avisos.iter().map(|a| sem_o_nome(a, alvo) + "; ").collect::<String>()
                ),
            )
        }
        Err(e) => item("Busca na internet (site e buscador)", "falha", "não terminou", e),
    });
    p.fechar().await;
    v
}

/// A Receita, o CNO e as bases públicas: o arquivo mais novo de cada origem, sem baixar.
async fn itens_das_origens(db: &Db, cfg: &Config) -> Vec<ItemRelatorio> {
    let mut v = Vec::new();
    let importado = Relatorios::receita_por_uf(db).await.unwrap_or_default();
    let (r, s) = medir(PRAZO, async {
        let meses = eng_prospeccao::receita::Remoto::new(&cfg.receita)?.meses().await?;
        Ok(meses.into_iter().max())
    })
    .await;
    v.push(match r {
        Ok(Some(mes)) => {
            let velho = importado.iter().any(|u| u.mes < mes);
            item(
                "Receita: mês mais novo no servidor",
                if velho { "atencao" } else { "ok" },
                mes,
                if velho { format!("a base importada é de um mês anterior; reimporte ({s:.1} s)") } else { format!("{s:.1} s") },
            )
        }
        Ok(None) => item("Receita: mês mais novo no servidor", "falha", "nenhum mês na listagem", format!("{s:.1} s")),
        Err(e) => item("Receita: mês mais novo no servidor", "falha", "não respondeu", format!("{e} ({s:.1} s)")),
    });
    let (r, s) = medir(PRAZO, eng_cno::sondar(&eng_cno::url(&cfg.receita.token))).await;
    v.push(item_teste(
        "CNO: arquivo das obras na Receita",
        r.map(|(versao, bytes)| {
            format!(
                "{}, {}",
                versao.unwrap_or_else(|| "sem data".into()),
                if bytes > 0 { super::tamanho(bytes as i64) } else { "tamanho não informado".into() }
            )
        }),
        s,
    ));
    let ufs: Vec<String> = importado.iter().map(|u| u.uf.clone()).collect();
    for (fonte, nome) in dossie::bases::conhecidas() {
        let (r, s) = medir(PRAZO, dossie::bases::sondagem::sondar(fonte, &ufs)).await;
        v.push(item_teste(&format!("Portal: {nome}"), r, s));
    }
    v
}

/// Licitações, radar, endereços, mapa e IA.
async fn itens_dos_servicos(db: &Db, cfg: &Config, ia: &Ia) -> Vec<ItemRelatorio> {
    let mut v = Vec::new();
    let (r, s) = medir(PRAZO, editais::sondar(db)).await;
    v.push(item_teste("Licitações abertas (PNCP)", r, s));
    let (r, s) = medir(PRAZO, radar::sondar_feeds(db, 3)).await;
    match r {
        Ok(feeds) if feeds.is_empty() => v.push(item("Radar de notícias", "info", "nenhuma busca cadastrada", "")),
        // o texto da busca pode ter o nome de um cliente: só o número da busca aparece
        Ok(feeds) => v.extend(feeds.into_iter().enumerate().map(|(k, (_, r))| {
            item_teste(&format!("Radar: busca {}", k + 1), r.map(|n| format!("{n} notícia(s) no feed")), s)
        })),
        Err(e) => v.push(item("Radar de notícias", "falha", "não respondeu", e)),
    }
    let (r, s) = medir(PRAZO, async {
        let http = eng_geo::cliente_http("Eng CRM")?;
        let e = eng_geo::Endereco {
            logradouro: Some("Rua Halfeld"),
            cidade: Some("Juiz de Fora"),
            uf: Some("MG"),
            bairro: None,
            cep: None,
        };
        Ok(eng_geo::localizar(&http, &e).await?)
    })
    .await;
    v.push(item_teste(
        "Localização de endereços (OpenStreetMap)",
        r.and_then(|p| p.map(|_| "achou a Rua Halfeld em Juiz de Fora".to_string()).ok_or_else(|| "não achou a Rua Halfeld".to_string())),
        s,
    ));
    for (nome, url) in [
        ("Mapa: OpenStreetMap", "https://tile.openstreetmap.org/1/0/0.png"),
        ("Mapa: satélite (Esri)", "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/1/0/0"),
    ] {
        let (r, s) = medir(PRAZO, async {
            Ok(if dossie::bases::comum::existe(url).await { "o servidor responde".to_string() } else { String::new() })
        })
        .await;
        v.push(item_teste(nome, r.and_then(|f| if f.is_empty() { Err("não respondeu".into()) } else { Ok(f) }), s));
    }
    if eng_sistema::ia::disponivel(&cfg.ia) {
        let (r, s) = medir(Duration::from_secs(180), eng_prospeccao::fila::testar_ia(cfg, ia)).await;
        v.push(item_teste("IA local", r.map(|x| format!("respondeu a {:.1} tokens/s", x.tokens_por_segundo)), s));
    } else {
        v.push(item("IA local", "info", "não testada", "a IA não está instalada (veja Programa e computador)"));
    }
    v
}
