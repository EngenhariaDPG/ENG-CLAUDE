//! Todo o SQL do complemento: títulos e baixas em [`titulos`]; contas, categorias e despesas fixas
//! em [`cadastros`]; o controle das migrações em [`migracoes`]. As tabelas ficam no schema `financeiro` (o único no `search_path`).

pub mod cadastros;
pub mod migracoes;
pub mod titulos;
