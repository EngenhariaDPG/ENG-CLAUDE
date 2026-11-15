//! Modelo das fontes públicas: a evidência, a consulta e o link (o Raio-X usa os mesmos).

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um fato curto e verificável sobre a empresa, com a fonte (ADR 0026).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[ts(rename = "EvidenciaRaioX")]
pub struct Evidencia {
    /// Número da evidência no Raio-X (E1, E2…); a IA cita por ele.
    pub numero: u32,
    /// Fonte: receita, site, busca, maps, cnes, autocompletar…
    pub fonte: String,
    /// O fato, em uma frase curta.
    pub fato: String,
    /// Tema do vocabulário que o fato indica, se indica.
    pub tema: Option<String>,
    /// Endereço para conferir.
    pub url: Option<String>,
    /// Data do fato, quando a fonte informa.
    pub data: Option<NaiveDate>,
    /// forte (registro oficial, categoria declarada), media (texto do site) ou fraca (busca).
    pub forca: String,
    /// É um risco (dívida ativa, recuperação judicial), não uma necessidade: vai para "atenção"
    /// e nunca indica serviço.
    #[serde(default)]
    pub risco: bool,
}

/// Uma consulta a uma fonte e como terminou.
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct Consulta {
    /// Fonte consultada.
    pub fonte: String,
    /// ok, nada, falhou, bloqueado, pulado.
    pub situacao: String,
    /// Detalhe para a tela (o que achou, o erro, por que pulou).
    pub detalhe: String,
    /// Quando foi feita.
    pub em: Option<NaiveDateTime>,
}

/// Consulta que você abre no navegador (a fonte pede captcha ou login).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
pub struct LinkConsulta {
    /// O que é.
    pub rotulo: String,
    /// Onde abrir.
    pub url: String,
    /// Para que serve (o que olhar lá).
    pub motivo: String,
}
