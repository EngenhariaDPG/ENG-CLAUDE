//! A ordem de serviço: o que se edita, o checklist, as horas, os materiais, as fotos e as não
//! conformidades, e as regras para gravar e para concluir (sem banco, testável sozinho).

use chrono::NaiveDate;
use eng_plataforma::campos::opcional;
use eng_plataforma::dinheiro::arredondar;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// Em que pé está a OS.
    #[derive(Default)]
    StatusOs {
        /// Agendada ou esperando agenda.
        #[default]
        Aberta => "aberta",
        /// Começou (alguém está no cliente).
        EmExecucao => "em_execucao",
        /// Feita: sai o relatório.
        Concluida => "concluida",
        /// Não vai acontecer (com o motivo).
        Cancelada => "cancelada",
    }
}

enum_texto! {
    /// De onde a OS veio.
    #[derive(Default)]
    OrigemOs {
        /// Gerada pelo contrato recorrente (uma por serviço e período).
        Contrato => "contrato",
        /// Do orçamento aceito sem contrato.
        Orcamento => "orcamento",
        /// Chamado do cliente ou OS a mais.
        #[default]
        Avulsa => "avulsa",
    }
}

enum_texto! {
    /// Como ficou cada item do checklist.
    #[derive(Default)]
    SituacaoItem {
        /// Ainda não marcado.
        #[default]
        Pendente => "pendente",
        /// Conforme / feito.
        Ok => "ok",
        /// Não conforme (vira não conformidade, se quiser).
        NaoOk => "nao_ok",
        /// Não se aplica neste cliente.
        NaoSeAplica => "nao_se_aplica",
    }
}

enum_texto! {
    /// O tamanho do problema de uma não conformidade.
    #[derive(Default)]
    Gravidade {
        /// Melhoria (sem risco).
        #[default]
        Baixa => "baixa",
        /// Corrigir em breve.
        Media => "media",
        /// Risco: corrigir já.
        Alta => "alta",
    }
}

/// Um item do checklist da execução (vem do catálogo; dá para acrescentar).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Verificacao {
    /// O que conferir ou fazer.
    pub texto: String,
    /// Não dá para concluir com ele pendente.
    pub obrigatorio: bool,
    /// Como ficou.
    pub situacao: SituacaoItem,
    /// Observação (a medição, o que foi visto).
    pub obs: Option<String>,
    /// O serviço do catálogo de onde veio (para agrupar no relatório).
    pub servico: Option<String>,
}

/// Horas trabalhadas na OS.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Apontamento {
    /// O dia (vazio = o da execução).
    pub data: Option<NaiveDate>,
    /// Quem trabalhou.
    pub quem: String,
    /// O custo da hora usado (cadastro); o valor fica congelado em `valor_hora`.
    pub custo_hora_id: Option<i64>,
    /// Quantas horas.
    #[ts(type = "string")]
    pub horas: Decimal,
    /// O valor da hora no dia em que foi apontado (custo interno; não sai no relatório).
    #[ts(type = "string | null")]
    pub valor_hora: Option<Decimal>,
    /// O que fez.
    pub descricao: Option<String>,
}

/// Um material usado.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Material {
    /// O quê.
    pub descricao: String,
    /// Quanto.
    #[ts(type = "string")]
    pub quantidade: Decimal,
    /// Unidade ("un", "m", "kg").
    pub unidade: Option<String>,
    /// Custo de uma unidade (interno; não sai no relatório).
    #[ts(type = "string | null")]
    pub custo_unitario: Option<Decimal>,
}

/// Uma foto da execução (o arquivo fica no cofre, pelo conteúdo).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Foto {
    /// O SHA-256 do arquivo no cofre.
    pub sha256: String,
    /// A extensão (jpg, png, webp).
    pub extensao: String,
    /// O que a foto mostra (vai no relatório).
    pub legenda: Option<String>,
}

/// Um problema encontrado, com a recomendação para o cliente.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct NaoConformidade {
    /// O que está errado.
    pub descricao: String,
    /// O tamanho do problema.
    pub gravidade: Gravidade,
    /// O que fazer.
    pub recomendacao: Option<String>,
}

/// O que se edita numa OS.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosOs {
    /// O cliente.
    pub parceiro_id: i64,
    /// A pessoa de contato.
    pub contato_id: Option<i64>,
    /// O contrato (gerada por ele ou OS a mais dele).
    pub contrato_id: Option<i64>,
    /// O orçamento aceito de onde veio.
    pub orcamento_id: Option<i64>,
    /// Título ("PMOC — nov/2026", "Vazamento na casa de máquinas").
    pub titulo: String,
    /// O que foi pedido.
    pub descricao: Option<String>,
    /// Quando (vazio = sem agenda ainda).
    pub data_prevista: Option<NaiveDate>,
    /// Hora (HH:MM).
    pub hora_prevista: Option<String>,
    /// Onde (vazio = o endereço do cliente).
    pub local: Option<String>,
    /// Quem vai (o técnico ou você).
    pub responsavel: Option<String>,
    /// O checklist.
    pub checklist: Vec<Verificacao>,
    /// As horas trabalhadas.
    pub horas: Vec<Apontamento>,
    /// Os materiais usados.
    pub materiais: Vec<Material>,
    /// As fotos.
    pub fotos: Vec<Foto>,
    /// O que foi feito (vai no relatório).
    pub relato: Option<String>,
    /// Os problemas encontrados.
    pub nao_conformidades: Vec<NaoConformidade>,
    /// Quanto cobrar quando concluir (OS avulsa ou do orçamento).
    #[ts(type = "string | null")]
    pub valor_a_faturar: Option<Decimal>,
    /// Observações internas.
    pub observacoes: Option<String>,
}

/// A conclusão: quando foi feita e quem recebeu pelo cliente.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Conclusao {
    /// O dia da execução (vazio = hoje).
    pub executada_em: Option<NaiveDate>,
    /// Quem acompanhou ou recebeu pelo cliente (vai na assinatura do relatório).
    pub recebido_por: Option<String>,
    /// O cargo dessa pessoa.
    pub cargo: Option<String>,
}

/// Por que a OS não vai acontecer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Cancelamento {
    /// O motivo (obrigatório).
    pub motivo: String,
    /// Quando (vazio = hoje).
    pub em: Option<NaiveDate>,
}

/// O que se faz com uma OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Mudar os dados (agenda, checklist, horas, fotos…).
    Editar,
    /// Começar a execução.
    Iniciar,
    /// Concluir.
    Concluir,
    /// Cancelar.
    Cancelar,
    /// Voltar a concluída para execução (para corrigir).
    Reabrir,
}

/// O que cada status permite: aberta e em execução editam, concluem e cancelam (só a aberta
/// inicia); a concluída só reabre; a cancelada fica como está.
pub fn permite(status: StatusOs, acao: Acao) -> Resultado<()> {
    use StatusOs::*;
    let ok = match acao {
        Acao::Editar | Acao::Concluir | Acao::Cancelar => matches!(status, Aberta | EmExecucao),
        Acao::Iniciar => status == Aberta,
        Acao::Reabrir => status == Concluida,
    };
    if ok {
        return Ok(());
    }
    Err(Erro::Regra(match status {
        Concluida => "A OS está concluída: reabra para mudar".into(),
        Cancelada => "A OS está cancelada e não muda mais".into(),
        _ => "Essa ação não vale para a OS como está".into(),
    }))
}

/// Confere o cancelamento: motivo obrigatório; a data não é futura (vazia = hoje).
pub fn conferir_cancelamento(mut c: Cancelamento, hoje: NaiveDate) -> Resultado<Cancelamento> {
    c.motivo = c.motivo.trim().to_string();
    if c.motivo.is_empty() {
        return Err(Erro::validacao(
            "motivo",
            "Diga por que a OS não vai acontecer",
        ));
    }
    let em = c.em.unwrap_or(hoje);
    if em > hoje {
        return Err(Erro::validacao("em", "A data não pode ser futura"));
    }
    c.em = Some(em);
    Ok(c)
}

/// Confere a conclusão: nada pendente (ver [`pendencias`]); a data da execução não é futura
/// (vazia = hoje); nomes sem espaços sobrando.
pub fn conferir_conclusao(mut c: Conclusao, d: &DadosOs, hoje: NaiveDate) -> Resultado<Conclusao> {
    let falta = pendencias(d);
    if !falta.is_empty() {
        return Err(Erro::Regra(format!(
            "Para concluir, falta {}",
            falta.join("; ")
        )));
    }
    let em = c.executada_em.unwrap_or(hoje);
    if em > hoje {
        return Err(Erro::validacao(
            "executada_em",
            "A data da execução não pode ser futura",
        ));
    }
    c.executada_em = Some(em);
    c.recebido_por = opcional(&c.recebido_por);
    c.cargo = opcional(&c.cargo);
    Ok(c)
}

/// "08:30" é uma hora válida (00:00 a 23:59).
pub fn hora_valida(h: &str) -> bool {
    let Some((a, b)) = h.split_once(':') else {
        return false;
    };
    a.len() == 2
        && b.len() == 2
        && a.parse::<u8>().is_ok_and(|x| x < 24)
        && b.parse::<u8>().is_ok_and(|x| x < 60)
}

/// Confere e arruma a OS antes de gravar:
///
/// - cliente e título obrigatórios; hora no formato HH:MM;
/// - linhas vazias saem (checklist sem texto, horas sem quem e sem horas, material sem descrição,
///   não conformidade sem descrição, foto sem arquivo);
/// - horas maiores que zero e até 24 por linha; material com quantidade maior que zero e custo não
///   negativo; valor a faturar não negativo;
/// - dinheiro com duas casas.
pub fn conferir(mut d: DadosOs) -> Resultado<DadosOs> {
    if d.parceiro_id <= 0 {
        return Err(Erro::validacao("parceiro_id", "Escolha o cliente"));
    }
    d.titulo = d.titulo.trim().to_string();
    if d.titulo.is_empty() {
        return Err(Erro::validacao("titulo", "Dê um título à OS"));
    }
    d.hora_prevista = opcional(&d.hora_prevista);
    if d.hora_prevista.as_deref().is_some_and(|h| !hora_valida(h)) {
        return Err(Erro::validacao("hora_prevista", "Hora no formato 08:30"));
    }
    for t in [
        &mut d.descricao,
        &mut d.local,
        &mut d.responsavel,
        &mut d.relato,
        &mut d.observacoes,
    ] {
        *t = opcional(t);
    }
    d.checklist.retain(|v| !v.texto.trim().is_empty());
    for v in &mut d.checklist {
        v.texto = v.texto.trim().to_string();
        v.obs = opcional(&v.obs);
    }
    conferir_horas(&mut d.horas)?;
    conferir_materiais(&mut d.materiais)?;
    d.fotos.retain(|f| !f.sha256.is_empty());
    d.nao_conformidades
        .retain(|n| !n.descricao.trim().is_empty());
    for n in &mut d.nao_conformidades {
        n.descricao = n.descricao.trim().to_string();
        n.recomendacao = opcional(&n.recomendacao);
    }
    if d.valor_a_faturar.is_some_and(|v| v < Decimal::ZERO) {
        return Err(Erro::validacao("valor_a_faturar", "Valor negativo"));
    }
    d.valor_a_faturar = d.valor_a_faturar.map(dinheiro);
    Ok(d)
}

/// Horas: linha vazia sai; as outras com quem e de 0 a 24 horas.
fn conferir_horas(horas: &mut Vec<Apontamento>) -> Resultado<()> {
    horas.retain(|h| !(h.quem.trim().is_empty() && h.horas.is_zero()));
    for (n, h) in horas.iter_mut().enumerate() {
        h.quem = h.quem.trim().to_string();
        if h.quem.is_empty() || h.horas <= Decimal::ZERO || h.horas > Decimal::from(24) {
            return Err(Erro::validacao(
                "horas",
                format!("Horas, linha {}: quem e de 0 a 24 horas", n + 1),
            ));
        }
        h.descricao = opcional(&h.descricao);
    }
    Ok(())
}

/// Materiais: linha sem descrição sai; as outras com quantidade e custo não negativo.
fn conferir_materiais(materiais: &mut Vec<Material>) -> Resultado<()> {
    materiais.retain(|m| !m.descricao.trim().is_empty());
    for m in materiais.iter_mut() {
        m.descricao = m.descricao.trim().to_string();
        if m.quantidade <= Decimal::ZERO || m.custo_unitario.is_some_and(|c| c < Decimal::ZERO) {
            return Err(Erro::validacao(
                "materiais",
                format!(
                    "{}: quantidade maior que zero e custo não negativo",
                    m.descricao
                ),
            ));
        }
        m.unidade = opcional(&m.unidade);
        m.custo_unitario = m.custo_unitario.map(dinheiro);
    }
    Ok(())
}

/// O valor em reais com duas casas ("900" vira "900.00").
pub fn dinheiro(v: Decimal) -> Decimal {
    let mut v = arredondar(v);
    v.rescale(2);
    v
}

/// O que falta para concluir: os itens obrigatórios do checklist ainda pendentes e o relato vazio.
/// Vazio = pode concluir.
pub fn pendencias(d: &DadosOs) -> Vec<String> {
    let mut l: Vec<String> = d
        .checklist
        .iter()
        .filter(|v| v.obrigatorio && v.situacao == SituacaoItem::Pendente)
        .map(|v| format!("marcar \"{}\"", v.texto))
        .collect();
    if d.relato.as_deref().is_none_or(|r| r.trim().is_empty()) {
        l.push("escrever o que foi feito".into());
    }
    l
}

/// O custo realizado (interno): horas × valor da hora congelado + materiais × custo.
pub fn custo(d: &DadosOs) -> Decimal {
    let horas: Decimal = d
        .horas
        .iter()
        .map(|h| h.horas * h.valor_hora.unwrap_or_default())
        .sum();
    let materiais: Decimal = d
        .materiais
        .iter()
        .map(|m| m.quantidade * m.custo_unitario.unwrap_or_default())
        .sum();
    dinheiro(horas + materiais)
}

/// O total de horas apontadas.
pub fn total_horas(d: &DadosOs) -> Decimal {
    d.horas.iter().map(|h| h.horas).sum()
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    /// Uma OS de PMOC com dois itens no checklist (um obrigatório) e o relato.
    pub fn os() -> DadosOs {
        DadosOs {
            parceiro_id: 1,
            titulo: "PMOC — nov/2026".into(),
            checklist: vec![
                Verificacao {
                    texto: "Limpar filtros".into(),
                    obrigatorio: true,
                    ..Default::default()
                },
                Verificacao {
                    texto: "Medir temperatura".into(),
                    ..Default::default()
                },
            ],
            relato: Some("Limpeza feita".into()),
            ..Default::default()
        }
    }

    #[test]
    fn cliente_titulo_e_hora() {
        assert!(conferir(DadosOs {
            parceiro_id: 0,
            ..os()
        })
        .is_err());
        assert!(conferir(DadosOs {
            titulo: " ".into(),
            ..os()
        })
        .is_err());
        for h in ["8:30", "24:00", "08:60", "ab:cd"] {
            assert!(
                conferir(DadosOs {
                    hora_prevista: Some(h.into()),
                    ..os()
                })
                .is_err(),
                "{h}"
            );
        }
        let d = conferir(DadosOs {
            hora_prevista: Some("08:30".into()),
            ..os()
        })
        .unwrap();
        assert_eq!(d.hora_prevista.as_deref(), Some("08:30"));
    }

    #[test]
    fn linhas_vazias_saem_e_as_outras_sao_conferidas() {
        let mut d = os();
        d.checklist.push(Verificacao::default());
        d.horas = vec![
            Apontamento::default(),
            Apontamento {
                quem: "Eng.".into(),
                horas: dec!(2),
                ..Default::default()
            },
        ];
        d.materiais = vec![
            Material::default(),
            Material {
                descricao: "Filtro".into(),
                quantidade: dec!(2),
                custo_unitario: Some(dec!(35)),
                ..Default::default()
            },
        ];
        d.nao_conformidades = vec![NaoConformidade::default()];
        d.fotos = vec![Foto::default()];
        let d = conferir(d).unwrap();
        assert_eq!(
            (d.checklist.len(), d.horas.len(), d.materiais.len()),
            (2, 1, 1)
        );
        assert!(d.nao_conformidades.is_empty() && d.fotos.is_empty());
        assert_eq!(d.materiais[0].custo_unitario, Some(dec!(35.00)));
        let mut d = os();
        d.horas = vec![Apontamento {
            quem: "Eng.".into(),
            horas: dec!(25),
            ..Default::default()
        }];
        assert!(conferir(d).is_err());
        let mut d = os();
        d.materiais = vec![Material {
            descricao: "Filtro".into(),
            ..Default::default()
        }];
        assert!(conferir(d).is_err(), "sem quantidade");
        assert!(conferir(DadosOs {
            valor_a_faturar: Some(dec!(-1)),
            ..os()
        })
        .is_err());
    }

    #[test]
    fn pendencias_para_concluir() {
        let d = os();
        assert_eq!(
            pendencias(&d),
            vec!["marcar \"Limpar filtros\"".to_string()]
        );
        let mut d = os();
        d.checklist[0].situacao = SituacaoItem::NaoSeAplica;
        d.relato = None;
        assert_eq!(pendencias(&d), vec!["escrever o que foi feito".to_string()]);
        d.relato = Some("ok".into());
        assert!(pendencias(&d).is_empty());
    }

    #[test]
    fn o_que_cada_status_permite() {
        use StatusOs::*;
        assert!(permite(Aberta, Acao::Iniciar).is_ok());
        assert!(permite(EmExecucao, Acao::Iniciar).is_err());
        assert!(permite(EmExecucao, Acao::Concluir).is_ok());
        assert!(permite(Concluida, Acao::Editar).is_err());
        assert!(permite(Concluida, Acao::Reabrir).is_ok());
        assert!(permite(Cancelada, Acao::Reabrir).is_err());
        assert!(permite(Cancelada, Acao::Editar).is_err());
    }

    #[test]
    fn concluir_e_cancelar() {
        let hoje = NaiveDate::from_ymd_opt(2026, 11, 14).unwrap();
        let erro = conferir_conclusao(Conclusao::default(), &os(), hoje).unwrap_err();
        assert!(erro.to_string().contains("Limpar filtros"), "{erro}");
        let mut d = os();
        d.checklist[0].situacao = SituacaoItem::Ok;
        let c = conferir_conclusao(
            Conclusao {
                recebido_por: Some(" Ana ".into()),
                ..Default::default()
            },
            &d,
            hoje,
        )
        .unwrap();
        assert_eq!(
            (c.executada_em, c.recebido_por.as_deref()),
            (Some(hoje), Some("Ana"))
        );
        let futuro = Conclusao {
            executada_em: hoje.succ_opt(),
            ..Default::default()
        };
        assert!(conferir_conclusao(futuro, &d, hoje).is_err());
        assert!(conferir_cancelamento(Cancelamento::default(), hoje).is_err());
        let c = conferir_cancelamento(
            Cancelamento {
                motivo: "Cliente remarcou".into(),
                em: None,
            },
            hoje,
        )
        .unwrap();
        assert_eq!(c.em, Some(hoje));
    }

    #[test]
    fn custo_e_horas() {
        let mut d = os();
        d.horas = vec![
            Apontamento {
                quem: "Eng.".into(),
                horas: dec!(2.5),
                valor_hora: Some(dec!(110)),
                ..Default::default()
            },
            Apontamento {
                quem: "Ajudante".into(),
                horas: dec!(2.5),
                valor_hora: None,
                ..Default::default()
            },
        ];
        d.materiais = vec![Material {
            descricao: "Filtro".into(),
            quantidade: dec!(2),
            custo_unitario: Some(dec!(35)),
            ..Default::default()
        }];
        assert_eq!(custo(&d), dec!(345.00));
        assert_eq!(total_horas(&d), dec!(5.0));
    }
}
