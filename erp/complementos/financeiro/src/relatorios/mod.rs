//! Os relatórios do Financeiro 1.1: o DRE gerencial ([`dre`]) e a cobrança dos atrasados
//! ([`cobranca`]); o [`servico`] busca os números no banco e grava os contatos de cobrança.

pub mod cobranca;
pub mod dre;
pub mod servico;
