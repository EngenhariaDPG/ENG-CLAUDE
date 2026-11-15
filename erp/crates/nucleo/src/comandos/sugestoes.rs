//! Os comandos das sugestões da IA (0.8, ADR 0044). O núcleo lê o que cada sugestão precisa (o
//! catálogo, o orçamento, a OS, o contrato, o CNPJ da empresa) e o `eng-erp-sugestoes` sugere. Nada
//! é gravado: a tela mostra e a pessoa decide.

use crate::app::App;
use base64::Engine;
use eng_erp_sugestoes::itens::ItemSugerido;
use eng_erp_sugestoes::nota::DadosNota;
use eng_erp_sugestoes::{itens, nota, textos, Sugestao};
use eng_plataforma::comando::Comando;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::contexto::Contexto;
use serde::Deserialize;
use ts_rs::TS;

/// Os itens do orçamento a partir do pedido do cliente.
#[derive(Debug, Deserialize, TS)]
pub struct SugestaoItens {
    /// O pedido, como o cliente escreveu.
    pub pedido: String,
}

impl Comando<App> for SugestaoItens {
    const NOME: &'static str = "sugestao_itens";
    type Saida = Sugestao<Vec<ItemSugerido>>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let db = app.db().await?;
        let catalogo = eng_erp_catalogo::servico::listar(&db, None, false).await?;
        let cfg = Contexto::config(app).await.ia;
        Ok(itens::sugerir(&Contexto::ia(app), &cfg, &self.pedido, &catalogo).await)
    }
}

/// O texto de apresentação da proposta do orçamento.
#[derive(Debug, Deserialize, TS)]
pub struct SugestaoApresentacao {
    /// O orçamento.
    pub id: i64,
}

impl Comando<App> for SugestaoApresentacao {
    const NOME: &'static str = "sugestao_apresentacao";
    type Saida = Sugestao<String>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let o = eng_erp_orcamento::servico::ver(&app.db().await?, self.id).await?;
        let cfg = Contexto::config(app).await.ia;
        Ok(textos::apresentacao(&Contexto::ia(app), &cfg, &o).await)
    }
}

/// O relato do que foi feito na OS.
#[derive(Debug, Deserialize, TS)]
pub struct SugestaoRelato {
    /// A OS.
    pub id: i64,
}

impl Comando<App> for SugestaoRelato {
    const NOME: &'static str = "sugestao_relato";
    type Saida = Sugestao<String>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let os = eng_erp_os::servico::ver(&app.db().await?, self.id).await?;
        let cfg = Contexto::config(app).await.ia;
        Ok(textos::relato(&Contexto::ia(app), &cfg, &os).await)
    }
}

/// O resumo do contrato.
#[derive(Debug, Deserialize, TS)]
pub struct SugestaoResumoContrato {
    /// O contrato.
    pub id: i64,
}

impl Comando<App> for SugestaoResumoContrato {
    const NOME: &'static str = "sugestao_resumo_contrato";
    type Saida = Sugestao<String>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let c = eng_erp_contrato::servico::ver(&app.db().await?, self.id).await?;
        let cfg = Contexto::config(app).await.ia;
        Ok(textos::resumo_contrato(&Contexto::ia(app), &cfg, &c).await)
    }
}

/// A leitura de uma nota fiscal (XML ou PDF) para lançar a conta.
#[derive(Debug, Deserialize, TS)]
pub struct SugestaoNota {
    /// O nome do arquivo.
    pub nome: String,
    /// O conteúdo em base64.
    pub conteudo: String,
}

impl Comando<App> for SugestaoNota {
    const NOME: &'static str = "sugestao_nota";
    type Saida = Sugestao<DadosNota>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(self.conteudo.trim())
            .map_err(|_| Erro::validacao("arquivo", "O arquivo não chegou inteiro"))?;
        // o CNPJ da empresa, para não ler o tomador como se fosse quem emitiu
        let proprio = eng_erp_cadastro::empresa::ver(&app.db().await?)
            .await?
            .cnpj
            .map(|c| c.chars().filter(char::is_ascii_digit).collect::<String>());
        let cfg = Contexto::config(app).await.ia;
        nota::ler(
            &Contexto::ia(app),
            &cfg,
            &self.nome,
            &bytes,
            proprio.as_deref(),
        )
        .await
    }
}
