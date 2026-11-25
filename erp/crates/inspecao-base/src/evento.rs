//! Uma inspeção no calendário (o ERP monta em `agenda.rs`; o `.ics` e o celular usam).

use crate::periodicidade::Situacao;
use chrono::NaiveDate;
use serde::Serialize;
use ts_rs::TS;

/// Uma inspeção no calendário.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct EventoAgenda {
    /// O dia em que aparece.
    pub data: NaiveDate,
    /// O prazo (na atrasada, o dia que passou; nas outras, o mesmo dia).
    pub prazo: NaiveDate,
    /// Atrasada, próxima (dentro do aviso), depois ou feita.
    pub situacao: Situacao,
    /// O equipamento.
    pub equipamento_id: i64,
    /// Como o equipamento se chama.
    pub identificacao: String,
    /// O cliente (a locadora).
    pub parceiro_nome: String,
    /// A obra.
    pub obra_id: i64,
    /// O nome da obra.
    pub obra_nome: String,
    /// A construtora.
    pub construtora: Option<String>,
    /// A inspeção feita (só na feita).
    pub inspecao_id: Option<i64>,
}
