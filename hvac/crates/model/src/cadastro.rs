//! O cadastro do usuário: equipamentos e terminais que ele mesmo preenche.
//!
//! Nenhuma marca vem de fábrica (decisão do Denys): o programa só sabe os **campos** que cada tipo
//! precisa. O cadastro fica fora do projeto (`%APPDATA%\eng-hvac\cadastro.json`), para valer em
//! todas as obras.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Tipo de item do cadastro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TipoItem {
    /// Evaporadora (unidade interna) ou equipamento compacto.
    Evaporadora,
    /// Condensadora (unidade externa).
    Condensadora,
    /// Difusor de insuflamento.
    Difusor,
    /// Grelha de retorno ou de exaustão.
    Grelha,
    /// Veneziana de tomada de ar externo.
    Veneziana,
    /// Filtro de ar.
    Filtro,
    /// Ventilador (insuflamento ou ar externo).
    Ventilador,
    /// Exaustor.
    Exaustor,
}

/// Um modelo cadastrado pelo usuário.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct ItemCadastro {
    /// Identificador (dado pelo programa).
    pub id: u64,
    /// Tipo.
    pub tipo: TipoItem,
    /// Fabricante (digitado pelo usuário).
    pub fabricante: String,
    /// Modelo ou código de catálogo.
    pub modelo: String,
    /// Capacidade de refrigeração (kcal/h). Zero quando não se aplica.
    pub capacidade_kcal_h: f64,
    /// Vazão nominal (m³/h). Zero quando não se aplica.
    pub vazao_m3_h: f64,
    /// Potência elétrica (W). Zero quando não se aplica.
    pub potencia_w: f64,
    /// Pressão estática disponível ou perda (Pa). Zero quando não se aplica.
    pub pressao_pa: f64,
    /// Observações livres (tensão, gás, classe de filtro…).
    pub observacao: String,
}

impl Default for ItemCadastro {
    fn default() -> Self {
        ItemCadastro {
            id: 0,
            tipo: TipoItem::Evaporadora,
            fabricante: String::new(),
            modelo: String::new(),
            capacidade_kcal_h: 0.0,
            vazao_m3_h: 0.0,
            potencia_w: 0.0,
            pressao_pa: 0.0,
            observacao: String::new(),
        }
    }
}

/// O cadastro inteiro do usuário.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct Cadastro {
    /// Itens, na ordem em que foram cadastrados.
    pub itens: Vec<ItemCadastro>,
    /// Próximo id livre.
    pub proximo_id: u64,
}
