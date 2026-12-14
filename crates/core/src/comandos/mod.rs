//! Comandos tipados (etapa 2 da ADR 0022): cada comando é um tipo, registrado pelo módulo dono.
//!
//! [`registro`] junta os módulos e o [`App`] despacha por ele (`App::chamar`). Os tipos das telas
//! saem daqui (`app/src/lib/gerado/api.ts`, teste `tipos_das_telas_em_dia`).
//!
//! Padrão de um comando:
//!
//! ```ignore
//! /// Lista as sugestões do Raio-X numa situação.
//! #[derive(Deserialize, TS)]
//! pub struct RadarListar { pub situacao: Option<String>, pub limite: Option<i64> }
//!
//! impl Comando<App> for RadarListar {
//!     const NOME: &'static str = "radar_listar";
//!     type Saida = Vec<radar::Sugestao>;
//!     async fn executar(self, app: &App) -> Resultado<Self::Saida> {
//!         radar::listar(&app.db().await?, self.situacao, self.limite).await
//!     }
//! }
//! ```

use crate::api::App;
use eng_plataforma::comando::Registro;

/// Futuro de um comando já em caixa (ver [`eng_plataforma::comando::FuturoComando`]).
pub type Futuro<'a> = eng_plataforma::comando::FuturoComando<'a>;
use std::sync::LazyLock;

pub mod base;
pub mod campanhas;
pub mod mercado;
pub mod painel;
pub mod propostas;
pub mod prospeccao;
pub mod radar;
pub mod sistema;
pub mod vendas;

// Os tipos de entrada e saída que vários módulos usam moram em `eng_plataforma::comando`.
pub use eng_plataforma::comando::{
    ArquivoAberto, Caminho, CampoDeTexto, Feito, Html, PastaAberta, PorId,
};

/// Todos os comandos tipados do Eng.
pub fn registro() -> &'static Registro<App> {
    static REGISTRO: LazyLock<Registro<App>> = LazyLock::new(|| {
        let mut r = Registro::novo();
        r.modulo::<painel::Painel>();
        r.modulo::<base::Base>();
        r.modulo::<vendas::Vendas>();
        r.modulo::<propostas::Propostas>();
        r.modulo::<mercado::MercadoEHipoteses>();
        r.modulo::<prospeccao::Prospeccao>();
        r.modulo::<campanhas::Campanhas>();
        r.modulo::<sistema::Sistema>();
        r.modulo::<radar::Radar>();
        // os comandos que moram nos crates dos módulos
        r.modulo::<eng_assistente::comandos::sistema::Sistema>();
        r.modulo::<eng_base::comandos::base::Base>();
        r.modulo::<eng_crm::comandos::carteira::ComandosCarteira>();
        r.modulo::<eng_crm::comandos::entrada::ComandosEntrada>();
        r.modulo::<eng_crm::comandos::qualificacao::ComandosQualificacao>();
        r.modulo::<eng_crm::comandos::parceiro::ComandosParceiro>();
        r.modulo::<eng_crm::comandos::erp::ComandosErp>();
        r.modulo::<eng_prospeccao::comandos::editais::ComandosEditais>();
        r.modulo::<eng_prospeccao::comandos::obras_cno::ComandosObrasCno>();
        r.modulo::<eng_crm::comandos::propostas::Propostas>();
        r.modulo::<eng_crm::comandos::vendas::Vendas>();
        r.modulo::<eng_prospeccao::comandos::base::Base>();
        r.modulo::<eng_prospeccao::comandos::campanhas::Campanhas>();
        r.modulo::<eng_prospeccao::comandos::mercado::MercadoEHipoteses>();
        r.modulo::<eng_prospeccao::comandos::prospeccao::Prospeccao>();
        r.modulo::<eng_prospeccao::comandos::radar::Radar>();
        r.modulo::<eng_prospeccao::comandos::setores::ComandosSetores>();
        r.modulo::<eng_prospeccao::comandos::sistema::Sistema>();
        r.modulo::<eng_prospeccao::comandos::vendas::Vendas>();
        r.modulo::<eng_prospeccao::comandos::treino::ComandosTreino>();
        r.modulo::<eng_sistema::comandos::sistema::Sistema>();
        r
    });
    &REGISTRO
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O arquivo de tipos das telas tem de bater com os comandos. Para regravar:
    /// `ENG_GERAR_TIPOS=1 cargo test -p eng-core tipos_das_telas_em_dia`.
    #[test]
    fn tipos_das_telas_em_dia() {
        let caminho = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../app/src/lib/gerado/api.ts"
        );
        let novo = registro().gerar_typescript();
        if std::env::var("ENG_GERAR_TIPOS").is_ok() {
            std::fs::create_dir_all(std::path::Path::new(caminho).parent().unwrap()).unwrap();
            std::fs::write(caminho, &novo).unwrap();
            return;
        }
        let atual = std::fs::read_to_string(caminho).unwrap_or_default();
        assert!(
            atual == novo,
            "app/src/lib/gerado/api.ts está desatualizado: rode ENG_GERAR_TIPOS=1 cargo test -p eng-core tipos_das_telas_em_dia"
        );
    }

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
