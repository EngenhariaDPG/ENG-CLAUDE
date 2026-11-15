//! O relatório da OS em HTML A4 (visita, manutenção, PMOC), para imprimir ou "Salvar como PDF" —
//! o mesmo estilo da proposta e do contrato. Função pura (testável sem banco): as fotos chegam já
//! como `data:` (o serviço lê do cofre).
//!
//! Sai o que o cliente precisa ver: o pedido, o checklist com a situação de cada item, o que foi
//! feito, as não conformidades com a recomendação, os materiais (sem custo), as horas, as fotos e as
//! assinaturas. **Nunca sai custo.** Antes de concluída, sai com a marca "RASCUNHO".

use crate::modelo::{Conclusao, DadosOs, Gravidade, SituacaoItem, StatusOs};
use eng_erp_cadastro::empresa::Empresa;
use eng_erp_cadastro::parceiro::DadosParceiro;
use eng_erp_orcamento::documento::ESTILO;
use eng_plataforma::tempo::data_br;
use eng_plataforma::texto::{esc_html, esc_html_br};
use rust_decimal::Decimal;
use std::fmt::Write;

/// Tudo o que o relatório mostra.
pub struct Relatorio<'a> {
    /// A própria empresa (cabeçalho e assinatura).
    pub empresa: &'a Empresa,
    /// O cliente.
    pub cliente: &'a DadosParceiro,
    /// OS-2026-0001.
    pub codigo: &'a str,
    /// Status (antes de concluída sai com marca d'água).
    pub status: StatusOs,
    /// A OS.
    pub dados: &'a DadosOs,
    /// A conclusão (data e quem recebeu).
    pub conclusao: Option<&'a Conclusao>,
    /// O código do contrato, quando há.
    pub contrato: Option<&'a str>,
    /// As fotos: (endereço `data:`, legenda).
    pub fotos: &'a [(String, Option<String>)],
}

/// O estilo a mais do relatório.
const ESTILO_RELATORIO: &str = ".sit { white-space: nowrap; font-weight: 600; } .ok { color: #1f6b46; } \
    .nok { color: #b3261e; } .na { color: #777; } .grav-alta { color: #b3261e; font-weight: 700; } \
    .grav-media { color: #9a6200; font-weight: 600; } .fotos { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; } \
    .fotos figure { margin: 0; break-inside: avoid; page-break-inside: avoid; } \
    .fotos img { width: 100%; max-height: 260px; object-fit: cover; border-radius: 4px; border: 1px solid #dfe2ee; } \
    .fotos figcaption { font-size: 8.5pt; color: #555; margin-top: 2px; }";

fn qtd(q: Decimal) -> String {
    q.normalize().to_string().replace('.', ",")
}

fn situacao(s: SituacaoItem) -> &'static str {
    match s {
        SituacaoItem::Ok => "<span class=\"sit ok\">✓ conforme</span>",
        SituacaoItem::NaoOk => "<span class=\"sit nok\">✗ não conforme</span>",
        SituacaoItem::NaoSeAplica => "<span class=\"sit na\">não se aplica</span>",
        SituacaoItem::Pendente => "<span class=\"sit na\">—</span>",
    }
}

fn gravidade(g: Gravidade) -> &'static str {
    match g {
        Gravidade::Alta => "<span class=\"grav-alta\">Alta</span>",
        Gravidade::Media => "<span class=\"grav-media\">Média</span>",
        Gravidade::Baixa => "Baixa",
    }
}

/// O cabeçalho e o quadro do cliente.
fn cabecalho(h: &mut String, r: &Relatorio) {
    let e = r.empresa;
    let nome = e
        .nome_fantasia
        .as_deref()
        .filter(|n| !n.is_empty())
        .unwrap_or(&e.razao_social);
    let info: Vec<String> = [
        &e.registro_crea.as_ref().map(|c| format!("CREA {c}")),
        &e.telefone,
        &e.email,
    ]
    .into_iter()
    .flatten()
    .map(|s| esc_html(s))
    .collect();
    let quando = r
        .conclusao
        .and_then(|c| c.executada_em)
        .or(r.dados.data_prevista)
        .map(data_br)
        .unwrap_or_default();
    let _ = write!(
        h,
        "<header><div><h1>{}</h1><div class=\"info\">{}</div></div>\
         <div class=\"num\">RELATÓRIO DE SERVIÇO<b>{}</b>{quando}</div></header>",
        esc_html(nome),
        info.join(" · "),
        esc_html(r.codigo)
    );
    let _ = write!(
        h,
        "<h2>{}</h2><div class=\"caixa\"><b>{}</b>",
        esc_html(&r.dados.titulo),
        esc_html(&r.cliente.nome)
    );
    let local = r.dados.local.clone().or_else(|| {
        let l: Vec<&str> = [&r.cliente.endereco, &r.cliente.bairro, &r.cliente.cidade]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect();
        (!l.is_empty()).then(|| l.join(", "))
    });
    if let Some(l) = local {
        let _ = write!(h, "<br>Local: {}", esc_html(&l));
    }
    if let Some(c) = r.contrato {
        let _ = write!(h, "<br>Contrato {}", esc_html(c));
    }
    if let Some(t) = &r.dados.responsavel {
        let _ = write!(h, "<br>Responsável pela execução: {}", esc_html(t));
    }
    h.push_str("</div>");
    if let Some(p) = &r.dados.descricao {
        let _ = write!(h, "<h2>O que foi pedido</h2><p>{}</p>", esc_html_br(p));
    }
}

/// O checklist, agrupado pelo serviço de onde veio cada item.
fn checklist(h: &mut String, d: &DadosOs) {
    if d.checklist.is_empty() {
        return;
    }
    h.push_str("<h2>Verificações</h2><table><thead><tr><th>Item</th><th>Situação</th><th>Observação</th></tr></thead><tbody>");
    let mut grupo: Option<&str> = None;
    for v in &d.checklist {
        if v.servico.as_deref() != grupo && v.servico.is_some() {
            grupo = v.servico.as_deref();
            let _ = write!(
                h,
                "<tr><td colspan=\"3\"><b>{}</b></td></tr>",
                esc_html(grupo.unwrap_or(""))
            );
        }
        let _ = write!(
            h,
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
            esc_html(&v.texto),
            situacao(v.situacao),
            esc_html(v.obs.as_deref().unwrap_or(""))
        );
    }
    h.push_str("</tbody></table>");
}

/// Relato, não conformidades, materiais e horas (a linha de horas sem dia mostra o da execução).
fn execucao(h: &mut String, d: &DadosOs, executada_em: Option<chrono::NaiveDate>) {
    if let Some(r) = &d.relato {
        let _ = write!(h, "<h2>O que foi feito</h2><p>{}</p>", esc_html_br(r));
    }
    if !d.nao_conformidades.is_empty() {
        h.push_str("<h2>Não conformidades e recomendações</h2><table><thead><tr><th>Gravidade</th><th>O que foi encontrado</th><th>Recomendação</th></tr></thead><tbody>");
        for n in &d.nao_conformidades {
            let _ = write!(
                h,
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                gravidade(n.gravidade),
                esc_html(&n.descricao),
                esc_html(n.recomendacao.as_deref().unwrap_or(""))
            );
        }
        h.push_str("</tbody></table>");
    }
    if !d.materiais.is_empty() {
        h.push_str("<h2>Materiais utilizados</h2><table><thead><tr><th>Material</th><th class=\"r\">Qtd.</th></tr></thead><tbody>");
        for m in &d.materiais {
            let _ = write!(
                h,
                "<tr><td>{}</td><td class=\"r\">{} {}</td></tr>",
                esc_html(&m.descricao),
                qtd(m.quantidade),
                esc_html(m.unidade.as_deref().unwrap_or(""))
            );
        }
        h.push_str("</tbody></table>");
    }
    if !d.horas.is_empty() {
        h.push_str("<h2>Horas</h2><table><thead><tr><th>Dia</th><th>Quem</th><th>O que fez</th><th class=\"r\">Horas</th></tr></thead><tbody>");
        for a in &d.horas {
            let _ = write!(
                h,
                "<tr><td>{}</td><td>{}</td><td>{}</td><td class=\"r\">{}</td></tr>",
                a.data.or(executada_em).map(data_br).unwrap_or_default(),
                esc_html(&a.quem),
                esc_html(a.descricao.as_deref().unwrap_or("")),
                qtd(a.horas)
            );
        }
        let total: Decimal = d.horas.iter().map(|a| a.horas).sum();
        let _ = write!(h, "</tbody><tfoot><tr><td colspan=\"3\">Total</td><td class=\"r\">{}</td></tr></tfoot></table>", qtd(total));
    }
}

/// As fotos em duas colunas, com a legenda.
fn fotos(h: &mut String, fotos: &[(String, Option<String>)]) {
    if fotos.is_empty() {
        return;
    }
    h.push_str("<h2>Fotos</h2><div class=\"fotos\">");
    for (i, (src, legenda)) in fotos.iter().enumerate() {
        let leg = legenda
            .as_deref()
            .map(esc_html)
            .unwrap_or_else(|| format!("Foto {}", i + 1));
        // o src é um data: montado pelo serviço a partir do cofre (base64), sem texto do usuário
        let _ = write!(
            h,
            "<figure><img src=\"{src}\" alt=\"{leg}\"><figcaption>{leg}</figcaption></figure>"
        );
    }
    h.push_str("</div>");
}

/// As assinaturas: quem executou (o responsável técnico) e quem recebeu pelo cliente.
fn assinaturas(h: &mut String, r: &Relatorio) {
    let e = r.empresa;
    let tecnico = r
        .dados
        .responsavel
        .clone()
        .or(e.responsavel_tecnico.clone())
        .unwrap_or(e.razao_social.clone());
    let crea = e
        .registro_crea
        .as_ref()
        .map(|c| format!("<br>CREA {}", esc_html(c)))
        .unwrap_or_default();
    let recebeu = r.conclusao.and_then(|c| c.recebido_por.clone());
    let cargo = r
        .conclusao
        .and_then(|c| c.cargo.clone())
        .map(|c| format!(" — {}", esc_html(&c)))
        .unwrap_or_default();
    let _ = write!(
        h,
        "<div class=\"ass\"><div><div class=\"linha\"></div>{}{crea}</div>\
         <div><div class=\"linha\"></div>Recebido por: {}{cargo}<br>{}</div></div>",
        esc_html(&tecnico),
        recebeu
            .as_deref()
            .map(esc_html)
            .unwrap_or_else(|| "____________________".into()),
        esc_html(&r.cliente.nome)
    );
}

/// O HTML do relatório, pronto para imprimir.
pub fn html(r: &Relatorio) -> String {
    let mut h = String::with_capacity(20_000 + r.fotos.iter().map(|f| f.0.len()).sum::<usize>());
    let _ = write!(
        h,
        "<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><title>Relatório {}</title>\
         <style>{ESTILO}{ESTILO_RELATORIO}</style></head><body><div class=\"pag\">",
        esc_html(r.codigo)
    );
    if r.status != StatusOs::Concluida {
        h.push_str("<div class=\"marca\">RASCUNHO</div>");
    }
    cabecalho(&mut h, r);
    checklist(&mut h, r.dados);
    execucao(&mut h, r.dados, r.conclusao.and_then(|c| c.executada_em));
    fotos(&mut h, r.fotos);
    assinaturas(&mut h, r);
    if let Some(t) = &r.empresa.texto_rodape {
        let _ = write!(h, "<footer>{}</footer>", esc_html(t));
    }
    h.push_str("</div></body></html>");
    h
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::testes::os;
    use crate::modelo::{Material, NaoConformidade};
    use rust_decimal_macros::dec;

    #[test]
    fn mostra_a_execucao_e_nunca_o_custo() {
        let mut d = os();
        d.checklist[0].situacao = SituacaoItem::Ok;
        d.checklist[1].situacao = SituacaoItem::NaoOk;
        d.checklist[1].obs = Some("18 °C".into());
        d.materiais = vec![Material {
            descricao: "Filtro G4".into(),
            quantidade: dec!(2),
            custo_unitario: Some(dec!(35.77)),
            ..Default::default()
        }];
        d.nao_conformidades = vec![NaoConformidade {
            descricao: "Dreno entupido".into(),
            gravidade: Gravidade::Alta,
            recomendacao: Some("Desobstruir".into()),
        }];
        let e = Empresa {
            razao_social: "Engenharia Exemplo Ltda".into(),
            registro_crea: Some("123".into()),
            ..Default::default()
        };
        let c = DadosParceiro {
            nome: "Condomínio Exemplo".into(),
            ..Default::default()
        };
        let conclusao = Conclusao {
            recebido_por: Some("Ana".into()),
            cargo: Some("Síndica".into()),
            ..Default::default()
        };
        let fotos = vec![(
            "data:image/jpeg;base64,AAAA".to_string(),
            Some("Filtro sujo".to_string()),
        )];
        let rel = Relatorio {
            empresa: &e,
            cliente: &c,
            codigo: "OS-2026-0001",
            status: StatusOs::Concluida,
            dados: &d,
            conclusao: Some(&conclusao),
            contrato: Some("CTR-2026-0001"),
            fotos: &fotos,
        };
        let h = html(&rel);
        for t in [
            "RELATÓRIO DE SERVIÇO",
            "OS-2026-0001",
            "✓ conforme",
            "✗ não conforme",
            "18 °C",
            "Dreno entupido",
            "grav-alta",
            "Filtro G4",
            "Filtro sujo",
            "Recebido por: Ana — Síndica",
            "Contrato CTR-2026-0001",
            "CREA 123",
        ] {
            assert!(h.contains(t), "falta {t}");
        }
        assert!(
            !h.contains("35,77") && !h.contains("35.77"),
            "custo não sai"
        );
        assert!(!h.contains("RASCUNHO"));
        let aberta = Relatorio {
            status: StatusOs::Aberta,
            ..rel
        };
        assert!(html(&aberta).contains("RASCUNHO"));
    }
}
