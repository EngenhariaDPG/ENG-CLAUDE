//! Parceiros (ADR 0033, fase 4 do Eng como apoiador de vendas): quem indica clientes — instaladores
//! de ar-condicionado, locadoras, contadores, técnicos de segurança, arquitetos, clientes. A
//! oportunidade guarda o parceiro que indicou; daí saem os números de cada um (indicações, vendas,
//! valor, comissão) e a tarefa de agradecer quando a indicação vira venda.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo e serviço | este arquivo | o parceiro, os tipos, conferir, salvar, listar, arquivar |
//! | repositório | [`repositorio`] | todo o SQL ([`Parceiros`]) |

pub mod repositorio;

pub use repositorio::Parceiros;

use chrono::NaiveDateTime;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Repositorio;
use eng_sistema::db::{self, auditar, obrigatorio, Db};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

enum_texto!(
    /// Que tipo de parceiro é.
    TipoParceiro {
        Instalador => "instalador",
        Locadora => "locadora",
        Contador => "contador",
        TecnicoSeguranca => "tecnico_seguranca",
        Arquiteto => "arquiteto",
        Construtora => "construtora",
        Cliente => "cliente",
        Sebrae => "sebrae",
        Outro => "outro",
    }
);

/// Um parceiro com os números das indicações.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Parceiro {
    /// Identificador no banco.
    pub id: i64,
    /// Nome (pessoa ou empresa).
    pub nome: String,
    /// Tipo.
    #[ts(as = "TipoParceiro")]
    pub tipo: String,
    /// Empresa cadastrada (id), se for uma.
    pub empresa_id: Option<i64>,
    /// Pessoa de contato.
    pub contato: Option<String>,
    /// Telefone ou WhatsApp.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// Comissão combinada (% do valor vendido).
    #[ts(type = "string | null")]
    pub comissao_pct: Option<Decimal>,
    /// Observações.
    pub obs: Option<String>,
    /// Oportunidades que ele indicou.
    pub indicacoes: i64,
    /// Destas, as abertas.
    pub abertas: i64,
    /// Destas, as vendas fechadas.
    pub ganhas: i64,
    /// Valor vendido pelas indicações.
    #[ts(type = "string")]
    pub valor_ganho: Decimal,
    /// Última indicação.
    pub ultima_indicacao: Option<NaiveDateTime>,
    /// Arquivado em (nada é apagado).
    pub arquivado_em: Option<NaiveDateTime>,
}

impl Parceiro {
    /// A comissão devida pelas vendas (valor × %).
    pub fn comissao(&self) -> Decimal {
        self.comissao_pct
            .map(|p| (self.valor_ganho * p / Decimal::from(100)).round_dp(2))
            .unwrap_or_default()
    }
}

/// O que a tela manda para criar ou editar um parceiro.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosParceiro {
    /// Nome.
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// Tipo.
    pub tipo: Option<TipoParceiro>,
    /// Empresa cadastrada.
    pub empresa_id: Option<i64>,
    /// Pessoa de contato.
    pub contato: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// Comissão (% do valor vendido).
    #[ts(type = "string | null")]
    pub comissao_pct: Option<Decimal>,
    /// Observações.
    pub obs: Option<String>,
}

impl DadosParceiro {
    /// Confere: nome e tipo obrigatórios, telefone com DDD, e-mail com @, comissão de 0 a 50%.
    pub fn conferir(&self) -> Resultado<DadosParceiro> {
        let nome = obrigatorio("nome", "Nome", &self.nome)?;
        let tipo = self
            .tipo
            .ok_or_else(|| Erro::validacao("tipo", "Escolha o tipo de parceiro"))?;
        let telefone = self
            .telefone
            .as_deref()
            .map(eng_plataforma::texto::so_digitos)
            .filter(|t| !t.is_empty());
        if telefone
            .as_deref()
            .is_some_and(|t| !(10..=11).contains(&t.len()))
        {
            return Err(Erro::validacao(
                "telefone",
                "Telefone com DDD (10 ou 11 dígitos)",
            ));
        }
        let email = db::validar_email(&self.email)?;
        if self
            .comissao_pct
            .is_some_and(|c| c < Decimal::ZERO || c > Decimal::from(50))
        {
            return Err(Erro::validacao("comissao_pct", "Comissão de 0% a 50%"));
        }
        Ok(DadosParceiro {
            nome: nome.chars().take(150).collect(),
            tipo: Some(tipo),
            empresa_id: self.empresa_id,
            contato: db::opcional(&self.contato),
            telefone,
            email,
            cidade: db::opcional(&self.cidade),
            comissao_pct: self.comissao_pct,
            obs: db::opcional(&self.obs),
        })
    }
}

/// Os parceiros com os números (ativos, ou também os arquivados).
pub async fn listar(db: &Db, incluir_arquivados: bool) -> Resultado<Vec<Parceiro>> {
    Parceiros::listar(db, incluir_arquivados).await
}

/// Cria ou edita o parceiro (auditado).
pub async fn salvar(db: &Db, id: Option<i64>, d: DadosParceiro) -> Resultado<Parceiro> {
    let d = d.conferir()?;
    if let Some(e) = d.empresa_id {
        eng_base::empresa::empresa_buscar(db, e).await?;
    }
    let mut tx = db.begin().await?;
    let (id, acao) = match id {
        None => (Parceiros::inserir(&mut tx, &d).await?, "criar"),
        Some(id) => {
            Parceiros::travar(&mut tx, id).await?;
            Parceiros::atualizar(&mut tx, id, &d).await?;
            (id, "editar")
        }
    };
    let p = Parceiros::travar(&mut tx, id).await?;
    auditar(&mut tx, "parceiro", id, acao, None::<&()>, Some(&p)).await?;
    tx.commit().await?;
    Ok(p)
}

/// O parceiro `id`.
pub async fn buscar(db: &Db, id: i64) -> Resultado<Parceiro> {
    Parceiros::buscar(db, id).await
}

/// Arquiva o parceiro (as indicações continuam ligadas a ele).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    Parceiros::arquivar(db, id).await
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn confere_o_parceiro() {
        let d = DadosParceiro {
            nome: "  Refrigeração Mantiqueira ".into(),
            tipo: Some(TipoParceiro::Instalador),
            telefone: Some("(32) 99999-1111".into()),
            comissao_pct: Some(Decimal::from(10)),
            ..Default::default()
        };
        let c = d.conferir().unwrap();
        assert_eq!(c.nome, "Refrigeração Mantiqueira");
        assert_eq!(c.telefone.as_deref(), Some("32999991111"));
        assert!(DadosParceiro {
            comissao_pct: Some(Decimal::from(60)),
            ..d.clone()
        }
        .conferir()
        .is_err());
        assert!(DadosParceiro { tipo: None, ..d }.conferir().is_err());
    }
}
