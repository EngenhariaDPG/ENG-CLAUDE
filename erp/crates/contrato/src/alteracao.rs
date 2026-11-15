//! As mudanças de um contrato já ativo — aditivo (valor, prazo, escopo), reajuste pelo índice,
//! renovação — e o fim dele (encerrar ou cancelar). Aqui ficam os pedidos e as regras; quem grava e
//! mexe nas parcelas é o [`crate::mudancas`]. Sem banco, testável sozinho.

use crate::modelo::TipoContrato;
use crate::modelo::{conferir_itens, DadosContrato, IndiceReajuste, ItemContrato, StatusContrato};
use crate::parcelas::somar_meses;
use chrono::NaiveDate;
use eng_plataforma::campos::opcional;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// O tipo de mudança registrada no histórico do contrato.
    TipoAlteracao {
        /// Mudança combinada de valor, prazo ou escopo (vira um termo aditivo).
        Aditivo => "aditivo",
        /// Reajuste anual pelo índice.
        Reajuste => "reajuste",
        /// Mais um período de vigência.
        Renovacao => "renovacao",
    }
}

enum_texto! {
    /// Por que o contrato terminou.
    #[derive(Default)]
    MotivoEncerramento {
        /// O serviço foi feito (avulso entregue).
        #[default]
        Concluido => "concluido",
        /// A vigência acabou e não houve renovação.
        FimDaVigencia => "fim_da_vigencia",
        /// O cliente pediu para parar.
        PedidoDoCliente => "pedido_do_cliente",
        /// O cliente não pagou.
        Inadimplencia => "inadimplencia",
        /// Outro (diga qual na observação).
        Outro => "outro",
    }
}

/// Um aditivo: muda o valor do período, acrescenta uma cobrança, muda o fim ou troca o escopo (um ou
/// mais ao mesmo tempo).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Aditivo {
    /// O que foi combinado e por quê (vai no termo aditivo).
    pub descricao: String,
    /// Quando foi combinado (vazio = hoje).
    pub data: Option<NaiveDate>,
    /// A partir de quando vale o valor novo (vazio = hoje).
    pub a_partir_de: Option<NaiveDate>,
    /// Recorrente: o valor novo de cada período.
    #[ts(type = "string | null")]
    pub novo_valor_periodo: Option<Decimal>,
    /// Um valor a mais, cobrado numa parcela própria (serviço extra).
    #[ts(type = "string | null")]
    pub valor_adicional: Option<Decimal>,
    /// O vencimento dessa parcela (vazio = sem data ainda).
    pub vencimento_adicional: Option<NaiveDate>,
    /// O fim novo da vigência (mais tarde gera parcelas; mais cedo cancela as que sobram).
    pub novo_fim: Option<NaiveDate>,
    /// O escopo novo, inteiro (vazio = não muda).
    pub itens: Option<Vec<ItemContrato>>,
}

/// Um reajuste pelo índice acumulado em 12 meses (você consulta o índice e digita o %).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Reajuste {
    /// O índice usado (vazio = o do contrato).
    pub indice: Option<IndiceReajuste>,
    /// O % acumulado (pode ser negativo, como o IGP-M em alguns anos).
    #[ts(type = "string")]
    pub percentual: Decimal,
    /// A partir de quando vale (vazio = a data-base do contrato).
    pub a_partir_de: Option<NaiveDate>,
    /// Observação (o período do índice, por exemplo).
    pub obs: Option<String>,
}

/// Mais um período de vigência, com reajuste junto se quiser.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Renovacao {
    /// O fim novo (vazio = 12 meses depois do fim atual).
    pub novo_fim: Option<NaiveDate>,
    /// Reajuste aplicado no novo período (em %, vazio = sem reajuste).
    #[ts(type = "string | null")]
    pub reajuste: Option<Decimal>,
    /// Observação.
    pub obs: Option<String>,
}

/// O fim do contrato: encerrado (cumprido) ou cancelado (interrompido), com o motivo.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Encerramento {
    /// Encerrado ou cancelado.
    pub status: StatusContrato,
    /// Por quê.
    pub motivo: MotivoEncerramento,
    /// Detalhes (obrigatório no "outro").
    pub obs: Option<String>,
    /// A data (vazia = hoje); parcelas que vencem depois dela são canceladas.
    pub em: Option<NaiveDate>,
}

/// O que se faz com um contrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Mudar os dados.
    Editar,
    /// Ativar (gera as parcelas).
    Ativar,
    /// Aditivo, reajuste ou renovação.
    Alterar,
    /// Encerrar ou cancelar.
    Terminar,
    /// Descartar o rascunho.
    Arquivar,
}

/// O que cada status permite: o rascunho edita, ativa e se descarta; o ativo muda só por alteração
/// registrada e pode terminar; encerrado e cancelado ficam como estão.
pub fn permite(status: StatusContrato, acao: Acao) -> Resultado<()> {
    let ok = matches!(
        (status, acao),
        (
            StatusContrato::Rascunho,
            Acao::Editar | Acao::Ativar | Acao::Arquivar
        ) | (StatusContrato::Ativo, Acao::Alterar | Acao::Terminar)
    );
    if ok {
        return Ok(());
    }
    Err(Erro::Regra(match status {
        StatusContrato::Ativo => {
            "O contrato está ativo: mude por aditivo, reajuste ou renovação".into()
        }
        StatusContrato::Rascunho => "Ative o contrato antes".into(),
        _ => format!("O contrato está {status} e não muda mais"),
    }))
}

/// Teto do reajuste em módulo (protege de digitar 468 no lugar de 4,68).
pub const TETO_REAJUSTE: Decimal = Decimal::from_parts(50, 0, 0, false, 0);

fn conferir_percentual(campo: &str, p: Decimal) -> Resultado<()> {
    if p.abs() > TETO_REAJUSTE {
        return Err(Erro::validacao(
            campo,
            "O reajuste fica entre -50% e 50% (o índice acumulado em 12 meses)",
        ));
    }
    Ok(())
}

fn so_recorrente(c: &DadosContrato, o_que: &str) -> Resultado<()> {
    if c.tipo != TipoContrato::Recorrente {
        return Err(Erro::Regra(format!(
            "{o_que} é do contrato recorrente; no avulso, faça um aditivo"
        )));
    }
    Ok(())
}

/// Confere o aditivo contra o contrato `c`:
///
/// - descrição obrigatória e pelo menos uma mudança;
/// - valor do período só no recorrente, não negativo; valor a mais maior que zero;
/// - o fim novo não vem antes do início nem depois de dez anos, e no recorrente não fica vazio;
/// - o escopo novo segue as regras dos itens;
/// - sem datas, vale hoje.
pub fn conferir_aditivo(mut a: Aditivo, c: &DadosContrato, hoje: NaiveDate) -> Resultado<Aditivo> {
    a.descricao = a.descricao.trim().to_string();
    if a.descricao.is_empty() {
        return Err(Erro::validacao(
            "descricao",
            "Diga o que o aditivo muda e por quê",
        ));
    }
    let muda = a.novo_valor_periodo.is_some()
        || a.valor_adicional.is_some()
        || a.novo_fim.is_some()
        || a.itens.is_some();
    if !muda {
        return Err(Erro::validacao(
            "descricao",
            "O aditivo precisa mudar algo: valor, valor a mais, fim ou escopo",
        ));
    }
    if let Some(v) = a.novo_valor_periodo {
        so_recorrente(c, "O valor do período")?;
        if v < Decimal::ZERO {
            return Err(Erro::validacao("novo_valor_periodo", "Valor negativo"));
        }
    }
    if a.valor_adicional.is_some_and(|v| v <= Decimal::ZERO) {
        return Err(Erro::validacao(
            "valor_adicional",
            "O valor a mais é maior que zero",
        ));
    }
    if let (Some(f), Some(i)) = (a.novo_fim, c.inicio) {
        let teto = somar_meses(i, 120).unwrap_or(f);
        if f < i || f > teto {
            return Err(Erro::validacao(
                "novo_fim",
                "O fim novo fica entre o início e dez anos depois",
            ));
        }
    }
    if let Some(itens) = a.itens.take() {
        a.itens = Some(conferir_itens(itens)?);
    }
    a.data = Some(a.data.unwrap_or(hoje));
    a.a_partir_de = Some(a.a_partir_de.unwrap_or(hoje));
    Ok(a)
}

/// Confere o reajuste: só no recorrente; % entre -50 e 50; vale a partir da data-base do contrato
/// (ou de hoje, se não houver).
pub fn conferir_reajuste(
    mut r: Reajuste,
    c: &DadosContrato,
    hoje: NaiveDate,
) -> Resultado<Reajuste> {
    so_recorrente(c, "O reajuste")?;
    conferir_percentual("percentual", r.percentual)?;
    r.indice = Some(r.indice.unwrap_or(c.indice_reajuste));
    r.a_partir_de = Some(r.a_partir_de.or(c.proximo_reajuste).unwrap_or(hoje));
    r.obs = opcional(&r.obs);
    Ok(r)
}

/// Confere a renovação: só no recorrente com fim; o fim novo (12 meses depois, se vazio) vem depois
/// do atual e até cinco anos; o reajuste junto segue a regra do reajuste.
pub fn conferir_renovacao(mut r: Renovacao, c: &DadosContrato) -> Resultado<Renovacao> {
    so_recorrente(c, "A renovação")?;
    let fim = c
        .fim
        .ok_or_else(|| Erro::Regra("O contrato não tem fim para renovar".into()))?;
    let novo = r.novo_fim.or_else(|| somar_meses(fim, 12)).unwrap_or(fim);
    let teto = somar_meses(fim, 60).unwrap_or(novo);
    if novo <= fim || novo > teto {
        return Err(Erro::validacao(
            "novo_fim",
            "O fim novo vem depois do atual (até cinco anos)",
        ));
    }
    if let Some(p) = r.reajuste {
        conferir_percentual("reajuste", p)?;
    }
    r.novo_fim = Some(novo);
    r.obs = opcional(&r.obs);
    Ok(r)
}

/// Confere o fim do contrato: só encerrado ou cancelado; o cancelamento não é "concluído" nem "fim da
/// vigência"; "outro" pede a explicação; a data não é futura (vazia = hoje).
pub fn conferir_encerramento(mut e: Encerramento, hoje: NaiveDate) -> Resultado<Encerramento> {
    if !matches!(
        e.status,
        StatusContrato::Encerrado | StatusContrato::Cancelado
    ) {
        return Err(Erro::validacao("status", "Escolha encerrar ou cancelar"));
    }
    let de_fim = matches!(
        e.motivo,
        MotivoEncerramento::Concluido | MotivoEncerramento::FimDaVigencia
    );
    if e.status == StatusContrato::Cancelado && de_fim {
        return Err(Erro::validacao(
            "motivo",
            "Cancelamento precisa do motivo (pedido do cliente, inadimplência ou outro)",
        ));
    }
    e.obs = opcional(&e.obs);
    if e.motivo == MotivoEncerramento::Outro && e.obs.is_none() {
        return Err(Erro::validacao("obs", "Explique o motivo"));
    }
    let em = e.em.unwrap_or(hoje);
    if em > hoje {
        return Err(Erro::validacao("em", "A data não pode ser futura"));
    }
    e.em = Some(em);
    Ok(e)
}

/// O contrato depois do aditivo (valor do período, fim e escopo novos; o resto igual).
pub fn com_aditivo(c: &DadosContrato, a: &Aditivo) -> DadosContrato {
    let mut n = c.clone();
    if a.novo_valor_periodo.is_some() {
        n.valor_periodo = a.novo_valor_periodo;
    }
    if a.novo_fim.is_some() {
        n.fim = a.novo_fim;
    }
    if let Some(itens) = &a.itens {
        n.itens = itens.clone();
    }
    n
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::testes::{avulso, dia, recorrente};
    use rust_decimal_macros::dec;

    #[test]
    fn o_que_cada_status_permite() {
        use StatusContrato::*;
        assert!(permite(Rascunho, Acao::Ativar).is_ok());
        assert!(permite(Rascunho, Acao::Alterar).is_err());
        assert!(permite(Ativo, Acao::Editar).is_err());
        assert!(permite(Ativo, Acao::Alterar).is_ok());
        assert!(permite(Ativo, Acao::Terminar).is_ok());
        assert!(permite(Ativo, Acao::Arquivar).is_err());
        assert!(permite(Encerrado, Acao::Alterar).is_err());
        assert!(permite(Cancelado, Acao::Terminar).is_err());
    }

    #[test]
    fn aditivo_precisa_de_descricao_e_de_mudanca() {
        let c = recorrente();
        assert!(conferir_aditivo(Aditivo::default(), &c, dia(0)).is_err());
        let so_texto = Aditivo {
            descricao: "Mais dois aparelhos".into(),
            ..Default::default()
        };
        assert!(conferir_aditivo(so_texto.clone(), &c, dia(0)).is_err());
        let a = conferir_aditivo(
            Aditivo {
                novo_valor_periodo: Some(dec!(1100)),
                ..so_texto.clone()
            },
            &c,
            dia(10),
        )
        .unwrap();
        assert_eq!((a.data, a.a_partir_de), (Some(dia(10)), Some(dia(10))));
        let valor_no_avulso = Aditivo {
            novo_valor_periodo: Some(dec!(1)),
            ..so_texto.clone()
        };
        assert!(conferir_aditivo(valor_no_avulso, &avulso(), dia(0)).is_err());
        let zero = Aditivo {
            valor_adicional: Some(Decimal::ZERO),
            ..so_texto.clone()
        };
        assert!(conferir_aditivo(zero, &c, dia(0)).is_err());
        let antes = Aditivo {
            novo_fim: Some(dia(-1)),
            ..so_texto
        };
        assert!(conferir_aditivo(antes, &c, dia(0)).is_err());
    }

    #[test]
    fn aditivo_muda_valor_fim_e_escopo() {
        let a = Aditivo {
            descricao: "x".into(),
            novo_valor_periodo: Some(dec!(1100)),
            novo_fim: Some(dia(400)),
            itens: Some(vec![]),
            ..Default::default()
        };
        let n = com_aditivo(&recorrente(), &a);
        assert_eq!(
            (n.valor_periodo, n.fim, n.itens.len()),
            (Some(dec!(1100)), Some(dia(400)), 0)
        );
        assert_eq!(n.titulo, "PMOC do bloco B");
    }

    #[test]
    fn reajuste_so_no_recorrente_e_com_limite() {
        let c = crate::modelo::conferir(recorrente()).unwrap();
        let r = conferir_reajuste(
            Reajuste {
                percentual: dec!(4.68),
                ..Default::default()
            },
            &c,
            dia(0),
        )
        .unwrap();
        assert_eq!(r.indice, Some(IndiceReajuste::Ipca));
        assert_eq!(
            r.a_partir_de,
            NaiveDate::from_ymd_opt(2027, 11, 1),
            "a data-base"
        );
        let alto = Reajuste {
            percentual: dec!(468),
            ..Default::default()
        };
        assert!(conferir_reajuste(alto, &c, dia(0)).is_err());
        assert!(conferir_reajuste(Reajuste::default(), &avulso(), dia(0)).is_err());
    }

    #[test]
    fn renovacao_doze_meses_depois() {
        let c = recorrente();
        let r = conferir_renovacao(Renovacao::default(), &c).unwrap();
        assert_eq!(r.novo_fim, NaiveDate::from_ymd_opt(2028, 10, 31));
        let antes = Renovacao {
            novo_fim: c.fim,
            ..Default::default()
        };
        assert!(conferir_renovacao(antes, &c).is_err());
        assert!(conferir_renovacao(Renovacao::default(), &avulso()).is_err());
    }

    #[test]
    fn encerrar_e_cancelar() {
        let e = conferir_encerramento(
            Encerramento {
                status: StatusContrato::Encerrado,
                ..Default::default()
            },
            dia(0),
        )
        .unwrap();
        assert_eq!(e.em, Some(dia(0)));
        let cancelar_concluido = Encerramento {
            status: StatusContrato::Cancelado,
            ..Default::default()
        };
        assert!(conferir_encerramento(cancelar_concluido, dia(0)).is_err());
        let outro_sem_obs = Encerramento {
            status: StatusContrato::Cancelado,
            motivo: MotivoEncerramento::Outro,
            ..Default::default()
        };
        assert!(conferir_encerramento(outro_sem_obs, dia(0)).is_err());
        let futuro = Encerramento {
            status: StatusContrato::Encerrado,
            em: Some(dia(1)),
            ..Default::default()
        };
        assert!(conferir_encerramento(futuro, dia(0)).is_err());
        assert!(
            conferir_encerramento(Encerramento::default(), dia(0)).is_err(),
            "rascunho não"
        );
    }
}
