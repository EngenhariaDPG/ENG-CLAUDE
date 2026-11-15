//! Identidade do produto: o que separa o **Eng Comercial** do **Eng ERP** no mesmo computador
//! (ADR 0040).
//!
//! Os dois produtos usam a mesma base de código (banco, PostgreSQL embutido, IA local, backup,
//! cofre de arquivos), mas cada um tem as suas pastas, as suas portas e o seu banco. O que muda de
//! um para o outro fica todo aqui, numa [`Identidade`]; o resto do código pergunta a
//! [`atual`] em vez de escrever "Eng" ou uma porta fixa.
//!
//! - O programa escolhe a identidade **uma vez**, no começo do `main`, com [`definir`].
//!   Quem não escolhe é o Eng Comercial ([`COMERCIAL`]) — assim nada muda para ele nem para os
//!   testes que já existiam.
//! - [`Identidade::irmaos`] diz onde ficam os dados dos outros produtos: é por ali que um
//!   produto acha o modelo de IA que o outro já baixou, sem baixar de novo.

use std::sync::OnceLock;

/// Tudo o que é próprio de um produto no computador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identidade {
    /// Identificador curto (`comercial`, `erp`).
    pub id: &'static str,
    /// Nome para mostrar ("Eng", "Eng ERP").
    pub nome: &'static str,
    /// Pasta dos dados dentro de `%LOCALAPPDATA%` (banco, IA, cofre, backups).
    pub pasta_dados: &'static str,
    /// Pasta da configuração dentro de `%APPDATA%`.
    pub pasta_config: &'static str,
    /// Nome do arquivo de configuração nessa pasta.
    pub arquivo_config: &'static str,
    /// Porta preferida do servidor local do produto (as telas falam com ele).
    pub porta_servidor: u16,
    /// Porta do PostgreSQL embutido (só neste computador).
    pub porta_pg: u16,
    /// Nome do banco no PostgreSQL.
    pub banco: &'static str,
    /// Nome do executável do servidor, sem extensão.
    pub exe_servidor: &'static str,
    /// Pastas de dados (em `%LOCALAPPDATA%`) dos outros produtos, para aproveitar o que eles já
    /// baixaram (modelo de IA e motor llama.cpp).
    pub irmaos: &'static [&'static str],
}

/// O Eng Comercial: os valores de sempre (não mudam, para a instalação existente continuar
/// achando tudo — ADR 0011).
pub const COMERCIAL: Identidade = Identidade {
    id: "comercial",
    nome: "Eng",
    pasta_dados: "Eng",
    pasta_config: "eng",
    arquivo_config: "eng.toml",
    porta_servidor: 47321,
    porta_pg: 5433,
    banco: "eng",
    exe_servidor: "EngServidor",
    irmaos: &["Eng ERP"],
};

/// O Eng ERP: outro produto, com pastas, portas e banco próprios (ADR 0040).
pub const ERP: Identidade = Identidade {
    id: "erp",
    nome: "Eng ERP",
    pasta_dados: "Eng ERP",
    pasta_config: "eng-erp",
    arquivo_config: "eng-erp.toml",
    porta_servidor: 47331,
    porta_pg: 5434,
    banco: "eng_erp",
    exe_servidor: "EngERPServidor",
    irmaos: &["Eng"],
};

static ATUAL: OnceLock<Identidade> = OnceLock::new();

/// Escolhe a identidade deste processo. Chame no começo do `main`, antes de qualquer pasta ou
/// conexão. Devolve `false` se outra identidade já tinha sido escolhida (a primeira vale).
pub fn definir(i: Identidade) -> bool {
    ATUAL.set(i).is_ok() || *atual() == i
}

/// A identidade deste processo ([`COMERCIAL`] se ninguém escolheu outra).
pub fn atual() -> &'static Identidade {
    ATUAL.get_or_init(|| COMERCIAL)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_dois_produtos_nao_dividem_pasta_porta_nem_banco() {
        assert_ne!(COMERCIAL.pasta_dados, ERP.pasta_dados);
        assert_ne!(COMERCIAL.pasta_config, ERP.pasta_config);
        assert_ne!(COMERCIAL.porta_servidor, ERP.porta_servidor);
        assert_ne!(COMERCIAL.porta_pg, ERP.porta_pg);
        assert_ne!(COMERCIAL.banco, ERP.banco);
        // cada um sabe onde o outro guarda os dados (para aproveitar o modelo de IA)
        assert!(COMERCIAL.irmaos.contains(&ERP.pasta_dados));
        assert!(ERP.irmaos.contains(&COMERCIAL.pasta_dados));
    }

    #[test]
    fn sem_escolha_e_o_comercial() {
        // os testes deste crate nunca chamam `definir`
        assert_eq!(atual().id, "comercial");
    }
}
