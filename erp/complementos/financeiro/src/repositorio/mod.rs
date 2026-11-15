//! Todo o SQL do complemento: títulos e baixas em [`titulos`]; contas, categorias e despesas fixas
//! em [`cadastros`]; o controle das migrações em [`migracoes`]; no Financeiro 1.1, as tabelas
//! fiscais em [`fiscal`], o extrato em [`extrato`], os relatórios e a cobrança em [`relatorios`] e
//! as notas anexadas em [`anexos`]. As tabelas ficam no schema `financeiro` (o único no `search_path`).

pub mod anexos;
pub mod cadastros;
pub mod extrato;
pub mod fiscal;
pub mod migracoes;
pub mod relatorios;
pub mod titulos;
