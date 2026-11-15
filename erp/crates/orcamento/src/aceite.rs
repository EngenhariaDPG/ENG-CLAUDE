//! Aceite, recusa e o que cada status permite (sem banco, testável sozinho).
//!
//! | Status | Editar | Enviar | Aceitar / recusar | Nova revisão | Arquivar |
//! | --- | --- | --- | --- | --- | --- |
//! | rascunho | sim | sim | sim (aceite sem envio formal) | — | sim |
//! | enviado | não (nova revisão) | sim (de novo) | sim | sim | — |
//! | recusado | — | — | — | sim (reabrir com outra proposta) | — |
//! | aceito, substituído | — | — | — | — | — |

use crate::modelo::{DadosOrcamento, StatusOrcamento};
use chrono::NaiveDate;
use eng_plataforma::campos::opcional;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// Como o cliente aceitou.
    #[derive(Default)]
    CanalAceite {
        /// Assinou a proposta.
        #[default]
        Assinatura => "assinatura",
        /// Respondeu no WhatsApp.
        Whatsapp => "whatsapp",
        /// Respondeu por e-mail.
        Email => "email",
        /// De boca (reunião ou telefone).
        Verbal => "verbal",
        /// Mandou o pedido de compra.
        PedidoCompra => "pedido_compra",
        /// Outro jeito.
        Outro => "outro",
    }
}

enum_texto! {
    /// Por que o cliente recusou.
    #[derive(Default)]
    MotivoRecusa {
        /// Achou caro.
        #[default]
        Preco => "preco",
        /// O prazo não serviu.
        Prazo => "prazo",
        /// Fechou com outro.
        Concorrente => "concorrente",
        /// Desistiu do serviço.
        Desistiu => "desistiu",
        /// Não respondeu.
        SemResposta => "sem_resposta",
        /// Outro motivo.
        Outro => "outro",
    }
}

/// O aceite do cliente.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Aceite {
    /// Qual opção (a posição na lista, a partir de 0).
    pub opcao: usize,
    /// Quem aceitou pelo cliente.
    pub por: String,
    /// Quando (vazio = hoje).
    pub em: Option<NaiveDate>,
    /// Por onde.
    pub canal: CanalAceite,
    /// Nº do pedido de compra ou outra referência.
    pub referencia: Option<String>,
    /// Observação.
    pub obs: Option<String>,
    /// O preço da opção aceita (gravado no aceite; não vem da tela).
    #[ts(type = "string | null")]
    pub valor: Option<Decimal>,
}

/// A recusa do cliente.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Recusa {
    /// Motivo.
    pub motivo: MotivoRecusa,
    /// Observação (o que o cliente disse).
    pub obs: Option<String>,
    /// Quando (vazio = hoje).
    pub em: Option<NaiveDate>,
}

/// Uma ação sobre o orçamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Gravar mudanças.
    Editar,
    /// Marcar como enviado ao cliente.
    Enviar,
    /// Registrar o aceite ou a recusa.
    Responder,
    /// Abrir uma revisão nova.
    Revisar,
    /// Descartar (arquivar) o rascunho.
    Arquivar,
}

/// O status permite a ação? (ver a tabela no topo do arquivo). Erro com o motivo, se não.
pub fn permite(status: StatusOrcamento, acao: Acao) -> Resultado<()> {
    use StatusOrcamento::*;
    let ok = match acao {
        Acao::Editar | Acao::Arquivar => status == Rascunho,
        Acao::Enviar | Acao::Responder => matches!(status, Rascunho | Enviado),
        Acao::Revisar => matches!(status, Enviado | Recusado),
    };
    if ok {
        return Ok(());
    }
    let porque = match (status, acao) {
        (Enviado, Acao::Editar) => {
            "Este orçamento já foi enviado: abra uma nova revisão para mudar"
        }
        (Aceito, _) => "Este orçamento já foi aceito",
        (Substituido, _) => "Há uma revisão mais nova deste orçamento",
        (Recusado, _) => "Este orçamento foi recusado: abra uma nova revisão para propor de novo",
        (Rascunho, Acao::Revisar) => "O rascunho ainda pode ser editado: não precisa de revisão",
        (Enviado, Acao::Arquivar) => {
            "Orçamento enviado não se descarta: registre a resposta do cliente"
        }
        _ => "O orçamento não está num estado que permita isso",
    };
    Err(Erro::Regra(porque.into()))
}

/// Dá para mandar ao cliente? Pelo menos um item com preço maior que zero em cada opção.
pub fn pronto_para_enviar(d: &DadosOrcamento, precos: &[Decimal]) -> Resultado<()> {
    if d.opcoes.iter().any(|o| o.itens.is_empty()) {
        return Err(Erro::Regra(
            "Toda opção precisa de pelo menos um item".into(),
        ));
    }
    if precos.iter().any(|p| *p <= Decimal::ZERO) {
        return Err(Erro::Regra(
            "Toda opção precisa ter preço maior que zero".into(),
        ));
    }
    Ok(())
}

/// Confere o aceite: a opção existe; quem aceitou é obrigatório; a data (vazia = hoje) não é
/// futura nem anterior ao orçamento. `valor` é o preço da opção escolhida.
pub fn conferir_aceite(
    mut a: Aceite,
    precos: &[Decimal],
    data_orcamento: NaiveDate,
    hoje: NaiveDate,
) -> Resultado<Aceite> {
    let valor = *precos
        .get(a.opcao)
        .ok_or_else(|| Erro::validacao("opcao", "Escolha a opção que o cliente aceitou"))?;
    a.por = a.por.trim().to_string();
    if a.por.is_empty() {
        return Err(Erro::validacao("por", "Quem aceitou pelo cliente?"));
    }
    let em = a.em.unwrap_or(hoje);
    if em > hoje || em < data_orcamento {
        return Err(Erro::validacao(
            "em",
            "A data do aceite fica entre a data do orçamento e hoje",
        ));
    }
    a.em = Some(em);
    a.referencia = opcional(&a.referencia);
    a.obs = opcional(&a.obs);
    a.valor = Some(valor);
    Ok(a)
}

/// Confere a recusa (data vazia = hoje; não pode ser futura).
pub fn conferir_recusa(mut r: Recusa, hoje: NaiveDate) -> Resultado<Recusa> {
    let em = r.em.unwrap_or(hoje);
    if em > hoje {
        return Err(Erro::validacao(
            "em",
            "A data da recusa não pode ser no futuro",
        ));
    }
    r.em = Some(em);
    r.obs = opcional(&r.obs);
    Ok(r)
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;
    use StatusOrcamento::*;

    fn dia(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
    }

    #[test]
    fn o_que_cada_status_permite() {
        assert!(permite(Rascunho, Acao::Editar).is_ok());
        assert!(
            permite(Rascunho, Acao::Responder).is_ok(),
            "aceite sem envio formal"
        );
        let e = permite(Enviado, Acao::Editar).unwrap_err();
        assert!(e.to_string().contains("nova revisão"));
        assert!(permite(Enviado, Acao::Revisar).is_ok());
        assert!(permite(Recusado, Acao::Revisar).is_ok());
        assert!(permite(Aceito, Acao::Revisar).is_err());
        assert!(permite(Substituido, Acao::Responder).is_err());
        assert!(permite(Enviado, Acao::Arquivar).is_err());
    }

    #[test]
    fn aceite_com_opcao_quem_e_data() {
        let precos = [dec!(1000), dec!(1500)];
        let a = Aceite {
            opcao: 1,
            por: " Ana ".into(),
            ..Default::default()
        };
        let c = conferir_aceite(a.clone(), &precos, dia(1), dia(10)).unwrap();
        assert_eq!(
            (c.por.as_str(), c.em, c.valor),
            ("Ana", Some(dia(10)), Some(dec!(1500)))
        );
        assert!(conferir_aceite(
            Aceite {
                opcao: 2,
                ..a.clone()
            },
            &precos,
            dia(1),
            dia(10)
        )
        .is_err());
        assert!(conferir_aceite(
            Aceite {
                por: " ".into(),
                ..a.clone()
            },
            &precos,
            dia(1),
            dia(10)
        )
        .is_err());
        assert!(conferir_aceite(
            Aceite {
                em: Some(dia(11)),
                ..a.clone()
            },
            &precos,
            dia(1),
            dia(10)
        )
        .is_err());
        assert!(conferir_aceite(
            Aceite {
                em: Some(dia(1)),
                ..a
            },
            &precos,
            dia(2),
            dia(10)
        )
        .is_err());
    }

    #[test]
    fn recusa_sem_data_futura() {
        assert_eq!(
            conferir_recusa(Recusa::default(), dia(10)).unwrap().em,
            Some(dia(10))
        );
        assert!(conferir_recusa(
            Recusa {
                em: Some(dia(11)),
                ..Default::default()
            },
            dia(10)
        )
        .is_err());
    }

    #[test]
    fn enviar_precisa_de_itens_com_preco() {
        let d = crate::modelo::testes::base();
        assert!(pronto_para_enviar(&d, &[dec!(10)]).is_ok());
        assert!(pronto_para_enviar(&d, &[dec!(0)]).is_err());
    }
}
