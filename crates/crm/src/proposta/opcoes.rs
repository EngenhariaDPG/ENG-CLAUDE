//! Opções na mesma proposta (ADR 0034): duas ou três (básica, completa…), cada item comum a todas ou
//! de uma opção. O total da proposta é o da opção recomendada (é o que vai para o funil); no aceite o
//! cliente escolhe uma e a venda fecha pelo total dela.

use super::modelo::{DadosItem, ItemProposta, PropostaCompleta};
use super::repositorio::{Itens, Propostas};
use super::{proposta_tx, ver};
use eng_plataforma::dinheiro::arredondar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{auditar, Db};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Quantas opções uma proposta oferece no máximo.
pub const MAX_OPCOES: usize = 3;

/// Uma opção da proposta (o número é a posição na lista, a partir de 1).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
pub struct OpcaoProposta {
    /// Nome (Básica, Completa…).
    pub nome: String,
    /// O que a opção inclui ou a diferença para as outras.
    #[serde(default)]
    pub descricao: Option<String>,
    /// A que você recomenda (o total da proposta é o dela).
    #[serde(default)]
    pub recomendada: bool,
}

/// O total de cada opção: os itens comuns mais os da opção, menos o desconto.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct TotalOpcao {
    /// Número da opção (1, 2 ou 3).
    pub numero: i16,
    /// Nome.
    pub nome: String,
    /// Descrição.
    pub descricao: Option<String>,
    /// É a recomendada.
    pub recomendada: bool,
    /// Itens só desta opção.
    pub itens: i64,
    /// Itens comuns + os da opção.
    #[ts(type = "string")]
    pub soma: Decimal,
    /// Soma menos o desconto.
    #[ts(type = "string")]
    pub total: Decimal,
}

/// Duas ou três opções (ou nenhuma), com nome, sem nome repetido e uma só recomendada (sem
/// nenhuma marcada, a primeira).
pub fn validar_opcoes(l: &[OpcaoProposta]) -> Resultado<Vec<OpcaoProposta>> {
    if l.len() == 1 || l.len() > MAX_OPCOES {
        return Err(Erro::validacao(
            "opcoes",
            "Ofereça duas ou três opções (ou nenhuma)",
        ));
    }
    let mut saida: Vec<OpcaoProposta> = Vec::with_capacity(l.len());
    for o in l {
        let nome: String = o.nome.trim().chars().take(60).collect();
        if nome.is_empty() {
            return Err(Erro::validacao("opcoes", "Dê um nome a cada opção"));
        }
        if saida
            .iter()
            .any(|x| x.nome.to_lowercase() == nome.to_lowercase())
        {
            return Err(Erro::validacao(
                "opcoes",
                format!("Opção \"{nome}\" repetida"),
            ));
        }
        saida.push(OpcaoProposta {
            nome,
            descricao: o
                .descricao
                .as_deref()
                .map(str::trim)
                .filter(|d| !d.is_empty())
                .map(|d| d.chars().take(500).collect()),
            recomendada: o.recomendada,
        });
    }
    match saida.iter().filter(|o| o.recomendada).count() {
        0 => {
            if let Some(o) = saida.first_mut() {
                o.recomendada = true;
            }
        }
        1 => {}
        _ => {
            return Err(Erro::validacao(
                "opcoes",
                "Marque só uma opção como recomendada",
            ))
        }
    }
    Ok(saida)
}

/// O número da opção recomendada (o total da proposta é o dela); `None` sem opções.
pub fn principal(l: &[OpcaoProposta]) -> Option<i16> {
    if l.is_empty() {
        return None;
    }
    Some(l.iter().position(|o| o.recomendada).unwrap_or(0) as i16 + 1)
}

/// A opção de um item: vazia (comum a todas) ou uma que existe.
pub fn conferir_opcao(opcao: Option<i16>, n: usize) -> Resultado<Option<i16>> {
    match opcao {
        None => Ok(None),
        Some(k) if k >= 1 && (k as usize) <= n => Ok(Some(k)),
        Some(_) => Err(Erro::validacao(
            "opcao",
            "Essa opção não existe na proposta",
        )),
    }
}

/// A opção escolhida no aceite: obrigatória quando a proposta tem opções, e só então.
pub fn conferir_escolha(opcao: Option<i16>, n: usize) -> Resultado<Option<i16>> {
    match (opcao, n) {
        (None, 0) => Ok(None),
        (Some(_), 0) => Err(Erro::validacao("opcao", "A proposta não tem opções")),
        (None, _) => Err(Erro::validacao(
            "opcao",
            "Escolha a opção que o cliente fechou",
        )),
        (k, n) => conferir_opcao(k, n),
    }
}

/// O total de cada opção.
pub fn totais(l: &[OpcaoProposta], itens: &[ItemProposta], desconto: Decimal) -> Vec<TotalOpcao> {
    let comum: Decimal = itens
        .iter()
        .filter(|i| i.opcao.is_none())
        .map(|i| i.subtotal)
        .sum();
    l.iter()
        .enumerate()
        .map(|(k, o)| {
            let numero = k as i16 + 1;
            let dela = itens.iter().filter(|i| i.opcao == Some(numero));
            let (n, s) = dela.fold((0, Decimal::ZERO), |(n, s), i| (n + 1, s + i.subtotal));
            let soma = comum + s;
            TotalOpcao {
                numero,
                nome: o.nome.clone(),
                descricao: o.descricao.clone(),
                recomendada: o.recomendada,
                itens: n,
                soma,
                total: (soma - desconto).max(Decimal::ZERO),
            }
        })
        .collect()
}

/// A menor soma entre as opções (o desconto não pode passar dela); sem opções, a soma dos itens.
/// `grupos`: (opção, quantos itens, soma) dos itens ativos.
pub fn menor_soma(grupos: &[(Option<i16>, i64, Decimal)], n: usize) -> Decimal {
    let comum: Decimal = grupos
        .iter()
        .filter(|g| g.0.is_none() || n == 0)
        .map(|g| g.2)
        .sum();
    (1..=n as i16)
        .map(|k| {
            comum
                + grupos
                    .iter()
                    .filter(|g| g.0 == Some(k))
                    .map(|g| g.2)
                    .sum::<Decimal>()
        })
        .min()
        .unwrap_or(comum)
}

/// Para enviar com opções: cada opção precisa de ao menos um item só dela.
pub fn conferir_envio(
    l: &[OpcaoProposta],
    grupos: &[(Option<i16>, i64, Decimal)],
) -> Resultado<()> {
    for (k, o) in l.iter().enumerate() {
        let numero = k as i16 + 1;
        if !grupos.iter().any(|g| g.0 == Some(numero) && g.1 > 0) {
            return Err(Erro::Regra(format!(
                "A opção \"{}\" não tem itens: adicione ao menos um item a ela (ou tire a opção)",
                o.nome
            )));
        }
    }
    Ok(())
}

/// O item de uma opção feito de um pacote do catálogo.
pub fn item_do_pacote(
    servico_id: i64,
    servico: &str,
    pacote: &PacoteParaOpcao,
    opcao: i16,
) -> DadosItem {
    let mut descricao = format!("{servico} — {}", pacote.nome);
    if let Some(e) = pacote.escopo.as_deref().filter(|e| !e.trim().is_empty()) {
        descricao.push('\n');
        descricao.push_str(e.trim());
    }
    if let Some(d) = pacote.prazo_dias {
        descricao.push_str(&format!("\nPrazo: {d} dias"));
    }
    DadosItem {
        servico_id: Some(servico_id),
        descricao: Some(descricao),
        qtd: Some(Decimal::ONE),
        valor_unitario: Some(arredondar(pacote.preco)),
        opcao: Some(opcao),
    }
}

/// O pacote do catálogo, como a montagem das opções usa.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PacoteParaOpcao {
    /// Nome do pacote.
    pub nome: String,
    /// O que inclui.
    pub escopo: Option<String>,
    /// Prazo em dias.
    pub prazo_dias: Option<i32>,
    /// Preço.
    pub preco: Decimal,
}

/// Monta as opções pelos pacotes do serviço (até três; a segunda fica recomendada): cada pacote vira
/// uma opção com um item. Os itens do serviço comuns a todas e os itens de opções antigas são
/// arquivados (ficam guardados), porque as opções novas os substituem.
pub async fn dos_pacotes(db: &Db, id: i64, servico_id: i64) -> Resultado<PropostaCompleta> {
    let mut tx = db.begin().await?;
    let antes = proposta_tx(&mut tx, id).await?;
    antes.exigir_rascunho()?;
    let Some(servico) = Itens::servico(&mut tx, servico_id, false).await? else {
        return Err(Erro::NaoEncontrado("Serviço".into()));
    };
    let pacotes = Itens::pacotes_do_servico(&mut tx, servico_id).await?;
    if pacotes.len() < 2 {
        return Err(Erro::Regra(format!(
            "O serviço {} tem {} pacote(s); cadastre ao menos dois no catálogo para montar opções",
            servico.nome,
            pacotes.len()
        )));
    }
    let pacotes: Vec<_> = pacotes.into_iter().take(MAX_OPCOES).collect();
    let opcoes: Vec<OpcaoProposta> = pacotes
        .iter()
        .enumerate()
        .map(|(k, p)| OpcaoProposta {
            nome: p.nome.chars().take(60).collect(),
            descricao: p.prazo_dias.map(|d| format!("Prazo: {d} dias")),
            recomendada: k == 1,
        })
        .collect();
    let opcoes = validar_opcoes(&opcoes)?;
    Itens::arquivar_para_opcoes(&mut tx, id, servico_id).await?;
    for (k, p) in pacotes.iter().enumerate() {
        let item =
            item_do_pacote(servico_id, &servico.nome, p, k as i16 + 1).conferir(Some(&servico))?;
        Itens::inserir(&mut tx, id, &item).await?;
    }
    Propostas::gravar_opcoes(&mut tx, id, &opcoes).await?;
    Propostas::recalcular(&mut tx, id).await?;
    let depois = proposta_tx(&mut tx, id).await?;
    auditar(
        &mut tx,
        "proposta",
        id,
        "opcoes_dos_pacotes",
        Some(&antes),
        Some(&depois),
    )
    .await?;
    tx.commit().await?;
    ver(db, id).await
}

#[cfg(test)]
mod testes {
    use super::*;

    fn op(nome: &str, rec: bool) -> OpcaoProposta {
        OpcaoProposta {
            nome: nome.into(),
            descricao: None,
            recomendada: rec,
        }
    }

    fn item(opcao: Option<i16>, v: i64) -> ItemProposta {
        ItemProposta {
            id: 0,
            proposta_id: 1,
            servico_id: None,
            servico_nome: None,
            descricao: "x".into(),
            qtd: Decimal::ONE,
            valor_unitario: Decimal::from(v),
            subtotal: Decimal::from(v),
            ordem: 0,
            opcao,
        }
    }

    #[test]
    fn opcoes_validas() {
        assert!(validar_opcoes(&[]).unwrap().is_empty());
        assert!(validar_opcoes(&[op("Básica", false)]).is_err());
        assert!(validar_opcoes(&[
            op("A", false),
            op("B", false),
            op("C", false),
            op("D", false)
        ])
        .is_err());
        assert!(validar_opcoes(&[op("Básica", false), op(" básica ", false)]).is_err());
        assert!(validar_opcoes(&[op("A", true), op("B", true)]).is_err());
        assert!(validar_opcoes(&[op("A", false), op("  ", false)]).is_err());
        let v = validar_opcoes(&[op("Básica", false), op("Completa", false)]).unwrap();
        assert!(v[0].recomendada && !v[1].recomendada);
        let v = validar_opcoes(&[op("Básica", false), op("Completa", true)]).unwrap();
        assert_eq!(principal(&v), Some(2));
        assert_eq!(principal(&[]), None);
    }

    #[test]
    fn opcao_do_item_e_do_aceite() {
        assert_eq!(conferir_opcao(None, 0).unwrap(), None);
        assert!(conferir_opcao(Some(1), 0).is_err());
        assert_eq!(conferir_opcao(Some(2), 2).unwrap(), Some(2));
        assert!(conferir_opcao(Some(3), 2).is_err());
        assert!(conferir_escolha(None, 2).is_err());
        assert!(conferir_escolha(Some(1), 0).is_err());
        assert_eq!(conferir_escolha(None, 0).unwrap(), None);
        assert_eq!(conferir_escolha(Some(1), 3).unwrap(), Some(1));
    }

    #[test]
    fn totais_por_opcao() {
        let l = validar_opcoes(&[op("Básica", false), op("Completa", true)]).unwrap();
        let itens = [
            item(None, 500),
            item(Some(1), 1000),
            item(Some(2), 2500),
            item(Some(2), 300),
        ];
        let t = totais(&l, &itens, Decimal::from(100));
        assert_eq!(t[0].soma, Decimal::from(1500));
        assert_eq!(t[0].total, Decimal::from(1400));
        assert_eq!(t[1].itens, 2);
        assert_eq!(t[1].total, Decimal::from(3200));
        let grupos = [
            (None, 1, Decimal::from(500)),
            (Some(1), 1, Decimal::from(1000)),
            (Some(2), 2, Decimal::from(2800)),
        ];
        assert_eq!(menor_soma(&grupos, 2), Decimal::from(1500));
        assert_eq!(menor_soma(&grupos[..1], 0), Decimal::from(500));
        assert!(conferir_envio(&l, &grupos).is_ok());
        assert!(conferir_envio(&l, &grupos[..2]).is_err());
    }

    #[test]
    fn item_feito_do_pacote() {
        let p = PacoteParaOpcao {
            nome: "Completo".into(),
            escopo: Some("Inspeção + teste".into()),
            prazo_dias: Some(10),
            preco: Decimal::new(250050, 2),
        };
        let d = item_do_pacote(7, "Laudo NR-13", &p, 2);
        assert_eq!(d.opcao, Some(2));
        assert_eq!(
            d.descricao.as_deref(),
            Some("Laudo NR-13 — Completo\nInspeção + teste\nPrazo: 10 dias")
        );
    }
}
