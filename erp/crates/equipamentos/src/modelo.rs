//! As fichas que a tela edita e as conferências: o tipo de equipamento com os campos próprios e o
//! checklist modelo (F8-R09), o equipamento (F8-R01), a obra (F8-R01), a ida para uma obra (F8-R02) e os
//! ajustes das inspeções (F8-R09). Sem banco: só regras.

use crate::periodicidade::Periodicidade;
use chrono::NaiveDate;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use ts_rs::TS;

enum_texto! {
    /// O que um campo próprio do tipo guarda.
    TipoCampo {
        /// Um texto livre.
        Texto => "texto",
        /// Um número (vírgula ou ponto).
        Numero => "numero",
        /// Uma data (AAAA-MM-DD).
        Data => "data",
        /// Uma das opções do campo.
        Escolha => "escolha",
    }
}

/// Um campo próprio de um tipo de equipamento ("Altura da torre", "Cabine").
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct CampoTipo {
    /// Identificador do campo dentro do tipo (os valores do equipamento usam ele).
    pub id: String,
    /// O nome na tela.
    pub rotulo: String,
    /// Texto, número, data ou escolha.
    pub tipo: TipoCampo,
    /// As opções (só na escolha).
    #[serde(default)]
    pub opcoes: Vec<String>,
}

pub use eng_erp_inspecao_base::checklist::ItemChecklist;

/// A ficha do tipo de equipamento.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosTipo {
    /// O nome ("Elevador cremalheira", "Balancim", "Grua").
    pub nome: String,
    /// Os campos próprios.
    pub campos: Vec<CampoTipo>,
    /// O checklist modelo: a primeira inspeção de um equipamento começa por ele.
    pub checklist: Vec<ItemChecklist>,
    /// A periodicidade padrão dos equipamentos deste tipo.
    pub periodicidade: Periodicidade,
    /// O modelo de checklist (F11-R02): a inspeção nova começa pelas perguntas dele e o relatório sai pelos blocos
    /// dele. Vazio = o checklist acima.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub modelo_id: Option<i64>,
}

/// A ficha do equipamento.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosEquipamento {
    /// O dono: o cliente (a locadora).
    pub parceiro_id: i64,
    /// O tipo.
    pub tipo_id: i64,
    /// Como o RT chama o equipamento ("Elevador 3").
    pub identificacao: String,
    /// Fabricante.
    pub fabricante: Option<String>,
    /// Modelo.
    pub modelo: Option<String>,
    /// Número de série.
    pub numero_serie: Option<String>,
    /// Capacidade ("1.500 kg", "20 pessoas").
    pub capacidade: Option<String>,
    /// Os valores dos campos do tipo (id do campo → valor em texto).
    #[serde(default)]
    pub campos: BTreeMap<String, String>,
    /// Observações.
    pub observacoes: Option<String>,
}

/// A ficha da obra.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosObra {
    /// O nome ("Residencial Exemplo, torre B").
    pub nome: String,
    /// Rua e número.
    pub endereco: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// A construtora que alugou o equipamento.
    pub construtora: Option<String>,
    /// O contato no canteiro.
    pub contato_nome: Option<String>,
    /// O telefone do contato.
    pub contato_telefone: Option<String>,
    /// Observações.
    pub observacoes: Option<String>,
    /// O número do Cadastro Nacional de Obras (CNO) da Receita, 12 algarismos (F9-R01). Com ele, o ERP confere
    /// a situação da obra no CNO (F9-R02). Vazio no JSON antigo do celular.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub cno: Option<String>,
    /// A latitude do ponto do GPS (fase 15, F15-R03), em graus; vazio no JSON antigo.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub latitude: Option<f64>,
    /// A longitude do ponto do GPS, em graus.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub longitude: Option<f64>,
    /// O relatório que vai para a obra traz só a parte dela (F18-R04); sem nada, o relatório completo.
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub relatorio_so_da_obra: bool,
}

/// Levar o equipamento a uma obra (fecha a obra anterior, se houver).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct IdaParaObra {
    /// A obra.
    pub obra_id: i64,
    /// Quando o equipamento chegou (vazio = a liberação inicial).
    #[ts(optional = nullable)]
    pub entrada: Option<NaiveDate>,
    /// Quando o RT liberou o equipamento na obra: a periodicidade conta daqui.
    pub liberacao_inicial: NaiveDate,
    /// A periodicidade (vazio = a padrão do tipo).
    #[ts(optional = nullable)]
    pub periodicidade: Option<Periodicidade>,
}

/// Os ajustes das inspeções.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, sqlx::FromRow)]
pub struct Ajustes {
    /// Quantos dias antes o Hoje e o sininho avisam (7 por padrão).
    pub aviso_dias: i32,
    /// O título do relatório.
    pub relatorio_titulo: String,
    /// O texto do rodapé do relatório.
    pub relatorio_rodape: Option<String>,
    /// O logotipo do relatório no cofre de arquivos.
    pub relatorio_logo: Option<String>,
}

/// Texto aparado e cortado; vazio vira nada.
pub(crate) fn limpo(t: &Option<String>, max: usize) -> Option<String> {
    t.as_deref()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(|x| x.chars().take(max).collect())
}

/// Texto obrigatório aparado e cortado; vazio é recusado com a mensagem.
fn obrigatorio(t: &str, max: usize, campo: &str, mensagem: &str) -> Resultado<String> {
    let t: String = t.trim().chars().take(max).collect();
    if t.is_empty() {
        return Err(Erro::validacao(campo, mensagem));
    }
    Ok(t)
}

/// Um identificador para o que veio sem: `prefixo` + o primeiro número livre.
fn id_livre(usados: &HashSet<String>, prefixo: &str) -> String {
    (1..)
        .map(|n| format!("{prefixo}{n}"))
        .find(|c| !usados.contains(c))
        .unwrap_or_default()
}

/// Confere o checklist: textos aparados, vazios fora, ids únicos (o que vem sem id ganha um) e cada pergunta pelo
/// formato (F11-R01; a regra fica em `inspecao-base`, igual no celular).
pub fn conferir_checklist(itens: Vec<ItemChecklist>) -> Resultado<Vec<ItemChecklist>> {
    eng_erp_inspecao_base::checklist::conferir_lista(itens)
}

/// Confere os campos próprios: rótulo, ids únicos, escolha com opções.
fn conferir_campos(campos: Vec<CampoTipo>) -> Resultado<Vec<CampoTipo>> {
    let mut usados = HashSet::new();
    let mut saida = Vec::new();
    for mut c in campos {
        c.rotulo = c.rotulo.trim().chars().take(80).collect();
        if c.rotulo.is_empty() {
            continue;
        }
        c.id = c.id.trim().chars().take(40).collect();
        if c.id.is_empty() || usados.contains(&c.id) {
            c.id = id_livre(&usados, "campo");
        }
        c.opcoes = c
            .opcoes
            .iter()
            .map(|o| o.trim().chars().take(80).collect::<String>())
            .filter(|o| !o.is_empty())
            .collect();
        if c.tipo == TipoCampo::Escolha && c.opcoes.is_empty() {
            return Err(Erro::validacao(
                "campos",
                format!("Dê as opções do campo \"{}\"", c.rotulo),
            ));
        }
        if c.tipo != TipoCampo::Escolha {
            c.opcoes.clear();
        }
        usados.insert(c.id.clone());
        saida.push(c);
    }
    Ok(saida)
}

/// Confere a ficha do tipo.
pub fn conferir_tipo(mut d: DadosTipo) -> Resultado<DadosTipo> {
    d.nome = obrigatorio(&d.nome, 120, "nome", "Dê um nome ao tipo")?;
    d.campos = conferir_campos(d.campos)?;
    d.checklist = conferir_checklist(d.checklist)?;
    d.periodicidade = d.periodicidade.conferir()?;
    Ok(d)
}

/// Confere um valor de campo pelo tipo do campo; devolve o valor como fica gravado.
fn conferir_valor(c: &CampoTipo, valor: &str) -> Resultado<String> {
    let erro = |m: &str| Erro::validacao("campos", format!("{}: {m}", c.rotulo));
    match c.tipo {
        TipoCampo::Texto => Ok(valor.chars().take(300).collect()),
        TipoCampo::Numero => {
            // "1.500,5" (com vírgula, o ponto é milhar) ou "1500.5": grava com ponto
            let n = if valor.contains(',') {
                valor.replace('.', "").replace(',', ".")
            } else {
                valor.to_string()
            };
            n.parse::<f64>()
                .map(|_| n.clone())
                .map_err(|_| erro("escreva um número"))
        }
        TipoCampo::Data => NaiveDate::parse_from_str(valor, "%Y-%m-%d")
            .map(|d| d.to_string())
            .map_err(|_| erro("escreva uma data")),
        TipoCampo::Escolha => c
            .opcoes
            .iter()
            .find(|o| o.as_str() == valor)
            .cloned()
            .ok_or_else(|| erro("escolha uma das opções")),
    }
}

/// Confere a ficha do equipamento com os campos do tipo dele (só os campos do tipo ficam).
pub fn conferir_equipamento(
    mut d: DadosEquipamento,
    campos: &[CampoTipo],
) -> Resultado<DadosEquipamento> {
    d.identificacao = obrigatorio(
        &d.identificacao,
        120,
        "identificacao",
        "Diga como chamar o equipamento",
    )?;
    d.fabricante = limpo(&d.fabricante, 120);
    d.modelo = limpo(&d.modelo, 120);
    d.numero_serie = limpo(&d.numero_serie, 80);
    d.capacidade = limpo(&d.capacidade, 80);
    d.observacoes = limpo(&d.observacoes, 5000);
    let mut valores = BTreeMap::new();
    for c in campos {
        if let Some(v) = d
            .campos
            .get(&c.id)
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
        {
            valores.insert(c.id.clone(), conferir_valor(c, v)?);
        }
    }
    d.campos = valores;
    Ok(d)
}

/// Confere a ficha da obra.
pub fn conferir_obra(mut d: DadosObra) -> Resultado<DadosObra> {
    d.nome = obrigatorio(&d.nome, 160, "nome", "Dê um nome à obra")?;
    d.endereco = limpo(&d.endereco, 300);
    d.cidade = limpo(&d.cidade, 120);
    d.uf = limpo(&d.uf, 2).map(|u| u.to_uppercase());
    d.construtora = limpo(&d.construtora, 160);
    d.contato_nome = limpo(&d.contato_nome, 120);
    d.contato_telefone = limpo(&d.contato_telefone, 40);
    d.observacoes = limpo(&d.observacoes, 5000);
    // F9-R01: 12 algarismos, com ou sem a máscara da Receita (00.000.00000/00)
    d.cno = match limpo(&d.cno, 40) {
        None => None,
        Some(t) => Some(
            eng_cno::numero(&t)
                .filter(|_| t.chars().filter(char::is_ascii_digit).count() == 12)
                .ok_or_else(|| {
                    Erro::validacao("cno", "O número do CNO tem 12 algarismos (00.000.00000/00)")
                })?,
        ),
    };
    // F15-R03: o ponto do GPS vale inteiro (os dois números, dentro do globo) ou some
    match (d.latitude, d.longitude) {
        (Some(la), Some(lo)) if (-90.0..=90.0).contains(&la) && (-180.0..=180.0).contains(&lo) => {}
        (None, None) => {}
        _ => return Err(Erro::validacao("latitude", "O ponto do GPS não está certo")),
    }
    Ok(d)
}

/// Confere a ida para a obra: a entrada (vazia = a liberação) não vem depois da liberação; sem
/// periodicidade, vale a `padrao` do tipo. Devolve a entrada e a periodicidade que ficam gravadas.
pub fn conferir_ida(
    ida: &IdaParaObra,
    padrao: Periodicidade,
) -> Resultado<(NaiveDate, Periodicidade)> {
    let entrada = ida.entrada.unwrap_or(ida.liberacao_inicial);
    if entrada > ida.liberacao_inicial {
        return Err(Erro::validacao(
            "liberacao_inicial",
            "A liberação inicial não pode ser antes da entrada na obra",
        ));
    }
    Ok((entrada, ida.periodicidade.unwrap_or(padrao).conferir()?))
}

/// Confere os ajustes: o aviso de 0 a 90 dias, o título obrigatório.
pub fn conferir_ajustes(mut a: Ajustes) -> Resultado<Ajustes> {
    if !(0..=90).contains(&a.aviso_dias) {
        return Err(Erro::validacao("aviso_dias", "O aviso vai de 0 a 90 dias"));
    }
    a.relatorio_titulo = obrigatorio(
        &a.relatorio_titulo,
        160,
        "relatorio_titulo",
        "Dê um título ao relatório",
    )?;
    a.relatorio_rodape = limpo(&a.relatorio_rodape, 2000);
    a.relatorio_logo = limpo(&a.relatorio_logo, 200);
    Ok(a)
}

#[cfg(test)]
#[path = "modelo_testes.rs"]
mod testes;
