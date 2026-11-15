//! A proposta para imprimir ("Salvar como PDF").

use super::aceite::nome_canal_aceite;
use super::modelo::{parcelas_em_valores, ItemProposta, Proposta, PropostaCompleta};
use super::ver;
use eng_base::empresa::{Contato, Empresa};
use eng_base::escritorio::Escritorio;
use eng_plataforma::dinheiro::reais as moeda;
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::data_br;
use eng_plataforma::texto::{esc_html, esc_html_br};
use eng_sistema::db::{hoje, Db};
use rust_decimal::Decimal;

/// "142398574-5" → "CREA 142398574-5"; "CREA-MG 1423…" fica como está.
fn rotulo_crea(c: &str) -> String {
    if c.trim_start().to_uppercase().starts_with("CREA") {
        c.trim().to_string()
    } else {
        format!("CREA {}", c.trim())
    }
}

/// "11222333000181" → "11.222.333/0001-81" (outro tamanho fica como está).
pub fn formatar_cnpj(c: &str) -> String {
    if c.len() == 14 {
        format!(
            "{}.{}.{}/{}-{}",
            &c[0..2],
            &c[2..5],
            &c[5..8],
            &c[8..12],
            &c[12..14]
        )
    } else {
        c.to_string()
    }
}

/// O estilo da impressão (A4).
const ESTILO: &str = r#"@page { size: A4; margin: 18mm 16mm; }
* { box-sizing: border-box; }
body { font-family: "Segoe UI", Arial, sans-serif; color: #1d2430; font-size: 11pt; margin: 0; }
.pag { max-width: 760px; margin: 0 auto; padding: 24px; position: relative; }
.marca { position: fixed; top: 40%; left: 0; right: 0; text-align: center; font-size: 80pt; color: rgba(200,0,0,.08); transform: rotate(-20deg); font-weight: 700; pointer-events: none; }
header { display: flex; justify-content: space-between; align-items: flex-end; border-bottom: 2px solid #1f4e79; padding-bottom: 10px; margin-bottom: 18px; }
header h1 { font-size: 16pt; margin: 0; color: #1f4e79; }
header .info { font-size: 9pt; color: #555; margin-top: 4px; }
.num { text-align: right; font-size: 10pt; }
.num b { font-size: 13pt; color: #1f4e79; display: block; }
h2 { font-size: 11pt; text-transform: uppercase; letter-spacing: .04em; color: #1f4e79; margin: 20px 0 6px; }
.cliente { background: #f3f6fa; padding: 10px 12px; border-radius: 6px; line-height: 1.5; }
table { width: 100%; border-collapse: collapse; margin-top: 4px; }
th { background: #1f4e79; color: #fff; font-weight: 600; font-size: 9.5pt; padding: 6px 8px; text-align: left; }
td { padding: 7px 8px; border-bottom: 1px solid #dde3ea; vertical-align: top; }
.r { text-align: right; white-space: nowrap; }
.n { width: 28px; color: #777; }
tfoot td { font-weight: 700; font-size: 12pt; border-bottom: none; border-top: 2px solid #1f4e79; }
dl { display: grid; grid-template-columns: 170px 1fr; gap: 4px 12px; margin: 0; }
dt { color: #555; }
.ass2 { margin-top: 56px; display: grid; grid-template-columns: 1fr 1fr; gap: 40px; text-align: center; font-size: 10pt; break-inside: avoid; page-break-inside: avoid; }
.ass2 .linha { border-top: 1px solid #333; margin: 0 8px 4px; }
table.parc { margin-top: 0; } table.parc th { background: #eef2f7; color: #1d2430; }
.global { background: #f3f6fa; border-left: 4px solid #1f4e79; padding: 10px 14px; font-size: 13pt; font-weight: 700; }
.inclui { margin: 6px 0 0; padding-left: 18px; color: #333; }
.aceito { color: #1f6b46; font-weight: 600; }
h3 { font-size: 10.5pt; color: #1f4e79; margin: 14px 0 4px; }
.opcao { border: 1px solid #dde3ea; border-radius: 6px; padding: 4px 12px 10px; margin-top: 10px; break-inside: avoid; page-break-inside: avoid; }
.rec { font-size: 8.5pt; background: #1f6b46; color: #fff; border-radius: 3px; padding: 1px 6px; vertical-align: middle; text-transform: uppercase; }
.obs { white-space: normal; line-height: 1.5; }
@media print { .pag { padding: 0; } }
"#;

/// HTML pronto para impressão / "Salvar como PDF".
pub async fn html(db: &Db, id: i64) -> Resultado<String> {
    let pc = ver(db, id).await?;
    let p = &pc.proposta;
    let esc_ = eng_base::escritorio::ver(db).await?;
    let emp = eng_base::empresa::empresa_buscar(db, p.empresa_id).await?;
    let contato = eng_base::empresa::contato_listar(db, p.empresa_id)
        .await?
        .into_iter()
        .next();
    Ok(montar(&pc, &esc_, &emp, contato))
}

/// Monta a página da proposta, sem banco.
fn montar(
    pc: &PropostaCompleta,
    esc_: &Escritorio,
    emp: &Empresa,
    contato: Option<Contato>,
) -> String {
    let p = &pc.proposta;
    let nome_esc = esc_
        .nome_fantasia
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| esc_.razao_social.clone());
    let secoes = secoes_html(p);
    let condicoes_html = condicoes_html(p);
    let aceite_nota = aceite_nota(p);
    let rascunho = if pc.editavel {
        "<div class=marca>RASCUNHO</div>"
    } else {
        ""
    };
    let linha_esc = linha_escritorio(esc_);
    let cliente_linha = cliente_linha(emp);
    let contato_txt = contato_txt(contato);
    let validade = p.validade.map(data_br).unwrap_or_else(|| "—".into());
    let assinatura = esc_
        .responsavel
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| nome_esc.clone());

    format!(
        r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><title>Proposta {codigo} Rev.{rev}</title>
<style>
{estilo}</style></head><body><div class="pag">{rascunho}
<header><div><h1>{nome_esc}</h1><div class="info">{linha_esc}</div></div>
<div class="num">PROPOSTA TÉCNICA E COMERCIAL<b>{codigo} · Rev.{rev}</b>{data}</div></header>
<h2>Cliente</h2>
<div class="cliente"><b>{cliente}</b><br>{cliente_linha}<br>{contato_txt}</div>
<h2>Objeto</h2><p>{titulo}</p>
{texto_padrao_bloco}
{secoes}
<h2>Investimento</h2>
{tabela_preco}
<h2>Condições</h2>
<dl>{condicoes_html}<dt>Prazo de execução</dt><dd>{prazo}</dd><dt>Validade da proposta</dt><dd>{validade}</dd></dl>
{obs}
<h2>Aceite</h2>
<p class=obs>A assinatura abaixo, ou a confirmação por escrito desta proposta (e-mail ou WhatsApp), formaliza a contratação nos termos aqui descritos.</p>
{aceite_nota}
<div class="ass2"><div><div class="linha"></div>{assinatura}<br><small>{crea}</small></div>
<div><div class="linha"></div>De acordo — {cliente}<br><small>Nome, cargo e data</small></div></div>
</div></body></html>"#,
        estilo = ESTILO,
        codigo = esc_html(&p.codigo),
        rev = p.revisao,
        data = data_br(p.enviada_em.map(|d| d.date()).unwrap_or_else(hoje)),
        cliente = esc_html(&emp.razao_social),
        titulo = esc_html(&p.titulo),
        tabela_preco = tabela_preco(pc),
        prazo = esc_html(p.prazo_execucao.as_deref().unwrap_or("A combinar")),
        texto_padrao_bloco = texto_padrao_bloco(esc_),
        obs = p
            .observacoes
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|o| format!("<h2>Observações</h2><p class=obs>{}</p>", esc_html_br(o)))
            .unwrap_or_default(),
        crea = esc_
            .crea
            .as_deref()
            .map(|c| esc_html(&rotulo_crea(c)))
            .unwrap_or_default(),
    )
}

/// O texto padrão do escritório para propostas, quando houver.
fn texto_padrao_bloco(esc_: &Escritorio) -> String {
    let texto_padrao = esc_
        .texto_padrao_proposta
        .as_deref()
        .map(esc_html_br)
        .unwrap_or_default();
    if texto_padrao.is_empty() {
        String::new()
    } else {
        format!("<p class=obs>{texto_padrao}</p>")
    }
}

/// As seções de texto livre (escopo, premissas…).
fn secoes_html(p: &Proposta) -> String {
    let mut secoes = String::new();
    for sc in &p.secoes.0 {
        secoes.push_str(&format!(
            "<h2>{}</h2><div class=obs>{}</div>",
            esc_html(&sc.titulo),
            esc_html_br(&sc.texto)
        ));
    }
    secoes
}

/// Condições de pagamento: a tabela de parcelas ou o texto livre.
fn condicoes_html(p: &Proposta) -> String {
    // com opções aceitas, as parcelas são do valor fechado na opção escolhida
    let base = match (p.aceite_opcao, p.aceite_valor) {
        (Some(_), Some(v)) => v,
        _ => p.total,
    };
    let parcelas = parcelas_em_valores(&p.parcelas.0, base);
    if parcelas.is_empty() {
        format!(
            "<dt>Condições de pagamento</dt><dd>{}</dd>",
            esc_html(p.condicoes_pagamento.as_deref().unwrap_or("—"))
        )
    } else {
        let linhas: String = parcelas
            .iter()
            .map(|(d, v, q)| {
                format!(
                    "<tr><td>{}</td><td>{}</td><td class=r>{}</td></tr>",
                    esc_html(d),
                    esc_html(q.as_deref().unwrap_or("")),
                    moeda(*v)
                )
            })
            .collect();
        let mut extra = p
            .condicoes_pagamento
            .as_deref()
            .filter(|c| !c.is_empty())
            .map(|c| format!("<p class=obs>{}</p>", esc_html(c)))
            .unwrap_or_default();
        if p.aceite_opcao.is_none() {
            if let Some(o) = p.opcoes.0.iter().find(|o| o.recomendada) {
                extra.push_str(&format!(
                    "<p class=obs>Valores pela opção recomendada ({}); nas outras, as mesmas proporções.</p>",
                    esc_html(&o.nome)
                ));
            }
        }
        format!(
        "<dt>Pagamento</dt><dd><table class=parc><thead><tr><th>Parcela</th><th>Quando</th><th class=r>Valor</th></tr></thead><tbody>{linhas}</tbody></table>{extra}</dd>"
    )
    }
}

/// A nota de aceite (só na proposta aceita).
fn aceite_nota(p: &Proposta) -> String {
    match (&p.aceite_canal, p.aceite_em) {
        (Some(c), Some(d)) if p.status == "aceita" => format!(
            "<p class=aceito>Proposta aceita em {} — {}{}{}.</p>",
            data_br(d),
            nome_canal_aceite(c),
            p.aceite_por
                .as_deref()
                .map(|x| format!(", por {}", esc_html(x)))
                .unwrap_or_default(),
            p.aceite_opcao
                .and_then(|k| p.opcoes.0.get(k as usize - 1))
                .map(|o| format!(" · opção escolhida: {}", esc_html(&o.nome)))
                .unwrap_or_default()
        ),
        _ => String::new(),
    }
}

/// O investimento: a tabela de itens (com desconto) ou o valor global com o que inclui.
fn tabela_preco(pc: &PropostaCompleta) -> String {
    let p = &pc.proposta;
    if !pc.opcoes.is_empty() {
        return tabela_opcoes(pc);
    }
    let mut linhas = String::new();
    for (i, it) in pc.itens.iter().enumerate() {
        linhas.push_str(&format!(
        "<tr><td class=n>{}</td><td>{}</td><td class=r>{}</td><td class=r>{}</td><td class=r>{}</td></tr>",
        i + 1,
        esc_html_br(&it.descricao),
        it.qtd.normalize(),
        moeda(it.valor_unitario),
        moeda(it.subtotal)
    ));
    }
    if p.mostrar_itens {
        let desconto = if p.desconto > Decimal::ZERO {
            format!(
            "<tr><td colspan=\"4\" class=\"r\" style=\"font-weight:400;font-size:10pt\">Soma dos itens</td><td class=\"r\" style=\"font-weight:400;font-size:10pt\">{}</td></tr><tr><td colspan=\"4\" class=\"r\" style=\"font-weight:400;font-size:10pt\">Desconto</td><td class=\"r\" style=\"font-weight:400;font-size:10pt\">−{}</td></tr>",
            moeda(pc.soma_itens),
            moeda(p.desconto)
        )
        } else {
            String::new()
        };
        format!(
        "<table><thead><tr><th>#</th><th>Descrição</th><th class=\"r\">Qtd</th><th class=\"r\">Valor unit.</th><th class=\"r\">Subtotal</th></tr></thead>\
<tbody>{linhas}</tbody><tfoot>{desconto}<tr><td colspan=\"4\" class=\"r\">Total</td><td class=\"r\">{}</td></tr></tfoot></table>",
        moeda(p.total)
    )
    } else {
        let inclui: String = pc
            .itens
            .iter()
            .map(|i| format!("<li>{}</li>", esc_html_br(&i.descricao)))
            .collect();
        format!(
            "<div class=global>Valor global: {}</div>{}",
            moeda(p.total),
            if inclui.is_empty() {
                String::new()
            } else {
                format!("<ul class=inclui>{inclui}</ul>")
            }
        )
    }
}

/// Com opções (ADR 0034): os itens comuns e, para cada opção, os itens dela e o total.
fn tabela_opcoes(pc: &PropostaCompleta) -> String {
    let p = &pc.proposta;
    let lista = |itens: Vec<&ItemProposta>| -> String {
        if itens.is_empty() {
            return String::new();
        }
        if !p.mostrar_itens {
            let li: String = itens
                .iter()
                .map(|i| format!("<li>{}</li>", esc_html_br(&i.descricao)))
                .collect();
            return format!("<ul class=inclui>{li}</ul>");
        }
        let linhas: String = itens
            .iter()
            .map(|it| {
                format!(
                    "<tr><td>{}</td><td class=r>{}</td><td class=r>{}</td><td class=r>{}</td></tr>",
                    esc_html_br(&it.descricao),
                    it.qtd.normalize(),
                    moeda(it.valor_unitario),
                    moeda(it.subtotal)
                )
            })
            .collect();
        format!("<table><thead><tr><th>Descrição</th><th class=r>Qtd</th><th class=r>Valor unit.</th><th class=r>Subtotal</th></tr></thead><tbody>{linhas}</tbody></table>")
    };
    let mut h =
        String::from("<p class=obs>Esta proposta traz opções: escolha uma delas no aceite.</p>");
    let comuns: Vec<&ItemProposta> = pc.itens.iter().filter(|i| i.opcao.is_none()).collect();
    if !comuns.is_empty() {
        h.push_str("<h3>Em todas as opções</h3>");
        h.push_str(&lista(comuns));
    }
    for o in &pc.opcoes {
        h.push_str(&format!(
            "<div class=opcao><h3>Opção {} — {}{}</h3>",
            o.numero,
            esc_html(&o.nome),
            if o.recomendada {
                " <span class=rec>recomendada</span>"
            } else {
                ""
            }
        ));
        if let Some(d) = &o.descricao {
            h.push_str(&format!("<p class=obs>{}</p>", esc_html_br(d)));
        }
        h.push_str(&lista(
            pc.itens
                .iter()
                .filter(|i| i.opcao == Some(o.numero))
                .collect(),
        ));
        h.push_str(&format!(
            "<div class=global>Total da opção {}: {}</div></div>",
            o.numero,
            moeda(o.total)
        ));
    }
    if p.desconto > Decimal::ZERO {
        h.push_str(&format!(
            "<p class=obs>Os totais já têm o desconto de {}.</p>",
            moeda(p.desconto)
        ));
    }
    h
}

/// A linha do cabeçalho com CNPJ, CREA, telefone e e-mail do escritório.
fn linha_escritorio(esc_: &Escritorio) -> String {
    [
        esc_.cnpj
            .as_deref()
            .map(|c| format!("CNPJ {}", formatar_cnpj(c))),
        esc_.crea.as_deref().map(rotulo_crea),
        esc_.telefone.clone(),
        esc_.email.clone(),
    ]
    .into_iter()
    .flatten()
    .filter(|s| !s.is_empty())
    .map(|s| esc_html(&s))
    .collect::<Vec<_>>()
    .join(" · ")
}

/// CNPJ e cidade/UF do cliente.
fn cliente_linha(emp: &Empresa) -> String {
    let cliente_doc = emp
        .cnpj
        .as_deref()
        .map(|c| format!("CNPJ {}", formatar_cnpj(c)))
        .unwrap_or_default();
    let cidade = [emp.cidade.clone(), emp.uf.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("/");
    [cliente_doc.clone(), esc_html(&cidade)]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// "A/C" do primeiro contato do cliente.
fn contato_txt(contato: Option<Contato>) -> String {
    contato
        .map(|c| {
            let mut s = format!("A/C {}", esc_html(&c.nome));
            if let Some(cg) = c.cargo {
                s.push_str(&format!(" — {}", esc_html(&cg)));
            }
            s
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formata_cnpj_e_crea() {
        assert_eq!(formatar_cnpj("11222333000181"), "11.222.333/0001-81");
        assert_eq!(rotulo_crea("142398574-5"), "CREA 142398574-5");
        assert_eq!(rotulo_crea("CREA-MG 1"), "CREA-MG 1");
    }
}
