//! O Eng CRM **deste computador** (pedido do Denys: os clientes do CRM têm que aparecer no ERP sem
//! copiar endereço e chave). O ERP lê — só lê — a configuração do Eng CRM na pasta dele
//! (`%APPDATA%\eng\eng.toml`): se a porta de integração está aberta, o endereço é
//! `http://127.0.0.1:{porta}` e a chave é a de lá. Nunca grava na configuração do CRM: abrir a porta
//! continua sendo decisão de quem usa o CRM.

use eng_protocolo::identidade::COMERCIAL;
use eng_sistema::config::Config;
use serde::Serialize;
use std::path::PathBuf;
use ts_rs::TS;

/// O que o ERP achou do Eng CRM nesta máquina (sem a chave: ela não vai para a tela).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct CrmLocal {
    /// A porta de integração está aberta no Eng CRM.
    pub porta_aberta: bool,
    /// O endereço para o ERP chamar.
    pub endereco: String,
}

/// Onde fica a configuração do Eng CRM (`ENG_CRM_CONFIG` troca, para os testes).
fn caminho() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ENG_CRM_CONFIG") {
        return Some(PathBuf::from(p));
    }
    Some(
        dirs::config_dir()?
            .join(COMERCIAL.pasta_config)
            .join(COMERCIAL.arquivo_config),
    )
}

/// O Eng CRM desta máquina e a chave (se a porta estiver aberta). `None`: não está instalado ou
/// nunca foi aberto (sem configuração).
pub fn achar() -> Option<(CrmLocal, Option<String>)> {
    let txt = std::fs::read_to_string(caminho()?).ok()?;
    let cfg: Config = toml::from_str(&txt).ok()?;
    let i = cfg.integracao;
    let aberta = i.ativo && !i.chave.trim().is_empty();
    Some((
        CrmLocal {
            porta_aberta: aberta,
            endereco: format!("http://127.0.0.1:{}", i.porta),
        },
        aberta.then_some(i.chave),
    ))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_porta_e_a_chave_do_crm() {
        let dir = std::env::temp_dir().join(format!("eng-crm-vizinho-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let arq = dir.join("eng.toml");
        std::env::set_var("ENG_CRM_CONFIG", &arq);
        assert!(achar().is_none(), "sem o CRM");
        std::fs::write(&arq, "[integracao]\nativo = false\nporta = 8794\n").unwrap();
        assert_eq!(achar().unwrap().0.porta_aberta, false);
        std::fs::write(
            &arq,
            "[integracao]\nativo = true\nporta = 8795\nchave = \"k-ficticia\"\n",
        )
        .unwrap();
        let (l, chave) = achar().unwrap();
        assert_eq!(
            (l.porta_aberta, l.endereco.as_str(), chave.as_deref()),
            (true, "http://127.0.0.1:8795", Some("k-ficticia"))
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
