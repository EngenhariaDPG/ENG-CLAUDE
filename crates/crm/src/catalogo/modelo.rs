//! Modelo do catálogo de serviços: o serviço, os pacotes, os dados da tela e as regras sem banco.

use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow;
use ts_rs::TS;

/// Um serviço do catálogo, com os pacotes, os relacionados e os motivos de compra.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
pub struct Servico {
    /// Identificador no banco.
    pub id: i64,
    /// Nome do serviço.
    pub nome: String,
    /// Unidade de venda (serviço, m², ponto, equipamento…)
    pub unidade: String,
    /// Preço base por unidade.
    #[ts(type = "string")]
    pub preco_base: Decimal,
    /// O serviço exige ART.
    pub exige_art: bool,
    /// É serviço recorrente (PMOC, manutenção…)
    pub recorrente: bool,
    /// Itens do checklist da OS.
    #[ts(as = "Vec<String>")]
    pub checklist_padrao: Json<Vec<String>>,
    /// Documentos que todo projeto deste serviço deve ter.
    #[ts(as = "Vec<String>")]
    pub docs_obrigatorios: Json<Vec<String>>,
    /// Texto padrão do item na proposta.
    pub descricao_padrao: Option<String>,
    /// Meses até vencer (laudo anual = 12). Gera a tarefa de renovação.
    pub validade_meses: Option<i32>,
    /// Quando foi arquivado (`None` = ativo).
    pub arquivado_em: Option<chrono::NaiveDateTime>,
    /// Pacotes prontos.
    #[sqlx(skip)]
    pub pacotes: Vec<Pacote>,
    /// Serviços que costumam vir depois deste.
    #[sqlx(skip)]
    pub relacionados: Vec<i64>,
    /// Motivos de compra ligados ao serviço.
    #[sqlx(skip)]
    pub motivos: Vec<i64>,
    /// Temas do Raio-X que o serviço atende (códigos de [`super::temas::TEMAS`]; ADR 0026).
    pub temas: Vec<String>,
    /// Id no Eng ERP: o serviço é a cópia do catálogo do ERP (2.44, F5-R02) e só se lê aqui.
    #[sqlx(default)]
    #[serde(default)]
    pub id_erp: Option<i64>,
    /// Código no Eng ERP (o que as obrigações guardam, F5-R03).
    #[sqlx(default)]
    #[serde(default)]
    pub codigo_erp: Option<String>,
    /// O serviço do ERP que ficou no lugar deste (juntado na conferência, F5-R01).
    #[sqlx(default)]
    #[serde(default)]
    pub substituido_por: Option<i64>,
}

/// Pacote pronto (básico/completo…): escopo, prazo e preço fechados.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Default, TS)]
#[serde(default)]
pub struct Pacote {
    /// Identificador no banco.
    pub id: i64,
    /// Serviço do catálogo (id).
    pub servico_id: i64,
    /// Nome do pacote.
    pub nome: String,
    /// O que o pacote inclui.
    pub escopo: Option<String>,
    /// Prazo de execução em dias.
    pub prazo_dias: Option<i32>,
    /// Preço fechado do pacote.
    #[ts(type = "string")]
    pub preco: Decimal,
    /// Posição na lista.
    pub ordem: i32,
}

/// O que a tela manda para criar ou editar um serviço.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosServico {
    /// Nome do serviço.
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// Unidade de venda (padrão: serviço)
    pub unidade: Option<String>,
    /// Preço base por unidade.
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub preco_base: Option<Decimal>,
    /// O serviço exige ART.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub exige_art: bool,
    /// É serviço recorrente.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub recorrente: bool,
    /// Itens do checklist da OS.
    #[ts(optional = nullable, as = "Option<Vec<String>>")]
    pub checklist_padrao: Vec<String>,
    /// Documentos que todo projeto deste serviço deve ter.
    #[ts(optional = nullable, as = "Option<Vec<String>>")]
    pub docs_obrigatorios: Vec<String>,
    /// Texto padrão do item na proposta.
    pub descricao_padrao: Option<String>,
    /// Validade em meses (o serviço vence e gera o próximo: inspeção, laudo)
    pub validade_meses: Option<i32>,
    /// `None` = não mexe; lista = substitui.
    pub pacotes: Option<Vec<DadosPacote>>,
    /// Serviços relacionados (ids), para sugerir junto.
    pub relacionados: Option<Vec<i64>>,
    /// Motivos de compra (ids) que o serviço atende.
    pub motivos: Option<Vec<i64>>,
    /// Temas do Raio-X que o serviço atende (`None` = não mexe; códigos desconhecidos são descartados).
    pub temas: Option<Vec<String>>,
}

/// Pacote como a tela manda (a ordem é a da lista; o id é novo a cada gravação).
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosPacote {
    /// nome do pacote (básico, completo…)
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// o que está incluído
    pub escopo: Option<String>,
    /// prazo de entrega em dias
    pub prazo_dias: Option<i32>,
    /// preço fechado
    #[ts(optional = nullable, as = "Option<eng_plataforma::comando::Numero>")]
    pub preco: Decimal,
}

/// A lista sem itens vazios e sem espaços nas pontas.
pub fn limpar_lista(v: &[String]) -> Vec<String> {
    v.iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

impl DadosServico {
    /// Preço não negativo, validade de 1 a 120 meses e pacotes com nome e preço não negativo.
    /// Devolve o preço base.
    pub fn conferir(&self) -> Resultado<Decimal> {
        let preco = self.preco_base.unwrap_or_default();
        if preco < Decimal::ZERO {
            return Err(Erro::validacao("preco_base", "Preço não pode ser negativo"));
        }
        if let Some(v) = self.validade_meses {
            if !(1..=120).contains(&v) {
                return Err(Erro::validacao(
                    "validade_meses",
                    "Validade entre 1 e 120 meses",
                ));
            }
        }
        for p in self.pacotes.iter().flatten() {
            if p.nome.trim().is_empty() {
                return Err(Erro::validacao("pacotes", "Todo pacote precisa de nome"));
            }
            if p.preco < Decimal::ZERO {
                return Err(Erro::validacao(
                    "pacotes",
                    "Preço do pacote não pode ser negativo",
                ));
            }
        }
        Ok(preco)
    }
}
