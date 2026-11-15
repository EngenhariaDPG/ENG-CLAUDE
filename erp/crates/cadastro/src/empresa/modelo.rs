//! Modelo dos dados da empresa e as regras para gravar (sem banco: tudo aqui é testável sozinho).

use eng_plataforma::campos::{opcional, validar_cnpj, validar_email, validar_uf};
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// Regime tributário da empresa: decide como o orçamento calcula os impostos sobre o preço.
    /// O padrão é o Simples Nacional (o da maioria das empresas de engenharia de uma pessoa só).
    #[derive(Default)]
    RegimeTributario {
        /// Microempreendedor individual (imposto fixo por mês).
        Mei => "mei",
        /// Simples Nacional (alíquota do anexo pela receita dos últimos 12 meses).
        #[default]
        Simples => "simples",
        /// Lucro presumido.
        Presumido => "presumido",
        /// Lucro real.
        Real => "real",
    }
}

/// Anexos do Simples Nacional possíveis para serviços de engenharia (o III ou o V, conforme o
/// fator R).
pub const ANEXOS_SIMPLES: &[&str] = &["III", "V"];

/// A alíquota do ISS vai de 2 % a 5 % (Lei Complementar 116/2003, com o mínimo da LC 157/2016).
pub const ISS_MINIMO: Decimal = Decimal::from_parts(2, 0, 0, false, 0);
/// Máximo do ISS (5 %).
pub const ISS_MAXIMO: Decimal = Decimal::from_parts(5, 0, 0, false, 0);

/// Teto da % de impostos sobre o preço (nenhum regime chega perto de 60 %).
pub const IMPOSTOS_MAXIMO: Decimal = Decimal::from_parts(60, 0, 0, false, 0);

/// Os dados da própria empresa: saem nos orçamentos, propostas, contratos e relatórios.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct Empresa {
    /// Razão social (obrigatória para salvar).
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// CNPJ (só os 14 dígitos).
    pub cnpj: Option<String>,
    /// Número do registro no CREA (da empresa ou do responsável técnico).
    pub registro_crea: Option<String>,
    /// Engenheiro responsável técnico (assina propostas e relatórios).
    pub responsavel_tecnico: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Endereço (rua, número, bairro).
    pub endereco: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Regime tributário.
    pub regime_tributario: RegimeTributario,
    /// Anexo do Simples Nacional ("III" ou "V"); só no regime Simples.
    pub anexo_simples: Option<String>,
    /// Alíquota do ISS do município, em %.
    #[ts(type = "string | null")]
    pub aliquota_iss: Option<Decimal>,
    /// Texto do rodapé dos documentos (dados bancários, PIX, observações).
    pub texto_rodape: Option<String>,
    /// Quanto de imposto sai do preço, em % (a alíquota efetiva que você paga sobre a nota). É a
    /// sugestão de cada orçamento novo.
    #[ts(type = "string | null")]
    pub impostos_percentual: Option<Decimal>,
}

/// Confere os dados antes de gravar e devolve-os arrumados:
///
/// - razão social obrigatória (sem espaços nas pontas);
/// - CNPJ com dígitos verificadores certos (guardado só com os números);
/// - UF e e-mail válidos; campos de texto vazios viram "sem valor";
/// - anexo do Simples só no regime Simples, e só III ou V; fora do Simples ele é apagado;
/// - ISS entre 2 % e 5 %; impostos sobre o preço de 0 % a menos de 60 %.
pub fn conferir(mut d: Empresa) -> Resultado<Empresa> {
    d.razao_social = d.razao_social.trim().to_string();
    if d.razao_social.is_empty() {
        return Err(Erro::validacao("razao_social", "Preencha a razão social"));
    }
    d.cnpj = match opcional(&d.cnpj) {
        Some(c) => Some(validar_cnpj(&c)?),
        None => None,
    };
    d.uf = validar_uf(&d.uf)?;
    d.email = validar_email(&d.email)?;
    for campo in [
        &mut d.nome_fantasia,
        &mut d.registro_crea,
        &mut d.responsavel_tecnico,
        &mut d.telefone,
        &mut d.endereco,
        &mut d.cidade,
        &mut d.texto_rodape,
    ] {
        *campo = opcional(campo);
    }
    d.anexo_simples = match (d.regime_tributario, opcional(&d.anexo_simples)) {
        (RegimeTributario::Simples, Some(a)) => {
            let a = a.to_uppercase();
            if !ANEXOS_SIMPLES.contains(&a.as_str()) {
                return Err(Erro::validacao(
                    "anexo_simples",
                    "Para serviços de engenharia, o anexo do Simples é o III ou o V",
                ));
            }
            Some(a)
        }
        _ => None,
    };
    if let Some(iss) = d.aliquota_iss {
        if iss < ISS_MINIMO || iss > ISS_MAXIMO {
            return Err(Erro::validacao(
                "aliquota_iss",
                "A alíquota do ISS vai de 2% a 5%",
            ));
        }
    }
    if d.impostos_percentual
        .is_some_and(|p| p < Decimal::ZERO || p >= IMPOSTOS_MAXIMO)
    {
        return Err(Erro::validacao(
            "impostos_percentual",
            "Os impostos sobre o preço vão de 0% a 59,99%",
        ));
    }
    Ok(d)
}

#[cfg(test)]
mod testes {
    use super::*;
    use rust_decimal_macros::dec;

    fn base() -> Empresa {
        Empresa {
            razao_social: "  Engenharia Exemplo Ltda ".into(),
            ..Default::default()
        }
    }

    #[test]
    fn razao_social_e_obrigatoria() {
        let e = conferir(Empresa::default()).unwrap_err();
        assert!(e.to_string().contains("razão social"));
        assert_eq!(
            conferir(base()).unwrap().razao_social,
            "Engenharia Exemplo Ltda"
        );
    }

    #[test]
    fn cnpj_fica_so_com_os_digitos_e_precisa_ser_valido() {
        let mut d = base();
        d.cnpj = Some("11.222.333/0001-81".into());
        assert_eq!(
            conferir(d.clone()).unwrap().cnpj.as_deref(),
            Some("11222333000181")
        );
        d.cnpj = Some("11.222.333/0001-80".into());
        assert!(conferir(d).is_err());
    }

    #[test]
    fn anexo_so_no_simples() {
        let mut d = base();
        d.anexo_simples = Some("v".into());
        assert_eq!(
            conferir(d.clone()).unwrap().anexo_simples.as_deref(),
            Some("V")
        );
        d.anexo_simples = Some("I".into());
        assert!(
            conferir(d.clone()).is_err(),
            "anexo I é comércio, não serviço"
        );
        d.regime_tributario = RegimeTributario::Presumido;
        assert_eq!(
            conferir(d).unwrap().anexo_simples,
            None,
            "fora do Simples some"
        );
    }

    #[test]
    fn iss_de_2_a_5_por_cento() {
        let mut d = base();
        for ok in [dec!(2), dec!(3.5), dec!(5)] {
            d.aliquota_iss = Some(ok);
            assert!(conferir(d.clone()).is_ok(), "{ok}");
        }
        for ruim in [dec!(1.99), dec!(5.01), dec!(0)] {
            d.aliquota_iss = Some(ruim);
            assert!(conferir(d.clone()).is_err(), "{ruim}");
        }
    }

    #[test]
    fn texto_vazio_vira_sem_valor() {
        let mut d = base();
        d.cidade = Some("   ".into());
        d.texto_rodape = Some(String::new());
        let c = conferir(d).unwrap();
        assert_eq!(c.cidade, None);
        assert_eq!(c.texto_rodape, None);
    }
}
