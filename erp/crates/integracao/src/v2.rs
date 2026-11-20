//! A v2 da conversa com o Eng CRM (ERP 1.6, fase 5 do acabamento, `docs/acabamento/fase-5.md`): o
//! ERP é o dono do catálogo e do preço. A cada conversa ele manda ao CRM:
//!
//! - o catálogo inteiro (só os ativos), com o serviço do CRM de onde cada um veio (F5-R02). O CRM
//!   responde a ligação de cada serviço com a cópia dele; o ERP guarda como vínculo `servico`, e daí
//!   em diante entende o `servico_id_eng` das vendas e dos pedidos de orçamento (F5-R01);
//! - os contratos ativos, com o cliente pelo id no CRM ou pelo CNPJ (F5-R05);
//!
//! e traz os dados da empresa do CRM, gravando só quando mudaram (F5-R06). Um CRM 2.43 ou mais velho
//! não tem a v2: as duas rotas respondem 404 e a conversa segue como antes.

use crate::cliente::ClienteCrm;
use crate::repositorio::Integracao;
use eng_erp_cadastro::empresa::{self, Empresa};
use eng_erp_catalogo::servico;
use eng_erp_contrato::repositorio::Contratos;
use eng_plataforma::erro::Resultado;
use eng_protocolo::integracao_v1::{EscritorioV1, OrigemErpV1};
use eng_protocolo::integracao_v2::{CatalogoV2, ContratoAtivoV2, ContratosV2, ServicoErpV2};
use eng_sistema::db::Db;
use rust_decimal::Decimal;
use std::collections::HashMap;

/// O que a v2 fez numa conversa (para o registro da conversa).
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, ts_rs::TS)]
pub struct FeitoV2 {
    /// O CRM fala a v2.
    pub crm_tem_v2: bool,
    /// Serviços mandados.
    pub servicos: usize,
    /// Contratos ativos mandados.
    pub contratos: usize,
    /// Os dados da empresa mudaram e foram gravados.
    pub empresa_mudou: bool,
}

/// Os vínculos de um tipo como mapa id no ERP → id no Eng CRM.
async fn do_erp_para_o_crm(db: &Db, tipo: &str) -> Resultado<HashMap<i64, i64>> {
    Ok(Integracao::vinculos(db, tipo)
        .await?
        .into_iter()
        .map(|(eng, erp)| (erp, eng))
        .collect())
}

/// A unidade como o CRM mostra ("por serviço", "por mês"…).
fn unidade(u: &str) -> &str {
    match u {
        "servico" => "serviço",
        "mes" => "mês",
        "metro" => "m",
        "metro_quadrado" => "m²",
        outro => outro,
    }
}

/// O catálogo ativo do ERP no formato da v2.
pub async fn catalogo(db: &Db) -> Resultado<CatalogoV2> {
    let ligados = do_erp_para_o_crm(db, "servico").await?;
    let mut servicos = Vec::new();
    for r in servico::listar(db, None, false).await? {
        let s = servico::ver(db, r.id).await?;
        let d = s.dados;
        servicos.push(ServicoErpV2 {
            id_erp: s.id,
            codigo: d.codigo.clone().unwrap_or_else(|| format!("SRV-{:04}", s.id)),
            nome: d.nome.clone(),
            unidade: unidade(d.unidade.as_str()).into(),
            preco_base: d.preco_base.unwrap_or(Decimal::ZERO),
            exige_art: d.exige_art,
            recorrente: d.recorrente,
            validade_meses: d.validade_meses.map(i32::from),
            descricao: d.descricao.clone(),
            checklist: serde_json::json!(d.checklist.iter().map(|i| i.texto.clone()).collect::<Vec<_>>()),
            documentos: serde_json::json!(d.documentos.iter().map(|x| x.nome.clone()).collect::<Vec<_>>()),
            id_eng: ligados.get(&s.id).copied(),
        });
    }
    Ok(CatalogoV2 { servicos })
}

/// Os contratos ativos no formato da v2: o cliente pelo id no CRM (quando veio de lá) ou pelo
/// documento; a oportunidade de origem, quando o contrato nasceu de um pedido do CRM.
pub async fn contratos(db: &Db) -> Resultado<ContratosV2> {
    let clientes = do_erp_para_o_crm(db, "cliente").await?;
    let por_contrato = do_erp_para_o_crm(db, "oportunidade_contrato").await?;
    let mut l = Vec::new();
    for c in Contratos::ativos_para_integracao(db).await? {
        let k = c.contrato;
        let mensal = k
            .valor_periodo
            .filter(|_| k.periodicidade_meses > 0)
            .map(|v| (v / Decimal::from(k.periodicidade_meses)).round_dp(2));
        l.push(ContratoAtivoV2 {
            id_erp: k.id,
            numero: k.codigo,
            origem: OrigemErpV1 {
                cliente_id_eng: clientes.get(&k.parceiro_id).copied(),
                cliente_cnpj: c.documento,
                oportunidade_id_eng: por_contrato.get(&k.id).copied(),
            },
            descricao: Some(k.titulo),
            inicio: k.inicio,
            fim: k.fim,
            valor_mensal: mensal,
            valor_total: None,
        });
    }
    Ok(ContratosV2 { contratos: l })
}

/// Manda o catálogo e os contratos ao CRM, guarda as ligações que ele devolve e traz os dados da
/// empresa.
pub async fn enviar(db: &Db, cli: &ClienteCrm) -> Resultado<FeitoV2> {
    let mut f = FeitoV2::default();
    let cat = catalogo(db).await?;
    let Some(r) = cli.catalogo(&cat).await? else {
        return Ok(f);
    };
    f.crm_tem_v2 = true;
    f.servicos = cat.servicos.len();
    for l in r.ligacoes {
        if Integracao::vinculo(db, "servico", l.id_eng).await? != Some(l.id_erp) {
            Integracao::vincular(db, "servico", l.id_eng, l.id_erp).await?;
        }
    }
    let ct = contratos(db).await?;
    if cli.contratos(&ct).await?.is_some() {
        f.contratos = ct.contratos.len();
    }
    f.empresa_mudou = escritorio(db, cli).await?;
    Ok(f)
}

/// Os dados da empresa do Eng CRM por cima dos do ERP (F5-R06): o que está preenchido lá vale; o
/// vazio lá não apaga o daqui. Os dados bancários entram no rodapé só se o rodapé está vazio (ele
/// pode ter mais coisa). Regime, ISS e impostos são só do ERP.
pub fn mesclar_escritorio(atual: &Empresa, e: &EscritorioV1) -> Empresa {
    let cheio = |v: &Option<String>| v.as_deref().map(str::trim).filter(|x| !x.is_empty()).map(String::from);
    let mut d = atual.clone();
    if !e.razao_social.trim().is_empty() {
        d.razao_social = e.razao_social.trim().to_string();
    }
    let campos = [
        (&e.nome_fantasia, &mut d.nome_fantasia),
        (&e.cnpj, &mut d.cnpj),
        (&e.crea, &mut d.registro_crea),
        (&e.responsavel, &mut d.responsavel_tecnico),
        (&e.telefone, &mut d.telefone),
        (&e.email, &mut d.email),
        (&e.endereco, &mut d.endereco),
        (&e.cidade, &mut d.cidade),
        (&e.uf, &mut d.uf),
    ];
    for (la, aqui) in campos {
        if let Some(v) = cheio(la) {
            *aqui = Some(v);
        }
    }
    if cheio(&d.texto_rodape).is_none() {
        if let Some(b) = cheio(&e.dados_bancarios) {
            d.texto_rodape = Some(b);
        }
    }
    d
}

/// Lê os dados da empresa do CRM e grava no ERP quando mudaram (auditado, como a tela grava).
/// Devolve se gravou. CRM sem a rota (2.39) ou dados que não passam na conferência (um CNPJ
/// errado lá): não grava nada.
pub async fn escritorio(db: &Db, cli: &ClienteCrm) -> Resultado<bool> {
    let Ok(e) = cli.escritorio().await else {
        return Ok(false);
    };
    let atual = empresa::ver(db).await?;
    let Ok(novo) = empresa::conferir(mesclar_escritorio(&atual, &e)) else {
        return Ok(false);
    };
    if novo == atual {
        return Ok(false);
    }
    empresa::salvar(db, novo).await?;
    Ok(true)
}
