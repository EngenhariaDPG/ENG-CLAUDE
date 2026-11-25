//! O calendário das inspeções em iCalendar (RFC 5545), para outros calendários lerem (F8-R10): o Mitra
//! assina um endereço `.ics` (a integração "Calendar Subscription" dele), e o Google Agenda e o Outlook
//! também. Sem banco: recebe os eventos (o ERP monta em `agenda.rs`) e escreve o texto.
//!
//! Cada inspeção é um evento de dia inteiro. O `UID` não muda entre uma leitura e outra (o calendário
//! que assina atualiza o evento em vez de duplicar): o prazo é `prazo-<equipamento>-<data>`, a feita é
//! `inspecao-<id>`.

use crate::evento::EventoAgenda;
use crate::periodicidade::Situacao;
use chrono::{NaiveDate, NaiveDateTime};

/// Escapa o texto de uma propriedade (vírgula, ponto e vírgula, barra invertida e quebra de linha).
fn escapar(t: &str) -> String {
    t.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

/// Dobra a linha em pedaços de até 75 bytes (a continuação começa com um espaço), sem cortar letra.
fn dobrar(linha: &str) -> String {
    let mut saida = String::new();
    let mut tamanho = 0;
    for c in linha.chars() {
        let n = c.len_utf8();
        if tamanho + n > 75 {
            saida.push_str("\r\n ");
            tamanho = 1;
        }
        saida.push(c);
        tamanho += n;
    }
    saida.push_str("\r\n");
    saida
}

/// A data no formato do iCalendar (AAAAMMDD).
fn data(d: NaiveDate) -> String {
    d.format("%Y%m%d").to_string()
}

/// O título do evento: a situação, o equipamento e a obra.
fn titulo(e: &EventoAgenda) -> String {
    let antes = match e.situacao {
        Situacao::Atrasada => "ATRASADA: inspeção",
        Situacao::Feita => "Inspeção feita",
        _ => "Inspeção",
    };
    format!("{antes} de {} — {}", e.identificacao, e.obra_nome)
}

/// Um evento VEVENT de dia inteiro.
fn evento(e: &EventoAgenda, carimbo: &str) -> String {
    let uid = match e.inspecao_id {
        Some(id) => format!("inspecao-{id}@eng-erp"),
        None => format!("prazo-{}-{}@eng-erp", e.equipamento_id, data(e.prazo)),
    };
    let mut detalhe = format!("Locadora: {}", e.parceiro_nome);
    if let Some(c) = &e.construtora {
        detalhe.push_str(&format!("\nConstrutora: {c}"));
    }
    if e.situacao == Situacao::Atrasada {
        detalhe.push_str(&format!("\nO prazo era {}", e.prazo.format("%d/%m/%Y")));
    }
    let fim = e.data.succ_opt().unwrap_or(e.data);
    [
        "BEGIN:VEVENT".to_string(),
        format!("UID:{uid}"),
        format!("DTSTAMP:{carimbo}"),
        format!("DTSTART;VALUE=DATE:{}", data(e.data)),
        format!("DTEND;VALUE=DATE:{}", data(fim)),
        format!("SUMMARY:{}", escapar(&titulo(e))),
        format!("DESCRIPTION:{}", escapar(&detalhe)),
        format!("LOCATION:{}", escapar(&e.obra_nome)),
        format!("CATEGORIES:{}", e.situacao.as_str()),
        "TRANSP:TRANSPARENT".to_string(),
        "END:VEVENT".to_string(),
    ]
    .iter()
    .map(|l| dobrar(l))
    .collect()
}

/// O arquivo `.ics` inteiro, com o nome do calendário e o carimbo de quando foi gerado.
pub fn calendario(eventos: &[EventoAgenda], agora: NaiveDateTime) -> String {
    let carimbo = agora.format("%Y%m%dT%H%M%S").to_string();
    let mut s = String::new();
    for l in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Eng ERP//Inspeções//PT-BR",
        "CALSCALE:GREGORIAN",
        "X-WR-CALNAME:Inspeções (Eng ERP)",
    ] {
        s.push_str(&dobrar(l));
    }
    for e in eventos {
        s.push_str(&evento(e, &carimbo));
    }
    s.push_str(&dobrar("END:VCALENDAR"));
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ev(situacao: Situacao, inspecao_id: Option<i64>) -> EventoAgenda {
        let d = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();
        EventoAgenda {
            data: d,
            prazo: NaiveDate::from_ymd_opt(2026, 11, 10).unwrap(),
            situacao,
            equipamento_id: 7,
            identificacao: "Elevador 3".into(),
            parceiro_nome: "Locadora Exemplo".into(),
            obra_id: 1,
            obra_nome: "Residencial Exemplo, torre B; fase 2".into(),
            construtora: Some("Construtora Exemplo".into()),
            inspecao_id,
        }
    }

    /// [F8-R10] o calendário tem os eventos de dia inteiro, o UID estável e o texto escapado e dobrado.
    #[test]
    fn f8_r10_icalendar() {
        let agora = NaiveDate::from_ymd_opt(2026, 11, 25)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();
        let s = calendario(
            &[ev(Situacao::Atrasada, None), ev(Situacao::Feita, Some(42))],
            agora,
        );
        assert!(s.starts_with("BEGIN:VCALENDAR\r\n") && s.ends_with("END:VCALENDAR\r\n"));
        assert_eq!(s.matches("BEGIN:VEVENT").count(), 2);
        assert!(
            s.contains("UID:prazo-7-20261110@eng-erp"),
            "o prazo atrasado guarda o dia do prazo no UID"
        );
        assert!(s.contains("UID:inspecao-42@eng-erp"));
        assert!(s.contains("DTSTART;VALUE=DATE:20261125\r\nDTEND;VALUE=DATE:20261126"));
        assert!(
            s.replace("\r\n ", "")
                .contains("Residencial Exemplo\\, torre B\\; fase 2"),
            "vírgula e ponto e vírgula escapados"
        );
        // o texto dobrado em linhas de 75 bytes volta a ser uma linha só ao ler
        let lido = s.replace("\r\n ", "");
        assert!(lido.contains("O prazo era 10/11/2026"));
        assert!(
            s.split("\r\n").all(|l| l.len() <= 75),
            "nenhuma linha passa de 75 bytes"
        );
    }
}
