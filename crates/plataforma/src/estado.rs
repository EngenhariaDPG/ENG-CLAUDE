//! Estados das entidades: enums gravados como texto e a máquina de estados.
//!
//! Toda entidade com ciclo de vida (proposta, projeto, OS, aditivo, lead…) declara o enum com
//! [`enum_texto!`](crate::enum_texto) e implementa [`Estado`] dizendo **só** quais passagens valem.
//! A conferência e o erro padrão ([`Erro::TransicaoInvalida`]) são escritos uma vez, aqui.
//!
//! ```
//! use eng_plataforma::{enum_texto, Estado};
//!
//! enum_texto! {
//!     /// Situação de um pedido de exemplo.
//!     Situacao { Aberto => "aberto", Fechado => "fechado" }
//! }
//!
//! impl Estado for Situacao {
//!     fn pode_ir_para(&self, para: Self) -> bool {
//!         matches!((self, para), (Situacao::Aberto, Situacao::Fechado))
//!     }
//! }
//!
//! assert!(Situacao::Aberto.conferir(Situacao::Fechado).is_ok());
//! assert!(Situacao::Fechado.conferir(Situacao::Aberto).is_err());
//! assert_eq!(Situacao::Aberto.proximos(), vec![Situacao::Fechado]);
//! ```

use crate::erro::{Erro, Resultado};

/// Enum gravado no banco como texto (`VARCHAR`). Implementado pela macro [`enum_texto!`](crate::enum_texto).
pub trait EnumTexto: Sized + Copy + PartialEq + 'static {
    /// Todos os valores, na ordem declarada.
    const TODOS: &'static [Self];
    /// Texto gravado no banco e enviado às telas (`snake_case`).
    fn as_str(&self) -> &'static str;
    /// Lê o texto do banco; texto desconhecido vira [`Erro::Parametros`].
    fn de_texto(s: &str) -> Resultado<Self>;
}

/// Máquina de estados de uma entidade.
///
/// Quem implementa diz só [`Estado::pode_ir_para`]; conferir a passagem, montar o erro e listar
/// os próximos estados vêm prontos. Regras que dependem de outros dados (ex.: "não conclui
/// projeto com OS aberta") continuam no serviço do módulo, depois de [`Estado::conferir`].
pub trait Estado: EnumTexto {
    /// A passagem de `self` para `para` é permitida?
    fn pode_ir_para(&self, para: Self) -> bool;

    /// Confere a passagem; se proibida, devolve [`Erro::TransicaoInvalida`] com os dois estados.
    fn conferir(&self, para: Self) -> Resultado<()> {
        if self.pode_ir_para(para) {
            Ok(())
        } else {
            Err(Erro::TransicaoInvalida {
                de: self.as_str().into(),
                para: para.as_str().into(),
            })
        }
    }

    /// Estados para onde dá para ir a partir deste (para as telas oferecerem só o permitido).
    fn proximos(&self) -> Vec<Self> {
        Self::TODOS
            .iter()
            .copied()
            .filter(|p| self.pode_ir_para(*p))
            .collect()
    }
}

/// Declara um enum de estado gravado como texto no banco, com conversão de/para `&str`,
/// serialização em `snake_case`, `Display`, o trait [`EnumTexto`] e o tipo das telas (`ts_rs::TS`;
/// a crate que usa a macro depende de `ts-rs`).
///
/// ```
/// eng_plataforma::enum_texto! {
///     /// Prioridade de exemplo.
///     Prioridade { Alta => "alta", Baixa => "baixa" }
/// }
/// assert_eq!(Prioridade::de_texto("alta").unwrap(), Prioridade::Alta);
/// assert_eq!(Prioridade::Baixa.to_string(), "baixa");
/// ```
#[macro_export]
macro_rules! enum_texto {
    ($(#[$m:meta])* $nome:ident { $($(#[$vm:meta])* $v:ident => $s:literal),* $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
        #[serde(rename_all = "snake_case")]
        $(#[$m])*
        pub enum $nome { $($(#[$vm])* #[allow(missing_docs)] $v),* }

        impl $nome {
            /// Todos os valores, na ordem da declaração.
            pub const TODOS: &'static [$nome] = &[$($nome::$v),*];

            /// O texto gravado no banco e usado pelas telas.
            pub fn as_str(&self) -> &'static str {
                match self { $($nome::$v => $s),* }
            }

            /// O valor a partir do texto; erro se o texto não é um dos valores.
            pub fn de_texto(s: &str) -> $crate::erro::Resultado<Self> {
                match s {
                    $($s => Ok($nome::$v),)*
                    _ => Err($crate::erro::Erro::Parametros(format!(
                        "valor inválido para {}: {s}", stringify!($nome)
                    ))),
                }
            }
        }

        impl $crate::estado::EnumTexto for $nome {
            const TODOS: &'static [$nome] = $nome::TODOS;
            fn as_str(&self) -> &'static str {
                $nome::as_str(self)
            }
            fn de_texto(s: &str) -> $crate::erro::Resultado<Self> {
                $nome::de_texto(s)
            }
        }

        impl std::fmt::Display for $nome {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}
