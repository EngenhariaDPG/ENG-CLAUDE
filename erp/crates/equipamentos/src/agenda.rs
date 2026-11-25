//! O calendário das inspeções (F8-R03) e o painel do Hoje e do sininho.
//!
//! - As feitas no período aparecem no dia delas (verde).
//! - Para cada equipamento numa obra: se o prazo passou, ele aparece em vermelho no dia de hoje (com a
//!   data do prazo), porque a próxima só se calcula quando a atrasada for feita; senão, o prazo e os
//!   ciclos seguintes que caem no período (amarelo dentro do aviso, azul depois).

use crate::inspecoes::{self, ResumoInspecao};
use crate::inspecoes_repositorio::Inspecoes;
use crate::periodicidade::{datas_no_periodo, situacao, Situacao};
use crate::repositorio::{Filtro, LinhaAjustes};
use crate::servico::{self, ResumoEquipamento};
use chrono::NaiveDate;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{hoje, Db};
use serde::Serialize;
use ts_rs::TS;

/// Uma inspeção no calendário.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct EventoAgenda {
    /// O dia em que aparece.
    pub data: NaiveDate,
    /// O prazo (na atrasada, o dia que passou; nas outras, o mesmo dia).
    pub prazo: NaiveDate,
    /// Atrasada, próxima (dentro do aviso), depois ou feita.
    pub situacao: Situacao,
    /// O equipamento.
    pub equipamento_id: i64,
    /// Como o equipamento se chama.
    pub identificacao: String,
    /// O cliente (a locadora).
    pub parceiro_nome: String,
    /// A obra.
    pub obra_id: i64,
    /// O nome da obra.
    pub obra_nome: String,
    /// A construtora.
    pub construtora: Option<String>,
    /// A inspeção feita (só na feita).
    pub inspecao_id: Option<i64>,
}

/// O que o Hoje e o sininho mostram.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct PainelInspecoes {
    /// Os dias de aviso (dos ajustes).
    pub aviso_dias: i32,
    /// Os equipamentos com a inspeção atrasada.
    pub atrasadas: Vec<ResumoEquipamento>,
    /// Os que vencem dentro do aviso.
    pub proximas: Vec<ResumoEquipamento>,
}

/// O evento de um equipamento numa data.
fn evento(
    e: &ResumoEquipamento,
    data: NaiveDate,
    prazo: NaiveDate,
    s: Situacao,
) -> Option<EventoAgenda> {
    Some(EventoAgenda {
        data,
        prazo,
        situacao: s,
        equipamento_id: e.id,
        identificacao: e.identificacao.clone(),
        parceiro_nome: e.parceiro_nome.clone(),
        obra_id: e.obra_id?,
        obra_nome: e.obra_nome.clone()?,
        construtora: e.construtora.clone(),
        inspecao_id: None,
    })
}

/// Os prazos dos equipamentos que estão em obra, de `de` a `ate`, vistos de `hoje`.
pub fn prazos(
    equipamentos: &[ResumoEquipamento],
    de: NaiveDate,
    ate: NaiveDate,
    hoje: NaiveDate,
    aviso: i32,
) -> Vec<EventoAgenda> {
    let mut saida = Vec::new();
    for e in equipamentos {
        let (Some(prazo), Some(p)) = (e.proxima, e.periodicidade) else {
            continue;
        };
        if prazo < hoje {
            if (de..=ate).contains(&hoje) {
                saida.extend(evento(e, hoje, prazo, Situacao::Atrasada));
            }
            continue;
        }
        for d in datas_no_periodo(prazo, p, de, ate) {
            saida.extend(evento(e, d, d, situacao(d, hoje, aviso)));
        }
    }
    saida
}

/// O evento de uma inspeção feita.
fn feita(i: &ResumoInspecao, e: Option<&ResumoEquipamento>) -> EventoAgenda {
    EventoAgenda {
        data: i.data,
        prazo: i.data,
        situacao: Situacao::Feita,
        equipamento_id: i.equipamento_id,
        identificacao: e.map(|e| e.identificacao.clone()).unwrap_or_default(),
        parceiro_nome: e.map(|e| e.parceiro_nome.clone()).unwrap_or_default(),
        obra_id: i.obra_id,
        obra_nome: i.obra_nome.clone(),
        construtora: None,
        inspecao_id: Some(i.id),
    }
}

/// O calendário de `de` a `ate` (até 62 dias), na ordem do dia e da obra.
pub async fn agenda(db: &Db, de: NaiveDate, ate: NaiveDate) -> Resultado<Vec<EventoAgenda>> {
    if ate < de || (ate - de).num_days() > 62 {
        return Err(Erro::validacao(
            "ate",
            "Escolha um período de até dois meses",
        ));
    }
    let aviso = LinhaAjustes::ler(db).await?.aviso_dias;
    let equipamentos = servico::listar(db, &Filtro::default()).await?;
    let mut eventos = prazos(&equipamentos, de, ate, hoje(), aviso);
    for l in Inspecoes::no_periodo(db, de, ate).await? {
        let r = inspecoes::resumo(&l);
        let e = equipamentos.iter().find(|e| e.id == r.equipamento_id);
        eventos.push(feita(&r, e));
    }
    eventos.sort_by(|a, b| {
        (a.data, &a.obra_nome, &a.identificacao).cmp(&(b.data, &b.obra_nome, &b.identificacao))
    });
    Ok(eventos)
}

/// As atrasadas e as que vencem dentro do aviso (o Hoje e o sininho).
pub async fn painel(db: &Db) -> Resultado<PainelInspecoes> {
    let aviso_dias = LinhaAjustes::ler(db).await?.aviso_dias;
    let lista = servico::listar(db, &Filtro::default()).await?;
    let de = |s: Situacao| {
        lista
            .iter()
            .filter(|e| e.situacao == Some(s))
            .cloned()
            .collect::<Vec<_>>()
    };
    Ok(PainelInspecoes {
        aviso_dias,
        atrasadas: de(Situacao::Atrasada),
        proximas: de(Situacao::Proxima),
    })
}

/// O calendário das inspeções em iCalendar (F8-R10): as feitas do último ano e os prazos do próximo
/// ano (o Mitra, o Google Agenda e o Outlook assinam o endereço; também dá para baixar o arquivo).
pub async fn ics(db: &Db) -> Resultado<String> {
    let h = hoje();
    let (de, ate) = (h - chrono::Days::new(365), h + chrono::Days::new(365));
    let aviso = LinhaAjustes::ler(db).await?.aviso_dias;
    let equipamentos = servico::listar(db, &Filtro::default()).await?;
    let mut eventos = prazos(&equipamentos, h, ate, h, aviso);
    for l in Inspecoes::no_periodo(db, de, h).await? {
        let r = inspecoes::resumo(&l);
        eventos.push(feita(
            &r,
            equipamentos.iter().find(|e| e.id == r.equipamento_id),
        ));
    }
    Ok(crate::ics::calendario(
        &eventos,
        eng_plataforma::tempo::agora(),
    ))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::periodicidade::{Periodicidade, Unidade};

    fn dia(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
    }

    fn equipamento(id: i64, proxima: Option<NaiveDate>, dias: i32) -> ResumoEquipamento {
        ResumoEquipamento {
            id,
            codigo: format!("EQP-{id}"),
            identificacao: format!("Elevador {id}"),
            tipo_id: 1,
            tipo_nome: "Elevador cremalheira".into(),
            parceiro_id: 1,
            parceiro_nome: "Locadora Exemplo".into(),
            numero_serie: None,
            obra_id: proxima.map(|_| 1),
            obra_nome: proxima.map(|_| "Obra Exemplo".into()),
            construtora: None,
            liberacao_inicial: None,
            periodicidade: proxima.map(|_| Periodicidade {
                numero: dias,
                unidade: Unidade::Dias,
            }),
            ultima_inspecao: None,
            proxima,
            situacao: None,
            arquivado: false,
        }
    }

    /// [F8-R03] a atrasada aparece hoje em vermelho; a semanal repete no mês; fora de obra não aparece.
    #[test]
    fn f8_r03_prazos_do_mes() {
        let lista = [
            equipamento(1, Some(dia(10)), 30),
            equipamento(2, Some(dia(23)), 7),
            equipamento(3, None, 30),
        ];
        let ev = prazos(&lista, dia(1), dia(30), dia(22), 7);
        let resumo: Vec<_> = ev
            .iter()
            .map(|e| (e.equipamento_id, e.data, e.situacao))
            .collect();
        assert_eq!(
            resumo,
            [
                (1, dia(22), Situacao::Atrasada),
                (2, dia(23), Situacao::Proxima),
                (2, dia(30), Situacao::Depois)
            ]
        );
        assert_eq!(ev[0].prazo, dia(10), "a atrasada guarda o prazo que passou");
        assert!(
            prazos(&lista, dia(1), dia(20), dia(22), 7)
                .iter()
                .all(|e| e.equipamento_id != 1),
            "hoje fora do período"
        );
    }
}
