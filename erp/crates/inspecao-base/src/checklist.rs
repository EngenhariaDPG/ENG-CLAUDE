//! Um item do checklist (o modelo do tipo ou o do equipamento), igual no ERP e no celular.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um item do checklist (o modelo do tipo ou o do equipamento). Nas telas é `ItemChecklistEquipamento`
/// (o catálogo já tem um `ItemChecklist`).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[ts(rename = "ItemChecklistEquipamento")]
pub struct ItemChecklist {
    /// Identificador do item (as respostas da inspeção usam ele).
    pub id: String,
    /// O que verificar.
    pub texto: String,
}
