//! Comandos do laudo técnico (fase 12, F12-R01, F12-R03 e F12-R04) e do relatório da obra (fase 18, F18-R04). Os nomes começam por `equipamento_` (o dono no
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
    r.registrar::<EquipamentoInspecaoRelatorioDaObra>(nome);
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

/// O relatório da obra da inspeção (fase 18, F18-R04): completo ou só a parte da obra, como diz o cadastro da obra.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoInspecaoRelatorioDaObra {
    /// A inspeção.
    pub inspecao_id: i64,
}

/// O PDF gerado na hora (endereço `data:`) e o nome do arquivo.
#[derive(Debug, serde::Serialize, TS)]
pub struct RelatorioDaObra {
    /// O PDF em endereço `data:application/pdf;base64,…`.
    pub pdf: String,
    /// O nome do arquivo ("relatorio-obra-INS-2026-0001.pdf").
    pub nome: String,
}

impl<C: Contexto> Comando<C> for EquipamentoInspecaoRelatorioDaObra {
    const NOME: &'static str = "equipamento_inspecao_relatorio_da_obra";
    type Saida = RelatorioDaObra;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let (pdf, nome) =
            crate::relatorio_da_obra::gerar(&app.db().await?, self.inspecao_id).await?;
        Ok(RelatorioDaObra { pdf, nome })
    }
}
