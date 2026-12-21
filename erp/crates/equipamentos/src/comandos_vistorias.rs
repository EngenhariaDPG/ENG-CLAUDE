//! Comandos da aba Vistorias (fase 31, F31-R01 e F31-R02): a lista agrupada e o relatório do período. Os nomes
//! começam por `equipamento_` (o dono no registro).

use crate::relatorio_vistorias::{self, RelatorioVistorias};
use crate::vistorias::{self, FiltroVistorias, PainelVistorias};
use eng_plataforma::comando::{Comando, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Registra os comandos deste arquivo no módulo `nome`.
pub fn registrar<C: Contexto>(r: &mut Registro<C>, nome: &'static str) {
    r.registrar::<EquipamentoVistorias>(nome);
    r.registrar::<EquipamentoVistoriasRelatorio>(nome);
}

/// [F31-R01] As vistorias do período e dos filtros, agrupadas, com os totais.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoVistorias {
    /// O período, os filtros e o agrupamento.
    pub filtro: FiltroVistorias,
}

impl<C: Contexto> Comando<C> for EquipamentoVistorias {
    const NOME: &'static str = "equipamento_vistorias";
    type Saida = PainelVistorias;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        vistorias::listar(&app.db().await?, &self.filtro).await
    }
}

/// [F31-R02] O relatório do período em PDF: só o resumo ou, com `completos`, o resumo e cada vistoria inteira.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoVistoriasRelatorio {
    /// O período, os filtros e o agrupamento da tela.
    pub filtro: FiltroVistorias,
    /// Junta o relatório completo de cada vistoria depois do resumo.
    pub completos: bool,
}

impl<C: Contexto> Comando<C> for EquipamentoVistoriasRelatorio {
    const NOME: &'static str = "equipamento_vistorias_relatorio";
    type Saida = RelatorioVistorias;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        relatorio_vistorias::gerar(&app.db().await?, &self.filtro, self.completos).await
    }
}
