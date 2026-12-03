//! O laudo técnico da inspeção (fase 12): a conclusão do responsável técnico sobre o equipamento (apto, apto com
//! restrição, inapto), o parecer e as recomendações; e a sugestão que a inspeção dá (F12-R03). Sem banco: o ERP
//! guarda, e o desenho do PDF usa o bloco "Conclusão" ([`crate::pdf::layout::Bloco::Conclusao`]).

use eng_plataforma::enum_texto;

enum_texto! {
    /// A situação do equipamento no laudo. Nas telas é `ConclusaoLaudo` (a OS já tem uma `Conclusao`).
    #[ts(rename = "ConclusaoLaudo")]
    Conclusao {
        /// Pode operar.
        Apto => "apto",
        /// Pode operar, com as recomendações cumpridas.
        AptoComRestricao => "apto_com_restricao",
        /// Não pode operar.
        Inapto => "inapto",
    }
}

impl Conclusao {
    /// O rótulo no laudo e na tela.
    pub fn rotulo(self) -> &'static str {
        match self {
            Conclusao::Apto => "Apto",
            Conclusao::AptoComRestricao => "Apto com restrição",
            Conclusao::Inapto => "Inapto",
        }
    }

    /// A cor da situação no PDF (verde, âmbar, vermelho).
    pub fn cor(self) -> u32 {
        match self {
            Conclusao::Apto => 0x2f9e6e,
            Conclusao::AptoComRestricao => 0xd97706,
            Conclusao::Inapto => 0xd64545,
        }
    }
}

/// A conclusão sugerida pela inspeção (F12-R03): sem pendência aberta, apto; com pendência aberta, apto com
/// restrição, e cada pendência aberta vira uma recomendação ("Corrigir: …"). O RT muda antes de emitir.
pub fn sugerir(abertas: &[String]) -> (Conclusao, String, Vec<String>) {
    if abertas.is_empty() {
        let parecer =
            "Na inspeção, o equipamento atendeu aos itens verificados e está apto a operar.";
        return (Conclusao::Apto, parecer.into(), vec![]);
    }
    let parecer = "Na inspeção, o equipamento apresentou não conformidades. Ele pode operar depois de cumpridas as \
                   recomendações abaixo.";
    let recomendacoes = abertas
        .iter()
        .map(|t| format!("Corrigir: {}", t.trim()))
        .collect();
    (Conclusao::AptoComRestricao, parecer.into(), recomendacoes)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F12-R03] a sugestão: sem pendência aberta, apto; com pendência, apto com restrição e uma recomendação por
    /// pendência.
    #[test]
    fn f12_r03_conclusao_sugerida() {
        let (c, parecer, r) = sugerir(&[]);
        assert_eq!(c, Conclusao::Apto);
        assert!(parecer.contains("apto") && r.is_empty());
        let (c, _, r) = sugerir(&["Freio sem teste".into(), " Placa ilegível ".into()]);
        assert_eq!(c, Conclusao::AptoComRestricao);
        assert_eq!(
            r,
            vec![
                "Corrigir: Freio sem teste".to_string(),
                "Corrigir: Placa ilegível".to_string()
            ]
        );
        assert_eq!(Conclusao::Inapto.as_str(), "inapto");
        assert_eq!(Conclusao::AptoComRestricao.rotulo(), "Apto com restrição");
    }
}
