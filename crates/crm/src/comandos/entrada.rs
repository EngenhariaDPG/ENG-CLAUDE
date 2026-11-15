//! Comandos das entradas (módulo `crm`, ADR 0031): o contato que chegou, os números por canal e os
//! custos de anúncio.

use crate::entrada::{
    self, CustoCanal, DadosConversaoEntrada, DadosEntrada, Entrada, FiltroEntrada,
    ResultadoEntradas,
};
use eng_plataforma::comando::{Comando, Feito, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos das entradas.
pub struct ComandosEntrada;

impl<C: Contexto> Modulo<C> for ComandosEntrada {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<EntradaPainel>(nome);
        r.registrar::<EntradaListar>(nome);
        r.registrar::<EntradaRegistrar>(nome);
        r.registrar::<EntradaResponder>(nome);
        r.registrar::<EntradaDescartar>(nome);
        r.registrar::<EntradaReabrir>(nome);
        r.registrar::<EntradaConverter>(nome);
        r.registrar::<EntradaCustoSalvar>(nome);
        r.registrar::<EntradaArquivar>(nome);
    }
}

/// Sem resposta, os números de cada canal e os custos de anúncio.
#[derive(Debug, Deserialize, TS)]
pub struct EntradaPainel {
    /// período em dias (padrão 90)
    #[ts(optional = nullable)]
    pub dias: Option<i64>,
}

impl<C: Contexto> Comando<C> for EntradaPainel {
    const NOME: &'static str = "entrada_painel";
    type Saida = entrada::PainelEntradas;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        entrada::painel(&app.db().await?, self.dias.unwrap_or(90)).await
    }
}

/// Os contatos que chegaram, com filtro.
#[derive(Debug, Deserialize, TS)]
pub struct EntradaListar {
    /// situação, canal, texto, período
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<FiltroEntrada>")]
    pub filtro: FiltroEntrada,
}

impl<C: Contexto> Comando<C> for EntradaListar {
    const NOME: &'static str = "entrada_listar";
    type Saida = Vec<Entrada>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        entrada::listar(&app.db().await?, &self.filtro).await
    }
}

/// Registra um contato que chegou (e a tarefa de responder em até 2 horas).
#[derive(Debug, Deserialize, TS)]
pub struct EntradaRegistrar {
    /// canal, quem, contato e o que pediu
    pub dados: DadosEntrada,
}

impl<C: Contexto> Comando<C> for EntradaRegistrar {
    const NOME: &'static str = "entrada_registrar";
    type Saida = Option<Entrada>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        entrada::registrar(&app.db().await?, self.dados).await
    }
}

/// Marca os contatos (seleção em `filtro.ids` ou os do filtro) como respondidos.
#[derive(Debug, Deserialize, TS)]
pub struct EntradaResponder {
    /// quais contatos
    pub filtro: FiltroEntrada,
}

impl<C: Contexto> Comando<C> for EntradaResponder {
    const NOME: &'static str = "entrada_responder";
    type Saida = ResultadoEntradas;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let ids = entrada::ids_do_lote(&db, &self.filtro).await?;
        entrada::responder(&db, &ids).await
    }
}

/// Descarta os contatos (spam, engano, fora da área).
#[derive(Debug, Deserialize, TS)]
pub struct EntradaDescartar {
    /// quais contatos
    pub filtro: FiltroEntrada,
    /// por quê
    #[ts(optional = nullable)]
    pub motivo: Option<String>,
}

impl<C: Contexto> Comando<C> for EntradaDescartar {
    const NOME: &'static str = "entrada_descartar";
    type Saida = ResultadoEntradas;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let ids = entrada::ids_do_lote(&db, &self.filtro).await?;
        entrada::descartar(&db, &ids, self.motivo).await
    }
}

/// Volta um contato descartado para "nova".
#[derive(Debug, Deserialize, TS)]
pub struct EntradaReabrir {
    /// id do contato
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EntradaReabrir {
    const NOME: &'static str = "entrada_reabrir";
    type Saida = Entrada;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        entrada::reabrir(&app.db().await?, self.id).await
    }
}

/// O contato vira oportunidade no funil (acha ou cadastra a empresa).
#[derive(Debug, Deserialize, TS)]
pub struct EntradaConverter {
    /// id do contato
    pub id: i64,
    /// serviço, valor, título e empresa (vazios: o que o contato trouxe)
    #[serde(default)]
    #[ts(optional = nullable, as = "Option<DadosConversaoEntrada>")]
    pub dados: DadosConversaoEntrada,
}

impl<C: Contexto> Comando<C> for EntradaConverter {
    const NOME: &'static str = "entrada_converter";
    type Saida = crate::crm::Oportunidade;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        entrada::converter(&app.db().await?, self.id, self.dados).await
    }
}

/// Grava o custo de anúncio de um canal num mês.
#[derive(Debug, Deserialize, TS)]
pub struct EntradaCustoSalvar {
    /// mês, canal, anúncio e valor
    pub custo: CustoCanal,
}

impl<C: Contexto> Comando<C> for EntradaCustoSalvar {
    const NOME: &'static str = "entrada_custo_salvar";
    type Saida = Vec<CustoCanal>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        entrada::salvar_custo(&app.db().await?, self.custo).await
    }
}

/// Arquiva o contato (continua guardado).
#[derive(Debug, Deserialize, TS)]
pub struct EntradaArquivar {
    /// id do contato
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EntradaArquivar {
    const NOME: &'static str = "entrada_arquivar";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        entrada::arquivar(&app.db().await?, self.id).await?;
        Ok(Feito { ok: true })
    }
}
