//! # eng-erp-integracao — a conversa com o Eng CRM (ERP 0.7, ADR 0039 e 0043)
//!
//! O Eng CRM (o antigo Eng Comercial) e o Eng ERP são programas separados, cada um com o seu banco,
//! que conversam pela porta de integração do Eng CRM com uma chave (contrato v1,
//! `docs/integracao/eng-erp-v1.md`, tipos em `eng_protocolo::integracao_v1`).
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | regras | [`modelo`] | conexão; cliente → parceiro, serviço → catálogo, venda → contrato ou OS (rascunho) |
//! | cliente HTTP | [`cliente`] | os pedidos à porta do Eng CRM |
//! | chegada | [`entrada`] | clientes e serviços no cadastro; vendas, perdas e "Orçar no ERP" na caixa de entrada |
//! | ações | [`acoes`] | criar contrato, OS ou orçamento de um pedido; descartar |
//! | volta | [`saida`] | os avisos de proposta, contrato, OS e fatura, com fila |
//! | conversa | [`sincronia`] | carga inicial, leitura dos avisos, confirmação e envio |
//! | Eng Gestão | [`legado`] | a importação dos contratos e contas antigos |
//! | v2 (1.6) | [`v2`] | o catálogo e os contratos ativos para o CRM; os dados da empresa de lá |
//! | tela e comandos | [`servico`], [`comandos`] | |
//! | SQL | [`repositorio`] | schema `integracao` |
//!
//! Nada vira contrato ativo sozinho: o que chega vai para a caixa de entrada e o engenheiro decide.

pub mod acoes;
pub mod cliente;
pub mod comandos;
pub mod entrada;
pub mod legado;
pub mod modelo;
pub mod repositorio;
pub mod saida;
pub mod servico;
pub mod sincronia;
pub mod v2;
