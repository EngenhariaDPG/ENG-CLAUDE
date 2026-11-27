//! Os comandos da lista "Vindos do celular" (F8-R13): listar, aceitar (criar novo ou "é o mesmo que"),
//! recusar e "Aceitar tudo". O núcleo registra pelo [`crate::comandos::ModuloEquipamentos`].

use crate::mudancas_servico::{self, ResultadoAceitarTudo, ResumoMudanca};
use eng_plataforma::comando::Comando;
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// A lista "Vindos do celular".
#[derive(Debug, Deserialize, TS)]
pub struct CampoMudancasListar {
    /// Também as já aceitas ou recusadas (as 300 mais novas).
    #[ts(optional = nullable)]
    pub todas: Option<bool>,
}

impl<C: Contexto> Comando<C> for CampoMudancasListar {
    const NOME: &'static str = "campo_mudancas_listar";
    type Saida = Vec<ResumoMudanca>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        mudancas_servico::listar(&app.db().await?, self.todas.unwrap_or(false)).await
    }
}

/// Aceita uma mudança do celular: grava a ficha (ou liga a coisa nova a uma ficha que já existe).
#[derive(Debug, Deserialize, TS)]
pub struct CampoMudancaAceitar {
    /// A mudança.
    pub id: i64,
    /// "É o mesmo que": a ficha do ERP que já é a coisa nova (vazio = criar nova).
    #[ts(optional = nullable)]
    pub mesmo_que: Option<i64>,
}

impl<C: Contexto> Comando<C> for CampoMudancaAceitar {
    const NOME: &'static str = "campo_mudanca_aceitar";
    type Saida = i64;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        mudancas_servico::aceitar(&app.db().await?, self.id, self.mesmo_que).await
    }
}

/// Recusa uma mudança do celular e as que dependem dela (ficam arquivadas).
#[derive(Debug, Deserialize, TS)]
pub struct CampoMudancaRecusar {
    /// A mudança.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for CampoMudancaRecusar {
    const NOME: &'static str = "campo_mudanca_recusar";
    type Saida = i64;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        Ok(mudancas_servico::recusar(&app.db().await?, self.id).await? as i64)
    }
}

/// Aceita todas as mudanças que esperam, na ordem (clientes, obras, equipamentos, idas…).
#[derive(Debug, Deserialize, TS)]
pub struct CampoMudancasAceitarTudo {}

impl<C: Contexto> Comando<C> for CampoMudancasAceitarTudo {
    const NOME: &'static str = "campo_mudancas_aceitar_tudo";
    type Saida = ResultadoAceitarTudo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        mudancas_servico::aceitar_tudo(&app.db().await?).await
    }
}
