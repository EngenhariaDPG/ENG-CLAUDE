//! Componentes de terceiros que o instalador baixa na hora de instalar, sempre na versão
//! mais recente (ADR 0011): o PostgreSQL embutido e o motor de IA (llama.cpp).
//! O modelo de IA **não** entra aqui: é escolhido e baixado em Configurações → IA local.
//!
//! - PostgreSQL: a última versão *menor* do major em uso. O major só é escolhido numa
//!   instalação nova (o mais novo suportado até [`PG_MAJOR_MAXIMO`]); com dados já criados,
//!   fica o major dos dados — trocar de major exige `pg_upgrade` e nunca é automático.
//! - llama.cpp: a última release do GitHub (CPU, Vulkan e, com placa NVIDIA, CUDA).
//!
//! Sem internet ou com a fonte fora do ar, cai para uma versão conhecida; se nem assim der,
//! devolve erro e o Eng tenta de novo ao abrir (o banco) ou em Configurações (a IA).

use crate::config::ConfigIa;
use crate::ia;
use crate::servidor_postgres::pasta_base;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// Maior major do PostgreSQL testado com o Eng. Um major novo só entra depois de testado.
pub const PG_MAJOR_MAXIMO: u32 = 18;
/// Usado quando não dá para descobrir a versão mais nova (sem acesso à lista oficial).
const PG_CONHECIDAS: &[(&str, &str)] = &[
    (
        "18.6",
        "https://sbp.enterprisedb.com/getfile.jsp?fileid=1260609",
    ),
    (
        "17.11",
        "https://sbp.enterprisedb.com/getfile.jsp?fileid=1260616",
    ),
];
const URL_VERSOES_PG: &str = "https://www.postgresql.org/versions.json";
const URL_PAGINA_EDB: &str = "https://www.enterprisedb.com/download-postgresql-binaries";
/// Lista das releases (mais novas primeiro). Não usamos `releases/latest`: desde 2026 o llama.cpp
/// também publica versões `v0.x` sem os pacotes de Windows, e a "latest" pode ser uma delas.
const URL_LLAMA_RELEASES: &str =
    "https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=30";
/// Arquivo com a versão instalada, dentro da pasta do componente.
const MARCA: &str = "ENG_VERSAO.txt";

/// Pasta dos programas do Eng (onde ficam `Eng.exe`, os programas e `pgsql`).
pub fn pasta_programa() -> PathBuf {
    eng_protocolo::pasta_programa()
}

fn versao_instalada(pasta: &Path) -> Option<String> {
    std::fs::read_to_string(pasta.join(MARCA))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Componentes de terceiros instalados (versões)
#[derive(Debug, Clone, Serialize, TS)]
pub struct Situacao {
    /// Versão do PostgreSQL embutido.
    pub postgres: Option<String>,
    /// Variantes do llama.cpp instaladas e a versão de cada.
    pub llama: Vec<(String, Option<String>)>,
}

/// Quais componentes estão instalados.
pub fn situacao() -> Situacao {
    Situacao {
        postgres: versao_instalada(&pasta_programa().join("pgsql")),
        llama: ["cpu", "vulkan", "cuda"]
            .iter()
            .map(|b| (b.to_string(), versao_instalada(&ia::pasta_llama(b))))
            .collect(),
    }
}

// ===================================================================== PostgreSQL

/// Major dos dados já criados (`pg-dados/PG_VERSION`), se houver.
fn pg_major_dos_dados() -> Option<u32> {
    std::fs::read_to_string(pasta_base().join("pg-dados").join("PG_VERSION"))
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// Versão a instalar a partir de `versions.json`: a menor mais nova do major pedido, ou do
/// major suportado mais novo até o máximo testado.
fn escolher_pg(versoes: &Value, major_fixo: Option<u32>) -> Option<String> {
    let lista = versoes.as_array()?;
    let mut melhor: Option<(u32, String)> = None;
    for v in lista {
        let Some(major) = v["major"].as_str().and_then(|m| m.parse::<u32>().ok()) else {
            continue;
        };
        let menor = v["latestMinor"]
            .as_str()
            .map(String::from)
            .or_else(|| v["latestMinor"].as_u64().map(|n| n.to_string()));
        let Some(menor) = menor else { continue };
        let serve = match major_fixo {
            Some(m) => major == m,
            None => major <= PG_MAJOR_MAXIMO && v["supported"].as_bool().unwrap_or(false),
        };
        if serve && melhor.as_ref().is_none_or(|(m, _)| major > *m) {
            melhor = Some((major, format!("{major}.{menor}")));
        }
    }
    melhor.map(|(_, v)| v)
}

/// Link do ZIP de binários para Windows na página da EnterpriseDB (os links são por número
/// de arquivo, então é preciso ler a página).
fn link_na_pagina_edb(html: &str, versao: &str) -> Option<String> {
    // a tabela tem a versão e, logo depois, os links de cada sistema; o de Windows x86-64
    // é o primeiro "getfile.jsp?fileid=" depois da versão
    let i = html.find(&format!(">{versao}<"))?;
    let resto = &html[i..];
    let j = resto.find("getfile.jsp?fileid=")?;
    let num: String = resto[j + "getfile.jsp?fileid=".len()..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    (!num.is_empty()).then(|| format!("https://sbp.enterprisedb.com/getfile.jsp?fileid={num}"))
}

async fn obter_texto(url: &str) -> Option<String> {
    let r = ia::http().ok()?.get(url).send().await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    r.text().await.ok()
}

/// Versão e links candidatos (na ordem de tentativa).
async fn resolver_pg(major_fixo: Option<u32>) -> (String, Vec<String>) {
    let versao = match obter_texto(URL_VERSOES_PG)
        .await
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| escolher_pg(&v, major_fixo))
    {
        Some(v) => v,
        None => {
            let conhecida = PG_CONHECIDAS
                .iter()
                .find(|(v, _)| major_fixo.is_none_or(|m| v.starts_with(&format!("{m}."))))
                .map(|(v, _)| v.to_string());
            match conhecida {
                Some(v) => v,
                None => return (String::new(), vec![]),
            }
        }
    };
    let mut urls = vec![format!(
        "https://get.enterprisedb.com/postgresql/postgresql-{versao}-1-windows-x64-binaries.zip"
    )];
    if let Some(u) = obter_texto(URL_PAGINA_EDB)
        .await
        .and_then(|h| link_na_pagina_edb(&h, &versao))
    {
        urls.push(u);
    }
    for (v, u) in PG_CONHECIDAS {
        if *v == versao {
            urls.push(u.to_string());
        }
    }
    (versao, urls)
}

/// Pastas do ZIP da EnterpriseDB que o Eng usa (o resto — pgAdmin, StackBuilder,
/// documentação, headers, símbolos — fica de fora).
fn entra_no_pg(nome: &str) -> Option<String> {
    let rel = nome.strip_prefix("pgsql/")?;
    let ok = rel.starts_with("bin/") || rel.starts_with("lib/") || rel.starts_with("share/");
    let fora = rel.starts_with("share/doc/") || rel.ends_with(".lib") || rel.contains("/pgxs/");
    (ok && !fora).then(|| rel.to_string())
}

fn extrair_pg(zip: &Path, destino: &Path) -> Resultado<u64> {
    let f = std::fs::File::open(zip)?;
    let mut z = zip::ZipArchive::new(f)
        .map_err(|e| Erro::Io(format!("ZIP do PostgreSQL inválido: {e}")))?;
    let mut n = 0;
    for i in 0..z.len() {
        let mut e = z
            .by_index(i)
            .map_err(|e| Erro::Io(format!("ZIP do PostgreSQL inválido: {e}")))?;
        let Some(rel) = e
            .enclosed_name()
            .and_then(|p| entra_no_pg(&p.to_string_lossy().replace('\\', "/")))
        else {
            continue;
        };
        let alvo = destino.join(rel);
        if e.is_dir() {
            std::fs::create_dir_all(&alvo)?;
            continue;
        }
        if let Some(p) = alvo.parent() {
            std::fs::create_dir_all(p)?;
        }
        let mut saida = std::fs::File::create(&alvo)?;
        std::io::copy(&mut e, &mut saida)?;
        n += 1;
    }
    let postgres = destino.join("bin").join(if cfg!(windows) {
        "postgres.exe"
    } else {
        "postgres"
    });
    if !postgres.is_file() && !destino.join("bin").join("postgres.exe").is_file() {
        return Err(Erro::Regra(
            "O pacote baixado não tem o servidor do PostgreSQL (bin/postgres.exe)".into(),
        ));
    }
    Ok(n)
}

/// Baixa e instala (ou atualiza) o PostgreSQL embutido em `<pasta do Eng>\pgsql`.
/// Devolve a versão instalada. Precisa do banco desligado.
pub async fn instalar_postgres(tarefa: &Trabalho) -> Resultado<String> {
    let destino = pasta_programa().join("pgsql");
    let major = pg_major_dos_dados();
    tarefa.etapa("Procurando a versão mais nova do PostgreSQL", 0, "bytes");
    let (versao, urls) = resolver_pg(major).await;
    if versao.is_empty() {
        return Err(Erro::Regra(format!(
            "Não achei uma versão do PostgreSQL {} para baixar",
            major.map_or(String::new(), |m| m.to_string())
        )));
    }
    if versao_instalada(&destino).as_deref() == Some(versao.as_str()) {
        return Ok(versao);
    }
    if crate::servidor_postgres::porta_aberta(crate::servidor_postgres::porta_padrao()).await {
        return Err(Erro::Regra(
            "O banco de dados está ligado: feche o Eng antes de atualizar o PostgreSQL".into(),
        ));
    }
    let downloads = pasta_base().join("downloads");
    let zip = downloads.join(format!("postgresql-{versao}-windows-x64.zip"));
    crate::disco::exigir(&pasta_base(), 1_200_000_000, "baixar o PostgreSQL")?;
    let mut ultimo_erro = None;
    for url in &urls {
        let total = ia::tamanho_remoto(url).await.unwrap_or(0);
        tarefa.etapa(format!("Baixando o PostgreSQL {versao}"), total, "bytes");
        match ia::baixar(url, &zip, tarefa).await {
            Ok(()) => {
                ultimo_erro = None;
                break;
            }
            Err(e) => {
                tracing::warn!("PostgreSQL de {url}: {e}");
                let _ = std::fs::remove_file(zip.with_extension("parcial"));
                ultimo_erro = Some(e);
            }
        }
    }
    if let Some(e) = ultimo_erro {
        return Err(e);
    }
    tarefa.etapa(format!("Instalando o PostgreSQL {versao}"), 0, "arquivos");
    // extrai ao lado e só troca no fim: uma falha no meio não estraga o que já funcionava
    let novo = destino.with_extension("novo");
    let velho = destino.with_extension("velho");
    let _ = std::fs::remove_dir_all(&novo);
    let (z, n) = (zip.clone(), novo.clone());
    tokio::task::spawn_blocking(move || extrair_pg(&z, &n))
        .await
        .map_err(|e| Erro::Io(e.to_string()))??;
    std::fs::write(novo.join(MARCA), &versao)?;
    let _ = std::fs::remove_dir_all(&velho);
    if destino.exists() {
        std::fs::rename(&destino, &velho)?;
    }
    std::fs::rename(&novo, &destino)?;
    let _ = std::fs::remove_dir_all(&velho);
    let _ = std::fs::remove_file(&zip);
    Ok(versao)
}

// ===================================================================== llama.cpp

/// Arquivos da release para cada backend: (backend, [nomes]).
fn escolher_llama(
    assets: &[String],
    cuda: bool,
    windows: bool,
) -> Vec<(&'static str, Vec<String>)> {
    let achar = |f: &dyn Fn(&str) -> bool| assets.iter().find(|a| f(a)).cloned();
    let mut v = vec![];
    if !windows {
        if let Some(a) =
            achar(&|a| a.ends_with("-bin-ubuntu-x64.tar.gz") || a.ends_with("-bin-ubuntu-x64.zip"))
        {
            v.push(("cpu", vec![a]));
        }
        return v;
    }
    if let Some(a) = achar(&|a| a.ends_with("-bin-win-cpu-x64.zip")) {
        v.push(("cpu", vec![a]));
    }
    if let Some(a) = achar(&|a| a.ends_with("-bin-win-vulkan-x64.zip")) {
        v.push(("vulkan", vec![a]));
    }
    if cuda {
        // a versão do CUDA muda (12.4, 13.x...): pega a mais nova que tiver o par llama + cudart
        let mut llamas: Vec<&String> = assets
            .iter()
            .filter(|a| {
                a.contains("-bin-win-cuda-") && a.ends_with("-x64.zip") && a.starts_with("llama-")
            })
            .collect();
        llamas.sort();
        for l in llamas.into_iter().rev() {
            let sufixo = &l[l.find("-bin-win-cuda-").unwrap_or(0)..];
            let cudart = format!("cudart-llama{sufixo}");
            if assets.contains(&cudart) {
                v.push(("cuda", vec![l.clone(), cudart]));
                break;
            }
        }
    }
    v
}

/// Da lista de releases (mais novas primeiro), a primeira que tem o pacote principal deste
/// sistema (no Windows, o de CPU, que traz o `llama-server`). As builds `bNNNNN` (com os pacotes)
/// saem marcadas como pré-lançamento e as `v0.x` como estáveis sem pacotes, então só rascunhos são pulados.
fn escolher_release_llama(
    lista: &Value,
    cuda: bool,
    windows: bool,
) -> Option<(String, Vec<String>)> {
    for r in lista.as_array()? {
        if r["draft"].as_bool().unwrap_or(false) {
            continue;
        }
        let Some(tag) = r["tag_name"].as_str() else {
            continue;
        };
        let assets: Vec<String> = r["assets"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x["name"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        if escolher_llama(&assets, cuda, windows)
            .iter()
            .any(|(b, _)| *b == "cpu")
        {
            return Some((tag.to_string(), assets));
        }
    }
    None
}

/// Tem placa NVIDIA (para decidir se baixa a versão CUDA)?
async fn tem_nvidia() -> bool {
    ia::detectar_hardware()
        .await
        .gpus
        .iter()
        .any(|g| g.fabricante == "nvidia")
}

/// Baixa e instala (ou atualiza) o motor de IA. `cuda`: `None` = só se houver placa NVIDIA.
/// Devolve a versão (tag da release). Não mexe nos modelos.
pub async fn instalar_motor_ia(
    cfg: &ConfigIa,
    cuda: Option<bool>,
    tarefa: &Trabalho,
) -> Resultado<String> {
    let cuda = match cuda {
        Some(c) => c,
        None => tem_nvidia().await,
    };
    tarefa.etapa("Procurando a versão mais nova do llama.cpp", 0, "bytes");
    // release mais nova que tenha o pacote deste sistema; sem acesso, a versão conhecida da configuração
    let lista = obter_texto(URL_LLAMA_RELEASES)
        .await
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let (tag, assets): (String, Vec<String>) =
        match lista.and_then(|j| escolher_release_llama(&j, cuda, cfg!(windows))) {
            Some(r) => r,
            None => {
                let v = cfg.versao_llama.clone();
                let assets = vec![
                    format!("llama-{v}-bin-win-cpu-x64.zip"),
                    format!("llama-{v}-bin-win-vulkan-x64.zip"),
                    format!("llama-{v}-bin-win-cuda-12.4-x64.zip"),
                    "cudart-llama-bin-win-cuda-12.4-x64.zip".to_string(),
                    format!("llama-{v}-bin-ubuntu-x64.tar.gz"),
                ];
                (v, assets)
            }
        };
    let base = cfg.url_llama.trim_end_matches('/');
    let escolha = escolher_llama(&assets, cuda, cfg!(windows));
    if escolha.is_empty() {
        return Err(Erro::Regra(format!(
            "A release {tag} do llama.cpp não tem pacote para este sistema"
        )));
    }
    let downloads = pasta_base().join("downloads");
    for (backend, arquivos) in escolha {
        let destino = ia::pasta_llama(backend);
        if versao_instalada(&destino).as_deref() == Some(tag.as_str()) {
            continue;
        }
        // pasta nova ao lado; troca só com tudo baixado e extraído
        let novo = destino.with_extension("novo");
        let _ = std::fs::remove_dir_all(&novo);
        for a in &arquivos {
            let url = format!("{base}/{tag}/{a}");
            let arq = downloads.join(a);
            let total = ia::tamanho_remoto(&url).await.unwrap_or(0);
            tarefa.etapa(
                format!("Baixando o llama.cpp {tag} ({backend})"),
                total,
                "bytes",
            );
            ia::baixar(&url, &arq, tarefa).await?;
            let (z, n) = (arq.clone(), novo.clone());
            tokio::task::spawn_blocking(move || ia::extrair(&z, &n))
                .await
                .map_err(|e| Erro::Io(e.to_string()))??;
            let _ = std::fs::remove_file(&arq);
        }
        std::fs::write(novo.join(MARCA), &tag)?;
        let _ = std::fs::remove_dir_all(&destino);
        std::fs::rename(&novo, &destino)?;
        #[cfg(unix)]
        if let Some(p) = ia::executavel_instalado(backend) {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755));
        }
    }
    Ok(tag)
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn escolhe_a_menor_mais_nova_do_major() {
        let v = json!([
            {"major": "16", "latestMinor": "15", "supported": true},
            {"major": "17", "latestMinor": "11", "supported": true},
            {"major": "18", "latestMinor": "6", "supported": true},
            {"major": "19", "latestMinor": "0", "supported": true},
            {"major": "13", "latestMinor": "23", "supported": false}
        ]);
        // instalação nova: o mais novo até o máximo testado (19 ainda não)
        assert_eq!(escolher_pg(&v, None).as_deref(), Some("18.6"));
        // dados criados no 17: continua no 17, na menor mais nova
        assert_eq!(escolher_pg(&v, Some(17)).as_deref(), Some("17.11"));
        assert_eq!(escolher_pg(&v, Some(12)), None);
    }

    #[test]
    fn acha_o_link_do_windows_na_pagina_da_edb() {
        let html = r#"<tr><td>18.6</td><td><a href="https://sbp.enterprisedb.com/getfile.jsp?fileid=1260609">x</a></td>
            <td><a href="https://sbp.enterprisedb.com/getfile.jsp?fileid=1260610">mac</a></td></tr>
            <tr><td>17.11</td><td><a href="https://sbp.enterprisedb.com/getfile.jsp?fileid=1260616">x</a></td></tr>"#;
        assert_eq!(
            link_na_pagina_edb(html, "17.11").as_deref(),
            Some("https://sbp.enterprisedb.com/getfile.jsp?fileid=1260616")
        );
        assert_eq!(
            link_na_pagina_edb(html, "18.6").as_deref(),
            Some("https://sbp.enterprisedb.com/getfile.jsp?fileid=1260609")
        );
        assert_eq!(link_na_pagina_edb(html, "16.15"), None);
    }

    #[test]
    fn so_extrai_o_que_o_eng_usa_do_pacote_do_postgres() {
        assert_eq!(
            entra_no_pg("pgsql/bin/postgres.exe").as_deref(),
            Some("bin/postgres.exe")
        );
        assert_eq!(
            entra_no_pg("pgsql/share/timezone/UTC").as_deref(),
            Some("share/timezone/UTC")
        );
        assert!(entra_no_pg("pgsql/pgAdmin 4/bin/pgAdmin4.exe").is_none());
        assert!(entra_no_pg("pgsql/StackBuilder/bin/stackbuilder.exe").is_none());
        assert!(entra_no_pg("pgsql/share/doc/postgresql/html/index.html").is_none());
        assert!(entra_no_pg("pgsql/lib/libpq.lib").is_none());
        assert!(entra_no_pg("pgsql/include/libpq-fe.h").is_none());
    }

    #[test]
    fn extrai_o_zip_filtrando_e_confere_o_servidor() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("eng-pgzip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("pg.zip");
        {
            let f = std::fs::File::create(&zip_path).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let o = zip::write::SimpleFileOptions::default();
            for (n, c) in [
                ("pgsql/bin/postgres.exe", "MZ"),
                ("pgsql/lib/plpgsql.dll", "MZ"),
                ("pgsql/pgAdmin 4/x.txt", "nao"),
            ] {
                z.start_file(n, o).unwrap();
                z.write_all(c.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        let destino = dir.join("pgsql");
        assert_eq!(extrair_pg(&zip_path, &destino).unwrap(), 2);
        assert!(destino.join("lib/plpgsql.dll").is_file());
        assert!(!destino.join("pgAdmin 4").exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn pula_release_sem_pacote_do_windows() {
        // como em out/2026: a "v0.7.0" não tem binários; a b11669, sim
        let lista = json!([
            {"tag_name": "v0.7.0", "draft": false, "prerelease": false,
             "assets": [{"name": "llama-v0.7.0-ui.tar.gz"}]},
            {"tag_name": "b11670", "draft": true,
             "assets": [{"name": "llama-b11670-bin-win-cpu-x64.zip"}]},
            {"tag_name": "b11669", "draft": false, "prerelease": true,
             "assets": [{"name": "llama-b11669-bin-win-cpu-x64.zip"},
                        {"name": "llama-b11669-bin-win-vulkan-x64.zip"},
                        {"name": "llama-b11669-bin-ubuntu-x64.tar.gz"}]},
            {"tag_name": "b11662", "assets": [{"name": "llama-b11662-bin-win-cpu-x64.zip"}]}
        ]);
        let (tag, assets) = escolher_release_llama(&lista, false, true).unwrap();
        assert_eq!(tag, "b11669");
        assert_eq!(assets.len(), 3);
        assert_eq!(
            escolher_release_llama(&lista, false, false).unwrap().0,
            "b11669"
        );
        assert!(escolher_release_llama(
            &json!([{"tag_name": "v0.7.0", "assets": []}]),
            false,
            true
        )
        .is_none());
    }

    #[test]
    fn escolhe_os_pacotes_do_llama_cpp_no_windows() {
        let assets: Vec<String> = [
            "llama-b9000-bin-win-cpu-x64.zip",
            "llama-b9000-bin-win-vulkan-x64.zip",
            "llama-b9000-bin-win-cuda-12.4-x64.zip",
            "llama-b9000-bin-win-cuda-13.1-x64.zip",
            "cudart-llama-bin-win-cuda-12.4-x64.zip",
            "cudart-llama-bin-win-cuda-13.1-x64.zip",
            "llama-b9000-bin-win-cpu-arm64.zip",
            "llama-b9000-bin-ubuntu-x64.tar.gz",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let e = escolher_llama(&assets, true, true);
        assert_eq!(e.len(), 3);
        assert_eq!(
            e[0],
            ("cpu", vec!["llama-b9000-bin-win-cpu-x64.zip".to_string()])
        );
        assert_eq!(
            e[1],
            (
                "vulkan",
                vec!["llama-b9000-bin-win-vulkan-x64.zip".to_string()]
            )
        );
        // CUDA: o par (llama + cudart) da versão mais nova
        assert_eq!(
            e[2].1,
            vec![
                "llama-b9000-bin-win-cuda-13.1-x64.zip",
                "cudart-llama-bin-win-cuda-13.1-x64.zip"
            ]
        );
        // sem placa NVIDIA, sem CUDA
        assert_eq!(escolher_llama(&assets, false, true).len(), 2);
        assert_eq!(
            escolher_llama(&assets, true, false),
            vec![("cpu", vec!["llama-b9000-bin-ubuntu-x64.tar.gz".to_string()])]
        );
    }
}
