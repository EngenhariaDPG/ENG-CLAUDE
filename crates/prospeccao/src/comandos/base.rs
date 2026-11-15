//! Comandos do módulo `base` (os que só dependem deste crate; etapa 5 da ADR 0022).

use crate::mensagens;
use eng_base::agenda;
use eng_plataforma::comando::{CampoDeTexto, Feito};
use eng_plataforma::comando::{Comando, Modulo, Registro};
use eng_plataforma::Erro;
use eng_plataforma::Resultado;
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use serde::Serialize;
use ts_rs::TS;

/// Comandos de `base` que moram neste crate.
pub struct Base;

impl<C: Contexto> Modulo<C> for Base {
    const NOME: &'static str = "base";
    fn comandos(r: &mut Registro<C>) {
        let nome = <Self as Modulo<C>>::NOME;
        r.registrar::<SetorTamanho>(nome);
        r.registrar::<TarefaRascunho>(nome);
        r.registrar::<MensagemModelos>(nome);
        r.registrar::<MensagemModeloSalvar>(nome);
        r.registrar::<MensagemModeloRestaurar>(nome);
    }
}

/// Empresas ativas na base local da Receita por UF que se encaixam no setor.
#[derive(Debug, Deserialize, TS)]
pub struct SetorTamanho {
    /// id do registro
    pub id: i64,
}

impl<C: Contexto> Comando<C> for SetorTamanho {
    const NOME: &'static str = "setor_tamanho";
    type Saida = crate::publico::TamanhoSetor;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        crate::publico::setor_tamanho(&app.db().await?, self.id).await
    }
}

/// Mensagem pronta da tarefa (e-mail ou WhatsApp), pelo modelo do tipo ou reescrita pela IA local.
#[derive(Debug, Deserialize, TS)]
pub struct TarefaRascunho {
    /// id da tarefa
    pub id: i64,
    /// `true` pede à IA local que reescreva com o histórico do cliente
    #[ts(optional = nullable)]
    pub ia: Option<bool>,
}

impl<C: Contexto> Comando<C> for TarefaRascunho {
    const NOME: &'static str = "tarefa_rascunho";
    type Saida = mensagens::Rascunho;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let t = agenda::buscar(&db, self.id).await?;
        if !self.ia.unwrap_or(false) {
            return mensagens::rascunho(&db, &t).await;
        }
        let cfg = app.config().await.ia;
        if let Some(p) = eng_sistema::ia::instalacao(&cfg).problema {
            return Err(Erro::Regra(format!("IA indisponível: {p}")));
        }
        mensagens::rascunho_ia(&db, &app.ia(), &cfg, &t).await
    }
}

/// Modelos de mensagem por tipo de tarefa e os campos que eles aceitam.
#[derive(Debug, Serialize, TS)]
pub struct ModelosMensagem {
    /// um por tipo de tarefa (o do escritório, se houver; senão o padrão)
    pub modelos: Vec<mensagens::Modelo>,
    /// campos aceitos nos textos
    pub campos: Vec<CampoDeTexto>,
}

/// Modelos de mensagem das tarefas (Configurações → Mensagens).
#[derive(Debug, Deserialize, TS)]
pub struct MensagemModelos {}

impl<C: Contexto> Comando<C> for MensagemModelos {
    const NOME: &'static str = "mensagem_modelos";
    type Saida = ModelosMensagem;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        Ok(ModelosMensagem {
            modelos: mensagens::modelos(&app.db().await?).await?,
            campos: mensagens::CAMPOS
                .iter()
                .map(|(campo, descricao)| CampoDeTexto { campo, descricao })
                .collect(),
        })
    }
}

/// Personaliza o modelo de mensagem de um tipo de tarefa.
#[derive(Debug, Deserialize, TS)]
pub struct MensagemModeloSalvar {
    /// tipo de tarefa
    pub tipo: String,
    /// assunto do e-mail
    #[ts(optional = nullable)]
    pub assunto: Option<String>,
    /// texto, com os campos `{…}`
    pub texto: String,
}

impl<C: Contexto> Comando<C> for MensagemModeloSalvar {
    const NOME: &'static str = "mensagem_modelo_salvar";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        mensagens::modelo_salvar(&app.db().await?, &self.tipo, self.assunto, self.texto).await?;
        Ok(Feito { ok: true })
    }
}

/// Volta o modelo de mensagem de um tipo de tarefa ao padrão do Eng.
#[derive(Debug, Deserialize, TS)]
pub struct MensagemModeloRestaurar {
    /// tipo de tarefa
    pub tipo: String,
}

impl<C: Contexto> Comando<C> for MensagemModeloRestaurar {
    const NOME: &'static str = "mensagem_modelo_restaurar";
    type Saida = Feito;
    async fn executar(self, app: &C) -> Resultado<Self::Saida> {
        mensagens::modelo_restaurar(&app.db().await?, &self.tipo).await?;
        Ok(Feito { ok: true })
    }
}
