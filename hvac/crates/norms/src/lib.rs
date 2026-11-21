//! Biblioteca normativa do Eng HVAC.
//!
//! Os dados ficam em `hvac/dados/normas.json`, embutido no programa na compilação: para mudar uma
//! regra de fábrica, edite o JSON (não o código). O usuário edita as regras de cada projeto na tela
//! "Projeto e normas"; o projeto guarda a sua cópia ([`hvac_model::Projeto::categorias`]).
//!
//! Este crate só **guarda e entrega** as regras. Quem aplica as regras a um ambiente é o
//! `hvac-air` (vazões) e o `hvac-calc` (lista de não conformidades).

use hvac_model::CategoriaUso;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use ts_rs::TS;

/// O JSON da biblioteca, embutido.
const NORMAS_JSON: &str = include_str!("../../../dados/normas.json");

/// Uma norma do quadro de normas (vai para o memorial).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Norma {
    /// Identificador ("nbr16401-3").
    pub id: String,
    /// Código ("ABNT NBR 16401-3").
    pub codigo: String,
    /// Título.
    pub titulo: String,
    /// O que o programa usa dela.
    pub uso: String,
}

/// A biblioteca inteira.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Biblioteca {
    /// Quadro de normas.
    pub normas: Vec<Norma>,
    /// Exigências por tipo de uso.
    pub categorias: Vec<CategoriaUso>,
}

/// A biblioteca de fábrica (lida uma vez).
///
/// # Panics
/// Se o JSON embutido estiver quebrado: é erro de quem editou o arquivo, e o teste
/// [`testes::biblioteca_le`] pega antes de chegar ao usuário.
pub fn biblioteca() -> &'static Biblioteca {
    static B: OnceLock<Biblioteca> = OnceLock::new();
    B.get_or_init(|| serde_json::from_str(NORMAS_JSON).expect("hvac/dados/normas.json inválido"))
}

/// Cópia das categorias de fábrica, para um projeto novo.
pub fn categorias_padrao() -> Vec<CategoriaUso> {
    biblioteca().categorias.clone()
}

/// A norma com este id.
pub fn norma(id: &str) -> Option<&'static Norma> {
    biblioteca().normas.iter().find(|n| n.id == id)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn biblioteca_le() {
        let b = biblioteca();
        assert!(b.normas.len() >= 10);
        assert!(b.categorias.iter().any(|c| c.id == "escritorio"));
        assert!(norma("nbr16401-3").is_some());
    }

    #[test]
    fn ids_unicos_e_niveis_completos() {
        let b = biblioteca();
        let mut ids: Vec<&str> = b.categorias.iter().map(|c| c.id.as_str()).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), n, "id de categoria repetido");
        for c in &b.categorias {
            // Fp e Fa vêm vazios ou com os três níveis, nunca pela metade
            assert!(matches!(c.fp_l_s_pessoa.len(), 0 | 3), "{}", c.id);
            assert!(matches!(c.fa_l_s_m2.len(), 0 | 3), "{}", c.id);
            assert!(!c.fonte.is_empty(), "{} sem fonte", c.id);
        }
    }

    #[test]
    fn nada_vem_marcado_como_conferido() {
        // quem confere é o responsável técnico, não o programa
        assert!(biblioteca().categorias.iter().all(|c| !c.conferido));
    }
}
