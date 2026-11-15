//! O contrato de prestação de serviços e o termo de cada alteração (aditivo, reajuste, renovação) em
//! HTML A4, para imprimir ou "Salvar como PDF" — o mesmo jeito e o mesmo estilo da proposta.
//! Funções puras (testáveis sem banco).
//!
//! As cláusulas são um **modelo de referência** escrito em português simples: a tela lembra de
//! conferir com o seu advogado, e as "condições adicionais" do contrato entram como cláusula própria.
//! Nunca sai custo nem margem.

use crate::alteracao::Aditivo;
use crate::modelo::{DadosContrato, IndiceReajuste, StatusContrato, TipoContrato};
use crate::repositorio::AlteracaoGravada;
use crate::servico::ContratoCompleto;
use eng_erp_cadastro::empresa::Empresa;
use eng_erp_cadastro::parceiro::{DadosParceiro, TipoPessoa};
use eng_erp_catalogo::servico::modelo::TipoDocumento;
use eng_erp_orcamento::documento::{formatar_documento, ESTILO};
use eng_plataforma::dinheiro::reais;
use eng_plataforma::tempo::{data_br, hoje};
use eng_plataforma::texto::{esc_html, esc_html_br};
use rust_decimal::Decimal;
use std::fmt::Write;

/// O que o documento precisa.
pub struct DocumentoContrato<'a> {
    /// A própria empresa (a contratada).
    pub empresa: &'a Empresa,
    /// O cliente (o contratante).
    pub cliente: &'a DadosParceiro,
    /// O contrato.
    pub contrato: &'a ContratoCompleto,
}

/// O estilo a mais das cláusulas.
const ESTILO_CLAUSULAS: &str = ".cl p { margin: 4px 0; text-align: justify; line-height: 1.5; } \
    .cl h2 { margin-top: 14px; } .partes p { margin: 3px 0; } \
    .ass3 { grid-template-columns: 1fr 1fr; row-gap: 46px; }";

/// Quantidade sem zeros sobrando ("2.000" → "2").
fn qtd(q: Decimal) -> String {
    q.normalize().to_string().replace('.', ",")
}

/// % sem zeros sobrando ("4.680" → "4,68").
fn pct(p: Decimal) -> String {
    qtd(p)
}

/// O começo do HTML, o cabeçalho e a marca d'água (rascunho ou cancelado).
fn abrir(h: &mut String, d: &DocumentoContrato, titulo: &str) {
    let c = d.contrato;
    let _ = write!(
        h,
        "<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><title>{} {}</title>\
         <style>{ESTILO}{ESTILO_CLAUSULAS}</style></head><body><div class=\"pag cl\">",
        esc_html(titulo),
        esc_html(&c.codigo)
    );
    match c.status {
        StatusContrato::Rascunho => h.push_str("<div class=\"marca\">RASCUNHO</div>"),
        StatusContrato::Cancelado => h.push_str("<div class=\"marca\">CANCELADO</div>"),
        _ => {}
    }
    let e = d.empresa;
    let nome = e
        .nome_fantasia
        .as_deref()
        .filter(|n| !n.is_empty())
        .unwrap_or(&e.razao_social);
    let contato: Vec<String> = [&e.telefone, &e.email, &e.cidade]
        .into_iter()
        .flatten()
        .map(|s| esc_html(s))
        .collect();
    let _ = write!(
        h,
        "<header><div><h1>{}</h1><div class=\"info\">{}</div></div>\
         <div class=\"num\">{}<b>{}</b></div></header>",
        esc_html(nome),
        contato.join(" · "),
        esc_html(&titulo.to_uppercase()),
        esc_html(&c.codigo)
    );
}

/// Endereço numa linha ("Rua X, Centro, Juiz de Fora/MG").
fn endereco(partes: &[&Option<String>], uf: &Option<String>) -> String {
    let mut l: Vec<&str> = partes
        .iter()
        .filter_map(|p| p.as_deref())
        .filter(|p| !p.is_empty())
        .collect();
    let cidade_uf;
    if let (Some(u), Some(ultima)) = (uf.as_deref(), l.pop()) {
        cidade_uf = format!("{ultima}/{u}");
        l.push(&cidade_uf);
    }
    esc_html(&l.join(", "))
}

/// As partes: a contratada (a empresa) e o contratante (o cliente).
fn partes(h: &mut String, d: &DocumentoContrato) {
    let e = d.empresa;
    let c = d.cliente;
    let mut contratada = format!("<b>{}</b>", esc_html(&e.razao_social));
    if let Some(cnpj) = &e.cnpj {
        let _ = write!(contratada, ", CNPJ {}", formatar_documento(cnpj));
    }
    let end = endereco(&[&e.endereco, &e.cidade], &e.uf);
    if !end.is_empty() {
        let _ = write!(contratada, ", com sede em {end}");
    }
    if let Some(rt) = &e.responsavel_tecnico {
        let _ = write!(
            contratada,
            ", tendo como responsável técnico {}",
            esc_html(rt)
        );
        if let Some(crea) = &e.registro_crea {
            let _ = write!(contratada, " (CREA {})", esc_html(crea));
        }
    }
    let rotulo = if c.tipo_pessoa == TipoPessoa::Pj {
        "CNPJ"
    } else {
        "CPF"
    };
    let mut contratante = format!("<b>{}</b>", esc_html(&c.nome));
    if let Some(doc) = &c.documento {
        let _ = write!(contratante, ", {rotulo} {}", formatar_documento(doc));
    }
    let end = endereco(&[&c.endereco, &c.bairro, &c.cidade], &c.uf);
    if !end.is_empty() {
        let _ = write!(contratante, ", {end}");
    }
    let _ = write!(
        h,
        "<div class=\"caixa partes\"><p>CONTRATADA: {contratada}.</p><p>CONTRATANTE: {contratante}.</p></div>"
    );
}

/// Uma cláusula numerada.
fn clausula(h: &mut String, n: &mut usize, titulo: &str, corpo: &str) {
    *n += 1;
    let _ = write!(h, "<h2>Cláusula {} — {}</h2>{corpo}", n, esc_html(titulo));
}

/// O objeto: os itens do escopo, os documentos entregues e a ART.
fn objeto(d: &DocumentoContrato) -> String {
    let c = &d.contrato.dados;
    let mut s = String::from("<p>A CONTRATADA presta à CONTRATANTE os serviços abaixo");
    if let Some(o) = &d.contrato.orcamento_codigo {
        let _ = write!(s, ", conforme a proposta {}", esc_html(o));
    }
    s.push_str(":</p><table><thead><tr><th class=\"n\">#</th><th>Serviço</th><th class=\"r\">Qtd.</th></tr></thead><tbody>");
    for (i, it) in c.itens.iter().enumerate() {
        let det = it
            .detalhe
            .as_ref()
            .map(|x| format!("<div class=\"det\">{}</div>", esc_html_br(x)))
            .unwrap_or_default();
        let _ = write!(
            s,
            "<tr><td class=\"n\">{}</td><td>{}{det}</td><td class=\"r\">{} {}</td></tr>",
            i + 1,
            esc_html(&it.descricao),
            qtd(it.quantidade),
            esc_html(it.unidade.as_deref().unwrap_or(""))
        );
    }
    s.push_str("</tbody></table>");
    let gera: Vec<String> = c
        .itens
        .iter()
        .flat_map(|i| &i.documentos)
        .filter(|x| x.tipo == TipoDocumento::Gera)
        .map(|x| esc_html(&x.nome))
        .collect();
    if !gera.is_empty() {
        let _ = write!(s, "<p>Documentos entregues: {}.</p>", gera.join("; "));
    }
    if c.itens.iter().any(|i| i.exige_art) {
        s.push_str("<p>Os serviços de engenharia são acompanhados da ART (Anotação de Responsabilidade Técnica) registrada no CREA.</p>");
    }
    s
}

/// A vigência.
fn vigencia(c: &DadosContrato) -> String {
    let inicio = c.inicio.map(data_br).unwrap_or_default();
    match (c.tipo, c.fim) {
        (TipoContrato::Recorrente, Some(f)) => format!(
            "<p>O contrato vale de {inicio} a {}, e pode ser renovado por acordo entre as partes.</p>",
            data_br(f)
        ),
        (_, Some(f)) => format!("<p>Os serviços começam em {inicio}, com prazo previsto até {}.</p>", data_br(f)),
        (_, None) => format!("<p>Os serviços começam em {inicio}.</p>"),
    }
}

/// O preço e o pagamento: o valor do período e as parcelas combinadas, e as retenções.
fn pagamento(d: &DocumentoContrato) -> String {
    let c = &d.contrato.dados;
    let mut s = String::new();
    if c.tipo == TipoContrato::Recorrente {
        let periodo = match c.periodicidade_meses {
            1 => "por mês".to_string(),
            n => format!("a cada {n} meses"),
        };
        let quando = if c.vence_mes_seguinte {
            "do mês seguinte ao período do serviço"
        } else {
            "do mês do serviço"
        };
        let _ = write!(
            s,
            "<p>A CONTRATANTE paga {} {periodo}, com vencimento no dia {} {quando}.</p>",
            reais(c.valor_periodo.unwrap_or_default()),
            c.dia_vencimento
        );
    }
    if !c.parcelas_avulsas.is_empty() {
        let rotulo = if c.tipo == TipoContrato::Recorrente {
            "Além disso, paga uma vez:"
        } else {
            "A CONTRATANTE paga pelos serviços:"
        };
        let _ = write!(s, "<p>{rotulo}</p><table><thead><tr><th>Parcela</th><th>Vencimento</th><th class=\"r\">Valor</th></tr></thead><tbody>");
        for p in &c.parcelas_avulsas {
            let _ = write!(
                s,
                "<tr><td>{}</td><td>{}</td><td class=\"r\">{}</td></tr>",
                esc_html(&p.descricao),
                p.vencimento
                    .map(data_br)
                    .unwrap_or_else(|| "conforme a descrição".into()),
                reais(p.valor)
            );
        }
        let total: Decimal = c.parcelas_avulsas.iter().map(|p| p.valor).sum();
        let _ = write!(s, "</tbody><tfoot><tr><td colspan=\"2\">Total</td><td class=\"r\">{}</td></tr></tfoot></table>", reais(total));
    }
    let r = &c.retencoes;
    let ret: Vec<String> = [
        ("ISS", r.iss),
        ("INSS", r.inss),
        ("IR", r.ir),
        ("PIS/COFINS/CSLL", r.pcc),
    ]
    .into_iter()
    .filter_map(|(n, p)| {
        p.filter(|x| !x.is_zero())
            .map(|x| format!("{n} {}%", pct(x)))
    })
    .collect();
    if !ret.is_empty() {
        let _ = write!(
            s,
            "<p>A CONTRATANTE retém na fonte, sobre cada nota fiscal: {}.</p>",
            ret.join(", ")
        );
    }
    s.push_str("<p>O atraso no pagamento acarreta multa de 2% e juros de 1% ao mês sobre o valor em atraso.</p>");
    s
}

/// O reajuste anual.
fn reajuste(c: &DadosContrato) -> String {
    match (c.indice_reajuste, c.proximo_reajuste) {
        (IndiceReajuste::Nenhum, _) | (_, None) => "<p>Os valores são fixos durante a vigência.</p>".into(),
        (i, Some(base)) => format!(
            "<p>Os valores são reajustados a cada 12 meses pela variação acumulada do {}, a partir de {}.</p>",
            i.rotulo(),
            data_br(base)
        ),
    }
}

/// O que a contratante fornece (os documentos que os serviços exigem).
fn obrigacoes_contratante(c: &DadosContrato) -> String {
    let exige: Vec<String> = c
        .itens
        .iter()
        .flat_map(|i| &i.documentos)
        .filter(|x| x.tipo == TipoDocumento::Exige)
        .map(|x| esc_html(&x.nome))
        .collect();
    let mut s = String::from("<p>Dar acesso aos locais, fornecer as informações necessárias, indicar um responsável para acompanhar os serviços e pagar nos vencimentos.</p>");
    if !exige.is_empty() {
        let _ = write!(s, "<p>Entregar à CONTRATADA: {}.</p>", exige.join("; "));
    }
    s
}

/// A cidade para o foro e a data ("Juiz de Fora/MG").
fn cidade(e: &Empresa) -> Option<String> {
    let c = e.cidade.as_deref().filter(|c| !c.is_empty())?;
    Some(match e.uf.as_deref() {
        Some(u) => format!("{c}/{u}"),
        None => c.to_string(),
    })
}

/// Local, data, assinaturas das partes e das testemunhas, e o rodapé; fecha o HTML.
fn fechar(h: &mut String, d: &DocumentoContrato) {
    let quando = d.contrato.ativado_em.map(|a| a.date()).unwrap_or_else(hoje);
    let lugar = cidade(d.empresa)
        .map(|c| format!("{}, ", esc_html(&c)))
        .unwrap_or_default();
    let _ = write!(
        h,
        "<p style=\"margin-top:18px\">{lugar}{}.</p>\
         <div class=\"ass ass3\"><div><div class=\"linha\"></div>CONTRATADA<br>{}</div>\
         <div><div class=\"linha\"></div>CONTRATANTE<br>{}</div>\
         <div><div class=\"linha\"></div>Testemunha<br>Nome e CPF</div>\
         <div><div class=\"linha\"></div>Testemunha<br>Nome e CPF</div></div>",
        data_br(quando),
        esc_html(&d.empresa.razao_social),
        esc_html(&d.cliente.nome)
    );
    if let Some(r) = &d.empresa.texto_rodape {
        let _ = write!(h, "<footer>{}</footer>", esc_html(r));
    }
    h.push_str("</div></body></html>");
}

/// O contrato de prestação de serviços em HTML, pronto para imprimir.
pub fn contrato_html(d: &DocumentoContrato) -> String {
    let c = &d.contrato.dados;
    let mut h = String::with_capacity(20_000);
    abrir(&mut h, d, "Contrato");
    let _ = write!(
        h,
        "<h2 style=\"font-size:12pt\">Contrato de prestação de serviços — {}</h2>",
        esc_html(&c.titulo)
    );
    partes(&mut h, d);
    h.push_str("<p>As partes acima combinam a prestação de serviços nas cláusulas a seguir.</p>");
    let mut n = 0;
    clausula(&mut h, &mut n, "Objeto", &objeto(d));
    clausula(&mut h, &mut n, "Vigência", &vigencia(c));
    clausula(&mut h, &mut n, "Preço e pagamento", &pagamento(d));
    clausula(&mut h, &mut n, "Reajuste", &reajuste(c));
    clausula(
        &mut h,
        &mut n,
        "Obrigações da CONTRATADA",
        "<p>Executar os serviços com técnica e segurança, seguindo as normas técnicas e regulamentadoras aplicáveis; entregar os documentos previstos; manter em sigilo as informações da CONTRATANTE.</p>",
    );
    clausula(
        &mut h,
        &mut n,
        "Obrigações da CONTRATANTE",
        &obrigacoes_contratante(c),
    );
    clausula(
        &mut h,
        &mut n,
        "Alterações e rescisão",
        "<p>Mudanças de valor, prazo ou escopo são feitas por termo aditivo assinado pelas partes. Qualquer das partes pode rescindir o contrato com aviso por escrito de 30 dias; os serviços já prestados são pagos.</p>",
    );
    if let Some(x) = &c.condicoes {
        clausula(
            &mut h,
            &mut n,
            "Condições adicionais",
            &format!("<p>{}</p>", esc_html_br(x)),
        );
    }
    let foro = cidade(d.empresa)
        .map(|c| format!("da comarca de {}", esc_html(&c)))
        .unwrap_or_else(|| "do domicílio da CONTRATADA".into());
    clausula(
        &mut h,
        &mut n,
        "Foro",
        &format!("<p>Fica eleito o foro {foro} para resolver qualquer questão deste contrato.</p>"),
    );
    fechar(&mut h, d);
    h
}

/// O título do termo de cada tipo de alteração.
fn titulo_do_termo(a: &AlteracaoGravada) -> String {
    match a.tipo.as_str() {
        "aditivo" => format!("Termo aditivo nº {}", a.numero),
        "reajuste" => format!("Termo de reajuste nº {}", a.numero),
        _ => format!("Termo de renovação nº {}", a.numero),
    }
}

/// O que mudou, comparando o contrato antes e depois (e o valor a mais do aditivo).
fn mudancas(a: &AlteracaoGravada) -> Vec<String> {
    let antes: DadosContrato = serde_json::from_value(a.antes.clone()).unwrap_or_default();
    let depois: DadosContrato = serde_json::from_value(a.depois.clone()).unwrap_or_default();
    let mut l = Vec::new();
    if antes.valor_periodo != depois.valor_periodo {
        l.push(format!(
            "O valor de cada período passa de {} para {}, a partir de {}.",
            reais(antes.valor_periodo.unwrap_or_default()),
            reais(depois.valor_periodo.unwrap_or_default()),
            data_br(a.a_partir_de)
        ));
    }
    if antes.fim != depois.fim {
        if let Some(f) = depois.fim {
            l.push(format!("A vigência passa a terminar em {}.", data_br(f)));
        }
    }
    let pedido: Aditivo = serde_json::from_value(a.dados.clone()).unwrap_or_default();
    if let (true, Some(v)) = (a.tipo == "aditivo", pedido.valor_adicional) {
        let venc = pedido
            .vencimento_adicional
            .map(|d| format!(", com vencimento em {}", data_br(d)))
            .unwrap_or_default();
        l.push(format!("A CONTRATANTE paga {} a mais{venc}.", reais(v)));
    }
    if antes.itens != depois.itens {
        let itens: Vec<String> = depois
            .itens
            .iter()
            .map(|i| {
                format!(
                    "{} ({} {})",
                    esc_html(&i.descricao),
                    qtd(i.quantidade),
                    esc_html(i.unidade.as_deref().unwrap_or(""))
                )
            })
            .collect();
        l.push(format!("O objeto passa a ser: {}.", itens.join("; ")));
    }
    l
}

/// O termo de uma alteração (aditivo, reajuste ou renovação) em HTML, pronto para imprimir.
pub fn aditivo_html(d: &DocumentoContrato, a: &AlteracaoGravada) -> String {
    let titulo = titulo_do_termo(a);
    let mut h = String::with_capacity(10_000);
    abrir(&mut h, d, &titulo);
    let _ = write!(
        h,
        "<h2 style=\"font-size:12pt\">{} ao contrato {} — {}</h2>",
        esc_html(&titulo),
        esc_html(&d.contrato.codigo),
        esc_html(&d.contrato.dados.titulo)
    );
    partes(&mut h, d);
    let _ = write!(
        h,
        "<p>As partes acima, que celebraram o contrato {}, combinam o seguinte:</p><ul>",
        esc_html(&d.contrato.codigo)
    );
    for m in mudancas(a) {
        let _ = write!(h, "<li>{m}</li>");
    }
    let _ = write!(
        h,
        "</ul><p>Motivo: {}</p><p>As demais cláusulas do contrato continuam valendo.</p>",
        esc_html_br(&a.descricao)
    );
    fechar(&mut h, d);
    h
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::modelo::testes::recorrente;
    use crate::modelo::Retencoes;
    use crate::servico::TotaisContrato;
    use rust_decimal_macros::dec;
    use serde_json::json;

    fn contrato(dados: DadosContrato, status: StatusContrato) -> ContratoCompleto {
        ContratoCompleto {
            id: 1,
            codigo: "CTR-2026-0001".into(),
            status,
            dados,
            parceiro_nome: "Cliente Exemplo".into(),
            orcamento_codigo: Some("ORC-2026-0001".into()),
            ativado_em: None,
            encerramento: None,
            parcelas: vec![],
            previa: vec![],
            totais: TotaisContrato::default(),
            alteracoes: vec![],
            avisos: Default::default(),
        }
    }

    fn empresa() -> Empresa {
        Empresa {
            razao_social: "Engenharia Exemplo Ltda".into(),
            cidade: Some("Cidade Exemplo".into()),
            uf: Some("MG".into()),
            ..Default::default()
        }
    }

    fn cliente() -> DadosParceiro {
        DadosParceiro {
            nome: "Condomínio Exemplo".into(),
            ..Default::default()
        }
    }

    #[test]
    fn contrato_tem_partes_clausulas_e_foro() {
        let mut d = crate::modelo::conferir(recorrente()).unwrap();
        d.retencoes = Retencoes {
            inss: Some(dec!(11)),
            ..Default::default()
        };
        d.custo_previsto = Some(dec!(4321.09));
        let c = contrato(d, StatusContrato::Ativo);
        let (e, cl) = (empresa(), cliente());
        let h = contrato_html(&DocumentoContrato {
            empresa: &e,
            cliente: &cl,
            contrato: &c,
        });
        for t in [
            "CONTRATADA: <b>Engenharia Exemplo Ltda</b>",
            "CONTRATANTE: <b>Condomínio Exemplo</b>",
            "conforme a proposta ORC-2026-0001",
            "R$ 900,00 por mês",
            "Implantação",
            "INSS 11%",
            "IPCA (IBGE), a partir de 01/11/2027",
            "foro da comarca de Cidade Exemplo/MG",
        ] {
            assert!(h.contains(t), "falta: {t}");
        }
        assert!(!h.contains("4.321,09"), "custo não sai");
        assert!(!h.contains("RASCUNHO"));
    }

    #[test]
    fn rascunho_tem_marca_e_termo_mostra_o_que_mudou() {
        let antes = recorrente();
        let mut depois = antes.clone();
        depois.valor_periodo = Some(dec!(1100));
        let c = contrato(depois.clone(), StatusContrato::Rascunho);
        let (e, cl) = (empresa(), cliente());
        let doc = DocumentoContrato {
            empresa: &e,
            cliente: &cl,
            contrato: &c,
        };
        assert!(contrato_html(&doc).contains("RASCUNHO"));
        let a = AlteracaoGravada {
            id: 1,
            tipo: "aditivo".into(),
            numero: 2,
            data: antes.inicio.unwrap(),
            a_partir_de: antes.inicio.unwrap(),
            descricao: "Mais dois aparelhos".into(),
            dados: json!({ "valor_adicional": "300", "descricao": "x" }),
            antes: serde_json::to_value(&antes).unwrap(),
            depois: serde_json::to_value(&depois).unwrap(),
        };
        let h = aditivo_html(&doc, &a);
        assert!(h.contains("Termo aditivo nº 2 ao contrato CTR-2026-0001"));
        assert!(h.contains("passa de R$ 900,00 para R$ 1.100,00"));
        assert!(h.contains("R$ 300,00 a mais"));
        assert!(h.contains("Motivo: Mais dois aparelhos"));
    }
}
