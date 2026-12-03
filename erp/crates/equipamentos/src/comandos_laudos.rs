//! Comandos do laudo técnico (fase 12, F12-R01, F12-R03 e F12-R04). Os nomes começam por `equipamento_` (o dono no
//! registro).

use crate::laudos::{self, DadosLaudo, Laudo, LaudoDaInspecao};
use eng_plataforma::comando::{Comando, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Registra os comandos deste arquivo no módulo `nome`.
pub fn registrar<C: Contexto>(r: &mut Registro<C>, nome: &'static str) {
    r.registrar::<EquipamentoLaudoDaInspecao>(nome);
    r.registrar::<EquipamentoLaudoPrevia>(nome);
    r.registrar::<EquipamentoLaudoEmitir>(nome);
    r.registrar::<EquipamentoLaudoListar>(nome);
}

/// A tela do laudo de uma inspeção: o laudo emitido e a sugestão.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoLaudoDaInspecao {
    /// A inspeção.
    pub inspecao_id: i64,
}

impl<C: Contexto> Comando<C> for EquipamentoLaudoDaInspecao {
    const NOME: &'static str = "equipamento_laudo_da_inspecao";
    type Saida = LaudoDaInspecao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        laudos::da_inspecao(&app.db().await?, self.inspecao_id).await
    }
}

/// A prévia do laudo em PDF (endereço `data:`), sem gravar.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoLaudoPrevia {
    /// A inspeção.
    pub inspecao_id: i64,
    /// A conclusão, o parecer e as recomendações como estão na tela.
    pub dados: DadosLaudo,
}

impl<C: Contexto> Comando<C> for EquipamentoLaudoPrevia {
    const NOME: &'static str = "equipamento_laudo_previa";
    type Saida = String;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        laudos::previa(&app.db().await?, self.inspecao_id, self.dados).await
    }
}

/// Emite o laudo (ou emite de novo), com o PDF nos documentos do cliente.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoLaudoEmitir {
    /// A inspeção.
    pub inspecao_id: i64,
    /// A conclusão, o parecer e as recomendações.
    pub dados: DadosLaudo,
}

impl<C: Contexto> Comando<C> for EquipamentoLaudoEmitir {
    const NOME: &'static str = "equipamento_laudo_emitir";
    type Saida = Laudo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        laudos::emitir(&app.db().await?, self.inspecao_id, self.dados).await
    }
}

/// Os laudos do equipamento.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoLaudoListar {
    /// O equipamento.
    pub equipamento_id: i64,
}

impl<C: Contexto> Comando<C> for EquipamentoLaudoListar {
    const NOME: &'static str = "equipamento_laudo_listar";
    type Saida = Vec<Laudo>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        laudos::do_equipamento(&app.db().await?, self.equipamento_id).await
    }
}
