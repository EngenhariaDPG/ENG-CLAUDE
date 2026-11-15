//! Modelo da qualificação: a ficha (por que compra agora, até quando, quem decide, verba,
//! concorrentes, tamanho), o roteiro da visita técnica, as objeções e a nota.

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow;
use ts_rs::TS;

enum_texto!(
    /// Por que a empresa compra agora.
    MotivoCompra {
        ObrigacaoLegal => "obrigacao_legal",
        Fiscalizacao => "fiscalizacao",
        Acidente => "acidente",
        ClienteExige => "cliente_exige",
        Seguro => "seguro",
        Licitacao => "licitacao",
        Melhoria => "melhoria",
        Outro => "outro",
    }
);

enum_texto!(
    /// Tem verba para o serviço?
    Verba {
        Tem => "tem",
        PrecisaAprovar => "precisa_aprovar",
        NaoTem => "nao_tem",
        NaoSabe => "nao_sabe",
    }
);

enum_texto!(
    /// Tipo de objeção do cliente.
    TipoObjecao {
        Preco => "preco",
        Prazo => "prazo",
        JaTemFornecedor => "ja_tem_fornecedor",
        NaoEPrioridade => "nao_e_prioridade",
        SemVerba => "sem_verba",
        PrecisaAprovacao => "precisa_aprovacao",
        Confianca => "confianca",
        Outro => "outro",
    }
);

/// Um passo do roteiro da visita técnica.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Default)]
pub struct PassoRoteiro {
    /// O que levantar.
    pub item: String,
    /// Feito na visita.
    #[serde(default)]
    pub feito: bool,
    /// O que achou (quantidades, medidas, observação).
    #[serde(default)]
    pub obs: Option<String>,
}

/// Uma objeção registrada.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Objecao {
    /// Tipo.
    pub tipo: TipoObjecao,
    /// O que o cliente disse.
    pub texto: Option<String>,
    /// Quando.
    pub em: NaiveDateTime,
}

/// A ficha de qualificação da oportunidade, como gravada.
#[derive(Debug, Clone, Serialize, FromRow, TS, Default)]
pub struct Qualificacao {
    /// Oportunidade (id).
    pub oportunidade_id: i64,
    /// Por que compra agora.
    #[ts(as = "Option<MotivoCompra>")]
    pub motivo_compra: Option<String>,
    /// Detalhe do motivo (qual norma, qual fiscalização, qual cliente).
    pub motivo_detalhe: Option<String>,
    /// Até quando precisa.
    pub prazo: Option<NaiveDate>,
    /// Quem decide (nome e cargo).
    pub decisor: Option<String>,
    /// Já falou com quem decide.
    pub falou_com_decisor: bool,
    /// Verba.
    #[ts(as = "Option<Verba>")]
    pub verba: Option<String>,
    /// Concorrentes na disputa.
    pub concorrentes: Option<String>,
    /// Tamanho (quantos equipamentos, área, pontos).
    pub tamanho: Option<String>,
    /// Data da visita técnica.
    pub visita_em: Option<NaiveDate>,
    /// O que ficou da visita.
    pub visita_obs: Option<String>,
    /// O roteiro da visita (do catálogo, marcado na visita).
    #[ts(as = "Vec<PassoRoteiro>")]
    pub roteiro: Json<Vec<PassoRoteiro>>,
    /// As objeções do cliente.
    #[ts(as = "Vec<Objecao>")]
    pub objecoes: Json<Vec<Objecao>>,
    /// Quando mudou.
    pub atualizado_em: Option<NaiveDateTime>,
}

/// O que a tela manda para gravar a ficha.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosQualificacao {
    /// Por que compra agora.
    pub motivo_compra: Option<MotivoCompra>,
    /// Detalhe do motivo.
    pub motivo_detalhe: Option<String>,
    /// Até quando precisa.
    pub prazo: Option<NaiveDate>,
    /// Quem decide.
    pub decisor: Option<String>,
    /// Já falou com quem decide.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub falou_com_decisor: bool,
    /// Verba.
    pub verba: Option<Verba>,
    /// Concorrentes.
    pub concorrentes: Option<String>,
    /// Tamanho.
    pub tamanho: Option<String>,
    /// Data da visita técnica.
    pub visita_em: Option<NaiveDate>,
    /// O que ficou da visita.
    pub visita_obs: Option<String>,
    /// O roteiro marcado.
    pub roteiro: Option<Vec<PassoRoteiro>>,
}

/// A ficha na tela: a gravada, a nota (0 a 100), o que falta e as respostas para as objeções.
#[derive(Debug, Clone, Serialize, TS)]
pub struct FichaQualificacao {
    /// A ficha (o roteiro vem do catálogo quando ainda não foi marcado).
    pub ficha: Qualificacao,
    /// Nota da qualificação (motivo, prazo, decisor e verba valem 25 cada).
    pub nota: i32,
    /// O que falta saber.
    pub falta: Vec<String>,
    /// Respostas sugeridas para cada tipo de objeção.
    pub respostas: Vec<RespostaObjecao>,
}

/// A resposta sugerida para um tipo de objeção.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RespostaObjecao {
    /// Tipo.
    pub tipo: TipoObjecao,
    /// Nome para a tela.
    pub rotulo: &'static str,
    /// Como responder.
    pub resposta: &'static str,
}

impl Qualificacao {
    /// A nota (0 a 100) e o que falta: por que compra agora, até quando, falou com quem decide e
    /// se tem verba valem 25 cada.
    pub fn nota(&self) -> (i32, Vec<String>) {
        let mut nota = 0;
        let mut falta = Vec::new();
        let mut conta = |ok: bool, o_que: &str| {
            if ok {
                nota += 25;
            } else {
                falta.push(o_que.to_string());
            }
        };
        conta(
            self.motivo_compra.is_some(),
            "por que precisa agora (obrigação, fiscalização, cliente que exige…)",
        );
        conta(self.prazo.is_some(), "até quando precisa");
        conta(self.falou_com_decisor, "falar com quem decide a compra");
        conta(
            matches!(self.verba.as_deref(), Some("tem")),
            "se tem verba aprovada",
        );
        (nota, falta)
    }
}

/// O nome de cada tipo de objeção e a resposta sugerida (serviço de engenharia, consultivo).
pub const RESPOSTAS: [(TipoObjecao, &str, &str); 8] = [
    (
        TipoObjecao::Preco,
        "Achou caro",
        "Mostre o que está incluído (visita, cálculo, ART, relatório) e o custo de não fazer: multa, interdição, seguro que não cobre. Ofereça uma versão menor (por etapa ou por equipamento) em vez de baixar o preço.",
    ),
    (
        TipoObjecao::Prazo,
        "Prazo",
        "Pergunte a data que não pode passar (fiscalização, auditoria, obra) e proponha o cronograma de trás para frente; se der, comece pelo que vence primeiro.",
    ),
    (
        TipoObjecao::JaTemFornecedor,
        "Já tem fornecedor",
        "Pergunte o que ele gostaria que fosse melhor no serviço atual e quando vence o laudo. Ofereça a próxima renovação ou um serviço relacionado que o atual não faz.",
    ),
    (
        TipoObjecao::NaoEPrioridade,
        "Não é prioridade agora",
        "Confirme a data da obrigação (vencimento, NR, fiscalização) e combine um retorno com data. Deixe a proposta pronta para quando a data chegar.",
    ),
    (
        TipoObjecao::SemVerba,
        "Sem verba",
        "Proponha dividir por etapas ou parcelar; pergunte quando abre o próximo orçamento e quem aprova.",
    ),
    (
        TipoObjecao::PrecisaAprovacao,
        "Precisa de aprovação",
        "Pergunte quem aprova e o que essa pessoa vai olhar; ofereça um resumo de uma página ou uma conversa rápida com ela.",
    ),
    (
        TipoObjecao::Confianca,
        "Não conhece o escritório",
        "Mande casos parecidos (com autorização), o registro no CREA e referências; ofereça a visita técnica para conhecer o local antes de fechar.",
    ),
    (
        TipoObjecao::Outro,
        "Outra",
        "Anote o que o cliente disse com as palavras dele e combine o próximo passo com data.",
    ),
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nota_da_qualificacao() {
        let mut q = Qualificacao::default();
        assert_eq!(q.nota().0, 0);
        assert_eq!(q.nota().1.len(), 4);
        q.motivo_compra = Some("fiscalizacao".into());
        q.prazo = NaiveDate::from_ymd_opt(2026, 12, 1);
        q.falou_com_decisor = true;
        q.verba = Some("precisa_aprovar".into());
        let (n, falta) = q.nota();
        assert_eq!(n, 75);
        assert_eq!(falta, vec!["se tem verba aprovada".to_string()]);
        assert_eq!(RESPOSTAS.len(), 8);
    }
}
