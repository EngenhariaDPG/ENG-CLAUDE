//! A v2 da integração no CRM (2.44, fase 5 do acabamento, `docs/acabamento/fase-5.md`): o que o Eng
//! ERP, agora dono do catálogo e do preço, manda ou mostra aqui.
//!
//! - os contratos ativos do ERP, só para ler na carteira (`PUT /integracao/v2/contratos`, F5-R05);
//! - o último orçamento do ERP da oportunidade (o valor e a situação, F5-R04).
//!
//! O catálogo (`PUT /integracao/v2/catalogo`) mora no módulo do catálogo (`erp.rs` de lá).

use crate::integracao::entrada::cliente_da_origem;
use super::v2_repositorio::{ContratoDoErp, IntegracaoV2, OrcamentoDoErp};
use eng_plataforma::erro::Resultado;
use eng_protocolo::integracao_v2::{ContratosV2, RecebidoV2};
use eng_sistema::db::{auditar, auditar_acao, Db};

/// Recebe os contratos ativos do ERP (F5-R05). O cliente é achado pelo id no CRM ou pelo CNPJ; sem
/// ele o contrato entra assim mesmo (a carteira mostra sem a empresa). O que não veio fica arquivado.
/// Só o que muda é gravado e auditado.
pub async fn receber_contratos(db: &Db, l: ContratosV2) -> Resultado<RecebidoV2> {
    let mut r = RecebidoV2 {
        recebidos: l.contratos.len(),
        ..Default::default()
    };
    // a empresa de cada contrato, antes da transação (a busca usa o banco direto)
    let mut empresas = Vec::with_capacity(l.contratos.len());
    for c in &l.contratos {
        empresas.push(cliente_da_origem(db, &c.origem).await.ok().map(|(e, _)| e));
    }
    let mut tx = db.begin().await?;
    for (c, empresa) in l.contratos.iter().zip(empresas) {
        // o CNPJ guardado só com os números
        let mut c = c.clone();
        c.origem.cliente_cnpj = c.origem.cliente_cnpj.as_deref().map(eng_plataforma::texto::so_digitos);
        let c = &c;
        let atual = IntegracaoV2::contrato(&mut tx, c.id_erp).await?;
        let igual = atual.as_ref().is_some_and(|a| {
            a.numero == c.numero
                && a.empresa_id == empresa
                && a.descricao == c.descricao
                && a.inicio == c.inicio
                && a.fim == c.fim
                && a.valor_mensal == c.valor_mensal
                && a.valor_total == c.valor_total
        });
        if igual {
            continue;
        }
        let id = IntegracaoV2::gravar_contrato(&mut tx, c, empresa).await?;
        auditar(&mut tx, "contrato_erp", id, "do_erp", None::<&()>, Some(c)).await?;
        r.mudaram += 1;
    }
    let vieram: Vec<i64> = l.contratos.iter().map(|c| c.id_erp).collect();
    for id in IntegracaoV2::arquivar_os_que_sumiram(&mut tx, &vieram).await? {
        auditar_acao(&mut tx, "contrato_erp", id, "arquivar").await?;
        r.arquivados += 1;
    }
    tx.commit().await?;
    Ok(r)
}

/// Os contratos ativos do ERP (de uma empresa, se pedido), para a carteira.
pub async fn contratos(db: &Db, empresa: Option<i64>) -> Resultado<Vec<ContratoDoErp>> {
    IntegracaoV2::contratos(db, empresa).await
}

/// O último orçamento do ERP da oportunidade (o valor e a situação, F5-R04).
pub async fn orcamento(db: &Db, oportunidade: i64) -> Resultado<Option<OrcamentoDoErp>> {
    IntegracaoV2::orcamento(db, oportunidade).await
}
