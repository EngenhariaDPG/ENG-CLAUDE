//! O serviço do catálogo e as regras para gravar (sem banco, testável sozinho).

use eng_plataforma::campos::opcional;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// Como o serviço é cobrado.
    #[derive(Default)]
    UnidadeServico {
        /// Por serviço (um laudo, um projeto).
        #[default]
        Servico => "servico",
        /// Por mês (contrato recorrente).
        Mes => "mes",
        /// Por visita.
        Visita => "visita",
        /// Por hora.
        Hora => "hora",
        /// Por metro.
        Metro => "metro",
        /// Por metro quadrado.
        MetroQuadrado => "metro_quadrado",
        /// Por ponto (de ancoragem, de ar-condicionado…).
        Ponto => "ponto",
        /// Por unidade (equipamento, vaso…).
        Unidade => "unidade",
    }
}

enum_texto! {
    /// O documento é gerado pelo serviço ou precisa vir antes dele.
    #[derive(Default)]
    TipoDocumento {
        /// O serviço gera (laudo, relatório, ART, projeto).
        #[default]
        Gera => "gera",
        /// O serviço exige do cliente (prontuário, planta, manual do equipamento).
        Exige => "exige",
    }
}

enum_texto! {
    /// O que é cada linha da composição de custo.
    #[derive(Default)]
    TipoItemCusto {
        /// Horas de trabalho (usa um custo da hora do Cadastro).
        #[default]
        Hora => "hora",
        /// Deslocamento (km, pedágio, diária, hospedagem).
        Deslocamento => "deslocamento",
        /// Material.
        Material => "material",
        /// Locação de equipamento.
        Equipamento => "equipamento",
        /// Serviço de terceiro por empreitada.
        Terceiro => "terceiro",
        /// Taxa da ART.
        Art => "art",
        /// Outro custo.
        Outro => "outro",
    }
}

/// Uma linha do checklist da execução.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct ItemChecklist {
    /// O que conferir ou fazer.
    pub texto: String,
    /// Não dá para concluir a OS sem marcar (a partir da 0.5).
    pub obrigatorio: bool,
}

/// Um documento que o serviço gera ou exige.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DocumentoServico {
    /// Nome do documento.
    pub nome: String,
    /// Gera ou exige.
    pub tipo: TipoDocumento,
}

/// Uma linha da composição padrão de custo.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct ItemComposicao {
    /// Tipo do custo.
    pub tipo: TipoItemCusto,
    /// Descrição ("Horas de campo", "Deslocamento ida e volta").
    pub descricao: String,
    /// Quantidade (horas, km, unidades).
    #[ts(type = "string")]
    pub quantidade: Decimal,
    /// Unidade da quantidade (h, km, un).
    pub unidade: Option<String>,
    /// Custo de uma unidade. Nas horas, só quando não usa um custo da hora do Cadastro.
    #[ts(type = "string | null")]
    pub custo_unitario: Option<Decimal>,
    /// Nas horas: o custo da hora do Cadastro (o valor vem de lá e acompanha as mudanças).
    pub custo_hora_id: Option<i64>,
}

/// O que se edita num serviço do catálogo.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosServico {
    /// Código curto que você escolhe (PMOC-M); único entre os ativos.
    pub codigo: Option<String>,
    /// Nome (obrigatório).
    pub nome: String,
    /// Descrição do escopo (vai para a proposta a partir da 0.3).
    pub descricao: Option<String>,
    /// Categoria livre (HVAC, NR-13, Altura, Içamento…).
    pub categoria: Option<String>,
    /// Como é cobrado.
    pub unidade: UnidadeServico,
    /// Preço de tabela, sem impostos destacados.
    #[ts(type = "string | null")]
    pub preco_base: Option<Decimal>,
    /// Precisa de ART.
    pub exige_art: bool,
    /// O documento entregue vale por N meses (vazio = não vence).
    pub validade_meses: Option<i16>,
    /// Serviço de contrato recorrente.
    pub recorrente: bool,
    /// De quantos em quantos meses (só no recorrente; 1 = mensal).
    pub periodicidade_meses: Option<i16>,
    /// O checklist da execução.
    pub checklist: Vec<ItemChecklist>,
    /// Os documentos que gera ou exige.
    pub documentos: Vec<DocumentoServico>,
    /// A composição padrão de custo.
    pub composicao: Vec<ItemComposicao>,
}

/// Confere e arruma um serviço antes de gravar:
///
/// - nome obrigatório; código em maiúsculas, até 20 letras, números e hífen;
/// - preço base não negativo; validade de 1 a 120 meses;
/// - recorrente: periodicidade de 1 a 24 meses (vazia = mensal); não recorrente: sem periodicidade;
/// - checklist e documentos sem linhas vazias;
/// - composição: descrição e quantidade maior que zero em toda linha; horas com custo da hora do
///   Cadastro ou custo unitário; os outros itens com custo unitário (zero vale).
pub fn conferir(mut d: DadosServico) -> Resultado<DadosServico> {
    d.nome = d.nome.trim().to_string();
    if d.nome.is_empty() {
        return Err(Erro::validacao("nome", "Dê um nome para o serviço"));
    }
    d.codigo = opcional(&d.codigo).map(|c| c.to_uppercase());
    if let Some(c) = &d.codigo {
        let ok = c.len() <= 20 && c.chars().all(|x| x.is_ascii_alphanumeric() || x == '-');
        if !ok {
            return Err(Erro::validacao(
                "codigo",
                "O código vai até 20 letras, números e hífen (ex.: PMOC-M)",
            ));
        }
    }
    d.descricao = opcional(&d.descricao);
    d.categoria = opcional(&d.categoria);
    if d.preco_base.is_some_and(|p| p < Decimal::ZERO) {
        return Err(Erro::validacao(
            "preco_base",
            "O preço não pode ser negativo",
        ));
    }
    if d.validade_meses.is_some_and(|v| !(1..=120).contains(&v)) {
        return Err(Erro::validacao(
            "validade_meses",
            "A validade vai de 1 a 120 meses",
        ));
    }
    d.periodicidade_meses = match (d.recorrente, d.periodicidade_meses) {
        (false, _) => None,
        (true, None) => Some(1),
        (true, Some(p)) if (1..=24).contains(&p) => Some(p),
        (true, Some(_)) => {
            return Err(Erro::validacao(
                "periodicidade_meses",
                "A periodicidade vai de 1 a 24 meses",
            ))
        }
    };
    d.checklist = d
        .checklist
        .into_iter()
        .map(|i| ItemChecklist {
            texto: i.texto.trim().to_string(),
            ..i
        })
        .filter(|i| !i.texto.is_empty())
        .collect();
    d.documentos = d
        .documentos
        .into_iter()
        .map(|x| DocumentoServico {
            nome: x.nome.trim().to_string(),
            ..x
        })
        .filter(|x| !x.nome.is_empty())
        .collect();
    d.composicao = conferir_composicao(std::mem::take(&mut d.composicao))?;
    Ok(d)
}

/// As linhas da composição conferidas (ver [`conferir`]). Linha toda vazia sai.
fn conferir_composicao(lista: Vec<ItemComposicao>) -> Resultado<Vec<ItemComposicao>> {
    let mut saida = Vec::new();
    for mut i in lista {
        i.descricao = i.descricao.trim().to_string();
        i.unidade = opcional(&i.unidade);
        let vazia = i.descricao.is_empty()
            && i.quantidade.is_zero()
            && i.custo_unitario.is_none()
            && i.custo_hora_id.is_none();
        if vazia {
            continue;
        }
        let nome = rotulo(&i);
        let erro = |m: &str| Erro::validacao("composicao", format!("{nome}: {m}"));
        if i.descricao.is_empty() {
            return Err(erro("falta a descrição"));
        }
        if i.quantidade <= Decimal::ZERO {
            return Err(erro("a quantidade precisa ser maior que zero"));
        }
        if i.custo_unitario.is_some_and(|c| c < Decimal::ZERO) {
            return Err(erro("o custo não pode ser negativo"));
        }
        if i.tipo != TipoItemCusto::Hora {
            i.custo_hora_id = None;
        } else if i.custo_hora_id.is_some() {
            i.custo_unitario = None;
        }
        if i.custo_hora_id.is_none() && i.custo_unitario.is_none() {
            return Err(erro(if i.tipo == TipoItemCusto::Hora {
                "escolha um custo da hora ou informe o valor da hora"
            } else {
                "informe o custo (zero vale)"
            }));
        }
        saida.push(i);
    }
    Ok(saida)
}

/// Como a linha aparece nas mensagens ("Horas de campo" ou o tipo, se não tiver descrição).
fn rotulo(i: &ItemComposicao) -> String {
    if i.descricao.is_empty() {
        format!("Linha de {}", i.tipo.as_str())
    } else {
        i.descricao.clone()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn base() -> DadosServico {
        DadosServico {
            nome: " PMOC mensal ".into(),
            ..Default::default()
        }
    }

    #[test]
    fn nome_e_codigo() {
        assert!(conferir(DadosServico::default()).is_err());
        let mut d = base();
        d.codigo = Some(" pmoc-m ".into());
        let c = conferir(d.clone()).unwrap();
        assert_eq!(
            (c.nome.as_str(), c.codigo.as_deref()),
            ("PMOC mensal", Some("PMOC-M"))
        );
        d.codigo = Some("PMOC M".into());
        assert!(conferir(d).is_err(), "espaço não vale no código");
    }

    #[test]
    fn recorrencia_e_validade() {
        let mut d = base();
        d.recorrente = true;
        assert_eq!(
            conferir(d.clone()).unwrap().periodicidade_meses,
            Some(1),
            "vazia = mensal"
        );
        d.periodicidade_meses = Some(25);
        assert!(conferir(d.clone()).is_err());
        d.recorrente = false;
        assert_eq!(conferir(d.clone()).unwrap().periodicidade_meses, None);
        d.validade_meses = Some(0);
        assert!(conferir(d.clone()).is_err());
        d.validade_meses = Some(12);
        assert!(conferir(d).is_ok());
    }

    #[test]
    fn listas_sem_linhas_vazias() {
        let mut d = base();
        d.checklist = vec![
            ItemChecklist {
                texto: " Limpar filtros ".into(),
                obrigatorio: true,
            },
            ItemChecklist::default(),
        ];
        d.documentos = vec![DocumentoServico::default()];
        d.composicao = vec![ItemComposicao::default()];
        let c = conferir(d).unwrap();
        assert_eq!(c.checklist.len(), 1);
        assert_eq!(c.checklist[0].texto, "Limpar filtros");
        assert!(c.documentos.is_empty() && c.composicao.is_empty());
    }

    #[test]
    fn composicao_precisa_de_quantidade_e_custo() {
        let mut d = base();
        let hora = ItemComposicao {
            descricao: "Horas de campo".into(),
            quantidade: dec!(3),
            ..Default::default()
        };
        d.composicao = vec![hora.clone()];
        assert!(conferir(d.clone())
            .unwrap_err()
            .to_string()
            .contains("custo da hora"));
        d.composicao = vec![ItemComposicao {
            custo_hora_id: Some(1),
            custo_unitario: Some(dec!(9)),
            ..hora.clone()
        }];
        let c = conferir(d.clone()).unwrap();
        assert_eq!(
            c.composicao[0].custo_unitario, None,
            "com custo da hora, o valor vem de lá"
        );
        d.composicao = vec![ItemComposicao {
            quantidade: dec!(0),
            custo_unitario: Some(dec!(100)),
            ..hora
        }];
        assert!(conferir(d.clone()).is_err());
        d.composicao = vec![ItemComposicao {
            tipo: TipoItemCusto::Material,
            descricao: "Filtro".into(),
            quantidade: dec!(2),
            custo_hora_id: Some(1),
            custo_unitario: Some(dec!(0)),
            ..Default::default()
        }];
        let c = conferir(d).unwrap();
        assert_eq!(
            c.composicao[0].custo_hora_id, None,
            "só a hora usa custo da hora"
        );
    }
}
