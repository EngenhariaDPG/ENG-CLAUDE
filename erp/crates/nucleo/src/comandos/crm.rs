//! O que a integração com o Eng CRM faz e precisa do [`App`] inteiro (ERP 0.7, ADR 0043): conversar
//! (os avisos de fatura dependem da situação das parcelas no Financeiro) e importar o antigo Eng
//! Gestão (as contas vão para o Financeiro). O resto da integração é do módulo
//! `eng-erp-integracao` (comandos `integracao_*`).

use crate::app::App;
use eng_erp_complemento::origem::SituacaoOrigem;
use eng_erp_integracao::legado::{self, ResumoLegado};
use eng_erp_integracao::repositorio::Integracao;
use eng_erp_integracao::saida;
use eng_erp_integracao::sincronia::{self, Conversa};
use eng_plataforma::comando::Comando;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{hoje, Db};
use serde::Deserialize;
use ts_rs::TS;

/// A situação no Financeiro das parcelas que interessam ao Eng CRM (vazio sem o complemento).
async fn situacoes(app: &App, db: &Db) -> Vec<SituacaoOrigem> {
    if !app.complementos().situacao().await.ligado {
        return Vec::new();
    }
    let chaves = match saida::chaves_de_fatura(db).await {
        Ok(c) if !c.is_empty() => c,
        _ => return Vec::new(),
    };
    let r = app
        .complementos()
        .chamar(
            "fin_situacao_origens",
            serde_json::json!({ "chaves": chaves }),
        )
        .await;
    r.ok()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Uma conversa com o Eng CRM (a tarefa de fundo chama a cada minuto).
pub async fn conversar(app: &App) -> Resultado<Conversa> {
    let db = app.db().await?;
    // nunca ligado e o Eng CRM deste computador com a porta aberta: liga sozinho (sem copiar nada)
    if eng_erp_integracao::servico::ligar_sozinho(&db).await? {
        tracing::info!("ligado sozinho ao Eng CRM deste computador");
    }
    let s = situacoes(app, &db).await;
    sincronia::conversar(&db, &s, hoje()).await
}

/// Importa o antigo Eng Gestão: clientes e contratos aqui; as contas em aberto no Financeiro (sem
/// ele, ficam de fora e dá para importar de novo depois de instalar).
pub async fn importar_legado(app: &App) -> Resultado<ResumoLegado> {
    let db = app.db().await?;
    let l = sincronia::ler_legado(&db).await?;
    let mut r = legado::importar_contratos(&db, &l, hoje()).await?;
    let titulos = legado::titulos_a_importar(&db, &l, &mut r).await?;
    if !app.complementos().situacao().await.ligado {
        r.titulos_fora += titulos.len();
    } else {
        for (id_eng, dados) in titulos {
            let v = app
                .complementos()
                .chamar(
                    "fin_titulo_salvar",
                    serde_json::json!({ "id": null, "dados": dados }),
                )
                .await?;
            let id = v["titulo"]["id"]
                .as_i64()
                .ok_or_else(|| Erro::Regra("O Financeiro não devolveu o título".into()))?;
            legado::titulo_importado(&db, id_eng, id).await?;
            r.titulos += 1;
        }
    }
    Integracao::legado_importado(&db).await?;
    Ok(r)
}

/// Conversa com o Eng CRM agora.
#[derive(Debug, Deserialize, TS)]
pub struct CrmConversar {}

impl Comando<App> for CrmConversar {
    const NOME: &'static str = "crm_conversar";
    type Saida = Conversa;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        conversar(app).await
    }
}

/// Importa os contratos e as contas do antigo Eng Gestão (guardados no Eng CRM).
#[derive(Debug, Deserialize, TS)]
pub struct CrmImportarLegado {}

impl Comando<App> for CrmImportarLegado {
    const NOME: &'static str = "crm_importar_legado";
    type Saida = ResumoLegado;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        importar_legado(app).await
    }
}
