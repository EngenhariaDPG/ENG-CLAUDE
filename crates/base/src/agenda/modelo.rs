//! Modelo da agenda: a tarefa, os tipos, o que a tela manda e as regras sem banco.

use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::evento::Evento;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json;
use sqlx::FromRow;
use std::collections::BTreeMap;
use ts_rs::TS;

enum_texto!(
    /// Situação da tarefa.
    EstadoTarefa {
        Pendente => "pendente",
        Concluida => "concluida",
        Descartada => "descartada",
    }
);

/// Tipos de tarefa e seus rótulos.
pub const TIPOS: &[(&str, &str)] = &[
    ("manual", "Tarefa"),
    ("followup_proposta", "Follow-up de proposta"),
    ("proposta_vencida", "Proposta vencida"),
    ("inicio_venda", "Preparar o início"),
    ("emitir_art", "Emitir ART"),
    ("emitir_nota", "Emitir nota fiscal"),
    ("cobranca", "Cobrança"),
    ("renovacao", "Renovação"),
    ("proximo_servico", "Próximo serviço"),
    ("pedir_indicacao", "Pedir indicação"),
    ("agradecer_parceiro", "Agradecer a indicação"),
    ("primeiro_contato", "Primeiro contato (campanha)"),
    ("responder_procura", "Responder cliente"),
    ("responder_entrada", "Responder contato que chegou"),
    ("proxima_atividade", "Próxima atividade"),
    ("retorno_lead", "Retorno combinado"),
    ("followup_lead", "Toque da cadência"),
    ("ligar_lead", "Ligar para o lead"),
    ("responder_email", "Responder e-mail"),
    ("lead_interessado", "Lead interessado"),
    ("decidir_piloto", "Decidir piloto"),
    ("revisao_comercial", "Revisão comercial"),
    ("questionario_uso", "Questionário de uso"),
    ("renovar_contrato", "Renovar contrato"),
    ("contrato_vencido", "Contrato vencido"),
    ("reajuste_contrato", "Reajuste de contrato"),
    ("obrigacao", "Obrigação do escritório"),
];

/// O rótulo de um tipo de tarefa ("followup_proposta" → "Follow-up de proposta").
pub fn rotulo_tipo(t: &str) -> &'static str {
    TIPOS
        .iter()
        .find(|(k, _)| *k == t)
        .map(|(_, r)| *r)
        .unwrap_or("Tarefa")
}

/// Hoje (no fuso do escritório).
pub fn hoje() -> NaiveDate {
    eng_sistema::db::hoje()
}

/// Uma tarefa da agenda, como as telas a veem.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Tarefa {
    /// Identificador no banco.
    pub id: i64,
    /// Tipo da tarefa (`followup_lead`, `cobrar_titulo`, `manual`…): diz de onde ela veio e como se resolve.
    pub tipo: String,
    /// O que fazer, numa linha.
    pub titulo: String,
    /// Detalhes para fazer a tarefa.
    pub descricao: Option<String>,
    /// Dia em que a tarefa vence.
    pub data: NaiveDate,
    /// Prioridade (maior = mais urgente).
    pub prioridade: i16,
    /// Pendente, concluída, adiada ou descartada.
    pub estado: String,
    /// Tipo do registro que gerou a tarefa (`lead`, `titulo`, `proposta`…); `manual` quando o engenheiro criou.
    pub origem_tipo: String,
    /// Origem (id).
    pub origem_id: Option<i64>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Nome da empresa (para mostrar).
    pub empresa_nome: Option<String>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Código da oportunidade (para mostrar).
    pub oportunidade_codigo: Option<String>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Dados extras da origem que a tela usa (ex.: a mensagem pronta do follow-up)
    #[ts(as = "Option<Value>")]
    pub contexto: Option<Json<Value>>,
    /// O que aconteceu, anotado ao concluir.
    pub resultado: Option<String>,
    /// Quantas vezes foi adiada.
    pub adiamentos: i32,
    /// Quem criou: `sistema` (varredura da agenda) ou `engenheiro`
    pub criado_por: String,
    /// Quando foi concluída.
    pub concluida_em: Option<NaiveDateTime>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
}

impl Tarefa {
    /// Só tarefa pendente pode ser concluída, adiada ou descartada.
    pub fn exigir_pendente(&self) -> Resultado<()> {
        if self.estado != EstadoTarefa::Pendente.as_str() {
            return Err(Erro::Regra(format!("Tarefa já está {}", self.estado)));
        }
        Ok(())
    }
}

/// Tarefa a criar (pelo sistema ou pelo engenheiro).
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(default)]
pub struct NovaTarefa {
    /// Tipo da tarefa (ver [`Tarefa::tipo`])
    pub tipo: String,
    /// O que fazer, numa linha.
    pub titulo: String,
    /// Detalhes para fazer a tarefa.
    pub descricao: Option<String>,
    /// Dia em que a tarefa vence.
    pub data: NaiveDate,
    /// 1 = urgente, 2 = normal, 3 = baixa.
    pub prioridade: i16,
    /// Tipo do registro que gerou a tarefa.
    pub origem_tipo: String,
    /// Origem (id).
    pub origem_id: Option<i64>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Dados extras da origem que a tela usa.
    pub contexto: Option<Value>,
    /// Evita duplicar a mesma tarefa automática.
    pub chave_unica: Option<String>,
    /// "sistema" ou "engenheiro".
    pub criado_por: String,
}

impl Default for NovaTarefa {
    fn default() -> Self {
        NovaTarefa {
            tipo: "manual".into(),
            titulo: String::new(),
            descricao: None,
            data: hoje(),
            prioridade: 2,
            origem_tipo: "manual".into(),
            origem_id: None,
            empresa_id: None,
            oportunidade_id: None,
            lead_id: None,
            contexto: None,
            chave_unica: None,
            criado_por: "sistema".into(),
        }
    }
}

/// O que a tela manda para criar ou editar uma tarefa.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosTarefa {
    /// O que fazer, numa linha.
    #[ts(optional = nullable, as = "Option<String>")]
    pub titulo: String,
    /// Detalhes.
    pub descricao: Option<String>,
    /// Dia em que vence (vazio = hoje)
    pub data: Option<NaiveDate>,
    /// Prioridade (maior = mais urgente).
    pub prioridade: Option<i16>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
}

impl DadosTarefa {
    /// Prioridade 1 (urgente), 2 (normal, o padrão) ou 3 (baixa).
    pub fn prioridade(&self) -> Resultado<i16> {
        let p = self.prioridade.unwrap_or(2);
        if !(1..=3).contains(&p) {
            return Err(Erro::validacao(
                "prioridade",
                "Prioridade 1 (urgente), 2 ou 3",
            ));
        }
        Ok(p)
    }
}

/// Filtro da lista de tarefas.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroTarefa {
    /// Só as tarefas neste estado.
    pub estado: Option<EstadoTarefa>,
    /// Só as tarefas deste tipo.
    pub tipo: Option<String>,
    /// A partir desta data.
    pub de: Option<NaiveDate>,
    /// Até esta data.
    pub ate: Option<NaiveDate>,
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Máximo de linhas.
    pub limite: Option<i64>,
}

/// A tela "hoje" da agenda.
#[derive(Debug, Clone, Serialize, TS)]
pub struct AgendaHoje {
    /// A data de hoje (do servidor)
    pub hoje: NaiveDate,
    /// Hoje é dia útil?
    pub dia_util: bool,
    /// Pendentes com data passada.
    pub atrasadas: Vec<Tarefa>,
    /// Pendentes para hoje.
    pub de_hoje: Vec<Tarefa>,
    /// Pendentes dos próximos dias.
    pub proximas: Vec<Tarefa>,
    /// Quantas foram concluídas hoje.
    pub concluidas_hoje: i64,
    /// Frases curtas do resumo do dia.
    pub resumo: Vec<String>,
}

/// Separa as pendentes em atrasadas, de hoje (por prioridade) e próximas.
pub fn separar(pendentes: Vec<Tarefa>, h: NaiveDate) -> (Vec<Tarefa>, Vec<Tarefa>, Vec<Tarefa>) {
    let mut atrasadas = vec![];
    let mut de_hoje = vec![];
    let mut proximas = vec![];
    for t in pendentes {
        if t.data < h {
            atrasadas.push(t);
        } else if t.data == h {
            de_hoje.push(t);
        } else {
            proximas.push(t);
        }
    }
    de_hoje.sort_by_key(|t| (t.prioridade, t.id));
    (atrasadas, de_hoje, proximas)
}

/// A frase do resumo do dia sobre as tarefas ("3 tarefa(s) para hoje (1 atrasada(s)): …").
pub fn resumo_das_tarefas(atrasadas: &[Tarefa], de_hoje: &[Tarefa]) -> String {
    if atrasadas.is_empty() && de_hoje.is_empty() {
        return "Nada pendente para hoje.".to_string();
    }
    let mut por_tipo: BTreeMap<&str, usize> = BTreeMap::new();
    for t in atrasadas.iter().chain(de_hoje.iter()) {
        *por_tipo.entry(rotulo_tipo(&t.tipo)).or_default() += 1;
    }
    let partes: Vec<String> = por_tipo
        .iter()
        .map(|(k, v)| format!("{v} {}", k.to_lowercase()))
        .collect();
    format!(
        "{} tarefa(s) para hoje{}: {}.",
        atrasadas.len() + de_hoje.len(),
        if atrasadas.is_empty() {
            String::new()
        } else {
            format!(" ({} atrasada(s))", atrasadas.len())
        },
        partes.join(", ")
    )
}

/// Uma tarefa foi concluída (avisado por `concluir`, na mesma transação). O CRM registra a
/// atividade na história da empresa; as obrigações marcam a ocorrência como feita.
#[derive(Debug, Clone)]
pub struct TarefaConcluida {
    /// a tarefa
    pub tarefa_id: i64,
    /// o tipo da tarefa (`obrigacao`, `followup_proposta`…)
    pub tipo: String,
    /// o registro que originou a tarefa (a ocorrência da obrigação, a proposta…)
    pub origem_id: Option<i64>,
    /// a empresa ligada à tarefa
    pub empresa_id: Option<i64>,
    /// a oportunidade ligada à tarefa
    pub oportunidade_id: Option<i64>,
    /// título da tarefa com o resultado ("Ligar para… — fechou")
    pub descricao: String,
}

impl Evento for TarefaConcluida {
    const NOME: &'static str = "tarefa concluída";
}
