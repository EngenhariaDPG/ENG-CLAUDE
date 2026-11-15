//! # eng-crm
//!
//! Módulo CRM: atividades e funil de oportunidades, catálogo de serviços, composição do preço, propostas
//! (revisões, envio, aceite: o aceite fecha a venda) a carteira (o que foi vendido, entrega, vencimento e
//! pós-venda) as entradas (o contato que chegou, tempo de resposta e números por canal) a
//! qualificação (ficha, roteiro da visita e objeções) e os parceiros que indicam clientes.
//!
//! Crate de domínio da arquitetura 3.0 (etapa 5 da ADR 0022): só depende de crates de baixo
//! (`eng-plataforma` e os módulos que ele usa); quem junta tudo é o `eng-core`.

// `enum_texto!` (enums de estado gravados como texto) vem da plataforma.
#[macro_use]
extern crate eng_plataforma;

pub mod carteira;
pub mod catalogo;
pub mod comandos;
pub mod crm;
pub mod entrada;
pub mod integracao;
pub mod parceiro;
pub mod precificacao;
pub mod proposta;
pub mod qualificacao;
