//! O Prumo no Eng ERP (0.8, ADR 0044): o mesmo assistente do Eng CRM (motor em `eng-assistente`),
//! com o perfil do ERP — as ferramentas daqui ([`ferramentas`]), a tradução para os comandos do ERP
//! ([`traducao`]) e o manual do ERP (`erp/MANUAL.md`). Os comandos `assistente_passo` e
//! `assistente_executar` (em `comandos/sistema.rs`) têm os mesmos nomes do CRM, e a tela é a mesma.

pub mod ferramentas;
pub mod traducao;

use crate::app::App;
use eng_assistente::assistente::{Acao, Comando, Execucao, Perfil};
use eng_plataforma::erro::{Erro, Resultado};
use serde_json::json;

/// O manual do ERP: as dúvidas são respondidas com trechos dele.
const MANUAL: &str = include_str!("../../../../MANUAL.md");

/// O Prumo do Eng ERP.
pub const PERFIL_ERP: Perfil = Perfil {
    programa: "Eng ERP",
    cuida_de: "clientes e fornecedores, catálogo de serviços, orçamentos, contratos, projetos (cronograma, prazos), ordens de serviço, documentos (ART, laudos, validade), financeiro e os pedidos do Eng CRM",
    ferramentas: ferramentas::FERRAMENTAS,
    manual: MANUAL,
    traduzir: traducao::comando,
};

/// Executa a ação do Prumo (a tela já pediu a confirmação quando precisava), pelos mesmos comandos
/// das telas.
pub async fn executar(app: &App, acao: Acao) -> Resultado<Execucao> {
    let valor = match (PERFIL_ERP.traduzir)(&acao)? {
        Comando::Tela(rota) => return Ok(Execucao::tela(rota)),
        Comando::Chamar(cmd, args) => app.chamar(&cmd, args).await?,
        Comando::Editar {
            ler,
            campos,
            gravar,
            id,
        } => {
            let atual = app.chamar(&ler.0, ler.1).await?;
            let dados = traducao::mesclar(&atual, &acao.args, &campos);
            app.chamar(&gravar, json!({ "id": id, "dados": dados }))
                .await?
        }
        Comando::SetorComCnaes { .. } => {
            return Err(Erro::Regra("Setores ficam no Eng CRM".into()));
        }
    };
    Ok(Execucao::valor(valor))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_manual_responde_duvidas_do_erp() {
        let t =
            eng_assistente::assistente::trechos(MANUAL, "como faço um contrato recorrente?", 1400);
        assert!(t.to_lowercase().contains("contrato"), "{t}");
        assert!(
            PERFIL_ERP.ferramenta("cadastrar_empresa").is_none(),
            "ferramenta do CRM não entra"
        );
        for f in PERFIL_ERP.ferramentas {
            let g = eng_assistente::assistente::esquema_ferramenta(f).gramatica();
            assert!(g.starts_with("root ::="), "{}", f.nome);
        }
    }
}
