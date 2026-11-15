//! ERP → Comercial: os avisos de contrato, ordem de serviço e fatura. Cada aviso é guardado em
//! `erp_aviso` (o mesmo id duas vezes é ignorado) e aplicado:
//!
//! | Aviso | O que o Comercial faz |
//! | --- | --- |
//! | contrato ativo com fim | os itens recorrentes da venda vencem no fim do contrato (a carteira avisa a renovação) |
//! | OS concluída | os itens da venda ainda não entregues passam a entregues na data (a validade conta daí) |
//! | fatura atrasada | tarefa de cobrança na agenda |
//! | fatura paga | fecha a tarefa de cobrança, se houver |
//! | todos | uma nota na história do cliente |
//!
//! Aviso com erro (cliente não encontrado…) fica na tela da integração para refazer.

use super::contrato::{
    AvisoErpV1, ContratoErpV1, FaturaErpV1, OrigemErpV1, OsErpV1, RecebimentoV1,
};
use super::repositorio::{AvisoRecebido, Integracao};
use crate::carteira::{self, DadosItemCarteira};
use crate::crm::{atividade_registrar, NovaAtividade, TipoAtividade};
use eng_base::agenda::{self, NovaTarefa};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tempo::data_br;
use eng_sistema::db::{self, Db};

/// Quantos avisos cabem num pedido.
pub const MAX_AVISOS: usize = 500;

/// Recebe os avisos do ERP: guarda cada um e aplica os novos.
pub async fn receber(db: &Db, avisos: Vec<AvisoErpV1>) -> Resultado<Vec<RecebimentoV1>> {
    if avisos.len() > MAX_AVISOS {
        return Err(Erro::validacao(
            "avisos",
            format!("No máximo {MAX_AVISOS} avisos por pedido"),
        ));
    }
    let mut out = Vec::with_capacity(avisos.len());
    for a in avisos {
        let id = a.id.trim().to_string();
        if id.is_empty() || id.len() > 80 {
            out.push(RecebimentoV1 {
                id,
                situacao: "erro".into(),
                texto: "Aviso sem id (ou com mais de 80 letras)".into(),
            });
            continue;
        }
        let Some(linha) =
            Integracao::guardar_aviso(db, &id, a.tipo.trim(), a.ocorrido_em, &a.dados).await?
        else {
            out.push(RecebimentoV1 {
                id,
                situacao: "repetido".into(),
                texto: "Já recebido antes".into(),
            });
            continue;
        };
        out.push(aplicar_e_anotar(db, linha, &id, a.tipo.trim(), &a.dados).await?);
    }
    super::anotar_contato(db).await?;
    Ok(out)
}

/// Aplica de novo um aviso que ficou com erro (o cliente foi cadastrado depois, por exemplo).
pub async fn refazer(db: &Db, id: i64) -> Resultado<AvisoRecebido> {
    let a = Integracao::aviso(db, id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Aviso do ERP".into()))?;
    if a.processado_em.is_some() {
        return Err(Erro::Regra("Esse aviso já foi aplicado".into()));
    }
    aplicar_e_anotar(db, id, &a.aviso_id, &a.tipo, &a.dados).await?;
    Integracao::aviso(db, id)
        .await?
        .ok_or_else(|| Erro::NaoEncontrado("Aviso do ERP".into()))
}

async fn aplicar_e_anotar(
    db: &Db,
    linha: i64,
    id: &str,
    tipo: &str,
    dados: &serde_json::Value,
) -> Resultado<RecebimentoV1> {
    let r = match tipo {
        "contrato" => contrato(db, de_json(dados)?).await,
        "os" => os(db, de_json(dados)?).await,
        "fatura" => fatura(db, linha, de_json(dados)?).await,
        _ => Ok((
            None,
            format!("Tipo \"{tipo}\" desconhecido: guardado sem efeito"),
        )),
    };
    Ok(match r {
        Ok((empresa, texto)) => {
            Integracao::anotar(db, linha, empresa, Ok(&texto)).await?;
            RecebimentoV1 {
                id: id.into(),
                situacao: "recebido".into(),
                texto,
            }
        }
        Err(e) => {
            let texto = e.to_string();
            Integracao::anotar(db, linha, None, Err(&texto)).await?;
            RecebimentoV1 {
                id: id.into(),
                situacao: "erro".into(),
                texto,
            }
        }
    })
}

fn de_json<T: serde::de::DeserializeOwned>(v: &serde_json::Value) -> Resultado<T> {
    serde_json::from_value(v.clone())
        .map_err(|e| Erro::validacao("dados", format!("Dados do aviso fora do contrato v1: {e}")))
}

/// A situação do ERP para o texto ("concluida" → "concluída").
fn rotulo(s: &str) -> String {
    match s {
        "concluida" => "concluída".into(),
        "em_execucao" => "em execução".into(),
        outro => outro.replace('_', " "),
    }
}

/// O cliente do aviso (pelo id no Comercial ou pelo CNPJ) e a oportunidade, se for dele.
pub async fn cliente_da_origem(db: &Db, o: &OrigemErpV1) -> Resultado<(i64, Option<i64>)> {
    let empresa = match (o.cliente_id_eng, o.cliente_cnpj.as_deref()) {
        (Some(id), _) if Integracao::existe_empresa(db, id).await? => id,
        (_, Some(cnpj)) => {
            let cnpj = eng_plataforma::texto::so_digitos(cnpj);
            eng_base::empresa::empresa_por_cnpj(db, &cnpj)
                .await?
                .map(|e| e.id)
                .ok_or_else(|| {
                    Erro::Regra(format!("Cliente com CNPJ {cnpj} não está no Comercial"))
                })?
        }
        _ => {
            return Err(Erro::Regra(
                "Cliente não encontrado no Comercial (mande o id ou o CNPJ)".into(),
            ))
        }
    };
    let op = match o.oportunidade_id_eng {
        Some(op) if Integracao::oportunidade_do_cliente(db, op, empresa).await? => Some(op),
        Some(op) => {
            return Err(Erro::Regra(format!(
                "A oportunidade {op} não é deste cliente"
            )))
        }
        None => None,
    };
    Ok((empresa, op))
}

async fn nota(db: &Db, empresa: i64, op: Option<i64>, texto: &str) -> Resultado<()> {
    atividade_registrar(
        db,
        NovaAtividade {
            empresa_id: empresa,
            oportunidade_id: op,
            projeto_id: None,
            tipo: Some(TipoAtividade::Nota),
            descricao: format!("Eng ERP: {texto}"),
            data: None,
            concluida: Some(true),
            proxima_atividade_em: None,
        },
    )
    .await?;
    Ok(())
}

async fn contrato(db: &Db, c: ContratoErpV1) -> Resultado<(Option<i64>, String)> {
    let (empresa, op) = cliente_da_origem(db, &c.origem).await?;
    let mut texto = format!("contrato {} {}", c.numero, rotulo(&c.status));
    if let Some(f) = c.fim {
        texto.push_str(&format!(", até {}", data_br(f)));
    }
    let mut renovar = 0;
    if let (Some(op), Some(fim), "ativo") = (op, c.fim, c.status.as_str()) {
        for item in Integracao::itens_da_carteira(db, op, false).await? {
            let d = DadosItemCarteira {
                vence_em: Some(fim),
                entregue_em: Some(c.inicio.unwrap_or_else(db::hoje)),
                ..Default::default()
            };
            carteira::editar(db, item, d).await?;
            renovar += 1;
        }
    }
    nota(db, empresa, op, &texto).await?;
    if renovar > 0 {
        texto.push_str(&format!(
            "; {renovar} item(ns) da carteira vencem no fim do contrato"
        ));
    }
    Ok((Some(empresa), texto))
}

async fn os(db: &Db, o: OsErpV1) -> Resultado<(Option<i64>, String)> {
    let (empresa, op) = cliente_da_origem(db, &o.origem).await?;
    let mut texto = format!("OS {} {}", o.numero, rotulo(&o.status));
    if let (Some(op), "concluida") = (op, o.status.as_str()) {
        let em = o.concluida_em.unwrap_or_else(db::hoje);
        let itens = Integracao::itens_da_carteira(db, op, true).await?;
        if !itens.is_empty() {
            let r = carteira::entregar(db, &itens, em).await?;
            texto.push_str(&format!(
                " em {}; {} item(ns) da carteira entregues",
                data_br(em),
                r.feitos
            ));
        }
    }
    nota(db, empresa, op, &texto).await?;
    Ok((Some(empresa), texto))
}

async fn fatura(db: &Db, linha: i64, f: FaturaErpV1) -> Resultado<(Option<i64>, String)> {
    let (empresa, op) = cliente_da_origem(db, &f.origem).await?;
    let valor = eng_plataforma::dinheiro::valor(f.valor);
    let mut texto = format!("fatura {} de R$ {valor} {}", f.numero, rotulo(&f.status));
    match f.status.as_str() {
        "atrasada" => {
            let mut tx = db.begin().await?;
            let criada = agenda::criar_tx(
                &mut tx,
                NovaTarefa {
                    tipo: "cobranca".into(),
                    titulo: format!("Fatura {} atrasada", f.numero),
                    descricao: Some(format!(
                        "R$ {valor}{}. Veio do Eng ERP: combine o pagamento antes de uma nova proposta.",
                        f.vencimento.map(|v| format!(", venceu em {}", data_br(v))).unwrap_or_default()
                    )),
                    data: db::hoje(),
                    prioridade: 2,
                    origem_tipo: "erp_aviso".into(),
                    origem_id: Some(linha),
                    empresa_id: Some(empresa),
                    oportunidade_id: op,
                    chave_unica: Some(format!("erp_fatura:{}", f.id_erp)),
                    criado_por: "erp".into(),
                    ..Default::default()
                },
            )
            .await?;
            tx.commit().await?;
            if criada.is_some() {
                texto.push_str("; cobrança na agenda");
            }
        }
        "paga" => {
            if let Some(a) = Integracao::aviso_da_fatura_atrasada(db, &f.id_erp).await? {
                let mut tx = db.begin().await?;
                let n =
                    agenda::concluir_da_origem(&mut tx, "erp_aviso", a, "Paga (Eng ERP)").await?;
                tx.commit().await?;
                if n > 0 {
                    texto.push_str("; cobrança fechada");
                }
            }
        }
        _ => {}
    }
    nota(db, empresa, op, &texto).await?;
    Ok((Some(empresa), texto))
}
