//! As regras dos documentos: os tipos, a quem o documento pertence, a ficha conferida, a situação
//! pela validade (válido, vencendo, vencido) e o que falta — os documentos que os serviços do
//! contrato ou da OS exigem ou geram e que ainda não foram anexados. Sem banco: só regras.

use chrono::NaiveDate;
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::texto::normalizar;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Quantos dias antes de vencer o documento aparece como "vencendo".
pub const AVISO_DIAS: i64 = 30;

/// Maior arquivo aceito pela tela (o cofre aceita mais; a tela manda em base64).
pub const TAMANHO_MAXIMO: usize = 100 * 1024 * 1024;

enum_texto! {
    /// Os tipos de documento que já vêm no ERP. Desde a 1.3 o tipo é livre (pedido do Denys: "nesse
    /// caso era um boleto"): o que não é um destes é gravado com o nome que a pessoa escreveu
    /// ([`tipo_conferido`]) e passa a aparecer na lista ([`crate::servico::tipos`]).
    TipoDeDocumento {
        /// Anotação de Responsabilidade Técnica.
        Art => "art",
        /// Laudo técnico (NR-13, NR-35, estrutural…).
        Laudo => "laudo",
        /// Projeto (desenhos, DWG, PDF).
        Projeto => "projeto",
        /// Memorial de cálculo ou descritivo.
        Memorial => "memorial",
        /// Relatório técnico ou de inspeção.
        Relatorio => "relatorio",
        /// Plano (PMOC, plano de rigging, plano de manutenção).
        Plano => "plano",
        /// Contrato ou proposta assinados.
        ContratoAssinado => "contrato_assinado",
        /// Certificado (calibração, treinamento, NR).
        Certificado => "certificado",
        /// Licença, alvará, certidão, registro (CREA, CNPJ).
        Licenca => "licenca",
        /// Nota fiscal ou recibo.
        Nota => "nota",
        /// Foto ou registro de campo.
        Foto => "foto",
        /// Livro do equipamento (o registro das manutenções e inspeções; F8-R14).
        Livro => "livro",
        /// Manual do fabricante (F8-R14).
        Manual => "manual",
        /// Outro.
        Outro => "outro",
    }
}

impl TipoDeDocumento {
    /// O nome para a tela e para casar com o que o catálogo pede ("ART", "Laudo"…).
    pub fn rotulo(&self) -> &'static str {
        match self {
            TipoDeDocumento::Art => "ART",
            TipoDeDocumento::Laudo => "Laudo",
            TipoDeDocumento::Projeto => "Projeto",
            TipoDeDocumento::Memorial => "Memorial",
            TipoDeDocumento::Relatorio => "Relatório",
            TipoDeDocumento::Plano => "Plano",
            TipoDeDocumento::ContratoAssinado => "Contrato assinado",
            TipoDeDocumento::Certificado => "Certificado",
            TipoDeDocumento::Licenca => "Licença",
            TipoDeDocumento::Nota => "Nota fiscal",
            TipoDeDocumento::Foto => "Foto",
            TipoDeDocumento::Livro => "Livro do equipamento",
            TipoDeDocumento::Manual => "Manual",
            TipoDeDocumento::Outro => "Outro",
        }
    }
}

enum_texto! {
    /// A quem o documento pertence.
    AlvoDocumento {
        /// A própria empresa (CREA, alvará, certidões).
        Empresa => "empresa",
        /// Um cliente ou fornecedor.
        Parceiro => "parceiro",
        /// Um contrato.
        Contrato => "contrato",
        /// Uma ordem de serviço.
        Os => "os",
        /// Um orçamento.
        Orcamento => "orcamento",
        /// Um projeto (1.2).
        Projeto => "projeto",
        /// Um equipamento em obra (F8-R14: a ART de instalação, o livro, o manual).
        Equipamento => "equipamento",
    }
}

/// A ficha do documento (o que a tela edita).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosDocumento {
    /// O tipo: um dos que vêm no ERP (`art`, `laudo`…) ou o nome escrito ("Boleto"), até 30 letras.
    pub tipo: String,
    /// O título ("ART do PMOC do bloco B", "Laudo NR-13 da caldeira 2").
    pub titulo: String,
    /// O número (da ART, do laudo, da nota…).
    pub numero: Option<String>,
    /// A data de emissão.
    pub emitido_em: Option<NaiveDate>,
    /// Vale até (vazio = não vence).
    pub validade: Option<NaiveDate>,
    /// A quem pertence.
    pub alvo: AlvoDocumento,
    /// O id do cliente, contrato, OS ou orçamento (vazio para a empresa).
    pub alvo_id: Option<i64>,
    /// Observações.
    pub observacoes: Option<String>,
}

/// Texto aparado; vazio vira nada.
fn limpo(t: &Option<String>) -> Option<String> {
    t.as_deref()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
}

/// Maior nome de tipo escrito pela pessoa (o tamanho da coluna).
pub const MAX_TIPO: usize = 30;

/// O tipo como é gravado: o código do tipo que já vem no ERP quando o escrito é ele (pelo código ou
/// pelo nome, sem acento: "Licença" → `licenca`); senão o nome escrito, aparado.
pub fn tipo_conferido(t: &str) -> Resultado<String> {
    let t = t.trim();
    if t.is_empty() {
        return Err(Erro::validacao("tipo", "Diga o tipo do documento"));
    }
    let n = normalizar(t);
    if let Some(x) = TipoDeDocumento::TODOS
        .iter()
        .find(|x| n == x.as_str() || n == normalizar(x.rotulo()))
    {
        return Ok(x.as_str().to_string());
    }
    if t.chars().count() > MAX_TIPO {
        return Err(Erro::validacao(
            "tipo",
            format!("O tipo vai até {MAX_TIPO} letras"),
        ));
    }
    Ok(t.to_string())
}

/// O nome do tipo para mostrar e para casar: o do tipo que vem no ERP, ou o próprio nome escrito.
pub fn rotulo_do_tipo(t: &str) -> String {
    TipoDeDocumento::de_texto(t)
        .map(|x| x.rotulo().to_string())
        .unwrap_or_else(|_| t.to_string())
}

/// Confere a ficha: o tipo, o título, a quem pertence, validade depois da emissão.
pub fn conferir(mut d: DadosDocumento) -> Resultado<DadosDocumento> {
    d.tipo = tipo_conferido(&d.tipo)?;
    d.titulo = d.titulo.trim().chars().take(200).collect();
    if d.titulo.is_empty() {
        return Err(Erro::validacao("titulo", "Dê um título ao documento"));
    }
    d.numero = limpo(&d.numero);
    d.observacoes = limpo(&d.observacoes);
    match (d.alvo, d.alvo_id) {
        (AlvoDocumento::Empresa, _) => d.alvo_id = None,
        (_, None) => {
            return Err(Erro::validacao(
                "alvo_id",
                "Escolha de quem é o documento (cliente, projeto, contrato, OS ou orçamento)",
            ))
        }
        _ => {}
    }
    if let (Some(e), Some(v)) = (d.emitido_em, d.validade) {
        if v < e {
            return Err(Erro::validacao(
                "validade",
                "A validade não pode ser antes da emissão",
            ));
        }
    }
    Ok(d)
}

/// A situação pela validade.
pub fn situacao(validade: Option<NaiveDate>, hoje: NaiveDate) -> &'static str {
    match validade {
        None => "sem_validade",
        Some(v) if v < hoje => "vencido",
        Some(v) if (v - hoje).num_days() <= AVISO_DIAS => "vencendo",
        Some(_) => "valido",
    }
}

/// Um documento que o serviço pede, com o que está anexado para ele (se houver).
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct DocumentoPedido {
    /// O nome como o catálogo diz ("ART", "Laudo NR-13").
    pub nome: String,
    /// `gera` (o serviço entrega) ou `exige` (precisa ter antes).
    pub tipo: String,
    /// O serviço que pede.
    pub servico: String,
    /// O documento anexado que atende, se houver (id).
    pub documento_id: Option<i64>,
}

/// Casa o que os serviços pedem com os documentos anexados (por título ou tipo, sem acento):
/// "ART" é atendido por um documento do tipo ART ou com "ART" no título.
pub fn casar(
    pedidos: Vec<(String, String, String)>,
    anexados: &[(i64, String, String)],
) -> Vec<DocumentoPedido> {
    let mut l: Vec<DocumentoPedido> = Vec::new();
    for (nome, tipo, servico) in pedidos {
        let n = normalizar(&nome);
        if n.is_empty() || l.iter().any(|p| normalizar(&p.nome) == n) {
            continue;
        }
        let achado = anexados.iter().find(|(_, t, titulo)| {
            let r = normalizar(&rotulo_do_tipo(t));
            let tit = normalizar(titulo);
            tit.contains(&n) || n.contains(&r) || n == normalizar(t)
        });
        l.push(DocumentoPedido {
            nome,
            tipo,
            servico,
            documento_id: achado.map(|a| a.0),
        });
    }
    l
}

#[cfg(test)]
mod testes {
    use super::*;

    fn d() -> DadosDocumento {
        DadosDocumento {
            tipo: "art".into(),
            titulo: "  ART do PMOC  ".into(),
            numero: Some(" 1420 ".into()),
            emitido_em: NaiveDate::from_ymd_opt(2026, 1, 10),
            validade: NaiveDate::from_ymd_opt(2027, 1, 9),
            alvo: AlvoDocumento::Contrato,
            alvo_id: Some(3),
            observacoes: Some("  ".into()),
        }
    }

    #[test]
    fn ficha_conferida() {
        let c = conferir(d()).unwrap();
        assert_eq!(
            (c.titulo.as_str(), c.numero.as_deref(), c.observacoes),
            ("ART do PMOC", Some("1420"), None)
        );
        assert!(
            conferir(DadosDocumento {
                alvo_id: None,
                ..d()
            })
            .is_err(),
            "contrato sem id"
        );
        let empresa = conferir(DadosDocumento {
            alvo: AlvoDocumento::Empresa,
            ..d()
        })
        .unwrap();
        assert_eq!(empresa.alvo_id, None);
        assert!(conferir(DadosDocumento {
            validade: NaiveDate::from_ymd_opt(2025, 1, 1),
            ..d()
        })
        .is_err());
        assert!(conferir(DadosDocumento {
            titulo: " ".into(),
            ..d()
        })
        .is_err());
    }

    #[test]
    fn tipo_livre() {
        assert_eq!(
            tipo_conferido(" Licença ").unwrap(),
            "licenca",
            "o nome do que já vem vira o código"
        );
        assert_eq!(tipo_conferido("nota fiscal").unwrap(), "nota");
        assert_eq!(tipo_conferido("ART").unwrap(), "art");
        assert_eq!(
            tipo_conferido("  Boleto ").unwrap(),
            "Boleto",
            "o escrito fica como escrito"
        );
        assert!(tipo_conferido(" ").is_err());
        assert!(tipo_conferido(&"x".repeat(31)).is_err());
        assert_eq!(
            (rotulo_do_tipo("nota"), rotulo_do_tipo("Boleto")),
            ("Nota fiscal".into(), "Boleto".into())
        );
        let pedidos = vec![("Boleto".to_string(), "exige".to_string(), "x".to_string())];
        let l = casar(
            pedidos,
            &[(9, "Boleto".to_string(), "Parcela 1".to_string())],
        );
        assert_eq!(l[0].documento_id, Some(9), "o tipo escrito também casa");
    }

    #[test]
    fn situacao_pela_validade() {
        let hoje = NaiveDate::from_ymd_opt(2026, 11, 15).unwrap();
        let em = |m, dia| NaiveDate::from_ymd_opt(2026, m, dia);
        assert_eq!(situacao(None, hoje), "sem_validade");
        assert_eq!(situacao(em(11, 14), hoje), "vencido");
        assert_eq!(situacao(em(12, 15), hoje), "vencendo");
        assert_eq!(situacao(em(12, 16), hoje), "valido");
    }

    #[test]
    fn o_que_falta_pelo_catalogo() {
        let pedidos = vec![
            ("ART".to_string(), "gera".to_string(), "PMOC".to_string()),
            (
                "Laudo NR-13".to_string(),
                "gera".to_string(),
                "Inspeção".to_string(),
            ),
            (
                "ART".to_string(),
                "gera".to_string(),
                "Inspeção".to_string(),
            ),
            (
                "Plano de rigging".to_string(),
                "gera".to_string(),
                "Rigging".to_string(),
            ),
        ];
        let anexados = vec![
            (7, "art".to_string(), "ART 1420".to_string()),
            (
                8,
                "laudo".to_string(),
                "Laudo NR-13 da caldeira".to_string(),
            ),
        ];
        let l = casar(pedidos, &anexados);
        assert_eq!(l.len(), 3, "ART repetida conta uma vez");
        assert_eq!(
            l.iter().map(|p| p.documento_id).collect::<Vec<_>>(),
            vec![Some(7), Some(8), None]
        );
    }
}
