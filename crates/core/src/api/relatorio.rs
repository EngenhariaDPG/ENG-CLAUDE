//! O relatório de funcionamento (fase 26, F26-R01): o `App` junta o que só ele sabe (o supervisor, as tarefas de
//! fundo, o correio, o disco) e roda a geração em segundo plano. O último relatório fica guardado em memória para a
//! tela; o arquivo fica na pasta de diagnóstico.

use super::App;
use crate::relatorio::{self, programa::DadosDoPrograma, RelatorioFuncionamento, SituacaoRelatorio};
use eng_plataforma::erro::Resultado;
use std::time::Instant;

impl App {
    /// [F26-R01] O último relatório e a geração em andamento.
    pub(crate) fn relatorio_ver(&self) -> SituacaoRelatorio {
        SituacaoRelatorio {
            relatorio: self.relatorio.lock().ok().and_then(|g| g.clone()),
            tarefa: self.tarefa_relatorio.ver(),
        }
    }

    /// [F26-R01] Começa a gerar o relatório em segundo plano. `ao_vivo` liga o teste das fontes na internet;
    /// `cnpj` troca a empresa de teste (vazio = a CEMIG).
    pub(crate) async fn relatorio_gerar(&self, ao_vivo: bool, cnpj: Option<String>) -> Resultado<SituacaoRelatorio> {
        let db = self.db().await?;
        let cfg = self.config.read().await.clone();
        let dados = self.dados_do_programa(&cfg).await;
        let (ia, guardado) = (self.ia.clone(), self.relatorio.clone());
        let pasta = cfg.pasta_arquivos().join("diagnostico");
        self.tarefa_relatorio.rodar(
            "Relatório de funcionamento",
            "O relatório já está sendo gerado; espere terminar",
            |t| async move {
                let inicio = Instant::now();
                let secoes = relatorio::montar(&db, &cfg, &ia, &dados, ao_vivo, cnpj.as_deref(), &t).await;
                let mut r = relatorio::juntar(&dados.versao, ao_vivo, inicio.elapsed().as_secs_f64(), secoes);
                let arquivo = relatorio::gravar(&pasta, &r).map_err(|e| e.to_string())?;
                r.arquivo = Some(arquivo.display().to_string());
                let frase = format!("Relatório pronto: {} falha(s) e {} atenção(ões)", r.falhas, r.atencoes);
                if let Ok(mut g) = guardado.lock() {
                    *g = Some(r);
                }
                Ok(frase)
            },
        )?;
        Ok(self.relatorio_ver())
    }

    /// O que o relatório precisa saber do programa e só o `App` tem.
    async fn dados_do_programa(&self, cfg: &crate::config::Config) -> DadosDoPrograma {
        let supervisor = self
            .supervisor_status()
            .await
            .map(|s| s.itens.into_iter().map(|i| (i.nome.to_string(), i.ok, i.texto)).collect())
            .unwrap_or_default();
        DadosDoPrograma {
            versao: crate::VERSAO.to_string(),
            embutido: cfg.embutido,
            disco_livre: crate::disco::espaco_livre(&crate::servidor_postgres::pasta_base()),
            supervisor,
            tarefas: self.situacao_tarefas(),
            correio_erro: self.correio.lock().ok().and_then(|g| g.ultimo_erro.clone()),
        }
    }
}

/// O relatório guardado entre as chamadas (o último gerado desde que o servidor ligou).
pub(crate) type Guardado = std::sync::Arc<std::sync::Mutex<Option<RelatorioFuncionamento>>>;
