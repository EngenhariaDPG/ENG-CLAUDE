//! Comandos deste crate (etapa 5 da ADR 0022): cada comando é genérico no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]) e o `eng-core` os registra para o `App`. O nome do arquivo segue o grupo de
//! comandos do núcleo de onde veio (a tela), e o `NOME` do módulo é o do registro de módulos
//! (`eng_sistema::modulos`).

pub mod carteira;
pub mod entrada;
pub mod erp;
pub mod parceiro;
pub mod propostas;
pub mod qualificacao;
pub mod vendas;
