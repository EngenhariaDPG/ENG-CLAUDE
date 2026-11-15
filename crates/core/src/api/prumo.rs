//! Ações do Prumo, o assistente (2.8): a conversa propõe uma ação e, confirmada, ela vira um ou mais
//! comandos do Eng. A conversa em si (entender o pedido, montar a ação) fica em `crate::assistente`.

use super::App;
use crate::erro::{Erro, Resultado};
use serde_json::{json, Value};

impl App {
    /// Executa uma ação do Prumo (a tela já pediu a confirmação quando precisava). Devolve o
    /// resultado resumido para a conversa, a tela a abrir (se for o caso) e o valor completo.
    pub(crate) async fn assistente_executar(
        &self,
        acao: crate::assistente::Acao,
    ) -> Resultado<crate::assistente::Execucao> {
        use crate::assistente::{comando, mesclar, Comando, Execucao};
        let valor = match comando(&acao)? {
            Comando::Tela(rota) => return Ok(Execucao::tela(rota)),
            Comando::Chamar(cmd, args) => self.chamar_aninhado(&cmd, args).await?,
            Comando::SetorComCnaes { dados, termos } => {
                self.prumo_setor_com_cnaes(dados, &termos).await?
            }
            Comando::Editar {
                ler,
                campos,
                gravar,
                id,
            } => {
                let atual = self.chamar_aninhado(&ler.0, ler.1).await?;
                let dados = mesclar(&atual, &acao.args, &campos, &gravar);
                self.chamar_aninhado(&gravar, json!({ "id": id, "dados": dados }))
                    .await?
            }
        };
        Ok(Execucao::valor(valor))
    }

    /// Setor pedido ao Prumo pelas palavras da atividade: acha os CNAEs (até 6) e salva o setor.
    async fn prumo_setor_com_cnaes(&self, mut dados: Value, termos: &[String]) -> Resultado<Value> {
        let mut codigos: Vec<Value> = Vec::new();
        for t in termos {
            let achados = self
                .chamar_aninhado("cnae_buscar", json!({ "texto": t }))
                .await?;
            let lista = achados.as_array().cloned().unwrap_or_default();
            for cod in crate::assistente::melhores_cnaes(&lista, t, 2) {
                if !codigos.contains(&cod) {
                    codigos.push(cod);
                }
            }
        }
        if codigos.is_empty() {
            return Err(Erro::validacao(
                "cnaes",
                "Não achei a atividade (CNAE) pelas palavras. Diga uma palavra da atividade (ex.: construção) ou o código CNAE",
            ));
        }
        codigos.truncate(6);
        dados["cnaes"] = Value::Array(codigos);
        self.chamar_aninhado("setor_salvar", json!({ "dados": dados }))
            .await
    }
}
