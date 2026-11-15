//! Treino da IA de vendas (ADR 0038, 2.36): o **manual de vendas** do escritório (editável; o
//! padrão vem com o Eng) e o que a IA aprende com as **correções** que você faz nas mensagens que
//! ela escreveu. As mensagens novas levam o trecho do manual que vale para o canal e as últimas
//! correções como exemplo ("escreva como a versão corrigida"). Você vê e esquece o que ela aprendeu.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo e serviço | este arquivo | o manual, as correções, o texto para a IA |
//! | manual padrão | `manual_padrao.md` | o conteúdo que vem com o Eng |
//! | repositório | [`repositorio`] | todo o SQL ([`Correcoes`]) |

pub mod repositorio;

pub use repositorio::Correcoes;

use chrono::NaiveDateTime;
use eng_plataforma::erro::Resultado;
use eng_plataforma::texto::normalizar;
use eng_plataforma::{Repositorio, Tx};
use eng_sistema::db::{auditar, Db};
use eng_sistema::parametros;
use serde::Serialize;
use sqlx::FromRow;
use ts_rs::TS;

/// O manual de vendas que vem com o Eng.
pub const MANUAL_PADRAO: &str = include_str!("manual_padrao.md");
const CHAVE_MANUAL: &str = "manual_vendas";
/// Quantas correções vão como exemplo em cada mensagem.
pub const EXEMPLOS_POR_MENSAGEM: i64 = 3;

/// O manual de vendas na tela.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ManualVendas {
    /// O texto (markdown: seções com "## ").
    pub texto: String,
    /// É o padrão do Eng (não foi editado).
    pub padrao: bool,
}

/// O manual de vendas (o editado, ou o padrão).
pub async fn manual(db: &Db) -> Resultado<ManualVendas> {
    Ok(match parametros::ler(db, CHAVE_MANUAL).await? {
        Some(t) if !t.trim().is_empty() => ManualVendas {
            texto: t,
            padrao: false,
        },
        _ => ManualVendas {
            texto: MANUAL_PADRAO.to_string(),
            padrao: true,
        },
    })
}

/// Grava o manual editado; vazio (ou igual ao padrão) volta ao padrão.
pub async fn salvar_manual(db: &Db, texto: Option<String>) -> Resultado<ManualVendas> {
    let t = texto.unwrap_or_default();
    let t = t.trim();
    let valor = if t.is_empty() || t == MANUAL_PADRAO.trim() {
        ""
    } else {
        t
    };
    parametros::gravar(db, CHAVE_MANUAL, valor).await?;
    manual(db).await
}

/// As seções do manual que valem para o canal: SPIN e objeções só na ligação e na visita (as
/// mensagens escritas não fazem perguntas em série); as outras sempre. Um manual sem seções vai
/// inteiro. Corta em 6.000 letras (o contexto da IA local é curto).
pub fn trecho_para(manual: &str, canal: &str) -> String {
    let conversa = matches!(canal, "ligacao" | "visita");
    let mut out = String::new();
    for (i, secao) in manual.split("\n## ").enumerate() {
        let titulo = normalizar(secao.lines().next().unwrap_or(""));
        let so_conversa = titulo.contains("spin") || titulo.contains("objec");
        if i > 0 && so_conversa && !conversa {
            continue;
        }
        if i > 0 {
            out.push_str("\n## ");
        }
        out.push_str(secao);
    }
    out.trim().chars().take(6000).collect()
}

/// Uma correção: o que a IA escreveu e como você deixou.
#[derive(Debug, Clone, Serialize, FromRow, TS, PartialEq)]
pub struct Correcao {
    /// Identificador.
    pub id: i64,
    /// Canal (whatsapp, email, ligacao, visita).
    pub canal: String,
    /// Campanha da mensagem.
    pub campanha_id: Option<i64>,
    /// Nome da campanha.
    pub campanha_nome: Option<String>,
    /// Lead da mensagem.
    pub lead_id: Option<i64>,
    /// Assunto que a IA escreveu (e-mail).
    pub assunto_antes: Option<String>,
    /// O texto da IA.
    pub antes: String,
    /// O assunto corrigido.
    pub assunto_depois: Option<String>,
    /// O texto corrigido.
    pub depois: String,
    /// Quando corrigiu pela primeira vez.
    pub criado_em: NaiveDateTime,
    /// Última correção.
    pub atualizado_em: NaiveDateTime,
    /// Esquecida em (nada é apagado).
    pub arquivado_em: Option<NaiveDateTime>,
}

/// A mensagem que você corrigiu, para registrar.
pub struct MensagemCorrigida<'a> {
    /// Canal.
    pub canal: &'a str,
    /// Campanha.
    pub campanha_id: Option<i64>,
    /// Lead.
    pub lead_id: Option<i64>,
    /// Assunto da IA.
    pub assunto_antes: Option<&'a str>,
    /// Texto da IA.
    pub antes: &'a str,
    /// Assunto corrigido.
    pub assunto_depois: Option<&'a str>,
    /// Texto corrigido.
    pub depois: &'a str,
}

fn so_letras(s: &str) -> String {
    normalizar(s)
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// Vale aprender com a correção? Não quando só mudou espaço, pontuação ou maiúscula.
pub fn vale_aprender(antes: &str, depois: &str) -> bool {
    !depois.trim().is_empty() && so_letras(antes) != so_letras(depois)
}

/// Registra a correção (na transação de quem salvou a mensagem). `primeira`: a mensagem ainda era
/// a da IA (cria a correção); senão, troca a versão corrigida da correção que já existe.
pub async fn registrar(
    tx: &mut Tx<'_>,
    m: &MensagemCorrigida<'_>,
    primeira: bool,
) -> Resultado<Option<i64>> {
    let mudou = vale_aprender(m.antes, m.depois)
        || m.assunto_antes.map(so_letras) != m.assunto_depois.map(so_letras);
    let existente = match m.lead_id {
        Some(l) if !primeira => Correcoes::da_mensagem(tx, l, m.canal).await?,
        _ => None,
    };
    let id = match existente {
        Some(id) => {
            Correcoes::trocar_depois(tx, id, m.assunto_depois, m.depois).await?;
            id
        }
        None if primeira && mudou => Correcoes::inserir(tx, m).await?,
        None => return Ok(None),
    };
    let c = Correcoes::travar(tx, id).await?;
    auditar(
        tx,
        "mensagem_correcao",
        id,
        if existente.is_some() {
            "editar"
        } else {
            "criar"
        },
        None::<&()>,
        Some(&c.canal),
    )
    .await?;
    Ok(Some(id))
}

/// As correções que vão de exemplo para uma mensagem do canal (as da campanha primeiro).
pub async fn exemplos(db: &Db, canal: &str, campanha_id: Option<i64>) -> Resultado<Vec<Correcao>> {
    Correcoes::do_canal(db, canal, campanha_id, EXEMPLOS_POR_MENSAGEM).await
}

fn cortar(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    format!("{}…", s.chars().take(max).collect::<String>())
}

/// Os exemplos em texto, para o pedido à IA (vazio sem exemplos).
pub fn texto_dos_exemplos(l: &[Correcao]) -> String {
    if l.is_empty() {
        return String::new();
    }
    let mut t = String::from(
        "\n\nCORREÇÕES QUE O ENGENHEIRO JÁ FEZ EM MENSAGENS SUAS (aprenda o estilo da versão corrigida: \
         tamanho, tom, o que ele tirou e o que pôs; não copie nomes nem fatos de outra empresa):",
    );
    for (i, c) in l.iter().enumerate() {
        let assunto = |a: &Option<String>| {
            a.as_deref()
                .map(|x| format!("Assunto: {x}\n"))
                .unwrap_or_default()
        };
        t.push_str(&format!(
            "\n\nEXEMPLO {} — VOCÊ ESCREVEU:\n{}{}\nELE CORRIGIU PARA:\n{}{}",
            i + 1,
            assunto(&c.assunto_antes),
            cortar(&c.antes, 700),
            assunto(&c.assunto_depois),
            cortar(&c.depois, 700)
        ));
    }
    t
}

/// O que a IA aprendeu (as correções valendo).
pub async fn listar(db: &Db) -> Resultado<Vec<Correcao>> {
    Correcoes::listar(db).await
}

/// Esquece a correção (deixa de ir como exemplo; nada é apagado).
pub async fn esquecer(db: &Db, id: i64) -> Resultado<()> {
    Correcoes::arquivar(db, id).await
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn manual_por_canal() {
        let w = trecho_para(MANUAL_PADRAO, "whatsapp");
        let l = trecho_para(MANUAL_PADRAO, "ligacao");
        assert!(w.contains("Dor → ganho") && w.contains("Gatilhos mentais"));
        assert!(!w.contains("Situação: entender") && !w.contains("Objeções comuns"));
        assert!(l.contains("SPIN") && l.contains("Objeções comuns"));
        assert!(
            MANUAL_PADRAO.chars().count() < 6000,
            "o padrão cabe inteiro"
        );
        assert_eq!(trecho_para("Seja breve.", "email"), "Seja breve.");
    }

    #[test]
    fn so_aprende_com_correcao_de_verdade() {
        assert!(!vale_aprender("Olá, João! Tudo bem?", "olá joão, tudo bem"));
        assert!(vale_aprender("Olá, João! Tudo bem?", "Bom dia, João."));
        assert!(!vale_aprender("Oi", "  "));
    }

    #[test]
    fn exemplos_para_a_ia() {
        let agora = chrono::NaiveDate::from_ymd_opt(2026, 11, 7)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap();
        let c = Correcao {
            id: 1,
            canal: "email".into(),
            campanha_id: None,
            campanha_nome: None,
            lead_id: None,
            assunto_antes: Some("Proposta".into()),
            antes: "Prezado senhor, venho por meio desta…".into(),
            assunto_depois: Some("Laudo NR-13 da caldeira".into()),
            depois: "Bom dia, João. Vi que vocês têm caldeira…".into(),
            criado_em: agora,
            atualizado_em: agora,
            arquivado_em: None,
        };
        assert_eq!(texto_dos_exemplos(&[]), "");
        let t = texto_dos_exemplos(&[c]);
        assert!(t.contains("EXEMPLO 1 — VOCÊ ESCREVEU:\nAssunto: Proposta\nPrezado senhor"));
        assert!(t.contains("ELE CORRIGIU PARA:\nAssunto: Laudo NR-13 da caldeira\nBom dia, João."));
    }
}
