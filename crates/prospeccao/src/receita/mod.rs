//! Base da Receita Federal local: baixa os dados abertos do CNPJ, filtra as UFs
//! escolhidas (só estabelecimentos ATIVOS) e grava no banco do Eng para as campanhas.
//!
//! Fonte: pasta pública da Receita (WebDAV). Arquivos mensais `AAAA-MM/`, com
//! 10 zips de Estabelecimentos, 10 de Empresas, 10 de Sócios, Cnaes e Municípios.
//! CSV sem cabeçalho, separador `;`, aspas, codificação latin1.

use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::config::ConfigReceita;
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::FromRow;
use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;
use ts_rs::TS;

mod download;
mod leitura;
mod repositorio;
#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_download;

pub use download::*;
pub use leitura::*;
use repositorio::BaseDaReceita;

/// As 27 UFs.
pub const UFS: [&str; 27] = [
    "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB", "PR",
    "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
];

/// Estimativa de estabelecimentos ativos por UF (milhares). Só para prever o
/// espaço antes da primeira importação; depois vale o número real.
const ESTIMATIVA_MIL: [(&str, u64); 27] = [
    ("AC", 70),
    ("AL", 230),
    ("AP", 60),
    ("AM", 280),
    ("BA", 1150),
    ("CE", 780),
    ("DF", 420),
    ("ES", 500),
    ("GO", 860),
    ("MA", 400),
    ("MT", 480),
    ("MS", 330),
    ("MG", 2600),
    ("PA", 560),
    ("PB", 330),
    ("PR", 1700),
    ("PE", 800),
    ("PI", 240),
    ("RJ", 2000),
    ("RN", 300),
    ("RS", 1600),
    ("RO", 190),
    ("RR", 55),
    ("SC", 1250),
    ("SP", 6400),
    ("SE", 190),
    ("TO", 150),
];

/// Bytes por estabelecimento no banco (dados + índices + empresa + sócios), medido na versão MySQL; confere com folga no PostgreSQL.
const BYTES_POR_ESTABELECIMENTO: u64 = 720;

/// Estimativa de estabelecimentos ativos na UF (para a prévia antes de baixar)
pub fn estimativa_estabelecimentos(uf: &str) -> u64 {
    ESTIMATIVA_MIL
        .iter()
        .find(|(u, _)| *u == uf)
        .map(|(_, n)| n * 1000)
        .unwrap_or(500_000)
}

/// Confere as UFs (maiúsculas, sem repetir; erro se alguma não existe)
pub fn validar_ufs(ufs: &[String]) -> Resultado<Vec<String>> {
    let mut saida = Vec::new();
    for u in ufs {
        let u = u.trim().to_uppercase();
        if !UFS.contains(&u.as_str()) {
            return Err(Erro::validacao("ufs", format!("UF inválida: {u}")));
        }
        if !saida.contains(&u) {
            saida.push(u);
        }
    }
    if saida.is_empty() {
        return Err(Erro::validacao("ufs", "Escolha ao menos uma UF"));
    }
    Ok(saida)
}

// ===================================================================== importação

/// Tabelas pequenas `codigo;descricao` (Cnaes, Municípios).
async fn importar_codigos(db: &Db, zip: &Path, tabela: &str, tarefa: &Trabalho) -> Resultado<u64> {
    let mut rx = ler_zip(zip.to_path_buf(), tarefa.clone(), 2000, |r| {
        let codigo: i32 = latin1(r.get(0)?).parse().ok()?;
        let desc = latin1(r.get(1)?);
        Some((codigo, desc))
    });
    let mut n = 0;
    while let Some(lote) = rx.recv().await {
        let lote = lote?;
        BaseDaReceita::gravar_codigos(db, tabela, &lote).await?;
        n += lote.len() as u64;
    }
    Ok(n)
}

/// Pasta onde os zips são baixados.
pub fn pasta_arquivos(mes: &str) -> PathBuf {
    eng_sistema::servidor_postgres::pasta_base()
        .join("receita")
        .join(mes)
}

/// Importa as UFs a partir dos zips já baixados em `pasta`.
/// Substitui o que houver dessas UFs na base local.
pub async fn importar_arquivos(
    db: &Db,
    pasta: &Path,
    mes: &str,
    ufs: &[String],
    tarefa: &Trabalho,
) -> Resultado<u64> {
    let ufs = validar_ufs(ufs)?;
    let mut zips: Vec<PathBuf> = std::fs::read_dir(pasta)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")))
        .collect();
    zips.sort();
    let de = |prefixo: &str| -> Vec<PathBuf> {
        zips.iter()
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(prefixo))
            })
            .cloned()
            .collect()
    };
    let estabs = de("Estabelecimentos");
    if estabs.is_empty() {
        return Err(Erro::Regra(format!(
            "Nenhum arquivo de Estabelecimentos em {}",
            pasta.display()
        )));
    }

    // 1) tabelas de códigos
    for (prefixo, tabela) in [
        ("Cnaes", "receita_cnae"),
        ("Municipios", "receita_municipio"),
    ] {
        for z in de(prefixo) {
            tarefa.etapa(format!("Lendo {}", nome(&z)), 0, "bytes");
            importar_codigos(db, &z, tabela, tarefa).await?;
        }
    }

    // 2) apaga o que existe dessas UFs
    for uf in &ufs {
        tarefa.etapa(format!("Limpando dados antigos de {uf}"), 0, "linhas");
        loop {
            let n = BaseDaReceita::apagar_pedaco_da_uf(db, uf).await?;
            tarefa.somar(n);
            if n == 0 {
                break;
            }
        }
        BaseDaReceita::esquecer_importacao(db, uf).await?;
    }

    // 3) estabelecimentos ativos das UFs
    let mut basicos: HashSet<i32> = HashSet::new();
    let mut total: u64 = 0;
    let mut por_uf: std::collections::HashMap<String, u64> = Default::default();
    let n_estabs = estabs.len();
    for (i, z) in estabs.iter().enumerate() {
        tarefa.etapa(
            format!(
                "Lendo {} ({}/{n_estabs}) — {total} ativos encontrados",
                nome(z),
                i + 1
            ),
            0,
            "bytes",
        );
        let ufs_f = ufs.clone();
        let mut rx = ler_zip(z.clone(), tarefa.clone(), 2000, move |r| {
            ler_estabelecimento(r, &ufs_f)
        });
        let mut lotes: u64 = 0;
        while let Some(lote) = rx.recv().await {
            let lote = lote?;
            lotes += 1;
            if lotes.is_multiple_of(100) {
                checar_disco()?;
            }
            BaseDaReceita::gravar_estabelecimentos(db, &lote).await?;
            for l in &lote {
                basicos.insert(l.cnpj_basico);
                *por_uf.entry(l.uf.clone()).or_default() += 1;
            }
            total += lote.len() as u64;
        }
    }
    if tarefa.cancelado() {
        return Err(Erro::Regra("Importação cancelada".into()));
    }

    // 4) empresas e sócios só dos CNPJs encontrados
    let basicos = Arc::new(basicos);
    for z in de("Empresas") {
        tarefa.etapa(format!("Lendo {}", nome(&z)), 0, "bytes");
        let b = basicos.clone();
        let mut rx = ler_zip(z.clone(), tarefa.clone(), 2000, move |r| ler_empresa(r, &b));
        while let Some(lote) = rx.recv().await {
            BaseDaReceita::gravar_empresas(db, &lote?).await?;
        }
    }
    // sócios: troca os das empresas importadas (quem saiu da sociedade não fica)
    tarefa.etapa("Atualizando os sócios", basicos.len() as u64, "empresas");
    let lista: Vec<i32> = basicos.iter().copied().collect();
    for pedaco in lista.chunks(5000) {
        if tarefa.cancelado() {
            return Err(Erro::Regra("Importação cancelada".into()));
        }
        BaseDaReceita::apagar_socios(db, pedaco).await?;
        tarefa.somar(pedaco.len() as u64);
    }
    checar_disco()?;
    for z in de("Socios") {
        tarefa.etapa(format!("Lendo {}", nome(&z)), 0, "bytes");
        let b = basicos.clone();
        let mut rx = ler_zip(z.clone(), tarefa.clone(), 2000, move |r| ler_socio(r, &b));
        while let Some(lote) = rx.recv().await {
            BaseDaReceita::gravar_socios(db, &lote?).await?;
        }
    }

    for uf in &ufs {
        BaseDaReceita::registrar_importacao(
            db,
            uf,
            mes,
            por_uf.get(uf).copied().unwrap_or(0) as i64,
        )
        .await?;
    }
    Ok(total)
}

/// Para a importação antes que o disco encha (o banco para quando o disco acaba).
fn checar_disco() -> Resultado<()> {
    if let Some(d) = eng_sistema::servidor_postgres::situacao_disco() {
        if d.nivel == "critico" {
            return Err(Erro::Regra(format!(
                "Importação pausada: o disco está quase cheio ({} livres). Libere espaço e importe de novo; \
                 os arquivos baixados ficam guardados.",
                eng_sistema::disco::gb(d.livre)
            )));
        }
    }
    Ok(())
}

fn nome(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Apaga as pastas de downloads de outros meses (cada mês tem ~7 GB).
fn limpar_meses_antigos(mes_atual: &str) {
    let raiz = eng_sistema::servidor_postgres::pasta_base().join("receita");
    let Ok(dir) = std::fs::read_dir(&raiz) else {
        return;
    };
    for e in dir.flatten() {
        let nome = e.file_name().to_string_lossy().into_owned();
        if e.path().is_dir() && nome != mes_atual && mes_do_href(&nome).is_some() {
            tracing::info!("apagando downloads antigos da Receita: {nome}");
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Baixa os arquivos do mês, vários ao mesmo tempo, com velocidade e tempo restante na etapa.
pub async fn baixar_todos(
    remoto: &Remoto,
    mes: &str,
    arquivos: &[ArquivoRemoto],
    pasta: &Path,
    simultaneos: usize,
    tarefa: &Trabalho,
) -> Resultado<()> {
    let total: u64 = arquivos.iter().map(|a| a.tamanho).sum();
    let n = arquivos.len();
    tarefa.etapa(format!("Baixando {n} arquivos de {mes}"), total, "bytes");
    let placar = Arc::new(Placar::new(tarefa));
    // o que já está no disco conta desde o início
    for a in arquivos {
        let p = pasta.join(&a.nome);
        let no_disco = tamanho_arquivo(&p)
            .filter(|t| *t == a.tamanho)
            .or_else(|| tamanho_arquivo(&p.with_extension("parcial")))
            .unwrap_or(0)
            .min(a.tamanho.max(1));
        placar.marcar(&a.nome, no_disco);
    }
    placar.inicio();
    let prontos = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let parar = Arc::new(std::sync::atomic::AtomicBool::new(false));
    // texto da etapa a cada segundo: quantos prontos, velocidade e tempo restante
    let relogio = {
        let (placar, prontos, parar, tarefa) = (
            placar.clone(),
            prontos.clone(),
            parar.clone(),
            tarefa.clone(),
        );
        let mes = mes.to_string();
        tokio::spawn(async move {
            while !parar.load(std::sync::atomic::Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let feito = placar.total();
                let vel = placar
                    .velocidade()
                    .map(|v| format!(" · {}", texto_velocidade(v, total.saturating_sub(feito))))
                    .unwrap_or_default();
                tarefa.texto(format!(
                    "Baixando os arquivos de {mes}: {} de {n} prontos{vel}",
                    prontos.load(std::sync::atomic::Ordering::SeqCst)
                ));
            }
        })
    };
    let sem = Arc::new(tokio::sync::Semaphore::new(simultaneos.clamp(1, 6)));
    let mut tarefas = tokio::task::JoinSet::new();
    // os maiores primeiro: aproveita melhor os downloads simultâneos
    let mut ordem: Vec<ArquivoRemoto> = arquivos.to_vec();
    ordem.sort_by_key(|b| std::cmp::Reverse(b.tamanho));
    for a in ordem {
        let (remoto, placar, tarefa, sem, prontos) = (
            remoto.clone(),
            placar.clone(),
            tarefa.clone(),
            sem.clone(),
            prontos.clone(),
        );
        let destino = pasta.join(&a.nome);
        let mes = mes.to_string();
        tarefas.spawn(async move {
            let _vez = sem.acquire_owned().await;
            if tarefa.cancelado() {
                return Err(Erro::Regra("Importação cancelada".into()));
            }
            let r = remoto.baixar(&mes, &a, &destino, &tarefa, &placar).await;
            if r.is_ok() {
                prontos.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
            r
        });
    }
    let mut erro: Option<Erro> = None;
    while let Some(r) = tarefas.join_next().await {
        let r = r.unwrap_or_else(|e| Err(Erro::Regra(format!("download interrompido: {e}"))));
        if let Err(e) = r {
            if erro.is_none() {
                // um arquivo falhou de vez: para os outros (o que já baixou fica guardado)
                tarefa.pedir_cancelamento();
                erro = Some(e);
            }
        }
    }
    parar.store(true, std::sync::atomic::Ordering::SeqCst);
    let _ = relogio.await;
    match erro {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// Fluxo completo: descobre o mês, baixa o que falta e importa.
pub async fn importar(
    db: &Db,
    cfg: &ConfigReceita,
    ufs: &[String],
    tarefa: &Trabalho,
) -> Resultado<u64> {
    let ufs = validar_ufs(ufs)?;
    tarefa.etapa("Consultando os dados abertos da Receita", 0, "");
    let remoto = Remoto::new(cfg)?;
    let (mes, arquivos) = remoto.mes_atual().await?;
    limpar_meses_antigos(&mes);
    let pasta = pasta_arquivos(&mes);
    tokio::fs::create_dir_all(&pasta).await?;

    // verificação de espaço antes de baixar (conta o que já está no disco)
    let p = previa_com(db, cfg, &ufs, Some((&mes, &arquivos))).await?;
    if !p.cabe {
        return Err(Erro::Regra(p.motivo.unwrap_or_default()));
    }

    baixar_todos(
        &remoto,
        &mes,
        &arquivos,
        &pasta,
        cfg.downloads_simultaneos as usize,
        tarefa,
    )
    .await?;
    if tarefa.cancelado() {
        return Err(Erro::Regra("Importação cancelada".into()));
    }

    let n = importar_arquivos(db, &pasta, &mes, &ufs, tarefa).await;
    // só apaga os downloads se a importação deu certo: se falhar, a próxima tentativa só importa
    if n.is_ok() && !cfg.manter_arquivos {
        let _ = tokio::fs::remove_dir_all(&pasta).await;
    }
    n
}

/// Remove uma UF da base local (e empresas/sócios que ficarem sem estabelecimento).
pub async fn remover_uf(db: &Db, uf: &str, tarefa: Option<&Trabalho>) -> Resultado<u64> {
    let uf = validar_ufs(&[uf.to_string()])?.remove(0);
    let mut total = 0;
    loop {
        let n = BaseDaReceita::apagar_pedaco_da_uf(db, &uf).await?;
        total += n;
        if let Some(t) = tarefa {
            t.avancar(total);
        }
        if n == 0 {
            break;
        }
    }
    BaseDaReceita::limpar_orfaos(db).await?;
    BaseDaReceita::esquecer_importacao(db, &uf).await?;
    Ok(total)
}

// ===================================================================== consultas

/// Uma UF já importada.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct UfImportada {
    /// UF (sigla do estado).
    pub uf: String,
    /// Mês dos arquivos (AAAA-MM)
    pub mes: String,
    /// Estabelecimentos ativos importados.
    pub estabelecimentos: i32,
    /// Quando foi importada.
    pub importado_em: chrono::NaiveDateTime,
}

/// As UFs já importadas, com o mês e quantos estabelecimentos vieram.
pub async fn importadas(db: &Db) -> Resultado<Vec<UfImportada>> {
    BaseDaReceita::importadas(db).await
}

/// Espaço ocupado pela base local no banco (bytes, com índices).
pub async fn tamanho_banco(db: &Db) -> Resultado<u64> {
    BaseDaReceita::tamanho(db).await
}

/// Uma UF na prévia da importação.
#[derive(Debug, Clone, Serialize, TS)]
pub struct PreviaUf {
    /// UF (sigla do estado).
    pub uf: String,
    /// Já está importada.
    pub importada: bool,
    /// Estabelecimentos ativos (real se já importada; senão estimativa).
    pub estabelecimentos: u64,
    /// O número é estimativa (ainda não importada)
    pub estimado: bool,
}

/// A prévia da importação: download, espaço no banco e no disco.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Previa {
    /// Mês mais recente na Receita (vazio se a Receita não respondeu)
    pub mes: Option<String>,
    /// Bytes que ainda faltam baixar (temporários, apagados ao final salvo configuração).
    pub download_bytes: u64,
    /// Quantos arquivos baixar.
    pub arquivos: usize,
    /// Quanto a base local deve crescer.
    pub banco_estimado_bytes: u64,
    /// Espaço que a base ocupa hoje no banco.
    pub banco_atual_bytes: u64,
    /// Limite de espaço configurado.
    pub limite_bytes: u64,
    /// Espaço livre no disco.
    pub disco_livre_bytes: Option<u64>,
    /// Cabe no limite e no disco.
    pub cabe: bool,
    /// Por que não cabe.
    pub motivo: Option<String>,
    /// As UFs.
    pub ufs: Vec<PreviaUf>,
}

/// A prévia da importação das UFs.
pub async fn previa(db: &Db, cfg: &ConfigReceita, ufs: &[String]) -> Resultado<Previa> {
    previa_com(db, cfg, ufs, None).await
}

async fn previa_com(
    db: &Db,
    cfg: &ConfigReceita,
    ufs: &[String],
    remoto: Option<(&str, &[ArquivoRemoto])>,
) -> Resultado<Previa> {
    let ufs = validar_ufs(ufs)?;
    let ja = importadas(db).await?;
    let atual = tamanho_banco(db).await?;
    let (mes, download, n_arquivos) = match remoto {
        Some((m, a)) => (
            Some(m.to_string()),
            faltando_baixar(&pasta_arquivos(m), a),
            a.len(),
        ),
        None => match Remoto::new(cfg)?.mes_atual().await {
            Ok((m, a)) => (
                Some(m.clone()),
                faltando_baixar(&pasta_arquivos(&m), &a),
                a.len(),
            ),
            Err(e) => {
                tracing::warn!("prévia sem acesso à Receita: {e}");
                (None, 0, 0)
            }
        },
    };
    let mut lista = Vec::new();
    let mut cresce: u64 = 0;
    for uf in &ufs {
        match ja.iter().find(|i| &i.uf == uf) {
            Some(i) => lista.push(PreviaUf {
                uf: uf.clone(),
                importada: true,
                estabelecimentos: i.estabelecimentos.max(0) as u64,
                estimado: false,
            }),
            None => {
                let n = estimativa_estabelecimentos(uf);
                cresce += n * BYTES_POR_ESTABELECIMENTO;
                lista.push(PreviaUf {
                    uf: uf.clone(),
                    importada: false,
                    estabelecimentos: n,
                    estimado: true,
                });
            }
        }
    }
    let limite = (cfg.limite_disco_gb.max(0.0) * 1024.0 * 1024.0 * 1024.0) as u64;
    let pasta = eng_sistema::servidor_postgres::pasta_base();
    let _ = std::fs::create_dir_all(&pasta);
    let livre = eng_sistema::disco::espaco_livre(&pasta);
    let mut motivo = None;
    if limite > 0 && atual + cresce > limite {
        motivo = Some(format!(
            "A base local passaria de {} para cerca de {}, acima do limite de {} definido em Configurações → Base da Receita",
            eng_sistema::disco::gb(atual),
            eng_sistema::disco::gb(atual + cresce),
            eng_sistema::disco::gb(limite)
        ));
    } else if let Some(l) = livre {
        // os downloads e o crescimento do banco convivem até o fim da importação,
        // e o Eng mantém uma folga para o banco de dados não parar
        let precisa = cresce + download;
        if let Err(e) = eng_sistema::disco::verificar(l, precisa, "importar a base da Receita") {
            motivo = Some(e.to_string());
        }
    }
    Ok(Previa {
        mes,
        download_bytes: download,
        arquivos: n_arquivos,
        banco_estimado_bytes: cresce,
        banco_atual_bytes: atual,
        limite_bytes: limite,
        disco_livre_bytes: livre,
        cabe: motivo.is_none(),
        motivo,
        ufs: lista,
    })
}

/// Um código com descrição (CNAE)
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Codigo {
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: i32,
    /// Descrição.
    pub descricao: String,
}

/// Busca CNAEs por código ou texto.
pub async fn cnaes(db: &Db, texto: &str) -> Resultado<Vec<Codigo>> {
    let t = texto.trim();
    let dig = eng_sistema::db::so_digitos(t);
    if !dig.is_empty() && dig.len() == t.replace(['-', '/', '.'], "").len() {
        return BaseDaReceita::cnaes_pelo_codigo(db, &dig).await;
    }
    BaseDaReceita::cnaes_pelo_texto(db, t).await
}

/// Municípios das UFs importadas (só os que têm estabelecimentos), por nome.
/// Município com quantos estabelecimentos ativos ele tem na base importada.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct MunicipioReceita {
    /// código do município na Receita
    pub codigo: i32,
    /// nome
    pub nome: String,
    /// UF
    pub uf: String,
    /// estabelecimentos ativos
    pub estabelecimentos: i64,
}

/// Municípios das UFs importadas, pelo nome, dos que têm mais empresas para os que têm menos.
pub async fn municipios(db: &Db, ufs: &[String], texto: &str) -> Resultado<Vec<MunicipioReceita>> {
    let ufs = validar_ufs(ufs)?;
    BaseDaReceita::municipios(db, &ufs, texto).await
}

/// Qualificação do sócio (tabela da Receita, só as comuns).
pub fn qualificacao(codigo: Option<i32>) -> &'static str {
    match codigo.unwrap_or(0) {
        5 => "Administrador",
        8 => "Conselheiro de Administração",
        10 => "Diretor",
        16 => "Presidente",
        17 => "Procurador",
        22 => "Sócio",
        28 => "Sócio-Gerente",
        49 => "Sócio-Administrador",
        50 => "Empresário",
        54 => "Fundador",
        65 => "Titular Pessoa Física",
        _ => "Sócio",
    }
}

/// Porte por extenso (ME, EPP, demais)
pub fn porte_texto(p: Option<&str>) -> &'static str {
    match p.unwrap_or("") {
        "01" => "Microempresa",
        "03" => "Empresa de Pequeno Porte",
        "05" => "Demais",
        _ => "Não informado",
    }
}

#[cfg(any(test, feature = "teste"))]
pub mod gerar_teste {
    //! Gera zips no formato da Receita para testes (também nos testes de integração do `eng-core`,
    //! com a feature `teste`).
    use std::io::Write;
    use std::path::Path;

    /// Grava um zip com um CSV no formato da Receita (latin1, `;`, aspas).
    pub fn zip(caminho: &Path, interno: &str, linhas: &[Vec<String>]) {
        let f = std::fs::File::create(caminho).unwrap();
        let mut z = zip::ZipWriter::new(f);
        z.start_file(interno, zip::write::SimpleFileOptions::default())
            .unwrap();
        for l in linhas {
            let campos: Vec<String> = l.iter().map(|c| format!("\"{c}\"")).collect();
            let linha = campos.join(";") + "\n";
            // latin1
            let bytes: Vec<u8> = linha.chars().map(|c| c as u32 as u8).collect();
            z.write_all(&bytes).unwrap();
        }
        z.finish().unwrap();
    }
}

/// Nomes de CNAEs e municípios pelos códigos (para mostrar filtros salvos).
/// Um CNAE com o nome.
#[derive(Debug, Clone, Serialize, TS)]
pub struct NomeCnae {
    /// código do CNAE
    pub codigo: i32,
    /// descrição (ou o código formatado, se a tabela não tiver)
    pub nome: String,
}

/// Um município da base da Receita com o nome e a UF.
#[derive(Debug, Clone, Serialize, TS)]
pub struct NomeMunicipio {
    /// código do município na Receita (não é o do IBGE)
    pub codigo: i32,
    /// nome (ou o código, se a tabela não tiver)
    pub nome: String,
    /// UF, pela primeira empresa achada no município
    pub uf: Option<String>,
}

/// Nomes de CNAEs e municípios (para mostrar os filtros de uma campanha).
#[derive(Debug, Clone, Serialize, TS)]
pub struct NomesReceita {
    /// os CNAEs pedidos (até 200)
    pub cnaes: Vec<NomeCnae>,
    /// os municípios pedidos (até 500)
    pub municipios: Vec<NomeMunicipio>,
}

/// Nomes dos CNAEs e municípios pedidos.
pub async fn nomes(db: &Db, cnaes: &[i32], municipios: &[i32]) -> Resultado<NomesReceita> {
    let mut out_c = vec![];
    for c in cnaes.iter().take(200) {
        let r = BaseDaReceita::nome_do_cnae(db, *c).await?;
        out_c.push(NomeCnae {
            codigo: *c,
            nome: r.unwrap_or_else(|| crate::campanha::formatar_cnae(*c)),
        });
    }
    let mut out_m = vec![];
    for m in municipios.iter().take(500) {
        let r = BaseDaReceita::nome_do_municipio(db, *m).await?;
        let uf = BaseDaReceita::uf_do_municipio(db, *m).await?;
        out_m.push(NomeMunicipio {
            codigo: *m,
            nome: r
                .map(|x| eng_base::cnpj::capitalizar(&x))
                .unwrap_or_else(|| m.to_string()),
            uf,
        });
    }
    Ok(NomesReceita {
        cnaes: out_c,
        municipios: out_m,
    })
}
