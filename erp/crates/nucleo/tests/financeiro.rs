//! Testes da 0.6 (o complemento Financeiro ligado ao ERP, ADR 0041) com PostgreSQL de verdade (ver
//! `comum`). O complemento roda no mesmo processo, pela biblioteca dele (o programa à parte é
//! testado no crate dele); o resto é o caminho de verdade: o usuário próprio no banco, o `iniciar`,
//! o repasse dos comandos `fin_*` e as origens que o ERP manda cobrar. Dados fictícios.

mod comum;

use chrono::Datelike;
use eng_erp_complemento::mensagem::{Iniciado, Iniciar, Pedido, Resposta, INICIAR};
use eng_erp_financeiro::comandos::{atender, Financeiro};
use eng_erp_nucleo::complementos::processo::Atendente;
use eng_erp_nucleo::App;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::ConfigConexao;
use serde_json::{json, Value};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::Mutex;

/// O complemento na mesma memória: guarda a conexão que recebeu no `iniciar` (para o teste de
/// isolamento) e atende pela biblioteca, como o programa faria.
#[derive(Default)]
struct Local {
    financeiro: Mutex<Option<Financeiro>>,
    conexao: Mutex<Option<ConfigConexao>>,
}

impl Local {
    async fn responder(&self, p: Pedido) -> Resultado<Resposta> {
        if p.cmd == INICIAR {
            let i: Iniciar =
                serde_json::from_value(p.args).map_err(|e| Erro::Parametros(e.to_string()))?;
            let db = eng_erp_financeiro::banco::conectar(&i.conexao).await;
            let r = db.map(|db| {
                *self.financeiro.try_lock().unwrap() = Some(Financeiro { db });
                json!(Iniciado {
                    versao: eng_erp_financeiro::VERSAO.into(),
                    contrato: i.contrato
                })
            });
            *self.conexao.lock().await = Some(i.conexao);
            return Ok(Resposta::de(p.id, r));
        }
        let f = self.financeiro.lock().await;
        Ok(atender(f.as_ref().unwrap(), p).await)
    }
}

impl Atendente for Local {
    fn pedir(&self, p: Pedido) -> Pin<Box<dyn Future<Output = Resultado<Resposta>> + Send + '_>> {
        Box::pin(self.responder(p))
    }
}

/// Um cliente, um PMOC mensal de R$ 900 (INSS de 11%) a partir do dia 1 deste mês por 12 meses com
/// implantação de R$ 500 hoje, e uma OS avulsa concluída com R$ 1.800 a faturar. Devolve o contrato.
async fn preparar(app: &App) -> i64 {
    let hoje = eng_sistema::db::hoje();
    let inicio = hoje.with_day(1).unwrap();
    let fim = inicio
        .checked_add_months(chrono::Months::new(12))
        .unwrap()
        .pred_opt()
        .unwrap();
    let c = app
        .chamar(
            "parceiro_salvar",
            json!({ "dados": { "nome": "Condomínio Exemplo", "cliente": true } }),
        )
        .await
        .unwrap();
    let ct = app
        .chamar("contrato_salvar", json!({ "dados": {
            "parceiro_id": c["id"], "titulo": "PMOC do bloco B", "tipo": "recorrente", "inicio": inicio, "fim": fim,
            "valor_periodo": "900", "periodicidade_meses": 1, "dia_vencimento": 10, "vence_mes_seguinte": true,
            "aviso_dias": 30, "indice_reajuste": "ipca", "retencoes": { "inss": "11" },
            "parcelas_avulsas": [ { "descricao": "Implantação", "valor": "500", "vencimento": hoje } ] } }))
        .await
        .unwrap();
    app.chamar("contrato_ativar", json!({ "id": ct["id"] }))
        .await
        .unwrap();
    let os = app
        .chamar(
            "os_salvar",
            json!({ "dados": { "parceiro_id": c["id"], "titulo": "Laudo da caldeira",
            "valor_a_faturar": "1800", "relato": "Laudo entregue" } }),
        )
        .await
        .unwrap();
    app.chamar("os_concluir", json!({ "id": os["id"], "conclusao": {} }))
        .await
        .unwrap();
    ct["id"].as_i64().unwrap()
}

/// Liga o complemento local sobre o banco do teste; devolve o atendente (com a conexão que recebeu).
async fn ligar(app: &App, db: &eng_sistema::db::Db, cfg: &ConfigConexao) -> Arc<Local> {
    let local = Arc::new(Local::default());
    let i = app
        .complementos()
        .ligar_com(db, cfg, local.clone())
        .await
        .unwrap();
    assert_eq!(i.versao, eng_erp_financeiro::VERSAO);
    local
}

#[tokio::test]
async fn sem_o_complemento_o_erp_mostra_o_a_faturar() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    preparar(&app).await;
    let erro = app.chamar("fin_painel", json!({})).await.unwrap_err();
    assert!(erro.to_string().contains("não está instalado"), "{erro}");
    let l = app.chamar("financeiro_a_faturar", json!({})).await.unwrap();
    // implantação + 12 meses + a OS
    assert_eq!(l.as_array().unwrap().len(), 14);
    assert!(l
        .as_array()
        .unwrap()
        .iter()
        .any(|o| o["chave"].as_str().unwrap().starts_with("os:") && o["valor"] == "1800.00"));
    assert_eq!(
        app.chamar("financeiro_situacao", json!({ "chaves": ["os:1"] }))
            .await
            .unwrap(),
        json!([])
    );

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

/// O usuário do complemento só enxerga o schema dele.
async fn isolado(local: &Local) {
    let c = local.conexao.lock().await.clone().unwrap();
    assert!(c.usuario.ends_with("_financeiro"), "{}", c.usuario);
    let pool = sqlx::PgPool::connect(&c.url()).await.unwrap();
    let erro = sqlx::query("SELECT count(*) FROM contrato.contrato")
        .fetch_one(&pool)
        .await
        .unwrap_err();
    assert!(erro.to_string().contains("permission denied"), "{erro}");
    pool.close().await;
}

/// Os títulos a receber, pela origem.
async fn titulos(app: &App) -> Vec<Value> {
    let l = app
        .chamar("fin_titulos", json!({ "tipo": "receber" }))
        .await
        .unwrap();
    l.as_array().unwrap().clone()
}

#[tokio::test]
async fn o_erp_manda_cobrar_e_o_financeiro_recebe() {
    let Some((app, db, cfg)) = comum::app_de_teste().await else {
        return;
    };
    let contrato = preparar(&app).await;
    let local = ligar(&app, &db, &cfg).await;
    isolado(&local).await;
    let r = app
        .chamar("financeiro_sincronizar", json!({}))
        .await
        .unwrap();
    assert_eq!(r["criados"], 14);
    assert_eq!(
        app.chamar("financeiro_sincronizar", json!({}))
            .await
            .unwrap()["criados"],
        0,
        "de novo não duplica"
    );
    let l = titulos(&app).await;
    let mensal = l
        .iter()
        .find(|t| t["referencia"].as_str().unwrap().starts_with("CTR-") && t["valor"] == "900.00")
        .unwrap();
    assert_eq!(mensal["retencoes"], "99.00", "11% de INSS");
    let implantacao = l.iter().find(|t| t["descricao"] == "Implantação").unwrap();
    // sem conta, a baixa pede para cadastrar; com o caixa, quita o saldo inteiro
    assert!(app
        .chamar(
            "fin_baixar",
            json!({ "id": implantacao["id"], "baixa": {} })
        )
        .await
        .is_err());
    app.chamar("fin_conta_salvar", json!({ "dados": { "nome": "Caixa", "tipo": "caixa", "saldo_inicial": "1000", "padrao": true } }))
        .await
        .unwrap();
    let t = app
        .chamar(
            "fin_baixar",
            json!({ "id": implantacao["id"], "baixa": {} }),
        )
        .await
        .unwrap();
    assert_eq!(
        (t["titulo"]["status"].as_str(), t["saldo"].as_str()),
        (Some("pago"), Some("0.00"))
    );
    let chave = implantacao["origem"].as_str().unwrap();
    let s = app
        .chamar("financeiro_situacao", json!({ "chaves": [chave] }))
        .await
        .unwrap();
    assert_eq!(
        (s[0]["status"].as_str(), s[0]["recebido"].as_str()),
        (Some("pago"), Some("445.00")),
        "500 − 11% retido"
    );
    let p = app.chamar("fin_painel", json!({})).await.unwrap();
    assert_eq!(p["saldo_contas"], "1445.00");
    cancelar_e_estornar(&app, contrato, &t).await;

    db.close().await;
    comum::apagar_banco(&cfg).await;
}

/// O contrato cancelado hoje cancela os títulos dos meses seguintes (o recebido fica); estornar a
/// baixa devolve o saldo; a despesa fixa gera o título a pagar.
async fn cancelar_e_estornar(app: &App, contrato: i64, pago: &Value) {
    app.chamar("contrato_terminar", json!({ "id": contrato, "encerramento": { "status": "cancelado", "motivo": "pedido_do_cliente" } }))
        .await
        .unwrap();
    let r = app
        .chamar("financeiro_sincronizar", json!({}))
        .await
        .unwrap();
    assert_eq!(r["cancelados"], 11, "{r}");
    assert_eq!(
        titulos(app)
            .await
            .iter()
            .filter(|t| t["status"] == "pago")
            .count(),
        1,
        "o recebido não muda"
    );
    let baixa = pago["baixas"][0]["id"].clone();
    assert!(
        app.chamar(
            "fin_cancelar",
            json!({ "id": pago["titulo"]["id"], "motivo": { "motivo": "x" } })
        )
        .await
        .is_err(),
        "com baixa"
    );
    let t = app
        .chamar(
            "fin_estornar",
            json!({ "baixa_id": baixa, "motivo": { "motivo": "Lançado errado" } }),
        )
        .await
        .unwrap();
    assert_eq!(
        (t["titulo"]["status"].as_str(), t["saldo"].as_str()),
        (Some("aberto"), Some("445.00"))
    );
    let hoje = eng_sistema::db::hoje();
    let r = app
        .chamar("fin_recorrencia_salvar", json!({ "dados": { "descricao": "Aluguel da sala", "valor": "1200", "dia_vencimento": hoje.day(), "inicio": hoje } }))
        .await
        .unwrap();
    assert_eq!(r.as_array().unwrap().len(), 1);
    let pagar = app
        .chamar("fin_titulos", json!({ "tipo": "pagar" }))
        .await
        .unwrap();
    assert!(!pagar.as_array().unwrap().is_empty() && pagar[0]["valor"] == "1200.00");
    let f = app
        .chamar("fin_fluxo", json!({ "meses": 3 }))
        .await
        .unwrap();
    assert_eq!(f.as_array().unwrap().len(), 3);
}
