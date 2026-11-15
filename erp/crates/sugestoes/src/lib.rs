//! # eng-erp-sugestoes
//!
//! As sugestões da IA local no Eng ERP (0.8, ADR 0044). Regra permanente: **tudo funciona à mão e a
//! IA só sugere** — nada aqui grava; a tela mostra a sugestão e a pessoa aceita, muda ou descarta.
//!
//! | Sugestão | Módulo | Sem a IA |
//! | --- | --- | --- |
//! | Itens do orçamento a partir do pedido do cliente | [`itens`] | os serviços do catálogo com mais palavras em comum |
//! | Texto de apresentação da proposta | [`textos::apresentacao`] | um texto montado com o cliente, os serviços, o prazo e as condições |
//! | Relato do que foi feito na OS | [`textos::relato`] | o checklist, as horas, os materiais e as não conformidades em frases |
//! | Resumo do contrato | [`textos::resumo_contrato`] | o resumo montado com valores, prazos, parcelas e avisos |
//! | Leitura da nota fiscal (XML ou PDF) | [`nota`] | o XML é lido por inteiro; do PDF, o que as regras acham (CNPJ, valor, datas, número) |
//!
//! Sem a IA instalada (ou se ela falhar) a sugestão sai pelo caminho sem IA, e a tela diz isso.
//! Os dados chegam prontos do núcleo (que lê o banco); aqui não há SQL.

pub mod itens;
pub mod nota;
pub mod textos;

use eng_sistema::config::ConfigIa;
use eng_sistema::ia::{self, Esquema, Ia};
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// Uma sugestão: o valor e como foi feita.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Sugestao<T> {
    /// O que se sugere.
    pub valor: T,
    /// Feita pela IA (falso: pelo caminho sem IA).
    pub com_ia: bool,
    /// O que a tela deve dizer (IA não instalada, a IA falhou…).
    pub aviso: Option<String>,
}

impl<T> Sugestao<T> {
    /// A sugestão feita sem a IA, com o motivo.
    pub fn sem_ia(valor: T, aviso: impl Into<String>) -> Self {
        Sugestao {
            valor,
            com_ia: false,
            aviso: Some(aviso.into()),
        }
    }

    /// A sugestão feita pela IA.
    pub fn da_ia(valor: T) -> Self {
        Sugestao {
            valor,
            com_ia: true,
            aviso: None,
        }
    }
}

/// O aviso de quando a IA não está instalada.
pub const SEM_IA: &str =
    "Sugestão sem a IA (instale em Configurações → IA local para uma sugestão melhor)";

/// A IA está pronta para usar (modelo instalado ou servidor externo configurado)?
pub fn ia_pronta(cfg: &ConfigIa) -> bool {
    let externa = cfg
        .url_externa
        .as_ref()
        .is_some_and(|u| !u.trim().is_empty());
    externa || ia::instalacao(cfg).problema.is_none()
}

/// Pergunta à IA, presa ao `esquema`. `Err(aviso)` quando não dá para usar a IA agora: a
/// sugestão segue pelo caminho sem IA com esse aviso.
pub async fn perguntar(
    ia_srv: &Ia,
    cfg: &ConfigIa,
    sistema: &str,
    usuario: &str,
    esquema: &Esquema,
    max_tokens: u32,
) -> Result<Value, String> {
    if !ia_pronta(cfg) {
        return Err(SEM_IA.into());
    }
    ia_srv
        .gerar(cfg, sistema, usuario, esquema, max_tokens)
        .await
        .map(|g| g.json)
        .map_err(|e| format!("A IA não respondeu ({e}); sugestão sem a IA"))
}
