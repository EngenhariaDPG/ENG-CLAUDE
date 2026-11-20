//! Os comandos da integração com o Eng CRM (prefixo `integracao_`), genéricos no contexto
//! ([`eng_sistema::contexto::Contexto`]). Conversar e importar o Gestão precisam do Financeiro e
//! ficam no núcleo (`crm_conversar`, `crm_importar_legado`).

use crate::acoes;
use crate::modelo::DadosConexao;
use crate::servico::{self, TelaIntegracao};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use eng_sistema::db::hoje;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo Integração no registro de comandos.
pub struct ModuloIntegracao;

impl<C: Contexto> Modulo<C> for ModuloIntegracao {
    const NOME: &'static str = "integracao";
    fn comandos(r: &mut Registro<C>) {
        let n = <Self as Modulo<C>>::NOME;
        r.registrar::<IntegracaoVer>(n);
        r.registrar::<IntegracaoSalvar>(n);
        r.registrar::<IntegracaoCriarContrato>(n);
        r.registrar::<IntegracaoCriarOs>(n);
        r.registrar::<IntegracaoCriarOrcamento>(n);
        r.registrar::<IntegracaoDescartar>(n);
        r.registrar::<IntegracaoReenviar>(n);
        r.registrar::<IntegracaoClienteDoCrm>(n);
        r.registrar::<IntegracaoAbrirNoCrm>(n);
    }
}

/// A tela da integração.
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoVer {}

impl<C: Contexto> Comando<C> for IntegracaoVer {
    const NOME: &'static str = "integracao_ver";
    type Saida = TelaIntegracao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::tela(&app.db().await?).await
    }
}

/// Grava a conexão com o Eng CRM (ligar confere antes).
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoSalvar {
    /// A conexão.
    pub dados: DadosConexao,
}

impl<C: Contexto> Comando<C> for IntegracaoSalvar {
    const NOME: &'static str = "integracao_salvar";
    type Saida = TelaIntegracao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar(&app.db().await?, self.dados).await
    }
}

/// Um comando que resolve um pedido da caixa de entrada e devolve o id do que criou.
macro_rules! do_pedido {
    ($(#[$m:meta])* $nome:ident, $cmd:literal, |$db:ident, $id:ident| $corpo:expr) => {
        $(#[$m])*
        #[derive(Debug, Deserialize, TS)]
        pub struct $nome {
            /// O pedido.
            pub id: i64,
        }

        impl<C: Contexto> Comando<C> for $nome {
            const NOME: &'static str = $cmd;
            type Saida = i64;
            async fn executar(self, app: &C) -> Resultado<Self::Saida> {
                let $db = &app.db().await?;
                let $id = self.id;
                $corpo.await
            }
        }
    };
}

do_pedido!(
    /// O contrato (rascunho) da venda fechada.
    IntegracaoCriarContrato, "integracao_criar_contrato", |db, id| acoes::criar_contrato(db, id, hoje())
);
do_pedido!(
    /// A OS avulsa da venda fechada.
    IntegracaoCriarOs, "integracao_criar_os", |db, id| acoes::criar_os(db, id)
);
do_pedido!(
    /// O orçamento (rascunho) do pedido "Orçar no ERP".
    IntegracaoCriarOrcamento, "integracao_criar_orcamento", |db, id| acoes::criar_orcamento(db, id)
);

/// Descarta o pedido (ou dá ciência da perda).
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoDescartar {
    /// O pedido.
    pub id: i64,
    /// Por quê (na perda, pode ficar vazio).
    pub motivo: String,
}

impl<C: Contexto> Comando<C> for IntegracaoDescartar {
    const NOME: &'static str = "integracao_descartar";
    type Saida = TelaIntegracao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        acoes::descartar(&db, self.id, &self.motivo).await?;
        servico::tela(&db).await
    }
}

/// Manda de novo um aviso ao Eng CRM.
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoReenviar {
    /// O id do aviso.
    pub id: String,
}

impl<C: Contexto> Comando<C> for IntegracaoReenviar {
    const NOME: &'static str = "integracao_reenviar";
    type Saida = TelaIntegracao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::reenviar(&app.db().await?, &self.id).await
    }
}

/// O parceiro daqui ligado ao cliente `id_eng` do Eng CRM (1.6, F5-R07: o "Abrir no Eng ERP" de lá
/// chega por `/clientes/do-crm/:id`). Vazio: o cliente ainda não veio para cá.
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoClienteDoCrm {
    /// O id do cliente no Eng CRM.
    pub id_eng: i64,
}

impl<C: Contexto> Comando<C> for IntegracaoClienteDoCrm {
    const NOME: &'static str = "integracao_cliente_do_crm";
    type Saida = Option<i64>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::repositorio::Integracao::vinculo(&app.db().await?, "cliente", self.id_eng).await
    }
}

/// Abre a ficha do mesmo cliente no Eng CRM (1.6, F5-R07). Recusa quando o cliente não veio de lá
/// ou quando o Eng CRM não está instalado neste computador.
#[derive(Debug, Deserialize, TS)]
pub struct IntegracaoAbrirNoCrm {
    /// O parceiro (cliente) daqui.
    pub parceiro_id: i64,
}

impl<C: Contexto> Comando<C> for IntegracaoAbrirNoCrm {
    const NOME: &'static str = "integracao_abrir_no_crm";
    type Saida = ();
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let Some(id) = crate::repositorio::Integracao::vinculo_erp(&db, "cliente", self.parceiro_id).await? else {
            return Err(eng_plataforma::erro::Erro::Regra(
                "Este cliente não veio do Eng CRM (não há a ficha dele lá)".into(),
            ));
        };
        eng_protocolo::abrir_o_outro(&format!("/empresas/{id}"))
            .map_err(|e| eng_plataforma::erro::Erro::Regra(e.mensagem))
    }
}
