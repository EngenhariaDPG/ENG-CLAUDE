//! Base sólida: backup diário com rodízio, atualização automática, pacote de
//! diagnóstico e o questionário de uso (o SQL dele em [`repositorio`]).

pub mod repositorio;

use crate::config::{Config, ConfigBackup};
use crate::db::{self, Db};
use crate::servidor_postgres as servidor_pg;
use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use repositorio::PesquisasDeUso;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use ts_rs::TS;

// ==================================================================== backup

/// Tabelas grandes que podem ser baixadas de novo (base da Receita e bases públicas do dossiê):
/// ficam fora do backup diário (só os dados; a estrutura vai).
pub const TABELAS_FORA_DO_BACKUP: &[&str] = &[
    "receita_estabelecimento",
    "receita_empresa",
    "receita_socio",
    "receita_importacao",
    "base_publica",
    "pgfn_divida",
    "sif_estabelecimento",
    "semad_licenca",
];

/// Prefixo dos backups automáticos (os manuais não são apagados pela rotação)
pub const PREFIXO_AUTO: &str = "auto-";

/// Um arquivo de backup na pasta de backups.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ArquivoBackup {
    /// Nome do arquivo.
    pub nome: String,
    /// Caminho completo.
    pub caminho: String,
    /// Tamanho em bytes.
    pub bytes: u64,
    /// Feito pelo backup automático.
    pub automatico: bool,
    /// Dia do backup (pelo nome do arquivo)
    pub data: Option<NaiveDate>,
}

/// Pasta dos backups (`<pasta dos arquivos>/backups`)
pub fn pasta_backups(cfg: &Config) -> PathBuf {
    cfg.pasta_arquivos().join("backups")
}

/// Data do nome `auto-eng-<banco>-AAAAMMDD-HHMMSS.sql`.
fn data_do_nome(nome: &str) -> Option<NaiveDate> {
    let semext = nome.strip_suffix(".sql")?;
    let partes: Vec<&str> = semext.rsplitn(3, '-').collect();
    // [HHMMSS, AAAAMMDD, resto]
    NaiveDate::parse_from_str(partes.get(1)?, "%Y%m%d").ok()
}

/// [F27-R03] A data e a hora do nome ("AAAAMMDDHHMMSS"), para ordenar os automáticos ("auto-…") junto dos manuais.
fn chave_de_data(nome: &str) -> String {
    let semext = nome.strip_suffix(".sql").unwrap_or(nome);
    let partes: Vec<&str> = semext.rsplitn(3, '-').collect();
    format!("{}{}", partes.get(1).unwrap_or(&""), partes.first().unwrap_or(&""))
}

/// Ordena do mais novo para o mais velho pela data do nome (antes, pelo nome: os automáticos, "auto-…", ficavam
/// depois dos manuais, "eng-…", e o supervisor mostrava um manual velho como o último backup).
fn ordenar_backups(v: &mut [ArquivoBackup]) {
    v.sort_by(|a, b| chave_de_data(&b.nome).cmp(&chave_de_data(&a.nome)).then(b.nome.cmp(&a.nome)));
}

/// Os backups da pasta, do mais novo para o mais velho.
pub fn listar_backups(cfg: &Config) -> Vec<ArquivoBackup> {
    let pasta = pasta_backups(cfg);
    let mut v: Vec<ArquivoBackup> = std::fs::read_dir(&pasta)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_name().to_string_lossy().ends_with(".sql"))
                .map(|e| {
                    let nome = e.file_name().to_string_lossy().to_string();
                    ArquivoBackup {
                        automatico: nome.starts_with(PREFIXO_AUTO),
                        data: data_do_nome(&nome),
                        bytes: e.metadata().map(|m| m.len()).unwrap_or(0),
                        caminho: e.path().display().to_string(),
                        nome,
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    ordenar_backups(&mut v);
    v
}

/// Quais backups automáticos apagar: mantém os `diarios` mais recentes (um por dia)
/// e o primeiro de cada um dos `mensais` meses anteriores.
pub fn escolher_para_apagar(nomes: &[String], regra: &ConfigBackup) -> Vec<String> {
    let mut autos: Vec<(NaiveDate, &String)> = nomes
        .iter()
        .filter(|n| n.starts_with(PREFIXO_AUTO))
        .filter_map(|n| data_do_nome(n).map(|d| (d, n)))
        .collect();
    autos.sort_by(|a, b| b.1.cmp(a.1)); // mais novos primeiro
    let mut manter: Vec<&String> = vec![];
    let mut dias: Vec<NaiveDate> = vec![];
    for (d, n) in &autos {
        if dias.len() < regra.manter_diarios && !dias.contains(d) {
            dias.push(*d);
            manter.push(n);
        }
    }
    // mensais: o mais antigo de cada mês fora dos diários
    let mut meses: Vec<(i32, u32)> = vec![];
    let mais_antigo_diario = dias.last().copied();
    let mut por_mes: Vec<(NaiveDate, &String)> = autos
        .iter()
        .filter(|(d, _)| mais_antigo_diario.map(|m| *d < m).unwrap_or(true))
        .map(|(d, n)| (*d, *n))
        .collect();
    por_mes.sort_by(|a, b| a.1.cmp(b.1)); // mais antigos primeiro dentro do mês
    let mut candidatos: Vec<(NaiveDate, &String)> = vec![];
    for (d, n) in por_mes {
        use chrono::Datelike;
        let k = (d.year(), d.month());
        if !meses.contains(&k) {
            meses.push(k);
            candidatos.push((d, n));
        }
    }
    candidatos.sort_by_key(|c| std::cmp::Reverse(c.0));
    for (_, n) in candidatos.into_iter().take(regra.manter_mensais) {
        manter.push(n);
    }
    autos
        .iter()
        .filter(|(_, n)| !manter.contains(n))
        .map(|(_, n)| (*n).clone())
        .collect()
}

/// Apaga os backups automáticos que saíram do rodízio. Devolve quantos apagou.
pub fn rodar_rodizio(cfg: &Config) -> usize {
    let pasta = pasta_backups(cfg);
    let nomes: Vec<String> = listar_backups(cfg).into_iter().map(|b| b.nome).collect();
    let mut n = 0;
    for nome in escolher_para_apagar(&nomes, &cfg.backup) {
        if std::fs::remove_file(pasta.join(&nome)).is_ok() {
            n += 1;
        }
    }
    n
}

/// Já existe backup automático de hoje?
pub fn tem_backup_hoje(cfg: &Config) -> bool {
    let h = db::hoje();
    listar_backups(cfg)
        .iter()
        .any(|b| b.automatico && b.data == Some(h))
}

// ================================================================ atualização

/// Manifesto publicado junto com cada versão (`versao.json`).
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
#[serde(default)]
pub struct Manifesto {
    /// Número da versão.
    pub versao: String,
    /// Data da versão.
    pub data: Option<String>,
    /// Anotações livres.
    pub notas: Option<String>,
    /// Endereço do instalador (Eng-x.y.z-setup.exe).
    pub url: String,
    /// SHA-256 do instalador (hexadecimal).
    pub sha256: String,
    /// Tamanho do instalador em bytes.
    pub tamanho: Option<u64>,
}

/// "1.3.0" > "1.2.10"?
pub fn versao_maior(nova: &str, atual: &str) -> bool {
    let partes = |v: &str| -> Vec<u64> {
        v.trim_start_matches('v')
            .split(['.', '-'])
            .take(3)
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    partes(nova) > partes(atual)
}

/// Baixa o manifesto da versão nova.
pub async fn buscar_manifesto(url: &str) -> Resultado<Manifesto> {
    if url.trim().is_empty() {
        return Err(Erro::Regra(
            "Endereço de atualização não configurado (Configurações → Atualização)".into(),
        ));
    }
    let r = crate::ia::http()?.get(url).send().await.map_err(|e| {
        Erro::Regra(format!(
            "Não consegui procurar atualização: {}",
            e.without_url()
        ))
    })?;
    if !r.status().is_success() {
        return Err(Erro::Regra(format!(
            "Servidor de atualização respondeu {}",
            r.status()
        )));
    }
    let m: Manifesto = r
        .json()
        .await
        .map_err(|e| Erro::Regra(format!("Manifesto de versão inválido: {e}")))?;
    if m.versao.is_empty() || m.url.is_empty() || m.sha256.len() != 64 {
        return Err(Erro::Regra(
            "Manifesto de versão incompleto (versão, url e sha256)".into(),
        ));
    }
    Ok(m)
}

/// SHA-256 de um arquivo (confere o instalador baixado)
pub fn sha256_arquivo(p: &Path) -> Resultado<String> {
    let mut f = std::fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Pasta onde o instalador novo é baixado.
pub fn pasta_atualizacao() -> PathBuf {
    crate::config::pasta_config().join("atualizacao")
}

/// Baixa o instalador e confere o SHA-256. Devolve o caminho do instalador pronto.
pub async fn baixar_atualizacao(m: &Manifesto, t: &Trabalho) -> Resultado<PathBuf> {
    let destino = pasta_atualizacao().join(format!("Eng-{}-setup.exe", m.versao));
    if destino.is_file() && sha256_arquivo(&destino)?.eq_ignore_ascii_case(&m.sha256) {
        return Ok(destino);
    }
    let total = match m.tamanho {
        Some(t) => t,
        None => crate::ia::tamanho_remoto(&m.url).await.unwrap_or(0),
    };
    t.etapa(format!("Baixando o Eng {}", m.versao), total, "bytes");
    crate::ia::baixar(&m.url, &destino, t).await?;
    t.etapa("Conferindo o arquivo (SHA-256)", 0, "");
    let h = sha256_arquivo(&destino)?;
    if !h.eq_ignore_ascii_case(&m.sha256) {
        let _ = std::fs::remove_file(&destino);
        return Err(Erro::Regra(
            "O arquivo baixado não confere (SHA-256 diferente). Nada foi instalado; tente de novo mais tarde.".into(),
        ));
    }
    Ok(destino)
}

/// Abre o instalador (o app deve fechar em seguida).
pub fn executar_instalador(p: &Path) -> Resultado<()> {
    if !p.is_file() {
        return Err(Erro::Regra(
            "Instalador não encontrado; baixe de novo".into(),
        ));
    }
    // /AUTO: o instalador entra em modo atualização, mostra só o progresso,
    // fecha este Eng com calma e o reabre no fim
    std::process::Command::new(p)
        .arg("/AUTO")
        .spawn()
        .map(|_| ())
        .map_err(|e| Erro::Regra(format!("Não consegui abrir o instalador: {e}")))
}

// ================================================================ diagnóstico

/// Config sem senhas.
pub fn config_sem_segredos(cfg: &Config) -> Value {
    let mut v = serde_json::to_value(cfg).unwrap_or(Value::Null);
    if let Some(c) = v.get_mut("conexao").and_then(|c| c.as_object_mut()) {
        if c.contains_key("senha") {
            c.insert("senha".into(), json!("***"));
        }
    }
    if let Some(c) = v.get_mut("email").and_then(|c| c.as_object_mut()) {
        c.insert("senha_app".into(), json!("***"));
    }
    if let Some(c) = v.get_mut("validacao").and_then(|c| c.as_object_mut()) {
        c.insert("maps_chave".into(), json!("***"));
    }
    v
}

fn adicionar_arquivo<W: Write + std::io::Seek>(
    z: &mut zip::ZipWriter<W>,
    nome: &str,
    caminho: &Path,
    limite: u64,
) -> Resultado<()> {
    let Ok(mut f) = std::fs::File::open(caminho) else {
        return Ok(());
    };
    let tam = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mut buf = vec![];
    if tam > limite {
        use std::io::Seek;
        f.seek(std::io::SeekFrom::Start(tam - limite))?;
    }
    f.read_to_end(&mut buf)?;
    let op = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    z.start_file(nome, op)
        .map_err(|e| Erro::Io(e.to_string()))?;
    z.write_all(&buf)?;
    Ok(())
}

/// Monta o .zip de diagnóstico: versão, configuração sem senhas, situação dos
/// processos e os logs dos últimos dias. Nada de dados de clientes.
pub fn gerar_diagnostico(cfg: &Config, situacao: &Value) -> Resultado<PathBuf> {
    let pasta = cfg.pasta_arquivos().join("diagnostico");
    std::fs::create_dir_all(&pasta)?;
    let arquivo = pasta.join(format!(
        "eng-diagnostico-{}.zip",
        db::agora().format("%Y%m%d-%H%M%S")
    ));
    let f = std::fs::File::create(&arquivo)?;
    let mut z = zip::ZipWriter::new(f);
    let op = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let info = json!({
        "versao": crate::VERSAO,
        "gerado_em": db::agora(),
        "sistema": std::env::consts::OS,
        "arquitetura": std::env::consts::ARCH,
        "situacao": situacao,
        "config": config_sem_segredos(cfg),
    });
    z.start_file("diagnostico.json", op)
        .map_err(|e| Erro::Io(e.to_string()))?;
    z.write_all(
        serde_json::to_string_pretty(&info)
            .unwrap_or_default()
            .as_bytes(),
    )?;
    // logs do app (últimos 7)
    let logs = crate::config::pasta_config().join("logs");
    let mut arquivos: Vec<PathBuf> = std::fs::read_dir(&logs)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "log"))
                .collect()
        })
        .unwrap_or_default();
    arquivos.sort();
    for p in arquivos.iter().rev().take(7) {
        let nome = format!(
            "logs/{}",
            p.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        );
        adicionar_arquivo(&mut z, &nome, p, 5 << 20)?;
    }
    // log do PostgreSQL embutido (final)
    adicionar_arquivo(
        &mut z,
        "logs/pg-erro.log",
        &crate::servidor_postgres::pasta_base().join("pg-erro.log"),
        1 << 20,
    )?;
    z.finish().map_err(|e| Erro::Io(e.to_string()))?;
    Ok(arquivo)
}

// ============================================================ questionário de uso

/// Uma resposta do questionário semanal de uso.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct RespostaUso {
    /// Identificador no banco.
    pub id: i64,
    /// Semana da resposta (segunda-feira)
    pub data: NaiveDate,
    /// Horas da semana gastas fora da engenharia (comercial, financeiro, papelada)
    #[ts(type = "string")]
    pub horas_fora_engenharia: Decimal,
    /// Horas de engenharia na semana.
    #[ts(type = "string | null")]
    pub horas_engenharia: Option<Decimal>,
    /// O que mais atrapalhou na semana.
    pub maior_dor: Option<String>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
}

/// Resposta do questionário que a tela manda.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosUso {
    /// Horas na semana gastas com o que não é engenharia (comercial, cobrança, papelada).
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub horas_fora_engenharia: Option<Decimal>,
    /// Horas de engenharia na semana.
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub horas_engenharia: Option<Decimal>,
    /// O que mais atrapalhou na semana.
    pub maior_dor: Option<String>,
    /// Semana da resposta (padrão: esta)
    pub data: Option<NaiveDate>,
}

/// Grava a resposta da semana (e fecha a tarefa do questionário)
pub async fn uso_responder(db: &Db, d: DadosUso) -> Resultado<RespostaUso> {
    let fora = d.horas_fora_engenharia.ok_or_else(|| {
        Erro::validacao(
            "horas_fora_engenharia",
            "Informe as horas fora da engenharia",
        )
    })?;
    let max = Decimal::from(100);
    if fora < Decimal::ZERO || fora > max {
        return Err(Erro::validacao(
            "horas_fora_engenharia",
            "Entre 0 e 100 horas",
        ));
    }
    if let Some(h) = d.horas_engenharia {
        if h < Decimal::ZERO || h > max {
            return Err(Erro::validacao("horas_engenharia", "Entre 0 e 100 horas"));
        }
    }
    let mut tx = db.begin().await?;
    let id = PesquisasDeUso::inserir(
        &mut tx,
        d.data.unwrap_or_else(db::hoje),
        fora.round_dp(1),
        d.horas_engenharia.map(|h| h.round_dp(1)),
        db::opcional(&d.maior_dor),
    )
    .await?;
    db::auditar_acao(&mut tx, "pesquisa_uso", id, "responder").await?;
    tx.commit().await?;
    PesquisasDeUso::buscar(db, id).await
}

/// As respostas do questionário ao longo do tempo.
#[derive(Debug, Clone, Serialize, TS)]
pub struct HistoricoUso {
    /// As respostas, da mais nova para a mais velha.
    pub respostas: Vec<RespostaUso>,
    /// Média das 4 primeiras respostas (ponto de partida).
    #[ts(type = "string | null")]
    pub inicio_media: Option<Decimal>,
    /// Média das 4 últimas respostas.
    #[ts(type = "string | null")]
    pub atual_media: Option<Decimal>,
    /// Já respondeu esta semana?
    pub respondeu_esta_semana: bool,
}

/// As respostas do questionário de uso.
pub async fn uso_historico(db: &Db) -> Resultado<HistoricoUso> {
    let respostas = PesquisasDeUso::todas(db).await?;
    let media = |v: &[RespostaUso]| -> Option<Decimal> {
        (!v.is_empty()).then(|| {
            (v.iter().map(|r| r.horas_fora_engenharia).sum::<Decimal>() / Decimal::from(v.len()))
                .round_dp(1)
        })
    };
    let n = respostas.len();
    let respondeu = PesquisasDeUso::respondeu_esta_semana(db).await?;
    Ok(HistoricoUso {
        inicio_media: media(&respostas[..n.min(4)]),
        atual_media: if n > 4 {
            media(&respostas[n - 4..])
        } else {
            None
        },
        respondeu_esta_semana: respondeu,
        respostas,
    })
}

// ===================================================================== backup

/// Backup com `pg_dump` em SQL puro (ver `App::backup`). Restaura com
/// `psql -d <banco_vazio> -f <arquivo>`. A base da Receita entra só com a estrutura.
pub async fn fazer_backup(cfg: &Config, automatico: bool) -> Resultado<PathBuf> {
    let c = cfg.conexao.clone().ok_or(Erro::SemConexao)?;
    let pasta = pasta_backups(cfg);
    tokio::fs::create_dir_all(&pasta).await?;
    // o backup tem mais ou menos o tamanho das tabelas do Eng (sem a base da Receita)
    crate::disco::exigir(&pasta, 200 * 1024 * 1024, "o backup")?;
    let arquivo = pasta.join(format!(
        "{}eng-{}-{}.sql",
        if automatico { PREFIXO_AUTO } else { "" },
        c.banco,
        db::agora().format("%Y%m%d-%H%M%S")
    ));
    let exe = localizar_pg_dump(cfg.pg_dump.as_deref()).ok_or_else(|| {
        Erro::Regra(
            "pg_dump não encontrado. Informe o caminho em eng.toml (pg_dump = \"...\")".into(),
        )
    })?;
    let mut cmd = tokio::process::Command::new(exe);
    cmd.arg(format!("--host={}", c.host))
        .arg(format!("--port={}", c.porta))
        .arg(format!("--username={}", c.usuario))
        .args([
            "--format=plain",
            "--encoding=UTF8",
            "--no-owner",
            "--no-privileges",
        ])
        .args(
            TABELAS_FORA_DO_BACKUP
                .iter()
                .map(|t| format!("--exclude-table-data={t}")),
        )
        .arg(format!("--file={}", arquivo.display()))
        .arg(&c.banco)
        .env("PGPASSWORD", &c.senha)
        .stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let saida = cmd.output().await?;
    if !saida.status.success() {
        let _ = tokio::fs::remove_file(&arquivo).await;
        return Err(Erro::Regra(format!(
            "pg_dump falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        )));
    }
    // arquivos dos documentos (cofre): só os que ainda não estão na cópia (nunca mudam depois de guardados)
    let destino = pasta.join("arquivos");
    match tokio::task::spawn_blocking(move || crate::arquivos::espelhar(&destino)).await {
        Ok(Ok(n)) if n > 0 => tracing::info!("backup: {n} arquivo(s) de documentos copiado(s)"),
        Ok(Ok(_)) => {}
        Ok(Err(e)) => {
            return Err(Erro::Regra(format!(
                "O banco foi copiado ({}), mas os arquivos dos documentos não: {e}",
                arquivo.display()
            )))
        }
        Err(e) => return Err(Erro::Io(e.to_string())),
    }
    if automatico {
        let n = rodar_rodizio(cfg);
        if n > 0 {
            tracing::info!("rodízio de backups: {n} antigo(s) apagado(s)");
        }
    }
    Ok(arquivo)
}

/// `pg_dump` configurado, o do PostgreSQL embutido, o do PATH ou o da instalação padrão.
fn localizar_pg_dump(configurado: Option<&str>) -> Option<PathBuf> {
    if let Some(c) = configurado.filter(|s| !s.trim().is_empty()) {
        return Some(PathBuf::from(c));
    }
    if let Some(p) = servidor_pg::pasta_pg().map(|b| servidor_pg::pg_dump(&b)) {
        if p.is_file() {
            return Some(p);
        }
    }
    let nome = if cfg!(windows) {
        "pg_dump.exe"
    } else {
        "pg_dump"
    };
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let p = dir.join(nome);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    let raizes: &[&str] = if cfg!(windows) {
        &["C:\\Program Files\\PostgreSQL"]
    } else {
        &["/usr/lib/postgresql"]
    };
    for base in raizes {
        if let Ok(rd) = std::fs::read_dir(base) {
            let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            dirs.sort();
            for d in dirs.into_iter().rev() {
                let p = d.join("bin").join(nome);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F27-R03] O backup automático de hoje vem antes do manual de outubro.
    #[test]
    fn f27_r03_ultimo_backup_pela_data() {
        let b = |nome: &str| ArquivoBackup {
            nome: nome.into(),
            automatico: nome.starts_with(PREFIXO_AUTO),
            data: data_do_nome(nome),
            bytes: 1,
            caminho: String::new(),
        };
        let mut v = vec![
            b("eng-eng-20261017-151119.sql"),
            b("auto-eng-eng-20261217-020000.sql"),
            b("auto-eng-eng-20261218-020000.sql"),
        ];
        ordenar_backups(&mut v);
        assert_eq!(v[0].nome, "auto-eng-eng-20261218-020000.sql");
        assert_eq!(v[2].nome, "eng-eng-20261017-151119.sql");
    }

    #[test]
    fn versoes() {
        assert!(versao_maior("1.3.0", "1.0.0"));
        assert!(versao_maior("1.10.0", "1.9.9"));
        assert!(!versao_maior("1.3.0", "1.3.0"));
        assert!(!versao_maior("v1.2.9", "1.3.0"));
    }

    #[test]
    fn rodizio_mantem_14_diarios_e_1_mensal() {
        let mut nomes = vec![];
        let inicio = NaiveDate::from_ymd_opt(2026, 8, 1).unwrap();
        for i in 0..60 {
            let d = inicio + chrono::Duration::days(i);
            nomes.push(format!("auto-eng-eng-{}-020000.sql", d.format("%Y%m%d")));
        }
        nomes.push("eng-eng-20260801-101010.sql".into()); // manual: nunca apaga
        let regra = ConfigBackup::default();
        let apagar = escolher_para_apagar(&nomes, &regra);
        let ficam: Vec<&String> = nomes.iter().filter(|n| !apagar.contains(n)).collect();
        // 14 diários + 1 mensal + 1 manual
        assert_eq!(ficam.len(), 16, "{ficam:?}");
        assert!(ficam.iter().any(|n| n.contains("20260929")));
        assert!(ficam.iter().any(|n| n.contains("20260901")), "{ficam:?}");
        assert!(!apagar.iter().any(|n| !n.starts_with("auto-")));
    }

    #[test]
    fn config_sem_senha() {
        let cfg = Config {
            conexao: Some(crate::config::ConfigConexao {
                senha: "segredo".into(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let v = config_sem_segredos(&cfg);
        assert_eq!(v["conexao"]["senha"], "***");
        assert!(!v.to_string().contains("segredo"));
    }
}
