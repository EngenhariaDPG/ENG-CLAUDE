//! Modelo dos cadastros: nomes sem duplicado, CNAE, municípios, setores e listas simples, com as
//! regras que não dependem do banco, e os eventos que avisam os outros módulos.

use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::Evento;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use ts_rs::TS;

// ===================================================================== nomes

/// Chave para comparar nomes: minúsculas, sem acento, espaços simples.
pub fn chave_nome(s: &str) -> String {
    eng_plataforma::texto::normalizar(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Nome limpo para gravar (espaços simples nas pontas e no meio).
pub fn limpar_nome(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Erro de validação "já existe" apontando o cadastro existente.
pub fn ja_existe(campo: &str, oque: &str, existente: &str) -> Erro {
    Erro::validacao(
        campo,
        format!("Já existe {oque} \"{existente}\" cadastrado. Use o que já existe em vez de criar outro."),
    )
}

// ===================================================================== CNAE

/// Uma subclasse da CNAE 2.3 (tabela oficial do IBGE).
#[derive(Debug, Clone, Serialize, FromRow, PartialEq, TS)]
pub struct Cnae {
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: i32,
    /// Descrição da subclasse.
    pub descricao: String,
    /// Classe a que pertence (4 dígitos)
    pub classe: String,
    /// Descrição da classe.
    pub classe_descricao: String,
    /// Seção (letra)
    pub secao: String,
    /// Descrição da seção.
    pub secao_descricao: String,
}

/// 4120-4/00
pub fn formatar_cnae(c: i32) -> String {
    let s = format!("{c:07}");
    format!("{}-{}/{}", &s[..4], &s[4..5], &s[5..])
}

/// Lê um código de CNAE escrito de qualquer jeito ("4120-4/00", "4120400", "4120400 construção").
/// `None` se não tiver os 7 dígitos.
pub fn ler_cnae(s: &str) -> Option<i32> {
    let d: String = s
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || "-./ ".contains(*c))
        .filter(|c| c.is_ascii_digit())
        .collect();
    (d.len() == 7).then(|| d.parse().ok()).flatten()
}

/// O código de CNAE de um valor da tela: número, texto ("4120-4/00") ou objeto com `codigo`.
pub fn cnae_do_valor(v: &Value) -> Option<i32> {
    match v {
        Value::Number(n) => n.as_i64().map(|x| x as i32),
        Value::String(s) => ler_cnae(s),
        Value::Object(o) => o.get("codigo").and_then(cnae_do_valor),
        _ => None,
    }
}

// ===================================================================== municípios

/// Um município oficial (IBGE), com o código da Receita e o DDD.
#[derive(Debug, Clone, Serialize, FromRow, PartialEq, TS)]
pub struct Municipio {
    /// Código do município no IBGE (7 dígitos)
    pub codigo_ibge: i32,
    /// Nome do município.
    pub nome: String,
    /// UF (sigla do estado).
    pub uf: String,
    /// Código do município na base da Receita Federal (diferente do IBGE)
    pub codigo_receita: Option<i32>,
    /// DDD dos telefones do município.
    pub ddd: Option<i16>,
}

/// A mensagem de cidade que não é município oficial (com sugestões, se houver).
pub fn mensagem_municipio(cidade: &str, uf: &str, parecidos: &[Municipio]) -> String {
    if parecidos.is_empty() {
        format!("\"{cidade}\" não é um município de {uf}. Escolha a cidade na lista.")
    } else {
        format!(
            "\"{cidade}\" não é um município de {uf}. Quis dizer: {}?",
            parecidos
                .iter()
                .take(3)
                .map(|m| m.nome.clone())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

// ===================================================================== setores

/// Uma linha da tabela `setor` (sem os CNAEs).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct SetorLinha {
    /// Identificador no banco.
    pub id: i64,
    /// Nome do setor.
    pub nome: String,
    /// Observação livre.
    pub observacao: Option<String>,
    /// Palavras no nome da empresa que também fazem parte do setor (separadas por vírgula)
    pub palavras: Option<String>,
    /// Inclui empresas que têm o CNAE como atividade secundária.
    pub incluir_secundarios: bool,
    /// De onde veio o setor: `engenheiro` ou `sistema`
    pub origem: String,
    /// Quando foi arquivado (`None` = ativo).
    pub arquivado_em: Option<chrono::NaiveDateTime>,
}

/// Um setor: nome, CNAEs e palavras; quantas campanhas e segmentos o usam.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Setor {
    /// A linha do setor.
    #[serde(flatten)]
    pub s: SetorLinha,
    /// Os CNAEs do setor.
    pub cnaes: Vec<Cnae>,
    /// Campanhas e segmentos que usam o setor.
    pub em_uso: i64,
}

impl Setor {
    /// As palavras do setor, separadas.
    pub fn lista_palavras(&self) -> Vec<String> {
        separar_palavras(self.s.palavras.as_deref())
    }
}

/// Separa as palavras ("construtora, incorporadora"), sem as de menos de 3 letras.
pub fn separar_palavras(p: Option<&str>) -> Vec<String> {
    p.unwrap_or("")
        .split([',', ';', '\n'])
        .map(limpar_nome)
        .filter(|x| x.chars().count() >= 3)
        .collect()
}

/// O que a tela manda para criar ou editar um setor.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosSetor {
    /// Nome do setor.
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// Observação livre.
    pub observacao: Option<String>,
    /// Códigos de 7 dígitos (aceita "4120-4/00").
    #[ts(optional = nullable, as = "Option<Vec<Value>>")]
    pub cnaes: Vec<Value>,
    /// Lista ("construtora, incorporadora") ou vazio.
    pub palavras: Option<String>,
    /// Inclui empresas que têm o CNAE como atividade secundária.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub incluir_secundarios: bool,
    /// De onde veio (`engenheiro` se vazio)
    pub origem: Option<String>,
}

impl DadosSetor {
    /// Os códigos de CNAE escritos na tela (ainda sem conferir na tabela oficial).
    pub fn codigos(&self) -> Resultado<Vec<i32>> {
        let mut codigos = Vec::new();
        for v in &self.cnaes {
            match cnae_do_valor(v) {
                Some(c) => codigos.push(c),
                None => {
                    return Err(Erro::validacao(
                        "cnaes",
                        format!(
                            "\"{}\" não é um código de CNAE (7 dígitos, ex.: 4120-4/00)",
                            v.as_str().unwrap_or(&v.to_string())
                        ),
                    ))
                }
            }
        }
        Ok(codigos)
    }

    /// Quem criou o setor: `ia` ou `engenheiro` (o padrão).
    pub fn origem(&self) -> &'static str {
        match self.origem.as_deref() {
            Some("ia") => "ia",
            _ => "engenheiro",
        }
    }
}

/// Os CNAEs ou as palavras de um setor mudaram (avisado por `setor_salvar`, na mesma transação):
/// as hipóteses de venda dos segmentos que usam o setor precisam ser medidas de novo.
#[derive(Debug, Clone)]
pub struct SetorMudou {
    /// o setor
    pub setor_id: i64,
}

impl Evento for SetorMudou {
    const NOME: &'static str = "setor mudou";
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_iguais_e_cnae() {
        assert_eq!(
            chave_nome("  Plano de  Rigging "),
            chave_nome("plano de rigging")
        );
        assert_eq!(chave_nome("Inspeção NR-13"), chave_nome("inspecao nr 13"));
        assert_ne!(chave_nome("NR-13"), chave_nome("NR-12"));
        assert_eq!(
            limpar_nome("  Construtoras   de  BH "),
            "Construtoras de BH"
        );
        assert_eq!(ler_cnae("4120-4/00"), Some(4120400));
        assert_eq!(ler_cnae("4120400 construção de edifícios"), Some(4120400));
        assert_eq!(ler_cnae("0111-3/01"), Some(111301));
        assert_eq!(ler_cnae("4120"), None);
        assert_eq!(formatar_cnae(111301), "0111-3/01");
        assert_eq!(
            separar_palavras(Some("construtora, incorporadora;; ab, ")),
            vec!["construtora", "incorporadora"]
        );
    }
}
