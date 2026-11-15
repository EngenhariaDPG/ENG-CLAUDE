//! Os textos que a IA redige a partir do que já está gravado: a apresentação da proposta, o relato
//! da OS e o resumo do contrato. Cada um tem a **base** montada sem a IA (os fatos, em frases), que
//! já serve de sugestão; com a IA, ela reescreve a base num texto corrido, proibida de acrescentar
//! número, data ou serviço que não esteja na base.

use crate::{perguntar, Sugestao};
use eng_erp_contrato::servico::ContratoCompleto;
use eng_erp_orcamento::servico::OrcamentoCompleto;
use eng_erp_os::modelo::SituacaoItem;
use eng_erp_os::servico::OsCompleta;
use eng_plataforma::dinheiro::reais;
use eng_plataforma::tempo::data_br;
use eng_sistema::config::ConfigIa;
use eng_sistema::ia::{Esquema, Ia};
use rust_decimal::Decimal;

/// Junta as partes não vazias com espaço.
fn juntar(partes: Vec<String>) -> String {
    partes
        .into_iter()
        .filter(|p| !p.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// "2" ou "2,5" (sem zeros à direita).
fn qtd(q: Decimal) -> String {
    q.normalize().to_string().replace('.', ",")
}

/// A base da apresentação: cliente, título, os itens da opção recomendada, prazo e condições.
pub fn apresentacao_base(o: &OrcamentoCompleto) -> String {
    let d = &o.dados;
    let i = d.opcoes.iter().position(|x| x.recomendada).unwrap_or(0);
    let itens: Vec<String> = d
        .opcoes
        .get(i)
        .map(|op| {
            op.itens
                .iter()
                .map(|it| match it.quantidade == Decimal::ONE {
                    true => it.descricao.clone(),
                    false => format!(
                        "{} ({} {})",
                        it.descricao,
                        qtd(it.quantidade),
                        it.unidade.as_deref().unwrap_or("un.")
                    ),
                })
                .collect()
        })
        .unwrap_or_default();
    let preco = o.totais.get(i).map(|t| reais(t.preco));
    juntar(vec![
        format!("Prezados, {}.", o.parceiro_nome),
        format!("Apresentamos a proposta {} para {}.", o.codigo, d.titulo),
        if itens.is_empty() {
            String::new()
        } else {
            format!("O escopo compreende: {}.", itens.join("; "))
        },
        preco
            .map(|p| format!("Investimento: {p}."))
            .unwrap_or_default(),
        d.prazo_execucao
            .as_deref()
            .map(|p| format!("Prazo de execução: {p}."))
            .unwrap_or_default(),
        d.condicoes_pagamento
            .as_deref()
            .map(|c| format!("Condições de pagamento: {c}."))
            .unwrap_or_default(),
        "Ficamos à disposição para esclarecer qualquer dúvida.".into(),
    ])
}

/// A base do relato: o checklist pela situação, as horas, os materiais e as não conformidades.
pub fn relato_base(os: &OsCompleta) -> String {
    let d = &os.dados;
    let com = |s: SituacaoItem| -> Vec<String> {
        d.checklist
            .iter()
            .filter(|v| v.situacao == s)
            .map(
                |v| match v.obs.as_deref().filter(|o| !o.trim().is_empty()) {
                    Some(o) => format!("{} ({o})", v.texto),
                    None => v.texto.clone(),
                },
            )
            .collect()
    };
    let lista = |rotulo: &str, l: Vec<String>| match l.is_empty() {
        true => String::new(),
        false => format!("{rotulo}: {}.", l.join("; ")),
    };
    let horas: Decimal = d.horas.iter().map(|h| h.horas).sum();
    let quem: Vec<String> = d
        .horas
        .iter()
        .map(|h| h.quem.clone())
        .fold(vec![], |mut v, q| {
            if !v.contains(&q) {
                v.push(q);
            }
            v
        });
    juntar(vec![
        format!(
            "Serviço {} ({}) para {}.",
            os.codigo, d.titulo, os.parceiro_nome
        ),
        lista("Verificado e conforme", com(SituacaoItem::Ok)),
        lista("Não conforme", com(SituacaoItem::NaoOk)),
        lista("Não se aplica", com(SituacaoItem::NaoSeAplica)),
        lista("Ainda pendente", com(SituacaoItem::Pendente)),
        match horas.is_zero() {
            true => String::new(),
            false => format!("Foram {} h de trabalho ({}).", qtd(horas), quem.join(", ")),
        },
        lista(
            "Materiais usados",
            d.materiais
                .iter()
                .map(|m| {
                    format!(
                        "{} {} {}",
                        qtd(m.quantidade),
                        m.unidade.as_deref().unwrap_or("un."),
                        m.descricao
                    )
                })
                .collect(),
        ),
        lista(
            "Não conformidades encontradas",
            d.nao_conformidades
                .iter()
                .map(|n| match &n.recomendacao {
                    Some(r) => format!(
                        "{} (gravidade {}; recomendação: {r})",
                        n.descricao,
                        n.gravidade.as_str()
                    ),
                    None => format!("{} (gravidade {})", n.descricao, n.gravidade.as_str()),
                })
                .collect(),
        ),
    ])
}

/// A base do resumo: valores, vigência, serviços, reajuste, parcelas e avisos.
pub fn resumo_contrato_base(c: &ContratoCompleto) -> String {
    let d = &c.dados;
    let valor = match (d.valor_periodo, d.periodicidade_meses) {
        (Some(v), 1) => format!("{} por mês, vencendo no dia {}", reais(v), d.dia_vencimento),
        (Some(v), n) if n > 1 => format!(
            "{} a cada {n} meses, vencendo no dia {}",
            reais(v),
            d.dia_vencimento
        ),
        _ => format!("total de {}", reais(c.totais.total)),
    };
    let vigencia = match (d.inicio, d.fim) {
        (Some(i), Some(f)) => format!("Vigência de {} a {}.", data_br(i), data_br(f)),
        (Some(i), None) => format!("Começa em {}, sem fim definido.", data_br(i)),
        _ => String::new(),
    };
    let servicos: Vec<String> = d.itens.iter().map(|i| i.descricao.clone()).collect();
    let mut avisos = Vec::new();
    if c.avisos.renovar {
        avisos.push("está perto do fim (renovar)");
    }
    if c.avisos.reajustar {
        avisos.push("chegou a data do reajuste");
    }
    if c.avisos.vencido {
        avisos.push("tem parcela vencida");
    }
    juntar(vec![
        format!(
            "Contrato {} ({}) com {}: {}.",
            c.codigo,
            c.status.as_str(),
            c.parceiro_nome,
            d.titulo
        ),
        format!("Valor: {valor}."),
        vigencia,
        match servicos.is_empty() {
            true => String::new(),
            false => format!("Serviços: {}.", servicos.join("; ")),
        },
        match (d.indice_reajuste.as_str(), d.proximo_reajuste) {
            ("nenhum", _) => "Sem reajuste.".into(),
            (i, Some(p)) => format!("Reajuste pelo {} em {}.", i.to_uppercase(), data_br(p)),
            (i, None) => format!("Reajuste pelo {}.", i.to_uppercase()),
        },
        format!(
            "Parcelas: {} vencido e {} a vencer.",
            reais(c.totais.vencido),
            reais(c.totais.a_vencer)
        ),
        match avisos.is_empty() {
            true => String::new(),
            false => format!("Atenção: {}.", avisos.join("; ")),
        },
    ])
}

/// Reescreve a `base` com a IA (o `pedido` diz para quem e em que tom); sem a IA, a base é a sugestão.
async fn redigir(ia_srv: &Ia, cfg: &ConfigIa, pedido: &str, base: String) -> Sugestao<String> {
    let sistema = "Você redige textos de uma empresa de engenharia, em português do Brasil, claros e profissionais. \
Use SÓ os fatos do texto-base: não acrescente número, data, valor, serviço, nome ou promessa que não esteja nele. \
Sem saudação inventada, sem marcadores entre colchetes.";
    let usuario = format!("{pedido}\n\nTexto-base (os fatos):\n{base}");
    let esquema = Esquema::Objeto(vec![("texto", Esquema::Mensagem)]);
    match perguntar(ia_srv, cfg, sistema, &usuario, &esquema, 700).await {
        Ok(r) => match r["texto"].as_str().map(str::trim).filter(|t| t.len() > 20) {
            Some(t) => Sugestao::da_ia(t.to_string()),
            None => Sugestao::sem_ia(base, "A IA devolveu um texto vazio; sugestão sem a IA"),
        },
        Err(aviso) => Sugestao::sem_ia(base, aviso),
    }
}

/// O texto de apresentação da proposta (vai para o campo "Apresentação" do orçamento).
pub async fn apresentacao(ia: &Ia, cfg: &ConfigIa, o: &OrcamentoCompleto) -> Sugestao<String> {
    let pedido = "Escreva a apresentação de uma proposta comercial para o cliente, em 2 ou 3 parágrafos curtos.";
    redigir(ia, cfg, pedido, apresentacao_base(o)).await
}

/// O relato do que foi feito na OS (vai para o campo "O que foi feito").
pub async fn relato(ia: &Ia, cfg: &ConfigIa, os: &OsCompleta) -> Sugestao<String> {
    let pedido = "Escreva o relato técnico do que foi feito nesta visita, para o relatório que o cliente recebe, \
na primeira pessoa do plural (verificamos, substituímos…), em 1 a 3 parágrafos.";
    redigir(ia, cfg, pedido, relato_base(os)).await
}

/// O resumo do contrato, para o engenheiro ler de relance ou mandar ao cliente.
pub async fn resumo_contrato(ia: &Ia, cfg: &ConfigIa, c: &ContratoCompleto) -> Sugestao<String> {
    let pedido = "Resuma este contrato em até 6 frases curtas: o que é, quanto, até quando e o que pede atenção.";
    redigir(ia, cfg, pedido, resumo_contrato_base(c)).await
}
