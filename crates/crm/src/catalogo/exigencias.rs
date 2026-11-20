//! Tabela de obrigações (ADR 0028): regras "atividade (CNAE) → exigência legal → tema", que você
//! edita no Eng. O Raio-X aplica as regras ao CNAE principal e aos secundários da empresa; cada
//! regra que casa vira uma evidência e, pelo tema, aponta para os serviços do catálogo que atendem
//! (ou mostra que nenhum atende). O grau de risco oficial da NR-4 vem de [`super::nr4`], não daqui.
//!
//! A regra casa pelo começo do CNAE de 7 dígitos: `41` pega toda a divisão 41 (construção de
//! edifícios), `4322302` só aquela subclasse. Nada é apagado (arquivar) e toda gravação é auditada.

pub use super::repositorio::Exigencias;
use super::temas;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Repositorio;
use eng_sistema::db::Db;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

/// Uma regra da tabela de obrigações.
#[derive(Debug, Clone, Serialize, FromRow, TS, PartialEq)]
#[ts(rename = "ExigenciaCnae")]
pub struct Exigencia {
    /// Identificador.
    pub id: i64,
    /// Começo do CNAE (2 a 7 dígitos).
    pub cnae_prefixo: String,
    /// Tema do vocabulário do Raio-X que a exigência indica.
    pub tema: String,
    /// O que a empresa é obrigada a ter ou fazer.
    pub exigencia: String,
    /// Norma ou lei.
    pub norma: Option<String>,
    /// Arquivada em (nada é apagado).
    pub arquivado_em: Option<chrono::NaiveDateTime>,
    /// O serviço do catálogo do Eng ERP que atende, pelo código lá (2.44, F5-R03). Vazio: vale o
    /// tema, como antes (e sempre, sem o ERP).
    #[sqlx(default)]
    pub servico_codigo_erp: Option<String>,
}

/// Os dados de uma regra para gravar.
#[derive(Debug, Clone, Deserialize, TS, Default)]
#[ts(rename = "DadosExigencia")]
pub struct DadosExigencia {
    /// Começo do CNAE (2 a 7 dígitos; pontos, traço e barra são ignorados).
    pub cnae_prefixo: String,
    /// Código do tema.
    pub tema: String,
    /// O que a empresa é obrigada a ter ou fazer.
    pub exigencia: String,
    /// Norma ou lei.
    #[ts(optional = nullable)]
    pub norma: Option<String>,
    /// O serviço do Eng ERP que atende, pelo código lá (2.44, F5-R03).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub servico_codigo_erp: Option<String>,
}

/// Uma regra que casou com um CNAE da empresa.
#[derive(Debug, Clone, PartialEq)]
pub struct Aplicada<'a> {
    /// A regra.
    pub regra: &'a Exigencia,
    /// O CNAE da empresa (7 dígitos).
    pub cnae: i32,
    /// É o CNAE principal.
    pub principal: bool,
}

/// Confere os dados: CNAE com 2 a 7 dígitos, tema do vocabulário, exigência escrita.
pub fn conferir(d: &DadosExigencia) -> Resultado<DadosExigencia> {
    let prefixo = eng_plataforma::texto::so_digitos(&d.cnae_prefixo);
    if !(2..=7).contains(&prefixo.len()) {
        return Err(Erro::validacao(
            "cnae_prefixo",
            "Informe de 2 a 7 dígitos do CNAE (ex.: 41 para toda a construção, 4322302 para uma subclasse)",
        ));
    }
    if temas::tema(d.tema.trim()).is_none() {
        return Err(Erro::validacao("tema", "Escolha uma necessidade da lista"));
    }
    let exigencia: String = d.exigencia.split_whitespace().collect::<Vec<_>>().join(" ");
    if exigencia.chars().count() < 5 {
        return Err(Erro::validacao(
            "exigencia",
            "Escreva o que a empresa é obrigada a ter ou fazer",
        ));
    }
    Ok(DadosExigencia {
        cnae_prefixo: prefixo,
        tema: d.tema.trim().to_string(),
        exigencia: exigencia.chars().take(300).collect(),
        norma: d
            .norma
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(|n| n.chars().take(80).collect()),
        servico_codigo_erp: d
            .servico_codigo_erp
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(|c| c.chars().take(30).collect()),
    })
}

/// Cria ou edita uma regra (auditado na mesma transação).
pub async fn salvar(db: &Db, id: Option<i64>, d: DadosExigencia) -> Resultado<Exigencia> {
    let d = conferir(&d)?;
    let mut tx = db.begin().await?;
    let (id, acao) = match id {
        None => (Exigencias::inserir(&mut tx, &d).await?, "criar"),
        Some(id) => {
            Exigencias::travar(&mut tx, id).await?;
            Exigencias::atualizar(&mut tx, id, &d).await?;
            (id, "editar")
        }
    };
    let x = Exigencias::travar(&mut tx, id).await?;
    auditar(&mut tx, "exigencia_cnae", id, acao, None::<&()>, Some(&x)).await?;
    tx.commit().await?;
    Ok(x)
}

/// As regras ativas.
pub async fn listar(db: &Db, incluir_arquivadas: bool) -> Resultado<Vec<Exigencia>> {
    Exigencias::listar(db, incluir_arquivadas).await
}

/// Arquiva a regra (continua guardada).
pub async fn arquivar(db: &Db, id: i64) -> Resultado<()> {
    Exigencias::arquivar(db, id).await
}

/// O CNAE com 7 dígitos (zeros à esquerda), como as regras comparam.
pub fn cnae_texto(cnae: i32) -> String {
    format!("{cnae:07}")
}

/// As regras ativas que casam com os CNAEs (principal primeiro). Um mesmo tema entra uma vez
/// por CNAE; a regra mais específica (prefixo mais longo) ganha.
pub fn aplicar<'a>(
    regras: &'a [Exigencia],
    principal: Option<i32>,
    secundarios: &[i32],
) -> Vec<Aplicada<'a>> {
    let cnaes = principal.into_iter().map(|c| (c, true)).chain(
        secundarios
            .iter()
            .filter(|c| Some(**c) != principal)
            .map(|c| (*c, false)),
    );
    let mut v: Vec<Aplicada<'a>> = Vec::new();
    for (cnae, principal) in cnaes {
        let texto = cnae_texto(cnae);
        let mut casam: Vec<&Exigencia> = regras
            .iter()
            .filter(|r| r.arquivado_em.is_none() && texto.starts_with(&r.cnae_prefixo))
            .collect();
        casam.sort_by_key(|r| std::cmp::Reverse(r.cnae_prefixo.len()));
        for r in casam {
            // o tema já veio de outro CNAE da empresa (ou de uma regra mais específica)
            if v.iter().any(|a| a.regra.tema == r.tema) {
                continue;
            }
            v.push(Aplicada {
                regra: r,
                cnae,
                principal,
            });
        }
    }
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    fn regra(id: i64, prefixo: &str, tema: &str) -> Exigencia {
        Exigencia {
            id,
            cnae_prefixo: prefixo.into(),
            tema: tema.into(),
            exigencia: "x".into(),
            norma: None,
            arquivado_em: None,
            servico_codigo_erp: None,
        }
    }

    #[test]
    fn casa_pelo_comeco_do_cnae_e_o_mais_especifico_ganha() {
        let mut regras = vec![
            regra(1, "43", "obras"),
            regra(2, "43", "trabalho_altura"),
            regra(3, "4321", "eletricidade"),
            regra(4, "4322302", "climatizacao"),
            regra(5, "05", "maquinas"),
            regra(6, "4321", "obras"),
        ];
        // 4321-5/00 instalações elétricas: as do 43 e as do 4321 (a do 4321 ganha em "obras")
        let a = aplicar(&regras, Some(4321500), &[]);
        let ids: Vec<i64> = a.iter().map(|x| x.regra.id).collect();
        assert_eq!(ids, vec![3, 6, 2]);
        // secundário com zero à esquerda (05.00-3) e o tema repetido não entra de novo
        let a = aplicar(&regras, Some(4322302), &[500301, 4322302]);
        let temas: Vec<(&str, bool)> = a
            .iter()
            .map(|x| (x.regra.tema.as_str(), x.principal))
            .collect();
        assert_eq!(
            temas,
            vec![
                ("climatizacao", true),
                ("obras", true),
                ("trabalho_altura", true),
                ("maquinas", false)
            ]
        );
        regras[4].arquivado_em = Some(chrono::NaiveDateTime::default());
        assert!(
            aplicar(&regras, None, &[500301]).is_empty(),
            "arquivada não vale"
        );
    }

    #[test]
    fn confere_os_dados() {
        let d = DadosExigencia {
            cnae_prefixo: "43.22-3/02".into(),
            tema: "climatizacao".into(),
            exigencia: "  Responsável   técnico  do PMOC ".into(),
            norma: Some(" ".into()),
            servico_codigo_erp: Some(" SRV-001 ".into()),
        };
        let c = conferir(&d).unwrap();
        assert_eq!(c.cnae_prefixo, "4322302");
        assert_eq!(c.exigencia, "Responsável técnico do PMOC");
        // o código do serviço do ERP sem espaços (F5-R03)
        assert_eq!(c.servico_codigo_erp.as_deref(), Some("SRV-001"));
        assert_eq!(c.norma, None);
        assert!(conferir(&DadosExigencia {
            cnae_prefixo: "4".into(),
            ..d.clone()
        })
        .is_err());
        assert!(conferir(&DadosExigencia {
            tema: "x".into(),
            ..d
        })
        .is_err());
    }
}
