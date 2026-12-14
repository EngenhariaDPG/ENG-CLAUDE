//! Comandos deste crate (etapa 5 da ADR 0022): cada comando é genérico no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]) e o `eng-core` os registra para o `App`. O nome do arquivo segue o grupo de
//! comandos do núcleo de onde veio (a tela), e o `NOME` do módulo é o do registro de módulos
//! (`eng_sistema::modulos`).

pub mod base;
pub mod campanhas;
pub mod editais;
pub mod mapa;
pub mod mercado;
pub mod obras_cno;
pub mod prospeccao;
pub mod radar;
pub mod setores;
pub mod sistema;
pub mod treino;
pub mod vendas;
