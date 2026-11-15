//! Leitura dos CSVs da Receita (latin1, `;`, sem cabeçalho) dentro dos zips, em lotes.

use super::*;

/// Texto latin1 sem espaços nas pontas.
pub(super) fn latin1(b: &[u8]) -> String {
    b.iter()
        .map(|&c| c as char)
        .collect::<String>()
        .trim()
        .to_string()
}

pub(super) fn opt(b: &[u8]) -> Option<String> {
    let t = latin1(b);
    (!t.is_empty()).then_some(t)
}

/// Data no formato da Receita (AAAAMMDD; zeros = vazio)
pub fn data_receita(b: &[u8]) -> Option<NaiveDate> {
    let t = latin1(b);
    if t.len() != 8 || t == "00000000" {
        return None;
    }
    NaiveDate::parse_from_str(&t, "%Y%m%d").ok()
}

pub(super) fn digitos(b: &[u8]) -> String {
    b.iter()
        .filter(|c| c.is_ascii_digit())
        .map(|&c| c as char)
        .collect()
}

pub(super) fn telefone(ddd: &[u8], num: &[u8]) -> Option<String> {
    let n = digitos(num);
    if n.len() < 8 || n.chars().all(|c| c == '0') {
        return None;
    }
    let d = digitos(ddd);
    let d = d.trim_start_matches('0');
    Some(format!("{d}{n}"))
}

pub(super) fn email(b: &[u8]) -> Option<String> {
    let e = latin1(b).to_lowercase();
    (e.contains('@') && e.contains('.') && !e.contains(' ') && e.len() <= 200).then_some(e)
}

/// Uma linha do arquivo de estabelecimentos (só os ativos das UFs escolhidas)
#[derive(Debug, Clone, PartialEq)]
pub struct LinhaEstabelecimento {
    /// CNPJ.
    pub cnpj: String,
    /// Raiz do CNPJ (8 dígitos)
    pub cnpj_basico: i32,
    /// É a matriz.
    pub matriz: bool,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// Início da atividade.
    pub data_inicio: Option<NaiveDate>,
    /// CNAE principal.
    pub cnae_principal: i32,
    /// CNAEs secundários (separados por vírgula)
    pub cnaes_secundarios: Option<String>,
    /// Tipo de logradouro (RUA, AVENIDA…)
    pub tipo_logradouro: Option<String>,
    /// Logradouro.
    pub logradouro: Option<String>,
    /// Número.
    pub numero: Option<String>,
    /// Complemento.
    pub complemento: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// CEP.
    pub cep: Option<String>,
    /// UF (sigla do estado).
    pub uf: String,
    /// Código do município na Receita.
    pub municipio: i32,
    /// Telefone 1 (DDD e número)
    pub telefone1: Option<String>,
    /// Telefone 2 (DDD e número)
    pub telefone2: Option<String>,
    /// E-mail.
    pub email: Option<String>,
}

/// Lê uma linha de Estabelecimentos. `None` se não for ativa ou não for de uma das UFs.
pub fn ler_estabelecimento(r: &csv::ByteRecord, ufs: &[String]) -> Option<LinhaEstabelecimento> {
    if r.len() < 28 || r.get(5)? != b"02" {
        return None;
    }
    let uf = latin1(r.get(19)?);
    if !ufs.contains(&uf) {
        return None;
    }
    // CNPJ alfanumérico (desde 07/2026): a ordem (filial) pode ter letras; a raiz (cnpj_basico)
    // ainda é numérica na base — se um dia vier com letras, a linha é ignorada (coluna numérica)
    let basico = digitos(r.get(0)?);
    let ordem = eng_sistema::db::normalizar_cnpj(&latin1(r.get(1)?));
    let dv = digitos(r.get(2)?);
    let cnpj = format!("{basico}{ordem}{dv}");
    if basico.len() != 8 || ordem.len() != 4 || dv.len() != 2 {
        return None;
    }
    let cep = digitos(r.get(18)?);
    let secundarios = latin1(r.get(12)?);
    Some(LinhaEstabelecimento {
        cnpj_basico: basico.parse().ok()?,
        cnpj,
        matriz: r.get(3)? == b"1",
        nome_fantasia: opt(r.get(4)?),
        data_inicio: data_receita(r.get(10)?),
        cnae_principal: latin1(r.get(11)?).parse().ok()?,
        cnaes_secundarios: (!secundarios.is_empty())
            .then(|| secundarios.chars().take(1200).collect()),
        tipo_logradouro: opt(r.get(13)?).map(|s| s.chars().take(30).collect()),
        logradouro: opt(r.get(14)?).map(|s| s.chars().take(200).collect()),
        numero: opt(r.get(15)?).map(|s| s.chars().take(20).collect()),
        complemento: opt(r.get(16)?).map(|s| s.chars().take(200).collect()),
        bairro: opt(r.get(17)?).map(|s| s.chars().take(100).collect()),
        cep: (cep.len() == 8).then_some(cep),
        uf,
        municipio: latin1(r.get(20)?).parse().ok()?,
        telefone1: telefone(r.get(21)?, r.get(22)?),
        telefone2: telefone(r.get(23)?, r.get(24)?),
        email: email(r.get(27)?),
    })
}

/// Uma linha do arquivo de empresas.
#[derive(Debug, Clone, PartialEq)]
pub struct LinhaEmpresa {
    /// Raiz do CNPJ.
    pub cnpj_basico: i32,
    /// Razão social.
    pub razao_social: String,
    /// Natureza jurídica (código)
    pub natureza_juridica: Option<i32>,
    /// Capital social.
    pub capital_social: Decimal,
    /// Porte da empresa na Receita.
    pub porte: Option<String>,
}

/// Lê uma linha de empresas (só as dos CNPJs já achados)
pub fn ler_empresa(r: &csv::ByteRecord, basicos: &HashSet<i32>) -> Option<LinhaEmpresa> {
    if r.len() < 6 {
        return None;
    }
    let basico: i32 = digitos(r.get(0)?).parse().ok()?;
    if !basicos.contains(&basico) {
        return None;
    }
    let capital = latin1(r.get(4)?).replace('.', "").replace(',', ".");
    Some(LinhaEmpresa {
        cnpj_basico: basico,
        razao_social: latin1(r.get(1)?).chars().take(200).collect(),
        natureza_juridica: latin1(r.get(2)?).parse().ok(),
        capital_social: Decimal::from_str(&capital)
            .unwrap_or_default()
            .min(Decimal::from(9_999_999_999_999_999i64)),
        porte: opt(r.get(5)?).filter(|p| p != "00"),
    })
}

/// Uma linha do arquivo de sócios.
#[derive(Debug, Clone, PartialEq)]
pub struct LinhaSocio {
    /// Raiz do CNPJ.
    pub cnpj_basico: i32,
    /// Nome do sócio.
    pub nome: String,
    /// 1 pessoa jurídica, 2 pessoa física, 3 estrangeiro.
    pub tipo: i32,
    /// Qualificação (código da Receita)
    pub qualificacao: Option<i32>,
    /// Data de entrada na sociedade.
    pub data_entrada: Option<NaiveDate>,
}

/// Lê uma linha de sócios (só os das empresas já achadas)
pub fn ler_socio(r: &csv::ByteRecord, basicos: &HashSet<i32>) -> Option<LinhaSocio> {
    if r.len() < 6 {
        return None;
    }
    let basico: i32 = digitos(r.get(0)?).parse().ok()?;
    if !basicos.contains(&basico) {
        return None;
    }
    let nome = latin1(r.get(2)?);
    if nome.is_empty() {
        return None;
    }
    Some(LinhaSocio {
        cnpj_basico: basico,
        nome: nome.chars().take(160).collect(),
        tipo: latin1(r.get(1)?).parse().unwrap_or(2),
        qualificacao: latin1(r.get(4)?).parse().ok(),
        data_entrada: data_receita(r.get(5)?),
    })
}

/// Lê o primeiro arquivo de um zip da Receita em outra thread e entrega lotes já filtrados.
/// O progresso (bytes descompactados) vai para `tarefa`.
pub(super) fn ler_zip<T, F>(
    caminho: PathBuf,
    tarefa: Trabalho,
    lote: usize,
    filtro: F,
) -> mpsc::Receiver<Resultado<Vec<T>>>
where
    T: Send + 'static,
    F: Fn(&csv::ByteRecord) -> Option<T> + Send + 'static,
{
    let (tx, rx) = mpsc::channel(4);
    tokio::task::spawn_blocking(move || {
        let r = (|| -> Resultado<()> {
            let f = std::fs::File::open(&caminho)?;
            let mut z = zip::ZipArchive::new(std::io::BufReader::new(f))
                .map_err(|e| Erro::Io(format!("{}: zip inválido ({e})", caminho.display())))?;
            if z.is_empty() {
                return Ok(());
            }
            let entrada = z
                .by_index(0)
                .map_err(|e| Erro::Io(format!("{}: {e}", caminho.display())))?;
            let total = entrada.size();
            let contador = Contador {
                dentro: entrada,
                lidos: 0,
            };
            let mut leitor = csv::ReaderBuilder::new()
                .delimiter(b';')
                .has_headers(false)
                .flexible(true)
                .quoting(true)
                .buffer_capacity(1 << 20)
                .from_reader(contador);
            etapa_total(&tarefa, total);
            let mut atual = Vec::with_capacity(lote);
            let mut reg = csv::ByteRecord::new();
            let mut n: u64 = 0;
            loop {
                match leitor.read_byte_record(&mut reg) {
                    Ok(false) => break,
                    Ok(true) => {}
                    Err(e) => {
                        // linha quebrada: pula
                        tracing::debug!("linha inválida em {}: {e}", caminho.display());
                        continue;
                    }
                }
                n += 1;
                if let Some(item) = filtro(&reg) {
                    atual.push(item);
                    if atual.len() >= lote {
                        let cheio = std::mem::replace(&mut atual, Vec::with_capacity(lote));
                        if tx.blocking_send(Ok(cheio)).is_err() {
                            return Ok(());
                        }
                    }
                }
                if n.is_multiple_of(50_000) {
                    tarefa.avancar(leitor.get_ref().lidos);
                    if tarefa.cancelado() {
                        return Err(Erro::Regra("Importação cancelada".into()));
                    }
                }
            }
            tarefa.avancar(total);
            if !atual.is_empty() {
                let _ = tx.blocking_send(Ok(atual));
            }
            Ok(())
        })();
        if let Err(e) = r {
            let _ = tx.blocking_send(Err(e));
        }
    });
    rx
}

pub(super) struct Contador<R> {
    dentro: R,
    lidos: u64,
}

impl<R: Read> Read for Contador<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.dentro.read(buf)?;
        self.lidos += n as u64;
        Ok(n)
    }
}

/// Recomeça a etapa atual (mesmo texto) com o tamanho em bytes que acabou de ser descoberto.
pub(super) fn etapa_total(tarefa: &Trabalho, total: u64) {
    tarefa.etapa(tarefa.ver().etapa, total, "bytes");
}
