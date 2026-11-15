//! Roteiro de ligação (ADR 0035): a abertura, o motivo (o gancho da campanha ou a necessidade que o
//! Raio-X achou), as perguntas, as objeções comuns de quem recebe a ligação e o histórico do lead.
//! O resultado se registra em um clique (`lead_registrar_contato` com o canal "ligação").

use crate::campanha::{buscar, lead_buscar, telefone_do_lead, Leads};
use eng_base::cnpj::capitalizar;
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::data_br;
use eng_sistema::db::Db;
use serde::Serialize;
use ts_rs::TS;

/// Uma objeção comum na ligação e como responder.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ObjecaoLigacao {
    /// O que a pessoa diz.
    pub rotulo: String,
    /// Como responder.
    pub resposta: String,
}

/// As objeções comuns de quem recebe a ligação (o padrão do Eng).
pub const OBJECOES: [(&str, &str); 5] = [
    (
        "Não tenho interesse",
        "Entendo. Só para eu não ligar à toa: hoje vocês já estão em dia com isso (laudo, NR, inspeção)? Se estiver tudo certo, anoto e não incomodo mais.",
    ),
    (
        "Já tenho quem faça",
        "Ótimo, é sinal de que vocês levam isso a sério. Quando vence o próximo? Posso mandar uma proposta para comparar na renovação.",
    ),
    (
        "Manda por e-mail",
        "Mando sim. Para não mandar algo genérico: quantos equipamentos (ou qual área) e até quando precisa? Para qual e-mail?",
    ),
    (
        "Agora não posso falar",
        "Sem problema. Qual o melhor dia e horário para eu retornar? (registre \"Pedir retorno\" com a data)",
    ),
    (
        "Está caro / não tem verba",
        "Pergunte o prazo da obrigação e ofereça fazer por etapa ou por equipamento; o custo de não fazer (multa, interdição, seguro) costuma pesar mais.",
    ),
];

/// As objeções do roteiro: as da persona primeiro (sem resposta, usa a do padrão parecida, se
/// houver), depois as do padrão que a persona não repete; até 7.
pub fn objecoes(persona: &[(String, String)]) -> Vec<ObjecaoLigacao> {
    let chave = |s: &str| {
        eng_plataforma::texto::normalizar(s)
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
    };
    let padrao_de = |rotulo: &str| {
        let k = chave(rotulo);
        OBJECOES
            .iter()
            .find(|(r, _)| {
                let p = chave(r);
                !k.is_empty() && (p.contains(&k) || k.contains(&p))
            })
            .map(|(_, resp)| resp.to_string())
    };
    let mut l: Vec<ObjecaoLigacao> = persona
        .iter()
        .map(|(o, r)| ObjecaoLigacao {
            rotulo: o.clone(),
            resposta: if r.is_empty() {
                padrao_de(o)
                    .unwrap_or_else(|| "(anote como você responde a isso na persona)".into())
            } else {
                r.clone()
            },
        })
        .collect();
    for (r, resp) in OBJECOES {
        if padrao_de(r).is_some()
            && !l
                .iter()
                .any(|o| padrao_de(&o.rotulo).as_deref() == Some(resp))
        {
            l.push(ObjecaoLigacao {
                rotulo: r.into(),
                resposta: resp.into(),
            });
        }
    }
    l.truncate(7);
    l
}

/// O roteiro da ligação para um lead.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RoteiroLigacao {
    /// Lead (id).
    pub lead_id: i64,
    /// Nome da empresa.
    pub nome: String,
    /// Com quem falar (decisor anotado ou sócio da Receita).
    pub decisor: Option<String>,
    /// Telefone para ligar (o escolhido na validação, senão o da Receita).
    pub telefone: Option<String>,
    /// WhatsApp, se houver.
    pub whatsapp: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// Serviço oferecido.
    pub servico: Option<String>,
    /// A abertura, pronta para ler.
    pub abertura: String,
    /// Por que ligar: o gancho e as necessidades que o Raio-X achou (com a norma).
    pub motivos: Vec<String>,
    /// Perguntas para a conversa.
    pub perguntas: Vec<String>,
    /// Objeções comuns e como responder.
    pub objecoes: Vec<ObjecaoLigacao>,
    /// O que já aconteceu com o lead (mais recente primeiro).
    pub historico: Vec<String>,
    /// O lead ainda não tem Raio-X (o roteiro fica só com a campanha).
    pub sem_raio_x: bool,
    /// A persona da campanha (nome), se houver.
    pub persona: Option<String>,
}

/// A abertura da ligação: quem fala, com quem quer falar e o motivo em uma frase.
pub fn abertura(
    quem: &str,
    escritorio: &str,
    decisor: Option<&str>,
    cargo: Option<&str>,
    motivo: Option<&str>,
) -> String {
    let saudacao = match quem.trim() {
        "" => format!("Bom dia! Aqui é da {escritorio}."),
        q => format!("Bom dia! Aqui é {q}, da {escritorio}."),
    };
    let com_quem = match decisor.and_then(|d| d.split_whitespace().next()) {
        Some(p) => format!(" Falo com {}?", capitalizar(p)),
        None => match cargo.map(str::trim).filter(|c| !c.is_empty()) {
            Some(c) => format!(" Posso falar com quem é {} aí?", c.to_lowercase()),
            None => " Quem cuida da manutenção e da segurança aí?".to_string(),
        },
    };
    let porque = match motivo.map(str::trim).filter(|m| !m.is_empty()) {
        Some(m) => format!(
            " Estou ligando porque {}. Tem dois minutos?",
            m.trim_end_matches('.')
        ),
        None => " Tem dois minutos?".to_string(),
    };
    format!("{saudacao}{com_quem}{porque}")
}

/// As dores da persona (vazio sem persona).
fn dores_da_persona(p: Option<&crate::persona::Persona>) -> Vec<String> {
    p.map(|p| crate::persona::linhas(p.dores.as_deref()))
        .unwrap_or_default()
}

/// Perguntas de situação a partir das dores da persona (até 3).
pub fn perguntas_da_persona(dores: &[String]) -> Vec<String> {
    dores
        .iter()
        .take(3)
        .map(|d| {
            format!(
                "Hoje, como vocês lidam com {}?",
                d.trim_end_matches(['.', '?']).to_lowercase()
            )
        })
        .collect()
}

/// O motivo da ligação pela primeira necessidade do Raio-X.
fn motivo_da_necessidade(rotulo: &str, norma: &str) -> String {
    format!(
        "empresas como a sua precisam de {} ({norma})",
        rotulo.to_lowercase()
    )
}

/// Monta o roteiro da ligação do lead.
pub async fn roteiro(db: &Db, lead_id: i64) -> Resultado<RoteiroLigacao> {
    let lead = lead_buscar(db, lead_id).await?;
    let camp = buscar(db, lead.campanha_id).await?;
    let esc = eng_base::escritorio::ver(db).await?;
    let rx = crate::raio_x::ver_lead(db, lead_id).await?;
    let v = crate::validacao::ver(db, lead_id).await?;
    let decisor = lead
        .decisor
        .clone()
        .or_else(|| lead.decisor_receita().map(|(n, c)| format!("{n} ({c})")));
    let persona = match camp.persona_id {
        Some(p) => Some(crate::persona::buscar(db, p).await?),
        None => None,
    };
    let dores = dores_da_persona(persona.as_ref());
    let mut motivos: Vec<String> = camp.gancho.clone().into_iter().collect();
    motivos.extend(dores.iter().take(2).map(|d| format!("Dor provável: {d}")));
    let (mut perguntas, sem_raio_x) = match &rx {
        Some(r) => {
            motivos.extend(
                r.dados
                    .necessidades
                    .iter()
                    .take(3)
                    .map(|n| format!("{} ({})", n.rotulo, n.norma)),
            );
            (r.dados.perguntas.clone(), false)
        }
        None => (Vec::new(), true),
    };
    // sem perguntas do Raio-X, as da persona (situação e problema, do SPIN)
    if perguntas.is_empty() {
        perguntas = perguntas_da_persona(&dores);
    }
    let escritorio = esc
        .nome_fantasia
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(esc.razao_social.clone());
    let motivo = camp.gancho.clone().or_else(|| {
        rx.as_ref()
            .and_then(|r| r.dados.necessidades.first())
            .map(|n| motivo_da_necessidade(&n.rotulo, &n.norma))
    });
    let historico = Leads::eventos(db, lead_id)
        .await?
        .into_iter()
        .take(5)
        .map(|e| format!("{}: {}", data_br(e.criado_em.date()), e.descricao))
        .collect();
    Ok(RoteiroLigacao {
        lead_id,
        nome: lead.nome(),
        abertura: abertura(
            esc.responsavel.as_deref().unwrap_or(""),
            &escritorio,
            decisor.as_deref(),
            persona.as_ref().and_then(|p| p.cargo.as_deref()),
            motivo.as_deref(),
        ),
        decisor,
        telefone: v
            .escolhidos
            .telefone
            .clone()
            .or_else(|| telefone_do_lead(&lead)),
        whatsapp: v.escolhidos.whatsapp.clone(),
        cidade: lead.cidade.as_deref().map(capitalizar),
        servico: camp.servico_nome.clone().or(camp.oferta.clone()),
        motivos,
        perguntas,
        objecoes: objecoes(&persona.as_ref().map(|p| p.objecoes()).unwrap_or_default()),
        historico,
        sem_raio_x,
        persona: persona.map(|p| p.nome),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn abertura_da_ligacao() {
        assert_eq!(
            abertura("Denys", "DPG Engenharia", Some("JOÃO DA SILVA (Sócio-Administrador)"), Some("Gerente"), Some("a NR-13 exige a inspeção das caldeiras.")),
            "Bom dia! Aqui é Denys, da DPG Engenharia. Falo com João? Estou ligando porque a NR-13 exige a inspeção das caldeiras. Tem dois minutos?"
        );
        assert_eq!(
            abertura("", "DPG", None, None, None),
            "Bom dia! Aqui é da DPG. Quem cuida da manutenção e da segurança aí? Tem dois minutos?"
        );
        assert_eq!(
            abertura("", "DPG", None, Some("Gerente de Manutenção"), None),
            "Bom dia! Aqui é da DPG. Posso falar com quem é gerente de manutenção aí? Tem dois minutos?"
        );
        assert_eq!(objecoes(&[]).len(), 5);
    }

    #[test]
    fn objecoes_da_persona_primeiro() {
        let p = vec![
            ("Já tenho quem faça".to_string(), String::new()),
            (
                "A obra é pequena".to_string(),
                "Mostre o plano simplificado".to_string(),
            ),
            ("Sem tempo".to_string(), String::new()),
        ];
        let o = objecoes(&p);
        assert_eq!(o[0].rotulo, "Já tenho quem faça");
        assert!(
            o[0].resposta.starts_with("Ótimo, é sinal"),
            "sem resposta: usa a do padrão"
        );
        assert_eq!(o[1].resposta, "Mostre o plano simplificado");
        assert!(o[2].resposta.contains("anote"));
        assert_eq!(
            o.iter()
                .filter(|x| x.rotulo == "Já tenho quem faça")
                .count(),
            1,
            "não repete"
        );
        assert_eq!(o.len(), 7);
    }
}
