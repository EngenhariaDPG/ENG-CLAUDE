//! # eng-plataforma
//!
//! A base comum de todos os módulos do Eng (Camada A da arquitetura, ADR 0022). Tudo o que mais de um
//! módulo precisa e que não é regra de negócio mora aqui, **uma vez só**:
//!
//! | Módulo | O que tem |
//! | --- | --- |
//! | [`comando`] | comandos tipados ([`comando::Comando`]), módulos e o registro que despacha e gera os tipos das telas |
//! | [`dinheiro`] | arredondar para centavos, "R$ 1.234,56", separador de milhar |
//! | [`erro`] | o erro padrão ([`Erro`]) e a forma entregue às telas |
//! | [`banco`] | o tipo do banco, transação, auditoria, códigos legíveis e a origem das gravações |
//! | [`evento`] | eventos de domínio: um módulo avisa, os interessados reagem na mesma transação |
//! | [`repositorio`] | o lugar do SQL de uma entidade ([`Repositorio`]): buscar, travar, arquivar prontos |
//! | [`estado`] | enums gravados como texto ([`enum_texto!`]) e a máquina de estados ([`Estado`]) |
//! | [`texto`] | normalização para busca (igual à `eng_norm` do banco), escape de HTML, dígitos |
//! | [`tarefa`] | tarefas de fundo ([`tarefa::TarefaDeFundo`]) e o agendador; trabalhos sob pedido com andamento |
//! | [`tempo`] | hoje, agora, data no formato brasileiro, fuso local |
//! | [`campos`] | validação de campos comuns: obrigatório, opcional, CNPJ, UF, e-mail, paginação |
//!
//! O que **não** entra aqui: regra de negócio (fica no módulo dono), conexão e migrações (dependem do
//! registro de módulos, ficam no núcleo) e qualquer coisa que conheça uma tabela de um módulo.

#![deny(missing_docs)]

pub mod banco;
pub mod campos;
pub mod comando;
pub mod dinheiro;
pub mod erro;
pub mod estado;
pub mod evento;
pub mod faixas;
pub mod repositorio;
pub mod tarefa;
pub mod tempo;
pub mod texto;

pub use banco::{Db, Tx};
pub use erro::{Erro, Resultado};
pub use estado::{EnumTexto, Estado};
pub use repositorio::Repositorio;
