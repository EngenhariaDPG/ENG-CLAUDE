//! # eng-core
//!
//! Núcleo do Eng: a camada que junta os módulos. As regras de negócio moram nos crates de domínio
//! (`eng-base`, `eng-crm`, `eng-prospeccao` — etapa 5 da ADR 0022; desde a 2.22 só o Comercial, ADR
//! 0025) e a base comum na `eng-plataforma`; aqui ficam o estado do programa (`api::App`), os comandos
//! que as telas chamam (`comandos`), as tarefas de fundo (`tarefas`), as reações aos eventos
//! (`reacoes`), as telas que juntam vários módulos (`visoes`, `painel`, `busca`) e a varredura da
//! agenda (`varredura`).
//! O app desktop e a CLI apenas chamam [`api::App::chamar`].

pub mod api;
pub mod busca;
pub mod comandos;
pub mod erro;
pub mod painel;
pub mod progresso;
pub mod reacoes;
pub mod relatorio;
pub mod tarefas;
pub mod varredura;
pub mod visoes;

pub use db::Db;
pub use erro::{Erro, ErroApi, Resultado};

pub use eng_sistema::VERSAO;

#[cfg(test)]
mod testes_integracao;

// Os módulos de domínio moram nos crates `eng-*` (etapa 5 da ADR 0022); o núcleo os reexporta para
// as camadas de cima (comandos, tarefas, visões) e para os programas continuarem usando
// `eng_core::<módulo>`.
pub use eng_assistente::assistente;
pub use eng_base::{agenda, cadastros, calendario, cnpj, contato, empresa, escritorio, importar};
pub use eng_crm::{
    carteira, catalogo, crm, entrada, parceiro, precificacao, proposta, qualificacao,
};
pub use eng_prospeccao::{
    campanha, dossie, editais, email, fila, mensagens, mercado_ia, pesquisa, publico, radar,
    raio_x, receita, validacao, vendas,
};
#[cfg(windows)]
pub use eng_sistema::processo_restrito;
pub use eng_sistema::{
    arquivos, componentes, config, db, disco, ia, manutencao, modulos, navegador, servidor_postgres,
};
