//! # eng-prospeccao
//!
//! Módulo Prospecção: base local da Receita, pesquisa na internet, campanhas e leads, validação de contatos,
//! Raio-X, e-mail, mensagens, fila, mapa de mercado, radar e o sistema de vendas.
//!
//! Crate de domínio da arquitetura 3.0 (etapa 5 da ADR 0022): só depende de crates de baixo
//! (`eng-plataforma` e os módulos que ele usa); quem junta tudo é o `eng-core`.

// `enum_texto!` (enums de estado gravados como texto) vem da plataforma.
#[macro_use]
extern crate eng_plataforma;

pub mod campanha;
pub mod comandos;
pub mod dossie;
pub mod editais;
pub mod email;
pub mod fila;
pub mod mapa;
pub mod mensagens;
pub mod mercado_ia;
pub mod obras_cno;
pub mod persona;
pub mod pesquisa;
pub mod publico;
pub mod radar;
pub mod raio_x;
pub mod receita;
pub mod roteiro;
pub mod treino;
pub mod validacao;
pub mod vendas;
