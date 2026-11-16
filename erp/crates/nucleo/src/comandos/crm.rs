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

/// O que o Gestão tem para importar, para a janela que pergunta uma vez só (1.0, pedido do Denys).
/// Já importado (ou sem integração): nada (a janela não aparece).
pub async fn previa_legado(app: &App) -> Resultado<Option<legado::PreviaLegado>> {
    let db = app.db().await?;
    let cx = Integracao::conexao(&db).await?;
    if !cx.ligada || cx.legado_importado_em.is_some() {
        return Ok(None);
    }
    let l = sincronia::ler_legado(&db).await?;
    let p = legado::previa(&l, hoje());
    Ok((p.contratos + p.titulos > 0).then_some(p))
}

/// Os dados da empresa no Eng CRM (1.2.1): a tela Dados da empresa preenche o formulário com eles
/// ("Trazer do Eng CRM"); nada é gravado aqui — a pessoa confere e salva.
#[derive(Debug, Clone, serde::Serialize, TS, PartialEq)]
pub struct EmpresaDoCrm {
    /// O que o CRM tem.
    pub dados: eng_protocolo::integracao_v1::EscritorioV1,
    /// `false` = Eng CRM antigo (antes da 2.40): veio só o nome e o CNPJ.
    pub completo: bool,
}

/// "Trazer do Eng CRM" em Dados da empresa.
#[derive(Debug, Deserialize, TS)]
pub struct CrmEmpresa {}

impl Comando<App> for CrmEmpresa {
    const NOME: &'static str = "crm_empresa";
    type Saida = EmpresaDoCrm;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        let (dados, completo) = sincronia::ler_escritorio(&app.db().await?).await?;
        Ok(EmpresaDoCrm { dados, completo })
    }
}

/// O que o Eng Gestão tem para importar (nada se já foi importado).
#[derive(Debug, Deserialize, TS)]
pub struct CrmPreviaLegado {}

impl Comando<App> for CrmPreviaLegado {
    const NOME: &'static str = "crm_previa_legado";
    type Saida = Option<legado::PreviaLegado>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        previa_legado(app).await
    }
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
