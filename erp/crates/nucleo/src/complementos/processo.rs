//! A conversa com o programa do complemento (ADR 0041, item 3): o ERP escreve um pedido por linha
//! na entrada padrão dele e lê a resposta na saída padrão; o erro padrão dele vai para o log do ERP.
//! Um pedido de cada vez (o complemento atende em ordem). Fechar o ERP fecha a entrada, e o
//! complemento sai sozinho; se não sair, é encerrado junto (`kill_on_drop`).

use eng_erp_complemento::mensagem::{Pedido, Resposta};
use eng_plataforma::erro::{Erro, Resultado};
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;

/// Quanto o ERP espera uma resposta do complemento.
pub const ESPERA: Duration = Duration::from_secs(60);

/// Quem atende os pedidos: o programa à parte ([`Processo`]) ou, nos testes, a biblioteca do
/// complemento no mesmo processo.
pub trait Atendente: Send + Sync {
    /// Manda o pedido e espera a resposta.
    fn pedir(&self, p: Pedido) -> Pin<Box<dyn Future<Output = Resultado<Resposta>> + Send + '_>>;
}

/// O programa do complemento ligado.
pub struct Processo {
    canal: Mutex<(ChildStdin, Lines<BufReader<ChildStdout>>)>,
    // guardado só para o processo morrer junto com o ERP
    _filho: Child,
}

impl Processo {
    /// Abre o programa `exe` (sem janela no Windows), com a entrada e a saída ligadas ao ERP.
    pub fn abrir(exe: &Path) -> Resultado<Processo> {
        let mut cmd = Command::new(exe);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        let mut filho = cmd.spawn().map_err(|e| {
            Erro::Regra(format!(
                "Não consegui abrir o complemento ({}): {e}",
                exe.display()
            ))
        })?;
        let entrada = filho
            .stdin
            .take()
            .ok_or_else(|| Erro::Regra("Complemento sem entrada".into()))?;
        let saida = filho
            .stdout
            .take()
            .ok_or_else(|| Erro::Regra("Complemento sem saída".into()))?;
        if let Some(erros) = filho.stderr.take() {
            // o log do complemento vai para o log do ERP
            tokio::spawn(async move {
                let mut l = BufReader::new(erros).lines();
                while let Ok(Some(linha)) = l.next_line().await {
                    tracing::info!("[financeiro] {linha}");
                }
            });
        }
        Ok(Processo {
            canal: Mutex::new((entrada, BufReader::new(saida).lines())),
            _filho: filho,
        })
    }

    async fn conversar(&self, p: Pedido) -> Resultado<Resposta> {
        let mut canal = self.canal.lock().await;
        let mut linha = serde_json::to_string(&p).map_err(|e| Erro::Parametros(e.to_string()))?;
        linha.push('\n');
        let caiu = |e: std::io::Error| Erro::Regra(format!("O complemento parou: {e}"));
        canal.0.write_all(linha.as_bytes()).await.map_err(caiu)?;
        canal.0.flush().await.map_err(caiu)?;
        tokio::time::timeout(ESPERA, Self::resposta_de(&mut canal.1, p.id))
            .await
            .map_err(|_| Erro::Regra("O complemento não respondeu a tempo".into()))?
    }

    /// Lê as respostas até a do pedido `id`. Uma resposta com outro número é de um pedido anterior
    /// que foi cancelado depois de escrito (a tela foi fechada antes da resposta, e o servidor
    /// largou a espera): ela fica para trás e é descartada. Antes da 1.7 ela era lida como a
    /// resposta do pedido seguinte, e daí em diante todos davam "fora de ordem" até reabrir o ERP.
    /// Como só um pedido fica em andamento de cada vez (o `Mutex`), as sobras vêm sempre antes.
    async fn resposta_de(
        saida: &mut Lines<BufReader<ChildStdout>>,
        id: u64,
    ) -> Resultado<Resposta> {
        loop {
            let linha = saida
                .next_line()
                .await
                .map_err(|e| Erro::Regra(format!("O complemento parou: {e}")))?
                .ok_or_else(|| Erro::Regra("O complemento fechou".into()))?;
            let r: Resposta = serde_json::from_str(&linha)
                .map_err(|e| Erro::Regra(format!("Resposta inválida do complemento: {e}")))?;
            if r.id == id {
                return Ok(r);
            }
            tracing::info!(
                "complemento: resposta do pedido {} (cancelado) descartada",
                r.id
            );
        }
    }
}

impl Atendente for Processo {
    fn pedir(&self, p: Pedido) -> Pin<Box<dyn Future<Output = Resultado<Resposta>> + Send + '_>> {
        Box::pin(self.conversar(p))
    }
}

#[cfg(all(test, unix))]
mod testes {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// Um complemento de mentira: responde cada pedido com o próprio número, depois de 0,3 s.
    fn complemento_lento(pasta: &Path) -> std::path::PathBuf {
        let exe = pasta.join("complemento.sh");
        std::fs::write(
            &exe,
            "#!/bin/sh\nwhile read l; do\n  id=$(echo \"$l\" | sed 's/.*\"id\":\\([0-9]*\\).*/\\1/')\n  sleep 0.3\n  echo \"{\\\"id\\\":$id,\\\"ok\\\":$id}\"\ndone\n",
        )
        .unwrap();
        std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
        exe
    }

    fn pedido(id: u64) -> Pedido {
        Pedido {
            id,
            cmd: "fin_teste".into(),
            args: serde_json::Value::Null,
        }
    }

    /// Um pedido largado no meio (a tela fechou antes da resposta) não estraga os seguintes: a
    /// resposta dele é descartada e o pedido seguinte recebe a própria.
    #[tokio::test]
    async fn pedido_cancelado_nao_atrasa_o_seguinte() {
        let pasta = std::env::temp_dir().join(format!("eng-complemento-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let p = Processo::abrir(&complemento_lento(&pasta)).unwrap();
        let largado = tokio::time::timeout(Duration::from_millis(100), p.pedir(pedido(1))).await;
        assert!(
            largado.is_err(),
            "o primeiro pedido foi largado antes da resposta"
        );
        let r = p.pedir(pedido(2)).await.unwrap();
        assert_eq!((r.id, r.ok), (2, Some(serde_json::json!(2))));
        let r = p.pedir(pedido(3)).await.unwrap();
        assert_eq!(r.id, 3);
        std::fs::remove_dir_all(&pasta).ok();
    }
}
