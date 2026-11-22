//! Os comandos do Eng ERP: [`registro`] junta os de cada módulo e o [`App`] despacha por ele.
//! Os tipos das telas saem daqui (`app/src/erp/gerado/api.ts`, teste `tipos_das_telas_em_dia`).
//!
//! Comando novo: no crate do módulo dono (`erp/crates/<módulo>/src/comandos.rs`), genérico no
//! contexto, e uma linha `r.modulo::<…>()` abaixo. Só o que precisa do [`App`] inteiro fica aqui
//! ([`sistema`]).

pub mod crm;
pub mod historico;
pub mod prumo;
pub mod resultado;
pub mod resultado_projeto;
pub mod sistema;
pub mod sugestoes;

use crate::app::App;
use eng_plataforma::comando::Registro;
use std::sync::LazyLock;

/// Todos os comandos do Eng ERP.
pub fn registro() -> &'static Registro<App> {
    static REGISTRO: LazyLock<Registro<App>> = LazyLock::new(|| {
        let mut r = Registro::novo();
        r.modulo::<sistema::Plataforma>();
        r.modulo::<eng_erp_cadastro::comandos::Cadastro>();
        r.modulo::<eng_erp_catalogo::comandos::Catalogo>();
        r.modulo::<eng_erp_orcamento::comandos::Orcamento>();
        r.modulo::<eng_erp_contrato::comandos::Contrato>();
        r.modulo::<eng_erp_os::comandos::OrdensServico>();
        r.modulo::<eng_erp_integracao::comandos::ModuloIntegracao>();
        r.modulo::<eng_erp_documentos::comandos::ModuloDocumentos>();
        r.modulo::<eng_erp_projetos::comandos::ModuloProjetos>();
        r.modulo::<eng_erp_equipamentos::comandos::ModuloEquipamentos>();
        r
    });
    &REGISTRO
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O arquivo de tipos das telas do ERP tem de bater com os comandos. Para regravar:
    /// `ENG_GERAR_TIPOS=1 cargo test -p eng-erp-nucleo tipos_das_telas_em_dia`.
    #[test]
    fn tipos_das_telas_em_dia() {
        let caminho = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../app/src/erp/gerado/api.ts"
        );
        let novo = registro()
            .gerar_typescript()
            .replacen("eng-core", "eng-erp-nucleo", 2);
        if std::env::var("ENG_GERAR_TIPOS").is_ok() {
            std::fs::create_dir_all(std::path::Path::new(caminho).parent().unwrap()).unwrap();
            std::fs::write(caminho, &novo).unwrap();
            return;
        }
        let atual = std::fs::read_to_string(caminho).unwrap_or_default();
        assert!(
            atual == novo,
            "app/src/erp/gerado/api.ts está desatualizado: rode ENG_GERAR_TIPOS=1 cargo test -p eng-erp-nucleo tipos_das_telas_em_dia"
        );
    }

    /// Todo comando registrado tem o prefixo do módulo que o registrou (`modulos.rs`).
    #[test]
    fn todo_comando_tem_o_dono_do_registro_de_modulos() {
        for nome in registro().nomes() {
            let dono = registro().dono(nome).unwrap();
            assert_eq!(
                crate::modulos::dono_do_comando(nome).map(|m| m.id),
                Some(dono),
                "{nome}: dono no registro ({dono}) diferente do registro de módulos"
            );
        }
    }
}
