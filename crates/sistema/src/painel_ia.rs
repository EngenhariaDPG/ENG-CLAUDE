//! O painel da IA local: o que a tela "Configurações → IA local" mostra e os botões dela (instalar,
//! cancelar, usar o modelo de outro produto). É o mesmo no Eng Comercial e no Eng ERP (ADR 0040):
//! cada produto guarda um [`PainelIa`] no seu servidor e só repassa os comandos.
//!
//! O painel não sabe nada do resto do produto: quando uma instalação termina, ele chama o
//! `depois` que o produto passou (o Comercial, por exemplo, acorda a fila das campanhas).
//!
//! Fica fora de [`crate::ia`] porque junta a IA com os [`crate::componentes`] (o download do motor),
//! e os componentes já usam a IA: assim nenhum dos dois depende do outro em círculo.

use crate::config::{Config, ConfigIa};
use crate::ia::*;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::{Progresso, Trabalho};
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::RwLock;
use ts_rs::TS;

/// Situação da IA local para a tela.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusIa {
    /// o que este computador tem (memória, processador, placa de vídeo)
    pub hardware: Hardware,
    /// modelo e motor recomendados para ele
    pub recomendacao: Recomendacao,
    /// modelos que o Eng sabe instalar
    pub modelos: Vec<Modelo>,
    /// modelos que o outro produto (Eng Comercial ou Eng ERP) já baixou e que este pode usar sem
    /// baixar de novo
    pub de_outros: Vec<ModeloDeOutro>,
    /// o que está instalado
    pub instalacao: Instalacao,
    /// o servidor da IA está ligado agora
    pub ligado: bool,
    /// o que a IA ligada tem de diferente do configurado (contexto reduzido por falta de memória)
    pub aviso: Option<String>,
    /// instalação em andamento (ou a última)
    pub tarefa: Progresso,
    /// configuração da IA
    pub config: ConfigIa,
}

/// A IA local de um produto: configuração, servidor do llama.cpp e o trabalho de instalação.
pub struct PainelIa {
    config: Arc<RwLock<Config>>,
    ia: Arc<Ia>,
    tarefa: Trabalho,
    hardware: tokio::sync::Mutex<Option<Hardware>>,
}

impl PainelIa {
    /// O painel sobre a configuração e a IA do produto. `tarefa` é o trabalho de instalação (o
    /// mesmo que o produto mostra na barra de progresso e cancela ao fechar).
    pub fn new(config: Arc<RwLock<Config>>, ia: Arc<Ia>, tarefa: Trabalho) -> Self {
        PainelIa {
            config,
            ia,
            tarefa,
            hardware: tokio::sync::Mutex::new(None),
        }
    }

    /// O hardware deste computador (detectado uma vez por sessão).
    async fn hardware(&self) -> Hardware {
        let mut g = self.hardware.lock().await;
        if g.is_none() {
            *g = Some(detectar_hardware().await);
        }
        g.clone().unwrap_or_default()
    }

    /// Situação da IA local.
    pub async fn status(&self) -> StatusIa {
        let hw = self.hardware().await;
        let cfg = self.config.read().await.ia.clone();
        StatusIa {
            recomendacao: recomendar(&hw),
            hardware: hw,
            modelos: modelos(&cfg),
            de_outros: if cfg.aproveitar_outros {
                modelos_dos_outros(&cfg)
            } else {
                Vec::new()
            },
            instalacao: instalacao(&cfg),
            ligado: self.ia.ligado().await,
            aviso: self.ia.aviso().await,
            tarefa: self.tarefa.ver(),
            config: cfg,
        }
    }

    /// Pede para a instalação parar.
    pub fn cancelar(&self) {
        self.tarefa.pedir_cancelamento();
    }

    /// Instala a IA em segundo plano (padrão: o recomendado para este computador). O que o outro
    /// produto já baixou é aproveitado (ver [`achar_modelo`]). No fim, desliga a IA ligada (a
    /// nova entra no próximo pedido) e chama `depois`.
    pub async fn instalar(
        &self,
        modelo: Option<String>,
        backend: Option<String>,
        depois: impl FnOnce() + Send + 'static,
    ) -> Resultado<StatusIa> {
        let hw = detectar_hardware().await;
        let rec = recomendar(&hw);
        *self.hardware.lock().await = Some(hw);
        let modelo = modelo
            .filter(|m| !m.is_empty())
            .unwrap_or_else(|| rec.modelo.to_string());
        let backend = backend
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| rec.backend.to_string());
        let nome = {
            let cfg = self.config.read().await;
            crate::ia::modelo(&cfg.ia, &modelo)
                .ok_or_else(|| Erro::validacao("modelo", "Modelo desconhecido"))?
                .nome
        };
        let titulo = format!("Instalando a IA: {nome} ({backend})");
        let (config, ia) = (self.config.clone(), self.ia.clone());
        let ocupado = "A instalação da IA já está em andamento";
        self.tarefa.rodar(&titulo, ocupado, |t| async move {
            let cfg_ia = config.read().await.ia.clone();
            // motor ainda não instalado (nem aqui nem no outro produto): a release mais nova
            let mut r = Ok(());
            if achar_executavel(&cfg_ia, &backend).is_none() {
                let cuda = Some(backend == "cuda");
                r = crate::componentes::instalar_motor_ia(&cfg_ia, cuda, &t)
                    .await
                    .map(|_| ());
            }
            if r.is_ok() {
                r = instalar(&cfg_ia, &modelo, &backend, &t).await;
            }
            if r.is_ok() {
                let mut c = config.write().await;
                c.ia.modelo = Some(modelo.clone());
                c.ia.backend = Some(backend.clone());
                if let Err(e) = c.salvar() {
                    tracing::warn!("não salvei a configuração da IA: {e}");
                }
            }
            ia.desligar().await;
            depois();
            r.map_err(|e| e.to_string())?;
            Ok(format!("IA instalada: {nome} ({backend})"))
        })?;
        Ok(self.status().await)
    }

    /// Passa a usar um modelo que o outro produto já baixou (nada é baixado nem copiado). Se o
    /// motor também não está aqui, ele vem do outro produto ou é baixado no próximo "Instalar".
    pub async fn usar_de_outro(&self, modelo_id: &str) -> Resultado<StatusIa> {
        {
            let mut c = self.config.write().await;
            let mut ia_cfg = c.ia.clone();
            usar_modelo_de_outro(&mut ia_cfg, modelo_id)?;
            if ia_cfg.backend.is_none() {
                ia_cfg.backend = Some(recomendar(&self.hardware().await).backend.to_string());
            }
            c.ia = ia_cfg;
            c.salvar()?;
        }
        self.ia.desligar().await;
        Ok(self.status().await)
    }
}
