//! Persona (ADR 0038, 2.36): para quem a campanha fala — o cargo, a empresa, as dores, o que ganha
//! resolvendo, as objeções e como falar com ela. A IA usa a persona da campanha nas mensagens e o
//! roteiro de ligação a usa na abertura, nos motivos e nas objeções.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo e serviço | este arquivo | a persona, conferir, salvar, listar, arquivar, o texto para a IA |
//! | repositório | [`repositorio`] | todo o SQL ([`Personas`]) |

pub mod repositorio;

pub use repositorio::Personas;

use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Repositorio;
use eng_sistema::db::{self, auditar, obrigatorio, Db};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

enum_texto!(
    /// O canal em que a persona costuma responder.
    CanalPersona {
        Whatsapp => "whatsapp",
        Email => "email",
        Ligacao => "ligacao",
        Visita => "visita",
    }
);

/// Uma persona.
#[derive(Debug, Clone, Serialize, FromRow, TS, PartialEq)]
pub struct Persona {
    /// Identificador no banco.
    pub id: i64,
    /// Nome curto ("Gestor de manutenção da indústria").
    pub nome: String,
    /// Cargo de quem decide ou influencia.
    pub cargo: Option<String>,
    /// Que empresa é (ramo, porte, região).
    pub empresa: Option<String>,
    /// Dores: o que a pressiona (uma por linha).
    pub dores: Option<String>,
    /// O que ganha resolvendo (uma por linha).
    pub ganhos: Option<String>,
    /// Objeções comuns, "objeção: resposta" (uma por linha).
    pub objecoes: Option<String>,
    /// Como falar com ela (tom, palavras, o que evitar).
    pub como_falar: Option<String>,
    /// Canal em que costuma responder.
    #[ts(as = "Option<CanalPersona>")]
    pub canal_preferido: Option<String>,
    /// Campanhas ativas com esta persona.
    pub campanhas: i64,
    /// Arquivada em (nada é apagado).
    pub arquivado_em: Option<NaiveDateTime>,
}

/// O que a tela manda para criar ou editar uma persona.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosPersona {
    /// Nome curto.
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// Cargo.
    pub cargo: Option<String>,
    /// Que empresa é.
    pub empresa: Option<String>,
    /// Dores (uma por linha).
    pub dores: Option<String>,
    /// Ganhos (um por linha).
    pub ganhos: Option<String>,
    /// Objeções ("objeção: resposta", uma por linha).
    pub objecoes: Option<String>,
    /// Como falar com ela.
    pub como_falar: Option<String>,
    /// Canal preferido.
    pub canal_preferido: Option<CanalPersona>,
}

fn limpo(s: &Option<String>, max: usize) -> Option<String> {
    db::opcional(s).map(|x| x.chars().take(max).collect())
}

impl DadosPersona {
    /// Confere: nome obrigatório e ao menos uma dor (a persona existe para dizer o que a pressiona).
    pub fn conferir(&self) -> Resultado<DadosPersona> {
        let nome = obrigatorio("nome", "Nome", &self.nome)?;
        let dores = limpo(&self.dores, 2000);
        if dores.is_none() {
            return Err(Erro::validacao(
                "dores",
                "Escreva ao menos uma dor (o que pressiona essa pessoa)",
            ));
        }
        Ok(DadosPersona {
            nome: nome.chars().take(100).collect(),
            cargo: limpo(&self.cargo, 150),
            empresa: limpo(&self.empresa, 300),
            dores,
            ganhos: limpo(&self.ganhos, 2000),
            objecoes: limpo(&self.objecoes, 3000),
            como_falar: limpo(&self.como_falar, 1000),
            canal_preferido: self.canal_preferido,
        })
    }
}

/// As linhas não vazias de um campo (sem marcadores "-", "•" ou "*" no começo).
pub fn linhas(s: Option<&str>) -> Vec<String> {
    s.unwrap_or("")
        .lines()
        .map(|l| l.trim().trim_start_matches(['-', '•', '*']).trim())
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

impl Persona {
    /// As objeções da persona: "objeção: resposta" (ou "objeção — resposta"); sem resposta, a
    /// resposta fica vazia.
    pub fn objecoes(&self) -> Vec<(String, String)> {
        linhas(self.objecoes.as_deref())
            .into_iter()
            .map(|l| {
                let par = l
                    .split_once(" — ")
                    .or_else(|| l.split_once(" - "))
                    .or_else(|| l.split_once(':'));
                match par {
                    Some((o, r)) => (o.trim().trim_matches('"').to_string(), r.trim().to_string()),
                    None => (l.trim_matches('"').to_string(), String::new()),
                }
            })
            .collect()
    }

    /// A persona em texto, para o pedido à IA (só o que foi preenchido).
    pub fn texto_para_ia(&self) -> String {
        let mut t = format!("PARA QUEM ESCREVEMOS (persona): {}", self.nome);
        let mut campo = |rotulo: &str, v: Option<&str>| {
            let l = linhas(v);
            if !l.is_empty() {
                t.push_str(&format!("\n{rotulo}: {}", l.join("; ")));
            }
        };
        campo("Cargo", self.cargo.as_deref());
        campo("Empresa", self.empresa.as_deref());
        campo("Dores", self.dores.as_deref());
        campo("O que ganha resolvendo", self.ganhos.as_deref());
        campo("Como falar com ela", self.como_falar.as_deref());
        let obj: Vec<String> = self.objecoes().into_iter().map(|(o, _)| o).collect();
        if !obj.is_empty() {
            t.push_str(&format!("\nObjeções comuns: {}", obj.join("; ")));
        }
        t
    }
}

/// As personas (ativas, ou também as arquivadas).
pub async fn listar(db: &Db, incluir_arquivadas: bool) -> Resultado<Vec<Persona>> {
    Personas::listar(db, incluir_arquivadas).await
}

/// A persona `id`.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Persona> {
    Personas::buscar(db, id).await
}

/// Cria ou edita a persona (auditado).
pub async fn salvar(db: &Db, id: Option<i64>, d: DadosPersona) -> Resultado<Persona> {
    let d = d.conferir()?;
    let mut tx = db.begin().await?;
    let (id, acao, antes) = match id {
        None => (Personas::inserir(&mut tx, &d).await?, "criar", None),
        Some(id) => {
            let antes = Personas::travar(&mut tx, id).await?;
            Personas::atualizar(&mut tx, id, &d).await?;
            (id, "editar", Some(antes))
        }
    };
    let p = Personas::travar(&mut tx, id).await?;
    auditar(&mut tx, "persona", id, acao, antes.as_ref(), Some(&p)).await?;
    tx.commit().await?;
    Ok(p)
}

/// Arquiva a persona (as campanhas que a usam continuam com ela).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    Personas::arquivar(db, id).await
}

#[cfg(test)]
mod testes {
    use super::*;

    fn p() -> Persona {
        Persona {
            id: 1,
            nome: "Gestor de manutenção".into(),
            cargo: Some("Gerente de manutenção".into()),
            empresa: Some("Indústria de alimentos, médio porte, Zona da Mata".into()),
            dores: Some("- Máquina parada\n- Fiscalização da NR-13\n\n".into()),
            ganhos: Some("Laudo em dia antes da visita do fiscal".into()),
            objecoes: Some("Já temos quem faz: pergunte quando venceu o último laudo\n\"Está caro\" — mostre o custo da parada\nAgora não".into()),
            como_falar: None,
            canal_preferido: Some("whatsapp".into()),
            campanhas: 0,
            arquivado_em: None,
        }
    }

    #[test]
    fn persona_para_a_ia_e_objecoes() {
        let t = p().texto_para_ia();
        assert!(t.starts_with("PARA QUEM ESCREVEMOS (persona): Gestor de manutenção"));
        assert!(t.contains("Dores: Máquina parada; Fiscalização da NR-13"));
        assert!(!t.contains("Como falar"));
        assert!(t.contains("Objeções comuns: Já temos quem faz; Está caro; Agora não"));
        let o = p().objecoes();
        assert_eq!(
            o[0],
            (
                "Já temos quem faz".into(),
                "pergunte quando venceu o último laudo".into()
            )
        );
        assert_eq!(
            o[1],
            ("Está caro".into(), "mostre o custo da parada".into())
        );
        assert_eq!(o[2].1, "");
    }

    #[test]
    fn confere_a_persona() {
        let d = DadosPersona {
            nome: "  Dono da construtora ".into(),
            dores: Some("Multa".into()),
            ..Default::default()
        };
        assert_eq!(d.conferir().unwrap().nome, "Dono da construtora");
        assert!(DadosPersona {
            dores: Some("  ".into()),
            ..d.clone()
        }
        .conferir()
        .is_err());
        assert!(DadosPersona {
            nome: " ".into(),
            ..d
        }
        .conferir()
        .is_err());
    }
}
