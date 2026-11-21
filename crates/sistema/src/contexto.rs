//! O que um comando de módulo pode pedir ao servidor (etapa 5 da ADR 0022).
//!
//! Os comandos moram no crate do módulo dono e são genéricos no contexto: `impl<C: Contexto>
//! Comando<C> for X`. O `App` do `eng-core` implementa este trait; o que só o `App` sabe fazer
//! (tarefas de fundo, fila de campanhas, correio, visões que juntam módulos) fica nos comandos do
//! núcleo.

use crate::config::Config;
use crate::db::Db;
use crate::ia::Ia;
use eng_plataforma::erro::Resultado;
use std::future::Future;
use std::sync::Arc;

/// O servidor visto por um comando: banco, configuração e IA local.
pub trait Contexto: Sync + Send + 'static {
    /// A conexão com o banco; erro se o servidor ainda não conectou.
    fn db(&self) -> impl Future<Output = Resultado<Db>> + Send;
    /// A configuração atual (uma cópia).
    fn config(&self) -> impl Future<Output = Config> + Send;
    /// Troca a configuração e grava no disco (a primeira abertura, fase 7, por exemplo).
    fn mudar_config<F: FnOnce(&mut Config) + Send>(&self, mudar: F) -> impl Future<Output = Resultado<Config>> + Send;
    /// A IA local (liga sozinha quando alguém pede uma resposta).
    fn ia(&self) -> Arc<Ia>;
}
