//! Aceite da proposta: proposta → aceita e oportunidade → ganha pelo valor fechado, com o canal, quem
//! aceitou e o comprovante — tudo na mesma transação. Desde a 2.22 (ADR 0025) o aceite só fecha a
//! venda: o trabalho é tocado fora do Eng.

use super::modelo::{validar_escolha, Proposta, StatusProposta};
use super::repositorio::{AceiteGravado, Itens, Propostas};
use super::{inicio, opcoes};
use super::{proposta_tx, transicao};
use crate::crm::{op_transicao, op_tx, op_valor_estimado_tx, Estagio};
use chrono::NaiveDate;
use eng_plataforma::dinheiro::arredondar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::arquivos::{self, Arquivos};
use eng_sistema::db::{auditar_acao, hoje, opcional, Db, Tx};
use rust_decimal::Decimal;
use serde::Deserialize;
use ts_rs::TS;

/// Canais de aceite aceitos.
pub const CANAIS_ACEITE: &[&str] = &[
    "assinatura",
    "whatsapp",
    "email",
    "verbal",
    "pedido_compra",
    "contrato",
    "outro",
];

/// O nome do canal de aceite para o documento.
pub fn nome_canal_aceite(c: &str) -> &'static str {
    match c {
        "assinatura" => "Assinatura na proposta",
        "whatsapp" => "WhatsApp",
        "email" => "E-mail",
        "verbal" => "De boca (reunião ou telefone)",
        "pedido_compra" => "Pedido de compra",
        "contrato" => "Contrato",
        _ => "Outro",
    }
}

/// Como o cliente aceitou a proposta.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct Aceite {
    /// Como o cliente aceitou (assinatura, whatsapp, email, verbal, pedido_compra, contrato, outro).
    pub canal: Option<String>,
    /// Data do aceite (padrão: hoje)
    pub em: Option<NaiveDate>,
    /// Quem aceitou pelo cliente.
    pub por: Option<String>,
    /// Nº do pedido de compra ou do contrato.
    pub referencia: Option<String>,
    /// Valor fechado (se o cliente fechou por outro valor na conversa).
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub valor: Option<Decimal>,
    /// Observação sobre o aceite.
    pub obs: Option<String>,
    /// Caminho do comprovante (print do WhatsApp, PDF assinado…).
    pub arquivo: Option<String>,
    /// A opção que o cliente fechou (obrigatória na proposta com opções).
    pub opcao: Option<i16>,
}

impl Aceite {
    /// Confere o aceite antes de abrir a transação: canal, valor e data. Devolve o canal.
    pub fn conferir(&self, hoje: NaiveDate) -> Resultado<Option<String>> {
        let canal = validar_escolha("canal", &self.canal, CANAIS_ACEITE)?;
        if self.valor.is_some_and(|v| v <= Decimal::ZERO) {
            return Err(Erro::validacao(
                "valor",
                "Valor fechado deve ser maior que zero",
            ));
        }
        if self.em.is_some_and(|d| d > hoje) {
            return Err(Erro::validacao("em", "Data do aceite no futuro"));
        }
        Ok(canal)
    }
}

/// Aceite: proposta → aceita e oportunidade → ganha pelo valor fechado.
pub async fn aceitar(db: &Db, id: i64, a: Aceite) -> Resultado<()> {
    let canal = a.conferir(hoje())?;
    // comprovante: guardado no cofre antes da transação (disco)
    let comprovante = match opcional(&a.arquivo) {
        Some(c) => Some(arquivos::guardar_caminho(&c).await?.1),
        None => None,
    };
    let mut tx = db.begin().await?;
    let p = proposta_tx(&mut tx, id).await?;
    let opcao = opcoes::conferir_escolha(a.opcao, p.opcoes.0.len())?;
    transicao(&mut tx, &p, StatusProposta::Aceita).await?;
    let total = match opcao {
        Some(k) => Itens::total_da_opcao(&mut tx, id, k).await?,
        None => p.total,
    };
    let valor_final = arredondar(a.valor.unwrap_or(total));
    let arquivo_id = match &comprovante {
        Some(g) => Some(Arquivos::registrar(&mut tx, g).await?),
        None => None,
    };
    let gravado = AceiteGravado {
        canal,
        em: a.em.unwrap_or_else(hoje),
        por: opcional(&a.por).map(|x| x.chars().take(120).collect()),
        referencia: opcional(&a.referencia).map(|x| x.chars().take(80).collect()),
        valor: valor_final,
        obs: opcional(&a.obs),
        arquivo_id,
        opcao,
    };
    Propostas::gravar_aceite(&mut tx, id, &gravado).await?;
    // o checklist de início nasce com os passos padrão (sinal pela parcela do valor fechado)
    let aceita = proposta_tx(&mut tx, id).await?;
    Propostas::gravar_inicio(&mut tx, id, &inicio::passos_padrao(&aceita, valor_final)).await?;
    ganhar(&mut tx, &p, valor_final).await?;
    auditar_acao(&mut tx, "proposta", id, "aceite").await?;
    tx.commit().await?;
    Ok(())
}

/// A oportunidade é ganha pelo valor fechado.
async fn ganhar(tx: &mut Tx<'_>, p: &Proposta, valor_final: Decimal) -> Resultado<()> {
    let op = op_tx(tx, p.oportunidade_id).await?;
    op_valor_estimado_tx(tx, op.id, valor_final).await?;
    if Estagio::de_texto(&op.estagio)?.aberto() {
        op_transicao(tx, op.id, Estagio::Ganha, None).await?;
    }
    Ok(())
}
