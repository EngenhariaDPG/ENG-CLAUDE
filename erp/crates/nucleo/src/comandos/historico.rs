//! O histórico das fichas (F3-R03, ADR 0049): as últimas mudanças de uma coisa, lidas da auditoria
//! que toda gravação do ERP já faz (`eng_plataforma::banco::historico`). Só leitura. A ação gravada
//! vira uma frase curta, e a origem vira "quem fez" (a tela é "você").

use crate::app::App;
use eng_plataforma::banco;
use eng_plataforma::comando::Comando;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// As coisas que têm ficha com histórico (o nome com que cada módulo audita).
const ENTIDADES: &[&str] = &["parceiro", "projeto", "orcamento", "contrato", "os", "documento", "servico"];

/// Quantas mudanças a ficha mostra.
const LIMITE: i64 = 10;

/// As últimas mudanças de uma ficha.
#[derive(Debug, Deserialize, TS)]
pub struct AuditoriaDe {
    /// A coisa: `parceiro`, `projeto`, `orcamento`, `contrato`, `os`, `documento` ou `servico`.
    pub entidade: String,
    /// O id dela.
    pub id: i64,
}

/// Uma mudança, pronta para a tela.
#[derive(Debug, Serialize, TS)]
pub struct MudancaFicha {
    /// Quando (`AAAA-MM-DDTHH:MM:SS`, hora local).
    pub quando: String,
    /// A ação como foi gravada (para quem quiser o detalhe).
    pub acao: String,
    /// A frase curta ("enviado ao cliente").
    pub frase: String,
    /// Quem fez: "você" (a tela), "Eng CRM", "Financeiro", "Prumo"…
    pub quem: String,
}

impl Comando<App> for AuditoriaDe {
    const NOME: &'static str = "auditoria_de";
    type Saida = Vec<MudancaFicha>;
    async fn executar(self, app: &App) -> Resultado<Self::Saida> {
        if !ENTIDADES.contains(&self.entidade.as_str()) {
            return Err(Erro::Regra(format!("A ficha \"{}\" não tem histórico", self.entidade)));
        }
        let db = app.db().await?;
        Ok(banco::historico(&db, &self.entidade, self.id, LIMITE)
            .await?
            .into_iter()
            .map(|m| MudancaFicha {
                quando: m.quando.format("%Y-%m-%dT%H:%M:%S").to_string(),
                frase: frase(&m.acao),
                quem: quem(m.origem.as_deref()),
                acao: m.acao,
            })
            .collect())
    }
}

/// A ação gravada como uma frase curta. As ações com nome de situação (`enviado`, `em_andamento`)
/// vêm das transições; as outras, das gravações comuns. O que não está na lista sai sem o "_".
pub fn frase(acao: &str) -> String {
    if let Some(n) = acao.strip_prefix("revisao_") {
        return format!("arquivo na revisão {n}");
    }
    let f = match acao {
        "criar" | "nova" => "criado",
        "salvar" | "editar" => "dados alterados",
        "arquivar" => "arquivado",
        "desarquivar" => "desarquivado",
        "revisar" => "nova revisão",
        "ligar" => "ligado a um projeto",
        "desligar" => "desligado do projeto",
        "linha_de_base" => "linha de base gravada",
        "cronograma" => "cronograma alterado",
        "enviar" | "enviado" => "enviado ao cliente",
        "aceitar" | "aceito" => "aceito",
        "recusar" | "recusado" => "recusado",
        "substituido" => "substituído por outra revisão",
        "ativar" | "ativo" => "ativado",
        "encerrar" | "encerrado" => "encerrado",
        "cancelar" | "cancelado" | "cancelada" => "cancelado",
        "em_andamento" => "começado",
        "pausado" => "pausado",
        "concluido" | "concluida" | "concluir" => "concluído",
        "em_execucao" => "execução começada",
        "reabrir" => "reaberto",
        "aditivo" | "alteracao" => "aditivo registrado",
        outra => return outra.replace('_', " "),
    };
    f.to_string()
}

/// A origem gravada como "quem fez".
pub fn quem(origem: Option<&str>) -> String {
    match origem {
        None => "você".into(),
        Some(o) if o.starts_with("integracao") => "Eng CRM".into(),
        Some(o) if o.starts_with("financeiro") => "Financeiro".into(),
        Some(o) if o.starts_with("prumo") || o.starts_with("assistente") => "Prumo".into(),
        Some(o) => o.into(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F3-R03] As ações viram frases curtas e a origem vira quem fez.
    #[test]
    fn f3_r03_frases_e_quem_fez() {
        assert_eq!(frase("criar"), "criado");
        assert_eq!(frase("enviado"), "enviado ao cliente");
        assert_eq!(frase("revisao_2"), "arquivo na revisão 2");
        assert_eq!(frase("em_andamento"), "começado");
        assert_eq!(frase("coisa_nova"), "coisa nova");
        assert_eq!(quem(None), "você");
        assert_eq!(quem(Some("integracao:comercial")), "Eng CRM");
        assert_eq!(quem(Some("financeiro")), "Financeiro");
    }
}
