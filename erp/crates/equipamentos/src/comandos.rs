//! Comandos dos equipamentos em obra (fase 8): genéricos no contexto do servidor
//! ([`eng_sistema::contexto::Contexto`]); o núcleo do ERP os registra (`eng-erp-nucleo`). Os nomes
//! começam por `equipamento_` (o equipamento, o tipo e os ajustes), `obra_` ou `inspecao_`.

use crate::agenda::{self, EventoAgenda, PainelInspecoes};
use crate::campo::{self, PareamentoCampo};
use crate::campo_dados::{self, DadosCampo};
use crate::inspecao::{Foto, NovaInspecao};
use crate::inspecoes::{self, ComecoInspecao, InspecaoCompleta, ResumoInspecao};
use crate::modelo::{Ajustes, DadosEquipamento, DadosObra, DadosTipo, IdaParaObra, ItemChecklist};
use crate::obras::{self, ObraCompleta, ResumoObra};
use crate::periodicidade::Periodicidade;
use crate::repositorio::Filtro;
use crate::servico::{self, EquipamentoCompleto, ResumoEquipamento};
use crate::tipos::{self, TipoEquipamento};
use chrono::NaiveDate;
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::erro::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// O módulo Equipamentos no registro de comandos.
pub struct ModuloEquipamentos;

impl<C: Contexto> Modulo<C> for ModuloEquipamentos {
    const NOME: &'static str = "equipamento";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<EquipamentoListar>(nome);
        r.registrar::<EquipamentoVer>(nome);
        r.registrar::<EquipamentoSalvar>(nome);
        r.registrar::<EquipamentoArquivar>(nome);
        r.registrar::<EquipamentoLevar>(nome);
        r.registrar::<EquipamentoRetirar>(nome);
        r.registrar::<EquipamentoCorrigirObra>(nome);
        r.registrar::<EquipamentoChecklistSalvar>(nome);
        r.registrar::<EquipamentoChecklistParaTipo>(nome);
        r.registrar::<EquipamentoTipoListar>(nome);
        r.registrar::<EquipamentoTipoSalvar>(nome);
        r.registrar::<EquipamentoTipoArquivar>(nome);
        r.registrar::<EquipamentoAjustesVer>(nome);
        r.registrar::<EquipamentoAjustesSalvar>(nome);
        r.registrar::<ObraListar>(nome);
        r.registrar::<ObraVer>(nome);
        r.registrar::<ObraSalvar>(nome);
        r.registrar::<ObraArquivar>(nome);
        r.registrar::<InspecaoComecar>(nome);
        r.registrar::<InspecaoRegistrar>(nome);
        r.registrar::<InspecaoFotoGuardar>(nome);
        r.registrar::<InspecaoFoto>(nome);
        r.registrar::<InspecaoVer>(nome);
        r.registrar::<InspecaoListar>(nome);
        r.registrar::<InspecaoArquivar>(nome);
        r.registrar::<InspecaoAgenda>(nome);
        r.registrar::<InspecaoPainel>(nome);
        r.registrar::<InspecaoIcs>(nome);
        r.registrar::<CampoVer>(nome);
        r.registrar::<CampoSalvar>(nome);
        r.registrar::<CampoDados>(nome);
        r.registrar::<crate::comandos_mudancas::ObraCnoConferir>(nome);
        r.registrar::<crate::comandos_mudancas::ObraCnoEstado>(nome);
        r.registrar::<crate::comandos_mudancas::ObraCnoParar>(nome);
        r.registrar::<crate::comandos_mudancas::CampoMudancasListar>(nome);
        r.registrar::<crate::comandos_mudancas::CampoMudancaAceitar>(nome);
        r.registrar::<crate::comandos_mudancas::CampoMudancaRecusar>(nome);
        r.registrar::<crate::comandos_mudancas::CampoMudancasAceitarTudo>(nome);
        // fase 11: os modelos de checklist, a biblioteca de imagens e o logo do cliente
        crate::comandos_modelos::registrar(r, nome);
        // fase 12: o laudo técnico
        crate::comandos_laudos::registrar(r, nome);
        // fase 31: a aba Vistorias e o relatório do período
        crate::comandos_vistorias::registrar(r, nome);
        // fase 22: o lugar da obra e o Raio-X da obra
        crate::comandos_lugar::registrar(r, nome);
    }
}

/// Texto vazio vira nada.
fn cheio(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

// ------------------------------------------------------------------ equipamento

/// A lista de equipamentos, com a obra atual e o prazo da próxima inspeção.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoListar {
    /// Parte da identificação, do código, do número de série, do cliente ou da obra.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// Um cliente (a ficha do cliente mostra os equipamentos dele).
    #[ts(optional = nullable)]
    pub parceiro_id: Option<i64>,
    /// Uma obra (os que estão nela agora).
    #[ts(optional = nullable)]
    pub obra_id: Option<i64>,
    /// Um tipo.
    #[ts(optional = nullable)]
    pub tipo_id: Option<i64>,
    /// Só os arquivados.
    #[ts(optional = nullable)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for EquipamentoListar {
    const NOME: &'static str = "equipamento_listar";
    type Saida = Vec<ResumoEquipamento>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let f = Filtro {
            busca: cheio(&self.busca),
            parceiro_id: self.parceiro_id,
            obra_id: self.obra_id,
            tipo_id: self.tipo_id,
            arquivados: self.arquivados.unwrap_or(false),
        };
        servico::listar(&app.db().await?, &f).await
    }
}

/// A ficha do equipamento, com o checklist e o histórico das obras.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EquipamentoVer {
    const NOME: &'static str = "equipamento_ver";
    type Saida = EquipamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::ver(&app.db().await?, self.id).await
    }
}

/// Grava a ficha do equipamento (sem `id`, cria).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// A ficha.
    pub dados: DadosEquipamento,
}

impl<C: Contexto> Comando<C> for EquipamentoSalvar {
    const NOME: &'static str = "equipamento_salvar";
    type Saida = EquipamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva ou desarquiva o equipamento.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for EquipamentoArquivar {
    const NOME: &'static str = "equipamento_arquivar";
    type Saida = EquipamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// Leva o equipamento a uma obra, com a liberação inicial (fecha a obra anterior).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoLevar {
    /// O equipamento.
    pub id: i64,
    /// A obra, a entrada, a liberação inicial e a periodicidade.
    pub ida: IdaParaObra,
    /// A saída da obra anterior (vazia = a entrada na nova).
    #[ts(optional = nullable)]
    pub saida_anterior: Option<NaiveDate>,
}

impl<C: Contexto> Comando<C> for EquipamentoLevar {
    const NOME: &'static str = "equipamento_levar";
    type Saida = EquipamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::levar(&app.db().await?, self.id, self.ida, self.saida_anterior).await
    }
}

/// Tira o equipamento da obra atual (as inspeções param).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoRetirar {
    /// O equipamento.
    pub id: i64,
    /// A data da saída.
    pub saida: NaiveDate,
}

impl<C: Contexto> Comando<C> for EquipamentoRetirar {
    const NOME: &'static str = "equipamento_retirar";
    type Saida = EquipamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::retirar(&app.db().await?, self.id, self.saida).await
    }
}

/// Corrige a entrada, a liberação inicial e a periodicidade de uma passagem por obra.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoCorrigirObra {
    /// A passagem por obra (a estadia).
    pub estadia_id: i64,
    /// A entrada (vazia = a liberação inicial).
    #[ts(optional = nullable)]
    pub entrada: Option<NaiveDate>,
    /// A liberação inicial.
    pub liberacao_inicial: NaiveDate,
    /// A periodicidade.
    pub periodicidade: Periodicidade,
}

impl<C: Contexto> Comando<C> for EquipamentoCorrigirObra {
    const NOME: &'static str = "equipamento_corrigir_obra";
    type Saida = EquipamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        servico::corrigir_estadia(
            &db,
            self.estadia_id,
            self.entrada,
            self.liberacao_inicial,
            self.periodicidade,
        )
        .await
    }
}

/// Grava o checklist do equipamento: a próxima inspeção começa por ele.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoChecklistSalvar {
    /// O equipamento.
    pub id: i64,
    /// Os itens, na ordem.
    pub itens: Vec<ItemChecklist>,
}

impl<C: Contexto> Comando<C> for EquipamentoChecklistSalvar {
    const NOME: &'static str = "equipamento_checklist_salvar";
    type Saida = EquipamentoCompleto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::salvar_checklist(&app.db().await?, self.id, self.itens).await
    }
}

/// Guarda o checklist do equipamento como o modelo do tipo dele.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoChecklistParaTipo {
    /// O equipamento.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EquipamentoChecklistParaTipo {
    const NOME: &'static str = "equipamento_checklist_para_tipo";
    type Saida = TipoEquipamento;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        servico::checklist_para_o_tipo(&app.db().await?, self.id).await
    }
}

// ------------------------------------------------------------------ tipos e ajustes

/// Os tipos de equipamento.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoTipoListar {
    /// Só os arquivados.
    #[ts(optional = nullable)]
    pub arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for EquipamentoTipoListar {
    const NOME: &'static str = "equipamento_tipo_listar";
    type Saida = Vec<TipoEquipamento>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        tipos::listar(&app.db().await?, self.arquivados.unwrap_or(false)).await
    }
}

/// Grava o tipo de equipamento (sem `id`, cria).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoTipoSalvar {
    /// Id; vazio = novo.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// A ficha.
    pub dados: DadosTipo,
}

impl<C: Contexto> Comando<C> for EquipamentoTipoSalvar {
    const NOME: &'static str = "equipamento_tipo_salvar";
    type Saida = TipoEquipamento;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        tipos::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva ou desarquiva o tipo de equipamento.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoTipoArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for EquipamentoTipoArquivar {
    const NOME: &'static str = "equipamento_tipo_arquivar";
    type Saida = TipoEquipamento;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        tipos::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// Os ajustes das inspeções (o aviso e o relatório).
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoAjustesVer {}

impl<C: Contexto> Comando<C> for EquipamentoAjustesVer {
    const NOME: &'static str = "equipamento_ajustes_ver";
    type Saida = Ajustes;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        tipos::ajustes(&app.db().await?).await
    }
}

/// Grava os ajustes das inspeções.
#[derive(Debug, Deserialize, TS)]
pub struct EquipamentoAjustesSalvar {
    /// Os ajustes.
    pub dados: Ajustes,
}

impl<C: Contexto> Comando<C> for EquipamentoAjustesSalvar {
    const NOME: &'static str = "equipamento_ajustes_salvar";
    type Saida = Ajustes;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        tipos::salvar_ajustes(&app.db().await?, self.dados).await
    }
}

// ------------------------------------------------------------------ obra

/// As obras.
#[derive(Debug, Deserialize, TS)]
pub struct ObraListar {
    /// Parte do nome, da construtora, do endereço ou da cidade.
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// Só as arquivadas.
    #[ts(optional = nullable)]
    pub arquivadas: Option<bool>,
}

impl<C: Contexto> Comando<C> for ObraListar {
    const NOME: &'static str = "obra_listar";
    type Saida = Vec<ResumoObra>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras::listar(
            &app.db().await?,
            cheio(&self.busca),
            self.arquivadas.unwrap_or(false),
        )
        .await
    }
}

/// A ficha da obra, com os equipamentos.
#[derive(Debug, Deserialize, TS)]
pub struct ObraVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for ObraVer {
    const NOME: &'static str = "obra_ver";
    type Saida = ObraCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras::ver(&app.db().await?, self.id).await
    }
}

/// Grava a ficha da obra (sem `id`, cria).
#[derive(Debug, Deserialize, TS)]
pub struct ObraSalvar {
    /// Id; vazio = nova.
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// A ficha.
    pub dados: DadosObra,
}

impl<C: Contexto> Comando<C> for ObraSalvar {
    const NOME: &'static str = "obra_salvar";
    type Saida = ObraCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras::salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva ou desarquiva a obra.
#[derive(Debug, Deserialize, TS)]
pub struct ObraArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for ObraArquivar {
    const NOME: &'static str = "obra_arquivar";
    type Saida = ObraCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        obras::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

// ------------------------------------------------------------------ inspeção

/// O checklist e as pendências abertas para começar a inspeção de um equipamento.
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoComecar {
    /// O equipamento.
    pub equipamento_id: i64,
}

impl<C: Contexto> Comando<C> for InspecaoComecar {
    const NOME: &'static str = "inspecao_comecar";
    type Saida = ComecoInspecao;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        inspecoes::comecar(&app.db().await?, self.equipamento_id).await
    }
}

/// Registra a inspeção (a mesma, pelo `uuid`, entra uma vez só).
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoRegistrar {
    /// A inspeção.
    pub dados: NovaInspecao,
}

impl<C: Contexto> Comando<C> for InspecaoRegistrar {
    const NOME: &'static str = "inspecao_registrar";
    type Saida = InspecaoCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let id = inspecoes::registrar(&db, self.dados, "erp").await?;
        inspecoes::ver(&db, id).await
    }
}

/// Guarda uma foto da inspeção no cofre (antes de registrar a inspeção que cita a foto).
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoFotoGuardar {
    /// O nome do arquivo (a extensão diz o tipo).
    pub nome: String,
    /// O conteúdo em base64 (com ou sem o prefixo `data:`).
    pub conteudo: String,
}

impl<C: Contexto> Comando<C> for InspecaoFotoGuardar {
    const NOME: &'static str = "inspecao_foto_guardar";
    type Saida = Foto;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        inspecoes::guardar_foto(&self.nome, &self.conteudo).await
    }
}

/// Uma foto do cofre como endereço `data:` (para mostrar).
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoFoto {
    /// A foto.
    pub foto: Foto,
}

impl<C: Contexto> Comando<C> for InspecaoFoto {
    const NOME: &'static str = "inspecao_foto";
    type Saida = String;
    async fn executar(self, _app: &C) -> Resultado<Self::Saida> {
        inspecoes::endereco_da_foto(&self.foto).await
    }
}

/// A inspeção inteira.
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoVer {
    /// Id.
    pub id: i64,
}

impl<C: Contexto> Comando<C> for InspecaoVer {
    const NOME: &'static str = "inspecao_ver";
    type Saida = InspecaoCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        inspecoes::ver(&app.db().await?, self.id).await
    }
}

/// As inspeções de um equipamento.
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoListar {
    /// O equipamento.
    pub equipamento_id: i64,
}

impl<C: Contexto> Comando<C> for InspecaoListar {
    const NOME: &'static str = "inspecao_listar";
    type Saida = Vec<ResumoInspecao>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        inspecoes::do_equipamento(&app.db().await?, self.equipamento_id).await
    }
}

/// Arquiva ou desarquiva a inspeção (a arquivada não conta para o prazo).
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoArquivar {
    /// Id.
    pub id: i64,
    /// `true` arquiva.
    pub arquivar: bool,
}

impl<C: Contexto> Comando<C> for InspecaoArquivar {
    const NOME: &'static str = "inspecao_arquivar";
    type Saida = InspecaoCompleta;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        inspecoes::arquivar(&app.db().await?, self.id, self.arquivar).await
    }
}

/// O calendário das inspeções de `de` a `ate` (até dois meses).
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoAgenda {
    /// O primeiro dia.
    pub de: NaiveDate,
    /// O último dia.
    pub ate: NaiveDate,
}

impl<C: Contexto> Comando<C> for InspecaoAgenda {
    const NOME: &'static str = "inspecao_agenda";
    type Saida = Vec<EventoAgenda>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        agenda::agenda(&app.db().await?, self.de, self.ate).await
    }
}

/// As inspeções atrasadas e as que vencem dentro do aviso (o Hoje e o sininho).
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoPainel {}

impl<C: Contexto> Comando<C> for InspecaoPainel {
    const NOME: &'static str = "inspecao_painel";
    type Saida = PainelInspecoes;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        agenda::painel(&app.db().await?).await
    }
}

/// O calendário das inspeções em iCalendar (.ics), para baixar ou assinar (F8-R10).
#[derive(Debug, Deserialize, TS)]
pub struct InspecaoIcs {}

impl<C: Contexto> Comando<C> for InspecaoIcs {
    const NOME: &'static str = "inspecao_ics";
    type Saida = String;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        agenda::ics(&app.db().await?).await
    }
}

// ------------------------------------------------------------------ Eng Campo (pareamento)

/// A tela de pareamento com o Eng Campo: ligado, a porta, o endereço e o código QR.
#[derive(Debug, Deserialize, TS)]
pub struct CampoVer {}

impl<C: Contexto> Comando<C> for CampoVer {
    const NOME: &'static str = "campo_ver";
    type Saida = PareamentoCampo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        campo::ver(&app.db().await?).await
    }
}

/// Liga ou desliga o servidor de campo, muda a porta ou troca a chave (o celular antigo para).
#[derive(Debug, Deserialize, TS)]
pub struct CampoSalvar {
    /// Ligado.
    pub ligado: bool,
    /// A porta (8797 por padrão).
    pub porta: i32,
    /// Sorteia uma chave nova.
    #[ts(optional = nullable)]
    pub trocar_chave: Option<bool>,
}

impl<C: Contexto> Comando<C> for CampoSalvar {
    const NOME: &'static str = "campo_salvar";
    type Saida = PareamentoCampo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        campo::salvar(
            &app.db().await?,
            self.ligado,
            self.porta,
            self.trocar_chave.unwrap_or(false),
        )
        .await
    }
}

/// O que o Eng Campo leva para a obra (a tela de pareamento mostra quantos equipamentos vão).
#[derive(Debug, Deserialize, TS)]
pub struct CampoDados {}

impl<C: Contexto> Comando<C> for CampoDados {
    const NOME: &'static str = "campo_dados";
    type Saida = DadosCampo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        campo_dados::montar(&app.db().await?).await
    }
}
