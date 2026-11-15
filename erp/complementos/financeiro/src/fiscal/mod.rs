//! O fiscal do Financeiro 1.1: as regras de imposto e de retenção são **dados com data de início**
//! (tabelas que o usuário edita na tela), não código. Lei nova = linha nova a partir do dia em que
//! passa a valer; a antiga continua valendo para trás, e nenhum programa precisa ser atualizado.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | regime, faixas, tributos, retenções e a regra da linha que vale ([`modelo::vigente`]) |
//! | apuração | [`apuracao`] | o DAS do Simples (faixa, fator R) e os tributos sobre a receita |
//! | retenções | [`retencoes`] | o que o cliente retém numa nota |
//! | serviço | [`servico`] | as tabelas, a apuração com os números do banco e o lançamento a pagar |

pub mod apuracao;
pub mod modelo;
pub mod retencoes;
pub mod servico;
