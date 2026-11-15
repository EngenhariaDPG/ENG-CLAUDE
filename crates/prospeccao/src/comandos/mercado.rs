//! Comandos do mapa de mercado: motivos de compra, segmentos, hipóteses de venda, evidências e pilotos

use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Comandos de `crm` que moram neste crate.
pub struct MercadoEHipoteses;

impl<C: Contexto> Modulo<C> for MercadoEHipoteses {
    const NOME: &'static str = "crm";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<MotivoListar>(nome);
        r.registrar::<MotivoSalvar>(nome);
        r.registrar::<MotivoArquivar>(nome);
        r.registrar::<SegmentoListar>(nome);
        r.registrar::<SegmentoVer>(nome);
        r.registrar::<SegmentoSalvar>(nome);
        r.registrar::<SegmentoArquivar>(nome);
        r.registrar::<SegmentoTamanho>(nome);
        r.registrar::<HipoteseVer>(nome);
        r.registrar::<HipoteseSalvar>(nome);
        r.registrar::<HipoteseMedir>(nome);
        r.registrar::<HipoteseSituacao>(nome);
        r.registrar::<HipoteseAceitar>(nome);
        r.registrar::<HipoteseArquivar>(nome);
        r.registrar::<EvidenciaAdicionar>(nome);
        r.registrar::<EvidenciaRemover>(nome);
        r.registrar::<PilotoVer>(nome);
    }
}

/// Lista os motivos de perda (para o funil e o relatório de perdas).
#[derive(Debug, Deserialize, TS)]
pub struct MotivoListar {
    /// `true` inclui os arquivados
    #[ts(optional = nullable)]
    pub incluir_arquivados: Option<bool>,
}

impl<C: Contexto> Comando<C> for MotivoListar {
    const NOME: &'static str = "motivo_listar";
    type Saida = Vec<crate::vendas::Motivo>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::motivos_listar(&app.db().await?, self.incluir_arquivados.unwrap_or(false))
            .await
    }
}

/// Cria (sem `id`) ou edita um motivo de perda.
#[derive(Debug, Deserialize, TS)]
pub struct MotivoSalvar {
    /// motivo a editar; vazio cria um novo
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// nome do motivo
    pub dados: crate::vendas::DadosMotivo,
}

impl<C: Contexto> Comando<C> for MotivoSalvar {
    const NOME: &'static str = "motivo_salvar";
    type Saida = crate::vendas::Motivo;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::motivo_salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva um motivo de perda (as perdas antigas continuam com ele).
#[derive(Debug, Deserialize, TS)]
pub struct MotivoArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for MotivoArquivar {
    const NOME: &'static str = "motivo_arquivar";
    type Saida = eng_plataforma::comando::Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::motivo_arquivar(&app.db().await?, self.id).await?;
        Ok(eng_plataforma::comando::Feito { ok: true })
    }
}

/// Lista os segmentos de mercado (públicos que as campanhas abordam).
#[derive(Debug, Deserialize, TS)]
pub struct SegmentoListar {}

impl<C: Contexto> Comando<C> for SegmentoListar {
    const NOME: &'static str = "segmento_listar";
    type Saida = Vec<crate::vendas::Segmento>;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::segmentos_listar(&app.db().await?).await
    }
}

/// Abre um segmento com os filtros e o tamanho.
#[derive(Debug, Deserialize, TS)]
pub struct SegmentoVer {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for SegmentoVer {
    const NOME: &'static str = "segmento_ver";
    type Saida = crate::vendas::Segmento;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::segmento_buscar(&app.db().await?, self.id).await
    }
}

/// Cria (sem `id`) ou edita um segmento de mercado.
#[derive(Debug, Deserialize, TS)]
pub struct SegmentoSalvar {
    /// segmento a editar; vazio cria um novo
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// nome e filtros (UFs, setores, porte…)
    pub dados: crate::vendas::DadosSegmento,
}

impl<C: Contexto> Comando<C> for SegmentoSalvar {
    const NOME: &'static str = "segmento_salvar";
    type Saida = crate::vendas::Segmento;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::segmento_salvar(&app.db().await?, self.id, self.dados).await
    }
}

/// Arquiva um segmento.
#[derive(Debug, Deserialize, TS)]
pub struct SegmentoArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for SegmentoArquivar {
    const NOME: &'static str = "segmento_arquivar";
    type Saida = eng_plataforma::comando::Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::segmento_arquivar(&app.db().await?, self.id).await?;
        Ok(eng_plataforma::comando::Feito { ok: true })
    }
}

/// Quantas empresas do segmento ainda podem ser abordadas (sem clientes e sem "não contatar").
#[derive(Debug, Deserialize, TS)]
pub struct SegmentoTamanho {
    /// filtros do público (UFs, setores, porte…)
    pub filtros: crate::campanha::Filtros,
}

impl<C: Contexto> Comando<C> for SegmentoTamanho {
    const NOME: &'static str = "segmento_tamanho";
    type Saida = crate::campanha::Contagem;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::segmento_tamanho(&app.db().await?, &self.filtros).await
    }
}

/// Abre a hipótese de venda com as evidências, o piloto e os números.
#[derive(Debug, Deserialize, TS)]
pub struct HipoteseVer {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for HipoteseVer {
    const NOME: &'static str = "hipotese_ver";
    type Saida = crate::vendas::Hipotese;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::hipotese_ver(&app.db().await?, &app.config().await.vendas, self.id).await
    }
}

/// Cria (sem `id`) ou edita uma hipótese de venda (quem compra o quê, e por quê).
#[derive(Debug, Deserialize, TS)]
pub struct HipoteseSalvar {
    /// hipótese a editar; vazio cria uma nova
    #[ts(optional = nullable)]
    pub id: Option<i64>,
    /// público, oferta, dor, canal e critério de sucesso
    pub dados: crate::vendas::DadosHipotese,
}

impl<C: Contexto> Comando<C> for HipoteseSalvar {
    const NOME: &'static str = "hipotese_salvar";
    type Saida = crate::vendas::Hipotese;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::hipotese_salvar(
            &app.db().await?,
            &app.config().await.vendas,
            self.id,
            self.dados,
        )
        .await
    }
}

/// Mede a hipótese agora (conversão do piloto contra o critério de sucesso).
#[derive(Debug, Deserialize, TS)]
pub struct HipoteseMedir {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for HipoteseMedir {
    const NOME: &'static str = "hipotese_medir";
    type Saida = crate::vendas::Hipotese;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::hipotese_medir(&app.db().await?, &app.config().await.vendas, self.id).await
    }
}

/// Muda a situação da hipótese (em piloto, validada, ajustar, abandonada).
#[derive(Debug, Deserialize, TS)]
pub struct HipoteseSituacao {
    /// id do registro
    pub id: i64,
    /// nova situação
    pub situacao: crate::vendas::SituacaoHipotese,
    /// o que foi decidido e por quê (fica no histórico)
    #[ts(optional = nullable)]
    pub decisao: Option<String>,
}

impl<C: Contexto> Comando<C> for HipoteseSituacao {
    const NOME: &'static str = "hipotese_situacao";
    type Saida = crate::vendas::Hipotese;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::hipotese_situacao(
            &app.db().await?,
            &app.config().await.vendas,
            self.id,
            self.situacao,
            self.decisao,
        )
        .await
    }
}

/// Aceita uma hipótese sugerida pela IA (vira uma hipótese de verdade, como ideia).
#[derive(Debug, Deserialize, TS)]
pub struct HipoteseAceitar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for HipoteseAceitar {
    const NOME: &'static str = "hipotese_aceitar";
    type Saida = eng_plataforma::comando::Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::mercado_ia::aceitar(&app.db().await?, self.id).await?;
        Ok(eng_plataforma::comando::Feito { ok: true })
    }
}

/// Arquiva uma hipótese de venda.
#[derive(Debug, Deserialize, TS)]
pub struct HipoteseArquivar {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for HipoteseArquivar {
    const NOME: &'static str = "hipotese_arquivar";
    type Saida = eng_plataforma::comando::Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::hipotese_arquivar(&app.db().await?, self.id).await?;
        Ok(eng_plataforma::comando::Feito { ok: true })
    }
}

/// Acrescenta uma evidência (a favor ou contra) a uma hipótese e devolve a hipótese atualizada.
#[derive(Debug, Deserialize, TS)]
pub struct EvidenciaAdicionar {
    /// hipótese que recebe a evidência
    pub hipotese_id: i64,
    /// tipo, texto e fonte da evidência
    pub dados: crate::vendas::DadosEvidencia,
}

impl<C: Contexto> Comando<C> for EvidenciaAdicionar {
    const NOME: &'static str = "evidencia_adicionar";
    type Saida = crate::vendas::Hipotese;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::evidencia_adicionar(
            &app.db().await?,
            &app.config().await.vendas,
            self.hipotese_id,
            self.dados,
        )
        .await
    }
}

/// Tira uma evidência da hipótese e devolve a hipótese atualizada.
#[derive(Debug, Deserialize, TS)]
pub struct EvidenciaRemover {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for EvidenciaRemover {
    const NOME: &'static str = "evidencia_remover";
    type Saida = crate::vendas::Hipotese;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::evidencia_remover(&app.db().await?, &app.config().await.vendas, self.id)
            .await
    }
}

/// O piloto de uma campanha: números do teste e a recomendação (escalar, ajustar, encerrar).
#[derive(Debug, Deserialize, TS)]
pub struct PilotoVer {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for PilotoVer {
    const NOME: &'static str = "piloto_ver";
    type Saida = crate::vendas::Piloto;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::vendas::piloto(&app.db().await?, &app.config().await.vendas, self.id).await
    }
}
