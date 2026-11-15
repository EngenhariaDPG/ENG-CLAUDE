//! Comandos do Contrato: genéricos no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]); o núcleo do ERP os registra (`eng-erp-nucleo`).

use crate::alteracao::{Aditivo, Encerramento, Reajuste, Renovacao};
use crate::modelo::DadosContrato;
use crate::mudancas;
use crate::parcelas::NovaParcela;
use crate::servico::{self, ContratoCompleto, Painel, ResumoContrato, TotaisContrato};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O módulo Contrato no registro de comandos.
pub struct Contrato;

impl<C: Contexto> Modulo<C> for Contrato {
    const NOME: &'static str = "contrato";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<ContratoListar>(nome);
        r.registrar::<ContratoPainel>(nome);
        r.registrar::<ContratoVer>(nome);
        r.registrar::<ContratoNovo>(nome);
        r.registrar::<ContratoDoOrcamento>(nome);
        r.registrar::<ContratoSalvar>(nome);
        r.registrar::<ContratoPrevia>(nome);
        r.registrar::<ContratoAtivar>(nome);
        r.registrar::<ContratoArquivar>(nome);
        r.registrar::<ContratoAditivo>(nome);
        r.registrar::<ContratoReajustar>(nome);
        r.registrar::<ContratoRenovar>(nome);
        r.registrar::<ContratoTerminar>(nome);
        r.registrar::<ContratoDocumento>(nome);
    }
}

/// Um comando que só leva o id do contrato.
macro_rules! comando_do_id {
    ($(#[$m:meta])* $nome:ident, $cmd:literal, $saida:ty, $f:path) => {
        $(#[$m])*
        #[derive(Debug, Deserialize, TS)]
        pub struct $nome {
            /// Id do contrato.
            pub id: i64,
        }

        impl<C: Contexto> Comando<C> for $nome {
            const NOME: &'static str = $cmd;
            type Saida = $saida;
            async fn executar(self, app: &C) -> Resultado<Self::Saida> {
                $f(&app.db().await?, self.id).await
            }
        }
    };
}

/// Um comando que leva o id do contrato e um pedido.
macro_rules! comando_com_pedido {
    ($(#[$m:meta])* $nome:ident, $cmd:literal, $campo:ident: $tipo:ty, $f:path) => {
        $(#[$m])*
        #[derive(Debug, Deserialize, TS)]
        pub struct $nome {
            /// Id do contrato.
            pub id: i64,
            /// O pedido.
            pub $campo: $tipo,
        }

        impl<C: Contexto> Comando<C> for $nome {
            const NOME: &'static str = $cmd;
            type Saida = ContratoCompleto;
            async fn executar(self, app: &C) -> Resultado<Self::Saida> {
                $f(&app.db().await?, self.id, self.$campo).await
            }
        }
    };
}

/// A lista de contratos (sem os descartados).
#[derive(Debug, Deserialize, TS)]
pub struct ContratoListar {
    /// Parte do código, do título ou do cliente.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// Só este status (rascunho, ativo, encerrado, cancelado).
    #[ts(optional = nullable)]
    pub status: Option<String>,
    /// Só o contrato feito deste orçamento.
    #[ts(optional = nullable)]
    pub orcamento_id: Option<i64>,
}

impl<C: Contexto> Comando<C> for ContratoListar {
    const NOME: &'static str = "contrato_listar";
    type Saida = Vec<ResumoContrato>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let status = self.status.as_deref().filter(|s| !s.is_empty());
        servico::listar(
            &app.db().await?,
            self.busca.as_deref(),
            status,
            self.orcamento_id,
        )
        .await
    }
}

/// O resumo dos contratos para o Início (a renovar, a reajustar, parcelas vencidas e próximas).
#[derive(Debug, Deserialize, TS)]
pub struct ContratoPainel {}

impl<C: Contexto> Comando<C> for ContratoPainel {
    const NOME: &'static str = "contrato_painel";
    type Saida = Painel;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::painel(&app.db().await?).await
    }
}

comando_do_id!(
    /// O contrato completo, com as parcelas e o histórico.
    ContratoVer, "contrato_ver", ContratoCompleto, servico::ver
);
comando_do_id!(
    /// Ativa o rascunho (gera as parcelas previstas).
    ContratoAtivar, "contrato_ativar", ContratoCompleto, servico::ativar
);
comando_do_id!(
    /// Descarta o rascunho (arquivado).
    ContratoArquivar, "contrato_arquivar", (), servico::arquivar
);

/// Os dados de um contrato novo em branco.
#[derive(Debug, Deserialize, TS)]
pub struct ContratoNovo {}

impl<C: Contexto> Comando<C> for ContratoNovo {
    const NOME: &'static str = "contrato_novo";
    type Saida = DadosContrato;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        Ok(servico::novo())
    }
}

/// O rascunho a partir do orçamento aceito (não grava).
#[derive(Debug, Deserialize, TS)]
pub struct ContratoDoOrcamento {
    /// Id do orçamento aceito.
    pub orcamento_id: i64,
}

impl<C: Contexto> Comando<C> for ContratoDoOrcamento {
    const NOME: &'static str = "contrato_do_orcamento";
    type Saida = DadosContrato;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::do_orcamento(&app.db().await?, self.orcamento_id).await
    }
}

/// Grava o rascunho (sem `id`, cria com o próximo código).
#[derive(Debug, Deserialize, TS)]
pub struct ContratoSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// Os dados.
    pub dados: DadosContrato,
}

impl<C: Contexto> Comando<C> for ContratoSalvar {
    const NOME: &'static str = "contrato_salvar";
    type Saida = ContratoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// As parcelas que o contrato geraria e as contas.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Previa {
    /// As parcelas.
    pub parcelas: Vec<NovaParcela>,
    /// As contas.
    pub totais: TotaisContrato,
}

/// A prévia das parcelas enquanto você edita (não grava).
#[derive(Debug, Deserialize, TS)]
pub struct ContratoPrevia {
    /// Os dados como estão na tela.
    pub dados: DadosContrato,
}

impl<C: Contexto> Comando<C> for ContratoPrevia {
    const NOME: &'static str = "contrato_previa";
    type Saida = Previa;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        let (parcelas, totais) = servico::previa(self.dados)?;
        Ok(Previa { parcelas, totais })
    }
}

comando_com_pedido!(
    /// Registra um aditivo (valor, valor a mais, prazo, escopo).
    ContratoAditivo, "contrato_aditivo", aditivo: Aditivo, mudancas::aditivo
);
comando_com_pedido!(
    /// Aplica o reajuste pelo índice.
    ContratoReajustar, "contrato_reajustar", reajuste: Reajuste, mudancas::reajustar
);
comando_com_pedido!(
    /// Renova por mais um período (com reajuste junto, se quiser).
    ContratoRenovar, "contrato_renovar", renovacao: Renovacao, mudancas::renovar
);
comando_com_pedido!(
    /// Encerra ou cancela, com o motivo.
    ContratoTerminar, "contrato_terminar", encerramento: Encerramento, mudancas::terminar
);

/// O contrato (ou o termo de uma alteração) em HTML para imprimir ou salvar em PDF.
#[derive(Debug, Deserialize, TS)]
pub struct ContratoDocumento {
    /// Id do contrato.
    pub id: i64,
    /// Id da alteração, para o termo dela (vazio = o contrato).
    #[ts(optional = nullable)]
    pub alteracao_id: Option<i64>,
}

impl<C: Contexto> Comando<C> for ContratoDocumento {
    const NOME: &'static str = "contrato_documento";
    type Saida = String;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::documento(&app.db().await?, self.id, self.alteracao_id).await
    }
}
