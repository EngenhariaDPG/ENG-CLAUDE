//! A conciliação bancária do Financeiro 1.1: o extrato OFX do banco entra, cada lançamento é ligado
//! a uma baixa (o pagamento ou o recebimento que ele comprova) e o saldo do programa bate com o do
//! banco.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | OFX | [`ofx`] | a leitura do arquivo (SGML ou XML, UTF-8 ou Windows-1252) |
//! | sugestão | [`sugestao`] | que título ou baixa cada lançamento pode ser |
//! | serviço | [`servico`] | importar, conciliar com um clique, pôr de lado, desfazer |

pub mod ofx;
pub mod servico;
pub mod sugestao;
