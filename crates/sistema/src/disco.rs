//! Espaço em disco: o banco para de gravar (e pode perder dados) quando o disco enche.
//! O Eng avisa antes e recusa trabalhos pesados que deixariam o disco no limite.

use eng_plataforma::erro::{Erro, Resultado};
use serde::Serialize;
use std::path::Path;
use ts_rs::TS;

/// Abaixo disto o Eng avisa no Painel e em Sistema.
pub const BAIXO: u64 = 5 * 1024 * 1024 * 1024;
/// Abaixo disto trabalhos pesados (Receita, IA, backup) não começam ou pausam.
pub const CRITICO: u64 = 1536 * 1024 * 1024;

/// Espaço em disco da pasta do banco, para a faixa de aviso.
#[derive(Debug, Clone, Serialize, PartialEq, TS)]
pub struct SituacaoDisco {
    /// Pasta medida.
    pub pasta: String,
    /// Bytes livres.
    pub livre: u64,
    /// "ok", "baixo", "critico"
    pub nivel: String,
    /// Aviso para a tela, quando o espaço está baixo.
    pub mensagem: Option<String>,
}

/// Nível do aviso pelo espaço livre: `ok`, `atencao` ou `critico`
pub fn nivel(livre: u64) -> &'static str {
    if livre < CRITICO {
        "critico"
    } else if livre < BAIXO {
        "baixo"
    } else {
        "ok"
    }
}

/// Situação do disco que contém `pasta` (o do banco e dos dados do Eng é
/// `servidor_postgres::situacao_disco`).
pub fn situacao_em(pasta: &Path) -> Option<SituacaoDisco> {
    let livre = livre_em(pasta)?;
    Some(montar(pasta, livre))
}

fn montar(pasta: &Path, livre: u64) -> SituacaoDisco {
    let n = nivel(livre);
    SituacaoDisco {
        pasta: pasta.display().to_string(),
        livre,
        nivel: n.into(),
        // a base da Receita só existe no Eng Comercial: o Eng ERP (ADR 0040) dá o conselho geral
        mensagem: match (n, eng_protocolo::identidade::atual().id == "erp") {
            ("critico", false) => Some(format!(
                "Disco quase cheio: só {} livres. O banco de dados pode parar. Libere espaço (apague arquivos, \
                 esvazie a lixeira ou remova estados da base da Receita em Configurações).",
                gb(livre)
            )),
            ("critico", true) => Some(format!(
                "Disco quase cheio: só {} livres. O banco de dados pode parar. Libere espaço (apague arquivos \
                 ou esvazie a lixeira).",
                gb(livre)
            )),
            ("baixo", false) => Some(format!(
                "Pouco espaço em disco: {} livres. Importações grandes da Receita podem não caber.",
                gb(livre)
            )),
            ("baixo", true) => Some(format!(
                "Pouco espaço em disco: {} livres. Os backups podem não caber.",
                gb(livre)
            )),
            _ => None,
        },
    }
}

/// Espaço livre no disco que contém `p`.
pub fn livre_em(p: &Path) -> Option<u64> {
    let _ = std::fs::create_dir_all(p);
    espaco_livre(p)
}

/// Recusa um trabalho que vai ocupar `bytes` se o disco ficar abaixo do mínimo seguro.
pub fn exigir(pasta: &Path, bytes: u64, acao: &str) -> Resultado<()> {
    let Some(livre) = livre_em(pasta) else {
        return Ok(()); // não deu para medir: segue
    };
    verificar(livre, bytes, acao)
}

/// Recusa a ação se ela deixaria o disco abaixo da folga do banco.
pub fn verificar(livre: u64, bytes: u64, acao: &str) -> Resultado<()> {
    if livre < bytes.saturating_add(CRITICO) {
        return Err(Erro::Regra(format!(
            "Espaço em disco insuficiente para {acao}: precisa de cerca de {} e há {} livres \
             (o Eng mantém {} de folga para o banco de dados não parar). Libere espaço e tente de novo.",
            gb(bytes),
            gb(livre),
            gb(CRITICO)
        )));
    }
    Ok(())
}

/// Espaço livre no disco que contém `p`.
pub fn espaco_livre(p: &Path) -> Option<u64> {
    let p = sem_prefixo_estendido(std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()));
    let discos = sysinfo::Disks::new_with_refreshed_list();
    discos
        .list()
        .iter()
        .filter(|d| p.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| d.available_space())
}

/// [F27-R02] O caminho sem o prefixo `\\?\` que o `canonicalize` põe no Windows ("\\?\C:\Users\…"). Com ele, o
/// caminho não começa com o ponto de montagem do disco ("C:\") e o espaço livre nunca era medido no Windows: o aviso
/// de disco cheio e a conferência antes de importar a Receita ficavam desligados.
pub fn sem_prefixo_estendido(p: std::path::PathBuf) -> std::path::PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        // "\\?\UNC\servidor\pasta" é um compartilhamento de rede: volta a "\\servidor\pasta"
        Some(r) if r.starts_with(r"UNC\") => std::path::PathBuf::from(format!(r"\\{}", &r[4..])),
        Some(r) => std::path::PathBuf::from(r),
        None => p,
    }
}

/// Tamanho para a tela: "12 GB", "1,5 GB", "300 MB".
pub fn gb(b: u64) -> String {
    let g = b as f64 / 1024.0 / 1024.0 / 1024.0;
    if g >= 10.0 {
        format!("{g:.0} GB")
    } else if g >= 1.0 {
        format!("{g:.1} GB").replace('.', ",")
    } else {
        format!("{:.0} MB", b as f64 / 1024.0 / 1024.0)
    }
}

pub use eng_plataforma::erro::erro_de_disco_cheio;

#[cfg(test)]
mod testes {
    use super::*;

    /// [F27-R02] O prefixo do Windows sai; o resto do caminho fica igual.
    #[test]
    fn f27_r02_caminho_sem_prefixo() {
        use std::path::PathBuf;
        assert_eq!(
            sem_prefixo_estendido(PathBuf::from(r"\\?\C:\Users\denys\AppData")),
            PathBuf::from(r"C:\Users\denys\AppData")
        );
        assert_eq!(
            sem_prefixo_estendido(PathBuf::from(r"\\?\UNC\servidor\dados")),
            PathBuf::from(r"\\servidor\dados")
        );
        assert_eq!(sem_prefixo_estendido(PathBuf::from("/home/x")), PathBuf::from("/home/x"));
    }

    #[test]
    fn niveis_e_exigencia() {
        assert_eq!(nivel(10 * 1024 * 1024 * 1024), "ok");
        assert_eq!(nivel(3 * 1024 * 1024 * 1024), "baixo");
        assert_eq!(nivel(500 * 1024 * 1024), "critico");
        assert!(verificar(10 * 1024 * 1024 * 1024, 1024 * 1024 * 1024, "x").is_ok());
        let e = verificar(
            3 * 1024 * 1024 * 1024,
            2 * 1024 * 1024 * 1024,
            "baixar a base",
        )
        .unwrap_err();
        assert!(e.to_string().contains("baixar a base"));
        assert!(montar(Path::new("/x"), 100)
            .mensagem
            .unwrap()
            .contains("quase cheio"));
        assert!(erro_de_disco_cheio(
            "InnoDB: Error number 28 means 'No space left on device'"
        ));
        assert!(erro_de_disco_cheio(
            "The table 'receita_estabelecimento' is full"
        ));
        assert!(!erro_de_disco_cheio("Access denied"));
    }
}
