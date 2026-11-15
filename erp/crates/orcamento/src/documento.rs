//! A proposta para o cliente em HTML (A4), para imprimir ou "Salvar como PDF" na janela de
//! impressão — o mesmo jeito da proposta do Eng Comercial. Função pura (testável sem banco).
//!
//! **Nunca sai custo, margem nem lucro** no documento: só o que o cliente paga.

use crate::aceite::{Aceite, CanalAceite};
use crate::calculo::TotaisOpcao;
use crate::modelo::{DadosOrcamento, StatusOrcamento};
use chrono::NaiveDate;
use eng_erp_cadastro::empresa::Empresa;
use eng_erp_cadastro::parceiro::{Contato, DadosParceiro, TipoPessoa};
use eng_erp_catalogo::servico::modelo::TipoDocumento;
use eng_plataforma::dinheiro::reais;
use eng_plataforma::tempo::data_br;
use eng_plataforma::texto::{esc_html, esc_html_br};
use rust_decimal::Decimal;
use std::fmt::Write;

/// Tudo o que a proposta mostra.
pub struct Documento<'a> {
    /// A própria empresa (cabeçalho, assinatura e rodapé).
    pub empresa: &'a Empresa,
    /// O cliente.
    pub cliente: &'a DadosParceiro,
    /// A pessoa que recebe (aos cuidados de).
    pub contato: Option<&'a Contato>,
    /// ORC-2026-0001.
    pub codigo: &'a str,
    /// Revisão.
    pub revisao: i16,
    /// Status (o rascunho sai com marca d'água).
    pub status: StatusOrcamento,
    /// Data do orçamento.
    pub data: NaiveDate,
    /// Válido até.
    pub valido_ate: NaiveDate,
    /// O orçamento.
    pub dados: &'a DadosOrcamento,
    /// A conta de cada opção (só os preços entram).
    pub totais: &'a [TotaisOpcao],
    /// O aceite, quando houver.
    pub aceite: Option<&'a Aceite>,
}

/// O estilo A4 dos documentos do ERP (a proposta e o contrato usam o mesmo).
pub const ESTILO: &str = r#"@page { size: A4; margin: 18mm 16mm; }
* { box-sizing: border-box; }
body { font-family: "Segoe UI", Arial, sans-serif; color: #1c2030; font-size: 10.5pt; margin: 0; }
.pag { max-width: 760px; margin: 0 auto; padding: 24px; }
.marca { position: fixed; top: 40%; left: 0; right: 0; text-align: center; font-size: 76pt; color: rgba(63,79,196,.08); transform: rotate(-20deg); font-weight: 700; pointer-events: none; }
header { display: flex; justify-content: space-between; gap: 16px; border-bottom: 2px solid #3f4fc4; padding-bottom: 10px; margin-bottom: 16px; }
header h1 { font-size: 15pt; margin: 0; color: #2f3c9e; }
header .info { font-size: 8.5pt; color: #555; margin-top: 4px; line-height: 1.45; }
.num { text-align: right; font-size: 9.5pt; white-space: nowrap; }
.num b { display: block; font-size: 13pt; color: #2f3c9e; }
h2 { font-size: 10.5pt; text-transform: uppercase; letter-spacing: .05em; color: #2f3c9e; margin: 18px 0 6px; }
.caixa { background: #f2f3fa; padding: 9px 12px; border-radius: 6px; line-height: 1.5; }
table { width: 100%; border-collapse: collapse; margin-top: 4px; }
th { background: #3f4fc4; color: #fff; font-weight: 600; font-size: 9pt; padding: 6px 8px; text-align: left; }
td { padding: 7px 8px; border-bottom: 1px solid #dfe2ee; vertical-align: top; }
.r { text-align: right; white-space: nowrap; }
.n { width: 26px; color: #777; }
.det { color: #555; font-size: 9pt; margin-top: 2px; }
tfoot td { font-weight: 700; font-size: 11.5pt; border-bottom: none; border-top: 2px solid #3f4fc4; }
.opcao { break-inside: avoid; page-break-inside: avoid; margin-top: 8px; }
.rec { font-size: 7.5pt; background: #1f6b46; color: #fff; border-radius: 3px; padding: 1px 6px; vertical-align: middle; text-transform: uppercase; margin-left: 6px; }
dl { display: grid; grid-template-columns: 160px 1fr; gap: 4px 12px; margin: 0; }
dt { color: #555; }
ul { margin: 4px 0 0; padding-left: 18px; }
.ass { margin-top: 52px; display: grid; grid-template-columns: 1fr 1fr; gap: 40px; text-align: center; font-size: 9.5pt; break-inside: avoid; page-break-inside: avoid; }
.ass .linha { border-top: 1px solid #333; margin: 0 8px 4px; }
.aceito { color: #1f6b46; font-weight: 600; }
footer { margin-top: 28px; border-top: 1px solid #dfe2ee; padding-top: 8px; font-size: 8.5pt; color: #555; white-space: pre-line; }
@media print { .pag { padding: 0; } }
"#;

/// "11222333000181" → "11.222.333/0001-81"; CPF → "000.000.000-00"; outro tamanho fica como está.
pub fn formatar_documento(d: &str) -> String {
    match d.len() {
        14 => format!(
            "{}.{}.{}/{}-{}",
            &d[..2],
            &d[2..5],
            &d[5..8],
            &d[8..12],
            &d[12..]
        ),
        11 => format!("{}.{}.{}-{}", &d[..3], &d[3..6], &d[6..9], &d[9..]),
        _ => d.to_string(),
    }
}

/// Quantidade sem zeros sobrando ("2.000" → "2"; "1.5" → "1,5").
fn qtd(q: Decimal) -> String {
    q.normalize().to_string().replace('.', ",")
}

fn nome_canal(c: CanalAceite) -> &'static str {
    match c {
        CanalAceite::Assinatura => "assinatura na proposta",
        CanalAceite::Whatsapp => "WhatsApp",
        CanalAceite::Email => "e-mail",
        CanalAceite::Verbal => "de boca (reunião ou telefone)",
        CanalAceite::PedidoCompra => "pedido de compra",
        CanalAceite::Outro => "outro meio",
    }
}

/// O HTML da proposta, pronto para imprimir.
pub fn html(d: &Documento) -> String {
    let mut h = String::with_capacity(16_000);
    let _ = write!(
        h,
        "<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><title>{} Rev.{}</title><style>{ESTILO}</style></head><body><div class=\"pag\">",
        esc_html(d.codigo),
        d.revisao
    );
    if d.status == StatusOrcamento::Rascunho {
        h.push_str("<div class=\"marca\">RASCUNHO</div>");
    }
    cabecalho(&mut h, d);
    cliente(&mut h, d);
    if let Some(a) = &d.dados.apresentacao {
        let _ = write!(h, "<h2>Apresentação</h2><p>{}</p>", esc_html_br(a));
    }
    for (i, (o, t)) in d.dados.opcoes.iter().zip(d.totais).enumerate() {
        opcao(&mut h, d, i, o, t);
    }
    documentos(&mut h, d);
    condicoes(&mut h, d);
    assinaturas(&mut h, d);
    if let Some(r) = &d.empresa.texto_rodape {
        let _ = write!(h, "<footer>{}</footer>", esc_html(r));
    }
    h.push_str("</div></body></html>");
    h
}

fn cabecalho(h: &mut String, d: &Documento) {
    let e = d.empresa;
    let nome = e
        .nome_fantasia
        .as_deref()
        .filter(|n| !n.is_empty())
        .unwrap_or(&e.razao_social);
    let mut info = Vec::new();
    if e.nome_fantasia.is_some() {
        info.push(esc_html(&e.razao_social));
    }
    if let Some(c) = &e.cnpj {
        info.push(format!("CNPJ {}", formatar_documento(c)));
    }
    if let Some(c) = &e.registro_crea {
        info.push(format!("CREA {}", esc_html(c)));
    }
    let contato: Vec<String> = [&e.telefone, &e.email, &e.cidade]
        .into_iter()
        .flatten()
        .map(|s| esc_html(s))
        .collect();
    let _ = write!(
        h,
        "<header><div><h1>{}</h1><div class=\"info\">{}<br>{}</div></div>\
         <div class=\"num\">PROPOSTA<b>{} · Rev.{}</b>{}<br>válida até {}</div></header>",
        esc_html(nome),
        info.join(" · "),
        contato.join(" · "),
        esc_html(d.codigo),
        d.revisao,
        data_br(d.data),
        data_br(d.valido_ate)
    );
}

fn cliente(h: &mut String, d: &Documento) {
    let c = d.cliente;
    let rotulo = if c.tipo_pessoa == TipoPessoa::Pj {
        "CNPJ"
    } else {
        "CPF"
    };
    let _ = write!(
        h,
        "<h2>{}</h2><div class=\"caixa\"><b>{}</b>",
        esc_html(&d.dados.titulo),
        esc_html(&c.nome)
    );
    if let Some(doc) = &c.documento {
        let _ = write!(h, " · {rotulo} {}", formatar_documento(doc));
    }
    let local: Vec<&str> = [&c.endereco, &c.bairro, &c.cidade, &c.uf]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect();
    if !local.is_empty() {
        let _ = write!(h, "<br>{}", esc_html(&local.join(", ")));
    }
    if let Some(p) = d.contato {
        let cargo = p
            .cargo
            .as_deref()
            .map(|c| format!(" ({})", esc_html(c)))
            .unwrap_or_default();
        let _ = write!(h, "<br>A/C {}{cargo}", esc_html(&p.nome));
    }
    h.push_str("</div>");
}

fn opcao(
    h: &mut String,
    d: &Documento,
    i: usize,
    o: &crate::modelo::OpcaoOrcamento,
    t: &TotaisOpcao,
) {
    h.push_str("<div class=\"opcao\">");
    if d.dados.opcoes.len() > 1 {
        let nome = if o.nome.is_empty() {
            format!("Opção {}", i + 1)
        } else {
            o.nome.clone()
        };
        let rec = if o.recomendada {
            "<span class=\"rec\">recomendada</span>"
        } else {
            ""
        };
        let _ = write!(h, "<h2>{}{rec}</h2>", esc_html(&nome));
    } else {
        h.push_str("<h2>Serviços</h2>");
    }
    h.push_str("<table><thead><tr><th class=\"n\">#</th><th>Serviço</th><th class=\"r\">Qtd.</th><th class=\"r\">Valor unit.</th><th class=\"r\">Total</th></tr></thead><tbody>");
    for (n, (item, ti)) in o.itens.iter().zip(&t.itens).enumerate() {
        let det = item
            .detalhe
            .as_deref()
            .map(|x| format!("<div class=\"det\">{}</div>", esc_html_br(x)))
            .unwrap_or_default();
        let periodo = match (item.recorrente, item.periodicidade_meses) {
            (true, Some(1) | None) => "<div class=\"det\">recorrente: todo mês</div>".to_string(),
            (true, Some(p)) => format!("<div class=\"det\">recorrente: a cada {p} meses</div>"),
            _ => String::new(),
        };
        let unidade = item
            .unidade
            .as_deref()
            .map(|u| format!(" {}", esc_html(u)))
            .unwrap_or_default();
        let _ = write!(
            h,
            "<tr><td class=\"n\">{}</td><td>{}{det}{periodo}</td><td class=\"r\">{}{unidade}</td><td class=\"r\">{}</td><td class=\"r\">{}</td></tr>",
            n + 1,
            esc_html(&item.descricao),
            qtd(item.quantidade),
            reais(ti.preco_unitario),
            reais(ti.preco_total)
        );
    }
    let _ = write!(h, "</tbody><tfoot><tr><td></td><td colspan=\"3\">Total</td><td class=\"r\">{}</td></tr></tfoot></table></div>", reais(t.preco));
}

/// O que o serviço entrega e o que ele precisa do cliente (sem repetir), e a nota da ART.
fn documentos(h: &mut String, d: &Documento) {
    let itens = d.dados.opcoes.iter().flat_map(|o| &o.itens);
    let mut gera: Vec<&str> = Vec::new();
    let mut exige: Vec<&str> = Vec::new();
    for doc in itens.clone().flat_map(|i| &i.documentos) {
        let lista = if doc.tipo == TipoDocumento::Gera {
            &mut gera
        } else {
            &mut exige
        };
        if !lista.contains(&doc.nome.as_str()) {
            lista.push(&doc.nome);
        }
    }
    let lista = |t: &[&str]| {
        t.iter()
            .map(|x| format!("<li>{}</li>", esc_html(x)))
            .collect::<String>()
    };
    if !gera.is_empty() {
        let _ = write!(h, "<h2>O que entregamos</h2><ul>{}</ul>", lista(&gera));
    }
    if !exige.is_empty() {
        let _ = write!(
            h,
            "<h2>O que precisamos de você</h2><ul>{}</ul>",
            lista(&exige)
        );
    }
    if itens.clone().any(|i| i.exige_art) {
        h.push_str("<p>Os serviços com responsabilidade técnica têm a ART (Anotação de Responsabilidade Técnica) registrada no CREA.</p>");
    }
}

fn condicoes(h: &mut String, d: &Documento) {
    let linhas: Vec<(&str, &Option<String>)> = vec![
        ("Condições de pagamento", &d.dados.condicoes_pagamento),
        ("Prazo de execução", &d.dados.prazo_execucao),
    ];
    h.push_str("<h2>Condições</h2><dl>");
    for (rotulo, v) in linhas {
        if let Some(v) = v {
            let _ = write!(h, "<dt>{rotulo}</dt><dd>{}</dd>", esc_html_br(v));
        }
    }
    let _ = write!(
        h,
        "<dt>Validade da proposta</dt><dd>{} dias (até {})</dd></dl>",
        d.dados.validade_dias,
        data_br(d.valido_ate)
    );
    if let Some(o) = &d.dados.observacoes {
        let _ = write!(h, "<h2>Observações</h2><p>{}</p>", esc_html_br(o));
    }
}

fn assinaturas(h: &mut String, d: &Documento) {
    if let Some(a) = d.aceite {
        let opcao = d
            .dados
            .opcoes
            .get(a.opcao)
            .map(|o| o.nome.as_str())
            .filter(|n| !n.is_empty());
        let _ = write!(
            h,
            "<p class=\"aceito\">Aceita{} em {} por {} ({}).</p>",
            opcao
                .map(|n| format!(" (opção {})", esc_html(n)))
                .unwrap_or_default(),
            a.em.map(data_br).unwrap_or_default(),
            esc_html(&a.por),
            nome_canal(a.canal)
        );
        return;
    }
    let e = d.empresa;
    let resp = e.responsavel_tecnico.as_deref().unwrap_or(&e.razao_social);
    let crea = e
        .registro_crea
        .as_deref()
        .map(|c| format!("<br>CREA {}", esc_html(c)))
        .unwrap_or_default();
    let _ = write!(
        h,
        "<div class=\"ass\"><div><div class=\"linha\"></div>{}{crea}</div><div><div class=\"linha\"></div>De acordo — {}<br>Data: ____/____/______</div></div>",
        esc_html(resp),
        esc_html(&d.cliente.nome)
    );
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::calculo::totais;
    use crate::modelo::{ItemOrcamento, OpcaoOrcamento};
    use eng_erp_catalogo::servico::modelo::{DocumentoServico, ItemComposicao};
    use rust_decimal_macros::dec;

    fn doc_de_teste(f: impl FnOnce(&mut DadosOrcamento)) -> String {
        let empresa = Empresa {
            razao_social: "Engenharia Exemplo Ltda".into(),
            cnpj: Some("11222333000181".into()),
            texto_rodape: Some("PIX: chave de exemplo".into()),
            ..Default::default()
        };
        let cliente = DadosParceiro {
            nome: "Condomínio <Exemplo>".into(),
            ..Default::default()
        };
        let mut d = DadosOrcamento {
            titulo: "PMOC".into(),
            validade_dias: 15,
            impostos_percentual: dec!(6),
            margem_percentual: dec!(30),
            opcoes: vec![OpcaoOrcamento {
                itens: vec![ItemOrcamento {
                    descricao: "PMOC mensal".into(),
                    quantidade: dec!(12),
                    exige_art: true,
                    recorrente: true,
                    composicao: vec![ItemComposicao {
                        descricao: "Horas".into(),
                        quantidade: dec!(3),
                        custo_unitario: Some(dec!(123.45)),
                        ..Default::default()
                    }],
                    documentos: vec![
                        DocumentoServico {
                            nome: "Relatório".into(),
                            tipo: TipoDocumento::Gera,
                        },
                        DocumentoServico {
                            nome: "Lista dos aparelhos".into(),
                            tipo: TipoDocumento::Exige,
                        },
                    ],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        f(&mut d);
        let t = totais(&d);
        let dia = NaiveDate::from_ymd_opt(2026, 11, 14).unwrap();
        html(&Documento {
            empresa: &empresa,
            cliente: &cliente,
            contato: None,
            codigo: "ORC-2026-0001",
            revisao: 2,
            status: StatusOrcamento::Rascunho,
            data: dia,
            valido_ate: dia + chrono::Duration::days(15),
            dados: &d,
            totais: &t,
            aceite: None,
        })
    }

    #[test]
    fn mostra_o_que_o_cliente_paga_e_nunca_o_custo() {
        let h = doc_de_teste(|_| {});
        assert!(h.contains("ORC-2026-0001 · Rev.2"));
        assert!(h.contains("RASCUNHO"));
        assert!(h.contains("11.222.333/0001-81"));
        assert!(h.contains("Condomínio &lt;Exemplo&gt;"), "texto escapado");
        // custo 370,35 → sugerido 578,67; × 12 = 6.944,04
        assert!(h.contains("578,67") && h.contains("6.944,04"), "{h}");
        assert!(
            !h.contains("370,35") && !h.contains("123,45"),
            "custo não sai na proposta"
        );
        assert!(h.contains("O que entregamos") && h.contains("O que precisamos de você"));
        assert!(h.contains("ART"));
        assert!(h.contains("recorrente: todo mês"));
        assert!(h.contains("PIX: chave de exemplo"));
    }

    #[test]
    fn varias_opcoes_com_a_recomendada_destacada() {
        let h = doc_de_teste(|d| {
            let mut b = d.opcoes[0].clone();
            b.nome = "Completa".into();
            b.recomendada = true;
            d.opcoes[0].nome = "Básica".into();
            d.opcoes.push(b);
        });
        assert!(h.contains("Básica") && h.contains("Completa"));
        assert_eq!(h.matches("recomendada</span>").count(), 1);
    }

    #[test]
    fn documentos_formatados() {
        assert_eq!(formatar_documento("52998224725"), "529.982.247-25");
        assert_eq!(formatar_documento("123"), "123");
    }
}
