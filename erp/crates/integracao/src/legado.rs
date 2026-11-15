//! A importação do antigo Eng Gestão (ADR 0043), que ficou guardado no banco do Eng CRM: os
//! clientes citados entram no cadastro; os contratos ativos que ainda não acabaram viram contratos
//! do ERP em **rascunho**, continuando do mês que vem (o engenheiro confere e ativa); as contas em
//! aberto vão para o Financeiro (quem chama é o núcleo, que fala com o complemento). Cada coisa
//! importada fica ligada à de origem: importar de novo não duplica.

use crate::entrada;
use crate::repositorio::Integracao;
use chrono::{Datelike, Months, NaiveDate};
use eng_erp_contrato::modelo::{DadosContrato, IndiceReajuste, TipoContrato};
use eng_plataforma::erro::Resultado;
use eng_plataforma::tempo::data_br;
use eng_protocolo::integracao_v1::{ContratoLegadoV1, LegadoV1, TituloLegadoV1};
use eng_sistema::db::Db;
use serde::Serialize;
use serde_json::{json, Value};
use ts_rs::TS;

/// O que a importação fez.
#[derive(Debug, Clone, Default, Serialize, TS, PartialEq)]
pub struct ResumoLegado {
    /// Clientes cadastrados ou atualizados.
    pub clientes: usize,
    /// Contratos criados (rascunho).
    pub contratos: usize,
    /// Contratos deixados de fora (encerrados, cancelados ou já acabados), com o porquê.
    pub contratos_fora: Vec<String>,
    /// Contas em aberto levadas ao Financeiro.
    pub titulos: usize,
    /// Contas que não foram (pagas, canceladas, ou sem o Financeiro), quantas.
    pub titulos_fora: usize,
    /// Já importados antes (não repetem).
    pub repetidos: usize,
}

/// O que há para importar do Gestão (para a janela que pergunta, antes de importar).
#[derive(Debug, Clone, Default, Serialize, TS, PartialEq)]
pub struct PreviaLegado {
    /// Contratos ativos que ainda não acabaram.
    pub contratos: usize,
    /// Contas em aberto.
    pub titulos: usize,
}

/// Conta o que o Gestão tem para importar (sem gravar nada).
pub fn previa(l: &LegadoV1, hoje: NaiveDate) -> PreviaLegado {
    PreviaLegado {
        contratos: l
            .contratos
            .iter()
            .filter(|c| contrato_vale(c, hoje).is_ok())
            .count(),
        titulos: l.titulos.iter().filter(|t| titulo_aberto(t)).count(),
    }
}

/// O contrato do Gestão ainda vale? (ativo e acaba depois do começo do mês que vem).
pub fn contrato_vale(c: &ContratoLegadoV1, hoje: NaiveDate) -> Result<NaiveDate, String> {
    let proximo = hoje.with_day(1).unwrap_or(hoje) + Months::new(1);
    if !c.status.eq_ignore_ascii_case("ativo") {
        return Err(format!("{}: {}", c.codigo, c.status));
    }
    if c.fim < proximo {
        return Err(format!("{}: acabou em {}", c.codigo, data_br(c.fim)));
    }
    Ok(proximo.max(c.inicio))
}

/// O contrato do ERP (rascunho) a partir do do Gestão, começando em `inicio`.
pub fn contrato_do_legado(
    c: &ContratoLegadoV1,
    parceiro: i64,
    inicio: NaiveDate,
    padrao: DadosContrato,
) -> DadosContrato {
    let titulo = match c.servico_nome.as_deref() {
        Some(s) if !c.objeto.contains(s) => format!("{s} — {}", c.objeto),
        _ => c.objeto.clone(),
    };
    DadosContrato {
        parceiro_id: parceiro,
        titulo: titulo.chars().take(200).collect(),
        tipo: TipoContrato::Recorrente,
        inicio: Some(inicio),
        fim: Some(c.fim),
        valor_periodo: Some(c.valor_mensal),
        periodicidade_meses: 1,
        dia_vencimento: c.dia_vencimento.clamp(1, 28),
        indice_reajuste: IndiceReajuste::de_texto(&c.reajuste_indice.to_lowercase())
            .unwrap_or(IndiceReajuste::Nenhum),
        observacoes: Some(format!(
            "Importado do Eng Gestão ({}), que começou em {}.{}",
            c.codigo,
            data_br(c.inicio),
            c.observacoes
                .as_deref()
                .map(|o| format!(" {o}"))
                .unwrap_or_default()
        )),
        ..padrao
    }
}

/// A conta do Gestão ainda está em aberto?
pub fn titulo_aberto(t: &TituloLegadoV1) -> bool {
    let s = t.status.to_lowercase();
    t.pago_em.is_none()
        && !(s.contains("pag") || s.contains("quit") || s.contains("cancel") || s.contains("baix"))
}

/// A conta do Gestão como título do Financeiro (os dados do comando `fin_titulo_salvar`).
pub fn titulo_do_legado(t: &TituloLegadoV1, cliente: Option<&str>) -> Value {
    let receber = t.tipo.to_lowercase().contains("rec");
    let competencia = t
        .competencia
        .as_deref()
        .and_then(|c| NaiveDate::parse_from_str(&format!("{c}-01"), "%Y-%m-%d").ok());
    json!({
        "tipo": if receber { "receber" } else { "pagar" },
        "pessoa": cliente.map(String::from).or_else(|| t.contraparte.clone()).unwrap_or_else(|| "Não informado".into()),
        "descricao": t.descricao,
        "competencia": competencia,
        "vencimento": t.vencimento,
        "valor": t.valor,
        "retencoes": "0",
        "documento_fiscal": t.nota_numero,
        "observacoes": format!("Importado do Eng Gestão ({})", t.codigo),
    })
}

/// Importa os clientes e os contratos. As contas ficam para [`titulos_a_importar`].
pub async fn importar_contratos(db: &Db, l: &LegadoV1, hoje: NaiveDate) -> Resultado<ResumoLegado> {
    let mut r = ResumoLegado::default();
    for c in &l.clientes {
        let mut c = c.clone();
        c.cliente = true;
        r.clientes += entrada::cliente(db, &c).await?.is_some() as usize;
    }
    for c in &l.contratos {
        if Integracao::vinculo(db, "legado_contrato", c.id_eng)
            .await?
            .is_some()
        {
            r.repetidos += 1;
            continue;
        }
        let inicio = match contrato_vale(c, hoje) {
            Ok(i) => i,
            Err(porque) => {
                r.contratos_fora.push(porque);
                continue;
            }
        };
        let Some(parceiro) = Integracao::vinculo(db, "cliente", c.cliente_id_eng).await? else {
            r.contratos_fora
                .push(format!("{}: cliente não encontrado", c.codigo));
            continue;
        };
        let d = contrato_do_legado(c, parceiro, inicio, eng_erp_contrato::servico::novo());
        let novo = eng_erp_contrato::servico::salvar(db, None, d).await?;
        Integracao::vincular(db, "legado_contrato", c.id_eng, novo.id).await?;
        r.contratos += 1;
    }
    Ok(r)
}

/// As contas em aberto ainda não importadas: (id no Gestão, dados do título do Financeiro).
pub async fn titulos_a_importar(
    db: &Db,
    l: &LegadoV1,
    r: &mut ResumoLegado,
) -> Resultado<Vec<(i64, Value)>> {
    let mut lista = Vec::new();
    for t in &l.titulos {
        if Integracao::vinculo(db, "legado_titulo", t.id_eng)
            .await?
            .is_some()
        {
            r.repetidos += 1;
            continue;
        }
        if !titulo_aberto(t) {
            r.titulos_fora += 1;
            continue;
        }
        let cliente = t
            .cliente_id_eng
            .and_then(|id| l.clientes.iter().find(|c| c.id_eng == id))
            .map(|c| c.razao_social.as_str());
        lista.push((t.id_eng, titulo_do_legado(t, cliente)));
    }
    Ok(lista)
}

/// Anota a conta do Gestão importada como o título `id_fin` do Financeiro.
pub async fn titulo_importado(db: &Db, id_eng: i64, id_fin: i64) -> Resultado<()> {
    Integracao::vincular(db, "legado_titulo", id_eng, id_fin).await
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn c(status: &str, fim: (i32, u32, u32)) -> ContratoLegadoV1 {
        ContratoLegadoV1 {
            id_eng: 1,
            codigo: "CT-0001".into(),
            cliente_id_eng: 12,
            servico_nome: Some("PMOC".into()),
            objeto: "Manutenção do ar-condicionado".into(),
            valor_mensal: dec!(800),
            dia_vencimento: 31,
            inicio: NaiveDate::from_ymd_opt(2025, 3, 1).unwrap(),
            fim: NaiveDate::from_ymd_opt(fim.0, fim.1, fim.2).unwrap(),
            status: status.into(),
            reajuste_indice: "IGPM".into(),
            observacoes: None,
        }
    }

    #[test]
    fn contrato_do_gestao_continua_do_mes_que_vem() {
        let hoje = NaiveDate::from_ymd_opt(2026, 11, 15).unwrap();
        let ativo = c("ativo", (2027, 2, 28));
        let inicio = contrato_vale(&ativo, hoje).unwrap();
        assert_eq!(inicio, NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
        let d = contrato_do_legado(&ativo, 7, inicio, eng_erp_contrato::modelo::padrao());
        assert_eq!(
            (d.dia_vencimento, d.indice_reajuste),
            (28, IndiceReajuste::Igpm)
        );
        assert_eq!(d.titulo, "PMOC — Manutenção do ar-condicionado");
        assert!(contrato_vale(&c("encerrado", (2027, 2, 28)), hoje).is_err());
        assert!(
            contrato_vale(&c("ativo", (2026, 11, 30)), hoje).is_err(),
            "acaba antes do mês que vem"
        );
    }

    #[test]
    fn so_conta_em_aberto_vai_para_o_financeiro() {
        let t = TituloLegadoV1 {
            id_eng: 9,
            codigo: "TIT-0009".into(),
            tipo: "receber".into(),
            descricao: "PMOC out/2026".into(),
            contraparte: None,
            cliente_id_eng: Some(12),
            competencia: Some("2026-10".into()),
            valor: dec!(800),
            vencimento: NaiveDate::from_ymd_opt(2026, 11, 10).unwrap(),
            pago_em: None,
            valor_pago: None,
            status: "aberto".into(),
            nota_numero: Some("123".into()),
        };
        assert!(titulo_aberto(&t));
        assert!(!titulo_aberto(&TituloLegadoV1 {
            status: "pago".into(),
            ..t.clone()
        }));
        let v = titulo_do_legado(&t, Some("Condomínio Exemplo"));
        assert_eq!(
            (v["tipo"].as_str(), v["pessoa"].as_str()),
            (Some("receber"), Some("Condomínio Exemplo"))
        );
        assert_eq!(v["competencia"], json!("2026-10-01"));
    }
}
