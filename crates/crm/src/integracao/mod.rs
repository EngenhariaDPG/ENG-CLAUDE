//! Integração com o **Eng ERP** (ADR 0039, 2.37): o Comercial e o ERP são programas separados
//! (instaladores e bancos próprios) que conversam pela rede, com uma chave de acesso.
//!
//! - **Comercial → ERP**: a fila de avisos sai da auditoria (todo gravar do Eng é auditado na mesma
//!   transação), sem mudar nenhum caminho de gravação. O ERP busca os avisos depois do último que
//!   viu (`eventos`) — clientes, serviços do catálogo, vendas fechadas e oportunidades perdidas, com o
//!   estado atual — e confirma até onde leu. Para a primeira vez, há as fotos (`clientes`, `servicos`,
//!   `vendas_desde`).
//! - **ERP → Comercial**: o ERP manda avisos de contrato, ordem de serviço e fatura
//!   ([`entrada`]); o Comercial guarda cada um (repetido é ignorado) e aplica na carteira, na história
//!   do cliente e na agenda.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | contrato v1 | [`contrato`] | os tipos que passam pela porta |
//! | Comercial → ERP | este arquivo | avisos, fotos, situação |
//! | ERP → Comercial | [`entrada`] | receber, aplicar, refazer |
//! | repositório | [`repositorio`] | todo o SQL ([`Integracao`]) |
//! | v2 (2.44) | [`v2`], [`v2_repositorio`] | contratos ativos e orçamento do ERP (o catálogo em `catalogo::erp`) |

pub mod contrato;
pub mod entrada;
pub mod repositorio;
pub mod v2_repositorio;
pub mod v2;

pub use contrato::*;
pub use repositorio::{AvisoRecebido, Integracao};

use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::Resultado;
use eng_sistema::db::{self, Db};
use eng_sistema::parametros;
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

const CONFIRMADO_ATE: &str = "erp_confirmado_ate";
const ULTIMO_CONTATO: &str = "erp_ultimo_contato";

/// O que o Comercial diz de si ao ERP.
pub async fn info(db: &Db, versao: &str) -> Resultado<InfoV1> {
    let esc = eng_base::escritorio::ver(db).await?;
    Ok(InfoV1 {
        produto: "Eng CRM".into(),
        versao: versao.into(),
        contrato: VERSAO_CONTRATO.into(),
        escritorio: esc
            .nome_fantasia
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(esc.razao_social.clone()),
        cnpj: esc.cnpj.clone(),
        ultimo_seq: Integracao::ultimo_seq(db).await?,
    })
}

/// Os dados da empresa para o ERP trazer (2.40): os mesmos do escritório, sem o custo da hora nem
/// o texto da proposta (que são do CRM).
pub async fn escritorio(db: &Db) -> Resultado<eng_protocolo::integracao_v1::EscritorioV1> {
    let e = eng_base::escritorio::ver(db).await?;
    Ok(eng_protocolo::integracao_v1::EscritorioV1 {
        razao_social: e.razao_social,
        nome_fantasia: e.nome_fantasia,
        cnpj: e.cnpj,
        crea: e.crea,
        responsavel: e.responsavel,
        telefone: e.telefone,
        email: e.email,
        endereco: e.endereco,
        cidade: e.cidade,
        uf: e.uf,
        dados_bancarios: e.dados_bancarios,
    })
}

/// Anota que o ERP falou com o Comercial agora.
pub async fn anotar_contato(db: &Db) -> Resultado<()> {
    parametros::gravar(
        db,
        ULTIMO_CONTATO,
        &db::agora().format("%Y-%m-%dT%H:%M:%S%.3f").to_string(),
    )
    .await
}

/// O tipo de aviso e o id do que mudou, para uma linha da auditoria (vazio = não interessa ao ERP).
pub fn tipo_do_aviso(entidade: &str, acao: &str, novo: Option<&Value>) -> Option<&'static str> {
    match entidade {
        "empresa" | "contato" => Some("cliente"),
        // a cópia do catálogo do ERP e a junção da conferência (2.44) não voltam para o ERP
        // (`do_erp` é a ação de `catalogo::erp::ACAO_DO_ERP`; escrita aqui para a integração não
        // depender do catálogo)
        "servico_catalogo" if acao == "do_erp" || acao == "juntar_ao_erp" => None,
        "servico_catalogo" => Some("servico"),
        // o botão "Orçar no ERP" (2.38) grava esta ação na auditoria
        "oportunidade" if acao == "orcar_erp" => Some("orcar"),
        "oportunidade" if acao == "estagio" => match novo.and_then(|v| v["estagio"].as_str()) {
            Some("ganha") => Some("venda"),
            Some("perdida") => Some("oportunidade_perdida"),
            _ => None,
        },
        _ => None,
    }
}

/// A oportunidade a orçar no ERP (aviso `orcar`, 2.38): o cliente, o serviço pedido, o valor
/// estimado e as últimas notas (o que o cliente pediu).
pub async fn orcar(db: &Db, oportunidade: i64) -> Resultado<Option<OportunidadeV1>> {
    let Some(o) = Integracao::oportunidade_para_orcar(db, oportunidade).await? else {
        return Ok(None);
    };
    let Some(cliente) = Integracao::cliente(db, o.empresa_id).await? else {
        return Ok(None);
    };
    let notas = Integracao::notas_da_oportunidade(db, oportunidade).await?;
    Ok(Some(OportunidadeV1 {
        oportunidade_id_eng: o.id,
        oportunidade_codigo: o.codigo,
        titulo: o.titulo,
        cliente,
        servico_id_eng: o.servico_id,
        servico_nome: o.servico_nome,
        valor_estimado: (!o.valor_estimado.is_zero()).then_some(o.valor_estimado),
        pedido: (!notas.is_empty()).then(|| notas.join("\n\n")),
        pedido_em: None,
    }))
}

/// Pede ao ERP um orçamento para a oportunidade (botão "Orçar no ERP", 2.38): grava a ação na
/// auditoria, e o ERP a recebe como aviso `orcar` na próxima busca. A oportunidade tem de estar
/// aberta.
pub async fn pedir_orcamento(db: &Db, oportunidade: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    let aberta = Integracao::oportunidade_aberta(&mut tx, oportunidade).await?;
    if !aberta {
        return Err(eng_plataforma::erro::Erro::Regra(
            "Só oportunidade aberta pode ser orçada no ERP".into(),
        ));
    }
    eng_sistema::db::auditar_acao(&mut tx, "oportunidade", oportunidade, "orcar_erp").await?;
    tx.commit().await?;
    Ok(())
}

/// O que sobrou do antigo Eng Gestão, para o ERP importar (ADR 0043): contratos, contas e os
/// clientes citados.
pub async fn legado(db: &Db) -> Resultado<LegadoV1> {
    let contratos = Integracao::legado_contratos(db).await?;
    let titulos = Integracao::legado_titulos(db).await?;
    let mut ids: Vec<i64> = contratos
        .iter()
        .map(|c| c.cliente_id_eng)
        .chain(titulos.iter().filter_map(|t| t.cliente_id_eng))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let mut clientes = Vec::new();
    for id in ids {
        clientes.extend(Integracao::cliente(db, id).await?);
    }
    Ok(LegadoV1 {
        contratos,
        titulos,
        clientes,
    })
}

/// A venda fechada (oportunidade ganha + proposta aceita), se a oportunidade estiver ganha.
pub async fn venda(db: &Db, oportunidade: i64) -> Resultado<Option<VendaV1>> {
    let Some(v) = Integracao::venda(db, oportunidade).await? else {
        return Ok(None);
    };
    if v.estagio != "ganha" {
        return Ok(None);
    }
    let Some(cliente) = Integracao::cliente(db, v.empresa_id).await? else {
        return Ok(None);
    };
    let itens = match v.proposta_id {
        Some(p) => Integracao::itens(db, p, v.aceite_opcao).await?,
        None => Vec::new(),
    };
    let aceite = v.proposta_id.map(|_| AceiteV1 {
        em: v.aceite_em,
        por: v.aceite_por.clone(),
        canal: v.aceite_canal.clone(),
        referencia: v.aceite_referencia.clone(),
        obs: v.aceite_obs.clone(),
    });
    Ok(Some(VendaV1 {
        oportunidade_id_eng: v.id,
        oportunidade_codigo: v.codigo,
        titulo: v.titulo,
        cliente,
        valor: v.valor_estimado,
        fechada_em: v.fechada_em,
        proposta_codigo: v.proposta_codigo,
        proposta_revisao: v.revisao,
        condicoes_pagamento: v.condicoes_pagamento,
        prazo_execucao: v.prazo_execucao,
        observacoes: v.observacoes,
        itens,
        aceite,
    }))
}

async fn dados_do_aviso(db: &Db, tipo: &str, id: i64) -> Resultado<Option<Value>> {
    let v = match tipo {
        "cliente" => Integracao::cliente(db, id).await?.map(serde_json::to_value),
        "servico" => Integracao::servico(db, id).await?.map(serde_json::to_value),
        "venda" => venda(db, id).await?.map(serde_json::to_value),
        "oportunidade_perdida" => Integracao::perda(db, id).await?.map(serde_json::to_value),
        "orcar" => orcar(db, id).await?.map(serde_json::to_value),
        _ => None,
    };
    Ok(v.transpose().unwrap_or_default())
}

/// Os avisos depois de `depois` (até `limite`, de 1 a 500), com o estado atual de cada coisa. Na
/// mesma página, a mesma coisa aparece uma vez só (com o `seq` da última mudança).
pub async fn eventos(db: &Db, depois: i64, limite: i64) -> Resultado<EventosV1> {
    let limite = limite.clamp(1, 500);
    let mut linhas = Integracao::auditoria(db, depois.max(0), limite + 1).await?;
    let mais = linhas.len() as i64 > limite;
    linhas.truncate(limite as usize);
    let mut eventos: Vec<EventoV1> = Vec::new();
    for l in &linhas {
        let Some(tipo) = tipo_do_aviso(&l.entidade, &l.acao, l.valor_novo.as_ref()) else {
            continue;
        };
        let id = match l.entidade.as_str() {
            "contato" => match Integracao::empresa_do_contato(db, l.entidade_id).await? {
                Some(e) => e,
                None => continue,
            },
            _ => l.entidade_id,
        };
        if let Some(e) = eventos
            .iter_mut()
            .find(|e| e.tipo == tipo && e.id_eng == id)
        {
            e.seq = l.id;
            e.ocorrido_em = l.criado_em;
            continue;
        }
        eventos.push(EventoV1 {
            seq: l.id,
            tipo: tipo.into(),
            ocorrido_em: l.criado_em,
            id_eng: id,
            dados: None,
        });
    }
    for e in &mut eventos {
        e.dados = dados_do_aviso(db, &e.tipo, e.id_eng).await?;
    }
    eventos.sort_by_key(|e| e.seq);
    let ate_seq = match (mais, linhas.last()) {
        (true, Some(l)) => l.id,
        _ => Integracao::ultimo_seq(db).await?.max(depois),
    };
    Ok(EventosV1 {
        eventos,
        ate_seq,
        mais,
    })
}

/// O ERP confirma que leu até `ate` (a tela mostra o que falta).
pub async fn confirmar(db: &Db, ate: i64) -> Resultado<()> {
    parametros::gravar(db, CONFIRMADO_ATE, &ate.max(0).to_string()).await?;
    anotar_contato(db).await
}

/// Clientes para a carga inicial, em páginas (`depois_id` = o maior id da página anterior).
pub async fn clientes(db: &Db, depois_id: i64, limite: i64) -> Resultado<Vec<ClienteV1>> {
    Integracao::clientes(db, depois_id, limite.clamp(1, 500)).await
}

/// O catálogo de serviços ativo.
pub async fn servicos(db: &Db) -> Resultado<Vec<ServicoV1>> {
    Integracao::servicos(db).await
}

/// As vendas fechadas desde a data (carga inicial).
pub async fn vendas_desde(db: &Db, desde: NaiveDate) -> Resultado<Vec<VendaV1>> {
    let mut l = Vec::new();
    for id in Integracao::vendas_desde(db, desde).await? {
        if let Some(v) = venda(db, id).await? {
            l.push(v);
        }
    }
    Ok(l)
}

/// A situação da integração para a tela.
#[derive(Debug, Clone, Serialize, TS)]
pub struct SituacaoIntegracao {
    /// Até onde o ERP confirmou que leu.
    pub confirmado_ate: i64,
    /// Mudanças que o ERP ainda não buscou.
    pub pendentes: i64,
    /// Última vez que o ERP falou com o Comercial.
    pub ultimo_contato: Option<NaiveDateTime>,
    /// Avisos do ERP com erro (cliente não encontrado…).
    pub avisos_com_erro: i64,
    /// Os avisos recebidos mais recentes (os com erro primeiro).
    pub avisos: Vec<AvisoRecebido>,
}

/// A situação da integração.
pub async fn situacao(db: &Db) -> Resultado<SituacaoIntegracao> {
    let confirmado_ate = parametros::ler(db, CONFIRMADO_ATE)
        .await?
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    Ok(SituacaoIntegracao {
        confirmado_ate,
        pendentes: Integracao::pendentes(db, confirmado_ate).await?,
        ultimo_contato: parametros::ler(db, ULTIMO_CONTATO)
            .await?
            .and_then(|v| v.parse().ok()),
        avisos_com_erro: Integracao::com_erro(db).await?,
        avisos: Integracao::avisos(db, 50).await?,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn o_que_vira_aviso() {
        assert_eq!(tipo_do_aviso("empresa", "editar", None), Some("cliente"));
        assert_eq!(tipo_do_aviso("contato", "criar", None), Some("cliente"));
        assert_eq!(
            tipo_do_aviso("servico_catalogo", "editar", None),
            Some("servico")
        );
        let ganha = json!({ "estagio": "ganha" });
        let perdida = json!({ "estagio": "perdida", "motivo_perda": "preco" });
        assert_eq!(
            tipo_do_aviso("oportunidade", "estagio", Some(&ganha)),
            Some("venda")
        );
        assert_eq!(
            tipo_do_aviso("oportunidade", "estagio", Some(&perdida)),
            Some("oportunidade_perdida")
        );
        assert_eq!(
            tipo_do_aviso(
                "oportunidade",
                "estagio",
                Some(&json!({ "estagio": "proposta" }))
            ),
            None
        );
        assert_eq!(tipo_do_aviso("oportunidade", "editar", None), None);
        assert_eq!(tipo_do_aviso("tarefa", "criar", None), None);
    }
}
