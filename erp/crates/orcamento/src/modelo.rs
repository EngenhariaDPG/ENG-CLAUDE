//! O orçamento, as opções e os itens, e as regras para gravar (sem banco, testável sozinho).

use chrono::NaiveDate;
use eng_erp_catalogo::servico::modelo::{DocumentoServico, ItemComposicao};
use eng_plataforma::campos::opcional;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// Em que pé está o orçamento.
    #[derive(Default)]
    StatusOrcamento {
        /// Sendo montado (só ele se edita).
        #[default]
        Rascunho => "rascunho",
        /// Mandado ao cliente, esperando a resposta.
        Enviado => "enviado",
        /// O cliente aceitou (vira contrato na 0.4).
        Aceito => "aceito",
        /// O cliente recusou.
        Recusado => "recusado",
        /// Uma revisão mais nova tomou o lugar dele.
        Substituido => "substituido",
    }
}

/// Um item do orçamento: um serviço (do catálogo ou avulso) com a composição de custo copiada.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct ItemOrcamento {
    /// O serviço do catálogo de onde veio (vazio = avulso).
    pub servico_id: Option<i64>,
    /// O que vai na proposta (obrigatório).
    pub descricao: String,
    /// O escopo detalhado do item (vai na proposta).
    pub detalhe: Option<String>,
    /// Quantidade (meses, visitas, unidades…).
    #[ts(type = "string")]
    pub quantidade: Decimal,
    /// Unidade para a proposta ("mês", "visita", "un").
    pub unidade: Option<String>,
    /// A composição de custo de UMA unidade, com o custo de cada linha já congelado.
    pub composicao: Vec<ItemComposicao>,
    /// Preço de uma unidade escolhido por você; vazio = o sugerido pela margem e impostos.
    #[ts(type = "string | null")]
    pub preco_unitario: Option<Decimal>,
    /// Precisa de ART.
    pub exige_art: bool,
    /// Documentos que gera ou exige (vão na proposta).
    pub documentos: Vec<DocumentoServico>,
    /// Serviço recorrente (o contrato da 0.4 gera as OS do período).
    pub recorrente: bool,
    /// De quantos em quantos meses, no recorrente.
    pub periodicidade_meses: Option<i16>,
}

/// Uma opção da proposta (ex.: "Básica" e "Completa"); o cliente aceita uma.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct OpcaoOrcamento {
    /// Nome da opção (com uma opção só, pode ficar vazio).
    pub nome: String,
    /// A que você recomenda (destacada na proposta; só uma).
    pub recomendada: bool,
    /// Os itens.
    pub itens: Vec<ItemOrcamento>,
}

/// O que se edita num orçamento.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosOrcamento {
    /// O cliente (cadastro de Clientes e fornecedores).
    pub parceiro_id: i64,
    /// A pessoa que recebe a proposta (contato do cliente).
    pub contato_id: Option<i64>,
    /// Título ("PMOC dos aparelhos do bloco B").
    pub titulo: String,
    /// Data do orçamento (vazia = hoje).
    pub data: Option<NaiveDate>,
    /// Vale por quantos dias.
    pub validade_dias: i16,
    /// % de imposto sobre o preço.
    #[ts(type = "string")]
    pub impostos_percentual: Decimal,
    /// % de margem desejada sobre o preço (o preço sugerido sai daqui).
    #[ts(type = "string")]
    pub margem_percentual: Decimal,
    /// Texto de abertura da proposta.
    pub apresentacao: Option<String>,
    /// Condições de pagamento.
    pub condicoes_pagamento: Option<String>,
    /// Prazo de execução.
    pub prazo_execucao: Option<String>,
    /// Observações.
    pub observacoes: Option<String>,
    /// As opções (pelo menos uma).
    pub opcoes: Vec<OpcaoOrcamento>,
}

/// Teto de impostos + margem: acima disso o preço sugerido explode (custo ÷ quase zero).
pub const TETO_IMPOSTOS_MAIS_MARGEM: Decimal = Decimal::from_parts(95, 0, 0, false, 0);

/// Confere e arruma o orçamento antes de gravar:
///
/// - cliente e título obrigatórios; validade de 1 a 365 dias;
/// - impostos e margem não negativos, e os dois somados abaixo de 95 %;
/// - pelo menos uma opção; com mais de uma, todas com nome, sem nome repetido; uma recomendada só;
/// - item sem nada sai; item com dados precisa de descrição, quantidade maior que zero e preço não
///   negativo; cada linha da composição com descrição, quantidade maior que zero e custo (congelado).
pub fn conferir(mut d: DadosOrcamento) -> Resultado<DadosOrcamento> {
    if d.parceiro_id <= 0 {
        return Err(Erro::validacao("parceiro_id", "Escolha o cliente"));
    }
    d.titulo = d.titulo.trim().to_string();
    if d.titulo.is_empty() {
        return Err(Erro::validacao("titulo", "Dê um título ao orçamento"));
    }
    if !(1..=365).contains(&d.validade_dias) {
        return Err(Erro::validacao(
            "validade_dias",
            "A validade vai de 1 a 365 dias",
        ));
    }
    let negativo = d.impostos_percentual < Decimal::ZERO || d.margem_percentual < Decimal::ZERO;
    if negativo || d.impostos_percentual + d.margem_percentual >= TETO_IMPOSTOS_MAIS_MARGEM {
        return Err(Erro::validacao(
            "margem_percentual",
            "Impostos e margem não podem ser negativos e, somados, ficam abaixo de 95%",
        ));
    }
    for t in [
        &mut d.apresentacao,
        &mut d.condicoes_pagamento,
        &mut d.prazo_execucao,
        &mut d.observacoes,
    ] {
        *t = opcional(t);
    }
    d.opcoes = conferir_opcoes(std::mem::take(&mut d.opcoes))?;
    Ok(d)
}

/// As opções conferidas (ver [`conferir`]).
fn conferir_opcoes(lista: Vec<OpcaoOrcamento>) -> Resultado<Vec<OpcaoOrcamento>> {
    if lista.is_empty() {
        return Err(Erro::validacao(
            "opcoes",
            "O orçamento precisa de pelo menos uma opção",
        ));
    }
    let varias = lista.len() > 1;
    let mut nomes: Vec<String> = Vec::new();
    let mut saida = Vec::new();
    for mut o in lista {
        o.nome = o.nome.trim().to_string();
        if varias && o.nome.is_empty() {
            return Err(Erro::validacao(
                "opcoes",
                "Com mais de uma opção, dê um nome a cada uma",
            ));
        }
        if varias && nomes.contains(&o.nome.to_lowercase()) {
            return Err(Erro::validacao(
                "opcoes",
                format!("A opção \"{}\" está repetida", o.nome),
            ));
        }
        nomes.push(o.nome.to_lowercase());
        o.itens = o
            .itens
            .into_iter()
            .map(conferir_item)
            .filter_map(Result::transpose)
            .collect::<Resultado<_>>()?;
        saida.push(o);
    }
    let recomendada = saida.iter().position(|o| o.recomendada);
    for (i, o) in saida.iter_mut().enumerate() {
        o.recomendada = varias && Some(i) == recomendada;
    }
    Ok(saida)
}

/// Um item conferido; `None` quando está todo vazio (sai da lista).
fn conferir_item(mut i: ItemOrcamento) -> Resultado<Option<ItemOrcamento>> {
    i.descricao = i.descricao.trim().to_string();
    i.detalhe = opcional(&i.detalhe);
    i.unidade = opcional(&i.unidade);
    if i.descricao.is_empty() && i.composicao.is_empty() && i.preco_unitario.is_none() {
        return Ok(None);
    }
    let erro = |m: String| Erro::validacao("opcoes", m);
    if i.descricao.is_empty() {
        return Err(erro("Todo item precisa de uma descrição".into()));
    }
    if i.quantidade <= Decimal::ZERO {
        return Err(erro(format!(
            "{}: a quantidade precisa ser maior que zero",
            i.descricao
        )));
    }
    if i.preco_unitario.is_some_and(|p| p < Decimal::ZERO) {
        return Err(erro(format!(
            "{}: o preço não pode ser negativo",
            i.descricao
        )));
    }
    if !i.recorrente {
        i.periodicidade_meses = None;
    }
    for l in &i.composicao {
        let ok = !l.descricao.trim().is_empty()
            && l.quantidade > Decimal::ZERO
            && l.custo_unitario.is_some_and(|c| c >= Decimal::ZERO);
        if !ok {
            return Err(erro(format!(
                "{}: cada linha de custo precisa de descrição, quantidade e custo",
                i.descricao
            )));
        }
    }
    Ok(Some(i))
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn item(nome: &str) -> ItemOrcamento {
        ItemOrcamento {
            descricao: nome.into(),
            quantidade: dec!(1),
            ..Default::default()
        }
    }

    pub(crate) fn base() -> DadosOrcamento {
        DadosOrcamento {
            parceiro_id: 1,
            titulo: " PMOC bloco B ".into(),
            validade_dias: 15,
            impostos_percentual: dec!(6),
            margem_percentual: dec!(30),
            opcoes: vec![OpcaoOrcamento {
                itens: vec![item("PMOC mensal")],
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn cliente_titulo_e_validade() {
        assert_eq!(conferir(base()).unwrap().titulo, "PMOC bloco B");
        let mut d = base();
        d.parceiro_id = 0;
        assert!(conferir(d).is_err());
        let mut d = base();
        d.validade_dias = 0;
        assert!(conferir(d).is_err());
    }

    #[test]
    fn impostos_mais_margem_abaixo_de_95() {
        let mut d = base();
        d.impostos_percentual = dec!(15);
        d.margem_percentual = dec!(80);
        assert!(conferir(d.clone()).is_err());
        d.margem_percentual = dec!(79.99);
        assert!(conferir(d.clone()).is_ok());
        d.margem_percentual = dec!(-1);
        assert!(conferir(d).is_err());
    }

    #[test]
    fn opcoes_com_nome_quando_varias_e_uma_recomendada() {
        let mut d = base();
        d.opcoes = vec![];
        assert!(conferir(d.clone()).is_err(), "pelo menos uma");
        let o = |n: &str, r: bool| OpcaoOrcamento {
            nome: n.into(),
            recomendada: r,
            itens: vec![item("x")],
        };
        d.opcoes = vec![o("Básica", false), o("", false)];
        assert!(conferir(d.clone()).is_err(), "sem nome");
        d.opcoes = vec![o("Básica", false), o("básica", false)];
        assert!(conferir(d.clone()).is_err(), "repetida");
        d.opcoes = vec![o("Básica", true), o("Completa", true)];
        let c = conferir(d.clone()).unwrap();
        assert_eq!(c.opcoes.iter().filter(|o| o.recomendada).count(), 1);
        d.opcoes = vec![o("", true)];
        assert!(
            !conferir(d).unwrap().opcoes[0].recomendada,
            "com uma opção só, nada a destacar"
        );
    }

    #[test]
    fn item_vazio_sai_e_item_com_dados_e_conferido() {
        let mut d = base();
        d.opcoes[0].itens.push(ItemOrcamento::default());
        assert_eq!(conferir(d.clone()).unwrap().opcoes[0].itens.len(), 1);
        d.opcoes[0].itens.push(ItemOrcamento {
            descricao: "Visita".into(),
            ..Default::default()
        });
        assert!(conferir(d.clone()).is_err(), "quantidade zero");
        d.opcoes[0].itens[2].quantidade = dec!(2);
        d.opcoes[0].itens[2].composicao = vec![ItemComposicao {
            descricao: "Horas".into(),
            quantidade: dec!(2),
            custo_hora_id: Some(1),
            ..Default::default()
        }];
        assert!(conferir(d.clone()).is_err(), "hora sem o valor congelado");
        d.opcoes[0].itens[2].composicao[0].custo_unitario = Some(dec!(110));
        assert!(conferir(d).is_ok());
    }
}
