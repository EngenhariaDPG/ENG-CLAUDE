//! O Eng ERP em execução: banco, configuração, IA local e o despacho dos comandos.
//!
//! Diferente do Eng Comercial (que tem um servidor à parte, o `EngServidor.exe`), o ERP roda o
//! núcleo **dentro do próprio programa** (`EngERP.exe`): é um produto de uma pessoa só, num
//! computador só, e o banco liga quando o programa abre e desliga quando ele fecha (ADR 0040).

use crate::comandos;
use crate::complementos::Complementos;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_sistema::config::Config;
use eng_sistema::db::Db;
use eng_sistema::disco::SituacaoDisco;
use eng_sistema::ia::Ia;
use eng_sistema::painel_ia::PainelIa;
use eng_sistema::servidor_postgres as servidor_pg;
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::RwLock;
use ts_rs::TS;

/// O programa em execução.
pub struct App {
    db: RwLock<Option<Db>>,
    config: Arc<RwLock<Config>>,
    /// Por que o banco não ligou (aparece na tela de abertura).
    ultimo_erro: RwLock<Option<String>>,
    /// O PostgreSQL embutido, quando fomos nós que o ligamos.
    processo: Mutex<Option<servidor_pg::Processo>>,
    /// Ligando o banco agora (a tela mostra a abertura).
    iniciando: AtomicBool,
    /// O que está acontecendo na partida ("Ligando o banco…").
    etapa: Mutex<Option<String>>,
    ia: Arc<Ia>,
    tarefa_ia: Trabalho,
    painel_ia: PainelIa,
    /// O complemento Financeiro (ADR 0041), quando instalado.
    complementos: Complementos,
}

/// A conexão com o banco como a tela mostra (sem a senha).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ConexaoVisivel {
    /// Servidor do banco.
    pub host: String,
    /// Porta.
    pub porta: u16,
    /// Nome do banco.
    pub banco: String,
}

/// A situação do programa, para a abertura e o rodapé das telas.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusErp {
    /// Versão do Eng ERP.
    pub versao: &'static str,
    /// Ligando o banco agora.
    pub iniciando: bool,
    /// Etapa da partida.
    pub etapa: Option<String>,
    /// O banco está conectado.
    pub conectado: bool,
    /// Por que o banco não ligou.
    pub erro: Option<String>,
    /// A conexão (sem a senha).
    pub conexao: Option<ConexaoVisivel>,
    /// Espaço livre no disco do banco.
    pub disco: Option<SituacaoDisco>,
    /// Pasta dos arquivos do ERP (backups, documentos).
    pub pasta_arquivos: String,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// O programa ainda sem banco (quem liga é [`App::iniciar`]). Lê a configuração do ERP.
    pub fn new() -> Self {
        let config = Arc::new(RwLock::new(Config::carregar()));
        let ia = Arc::new(Ia::new());
        let tarefa_ia = Trabalho::default();
        App {
            db: RwLock::new(None),
            painel_ia: PainelIa::new(config.clone(), ia.clone(), tarefa_ia.clone()),
            config,
            ultimo_erro: RwLock::new(None),
            processo: Mutex::new(None),
            iniciando: AtomicBool::new(true),
            etapa: Mutex::new(None),
            ia,
            tarefa_ia,
            complementos: Complementos::default(),
        }
    }

    /// O programa sobre um banco já aberto (testes e ferramentas).
    pub async fn com_db(db: Db) -> Self {
        let app = App::new();
        *app.db.write().await = Some(db);
        app.iniciando.store(false, Ordering::SeqCst);
        app
    }

    fn definir_etapa(&self, e: Option<&str>) {
        if let Ok(mut g) = self.etapa.lock() {
            *g = e.map(String::from);
        }
    }

    /// Liga o PostgreSQL embutido do ERP (baixa se faltar), conecta e aplica as migrações.
    /// Erros ficam em [`StatusErp::erro`] para a tela mostrar.
    pub async fn iniciar(&self) {
        self.iniciando.store(true, Ordering::SeqCst);
        match self.ligar_banco().await {
            Ok(()) => self.ligar_complementos().await,
            Err(e) => {
                tracing::error!("banco do ERP: {e}");
                *self.ultimo_erro.write().await = Some(e.to_string());
            }
        }
        self.definir_etapa(None);
        self.iniciando.store(false, Ordering::SeqCst);
    }

    /// O banco embutido: acha (ou baixa) o PostgreSQL, garante o banco ligado e conecta.
    async fn ligar_banco(&self) -> Resultado<()> {
        let mut cfg = self.config.read().await.clone();
        // conexão externa configurada à mão no eng-erp.toml: usa ela
        if !cfg.embutido && cfg.conexao.is_some() {
            return self.conectar(&cfg).await;
        }
        if servidor_pg::pasta_pg().is_none() {
            self.definir_etapa(Some("Baixando o banco de dados (PostgreSQL)…"));
            eng_sistema::componentes::instalar_postgres(&Trabalho::default()).await?;
        }
        let base = servidor_pg::pasta_pg().ok_or_else(|| {
            Erro::Regra(
                "O banco de dados (PostgreSQL) não foi encontrado na pasta do programa. Reinstale o Eng ERP."
                    .into(),
            )
        })?;
        let porta = cfg
            .conexao
            .as_ref()
            .filter(|_| cfg.embutido)
            .map(|c| c.porta)
            .unwrap_or_else(servidor_pg::porta_padrao);
        let etapa = |m: &str| self.definir_etapa(Some(m));
        let e = servidor_pg::garantir(&base, porta, &etapa).await?;
        cfg.conexao = Some(e.conexao);
        cfg.embutido = true;
        cfg.pg_dump = Some(servidor_pg::pg_dump(&e.pasta_pg).display().to_string());
        if let Err(err) = cfg.salvar() {
            tracing::warn!("não salvei a configuração: {err}");
        }
        *self.config.write().await = cfg.clone();
        if let Ok(mut p) = self.processo.lock() {
            *p = e.processo;
        }
        self.definir_etapa(Some("Conectando…"));
        self.conectar(&cfg).await
    }

    async fn conectar(&self, cfg: &Config) -> Resultado<()> {
        let c = cfg.conexao.clone().ok_or(Erro::SemConexao)?;
        let pool = crate::banco::conectar(&c).await?;
        *self.db.write().await = Some(pool);
        *self.ultimo_erro.write().await = None;
        Ok(())
    }

    /// Procura e liga o complemento Financeiro (se instalado) e manda o que cobrar. O motivo de não
    /// ligar fica na situação dele; o ERP segue funcionando.
    pub async fn ligar_complementos(&self) {
        let (Ok(db), Some(conexao)) = (self.db().await, self.config.read().await.conexao.clone())
        else {
            return;
        };
        self.complementos.ligar(&db, &conexao).await;
        if self.complementos.situacao().await.ligado {
            if let Err(e) = self.complementos.sincronizar(&db).await {
                tracing::warn!("financeiro: sincronizar: {e}");
            }
        }
    }

    /// O complemento Financeiro.
    pub fn complementos(&self) -> &Complementos {
        &self.complementos
    }

    /// Fecha tudo com calma: cancela a instalação da IA, desliga a IA, fecha o banco e desliga o
    /// PostgreSQL embutido (se fomos nós que o ligamos).
    pub async fn encerrar(&self) {
        self.tarefa_ia.pedir_cancelamento();
        self.complementos.desligar().await;
        self.ia.desligar().await;
        if let Some(pool) = self.db.write().await.take() {
            pool.close().await;
        }
        let processo = self.processo.lock().ok().and_then(|mut p| p.take());
        if let (Some(filho), Some(c)) = (processo, self.config.read().await.conexao.clone()) {
            servidor_pg::desligar(&c, filho).await;
        }
    }

    /// Tarefas de fundo enquanto o programa está aberto: o backup automático do dia (uma vez,
    /// quando o banco estiver pronto), as OS do cronograma dos contratos (uma vez por dia), o que
    /// cobrar para o Financeiro (a cada 10 minutos) e desligar a IA parada há 10 minutos.
    pub fn ligar_tarefas(app: &Arc<App>) {
        // fase 8 (F8-R07): o servidor de campo do Eng Campo, ligado e desligado pelos ajustes
        // (Configurações → Eng Campo); confere a cada 5 segundos, para ligar logo depois do clique
        let campo = app.clone();
        tokio::spawn(async move {
            let mut vigia = eng_erp_campo::Vigia::default();
            loop {
                vigia.conferir(&campo).await;
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });
        let app = app.clone();
        tokio::spawn(async move {
            // o dia em que as OS dos contratos já foram geradas
            let mut os_geradas_em: Option<chrono::NaiveDate> = None;
            let mut minutos: u64 = 0;
            loop {
                tokio::time::sleep(Duration::from_secs(60)).await;
                minutos += 1;
                // o Financeiro recebe o que cobrar a cada 10 minutos
                if minutos.is_multiple_of(10) && app.complementos.situacao().await.ligado {
                    if let Ok(db) = app.db().await {
                        if let Err(e) = app.complementos.sincronizar(&db).await {
                            tracing::warn!("financeiro: sincronizar: {e}");
                        }
                    }
                }
                // a conversa com o Eng CRM (só faz algo com a integração ligada)
                if app.db.read().await.is_some() {
                    if let Err(e) = crate::comandos::crm::conversar(&app).await {
                        tracing::warn!("Eng CRM: {e}");
                    }
                }
                // fase 9 (F9-R02): a conferência semanal das obras no CNO (uma vez por hora, vê se está na hora)
                if minutos.is_multiple_of(60) {
                    if let Ok(db) = app.db().await {
                        if eng_erp_equipamentos::cno::precisa_conferir(&db).await.unwrap_or(false) {
                            let token = app.config().await.receita.token;
                            if let Err(e) = eng_erp_equipamentos::cno::comecar(db, token) {
                                tracing::warn!("CNO: {e}");
                            }
                        }
                    }
                }
                app.ia.desligar_se_ocioso(Duration::from_secs(600)).await;
                let cfg = app.config().await;
                let pronto = app.db.read().await.is_some();
                let hoje = eng_sistema::db::hoje();
                if pronto && os_geradas_em != Some(hoje) {
                    if let Ok(db) = app.db().await {
                        match eng_erp_os::geracao::gerar(&db, hoje).await {
                            Ok(g) => {
                                os_geradas_em = Some(hoje);
                                tracing::info!(
                                    "OS dos contratos: {} novas, {} canceladas",
                                    g.criadas,
                                    g.canceladas
                                );
                            }
                            Err(e) => tracing::warn!("OS dos contratos: {e}"),
                        }
                    }
                }
                if pronto
                    && cfg.backup.automatico
                    && !eng_sistema::manutencao::tem_backup_hoje(&cfg)
                {
                    match eng_sistema::manutencao::fazer_backup(&cfg, true).await {
                        Ok(a) => tracing::info!("backup automático: {}", a.display()),
                        Err(e) => tracing::warn!("backup automático: {e}"),
                    }
                }
            }
        });
    }

    /// A conexão com o banco (erro "sem conexão" enquanto ele não liga).
    pub async fn db(&self) -> Resultado<Db> {
        self.db.read().await.clone().ok_or(Erro::SemConexao)
    }

    /// A configuração atual (uma cópia).
    pub async fn config(&self) -> Config {
        self.config.read().await.clone()
    }

    /// Troca a configuração e grava no disco.
    pub async fn mudar_config(&self, mudar: impl FnOnce(&mut Config)) -> Resultado<Config> {
        let mut c = self.config.write().await;
        mudar(&mut c);
        c.salvar()?;
        Ok(c.clone())
    }

    /// O painel da IA local (status, instalar, usar o modelo do Comercial).
    pub fn painel_ia(&self) -> &PainelIa {
        &self.painel_ia
    }

    /// A situação do programa.
    pub async fn status(&self) -> StatusErp {
        let cfg = self.config.read().await.clone();
        StatusErp {
            versao: crate::VERSAO,
            iniciando: self.iniciando.load(Ordering::SeqCst),
            etapa: self.etapa.lock().ok().and_then(|e| e.clone()),
            conectado: self.db.read().await.is_some(),
            erro: self.ultimo_erro.read().await.clone(),
            conexao: cfg.conexao.as_ref().map(|c| ConexaoVisivel {
                host: c.host.clone(),
                porta: c.porta,
                banco: c.banco.clone(),
            }),
            disco: servidor_pg::situacao_disco(),
            pasta_arquivos: cfg.pasta_arquivos().display().to_string(),
        }
    }

    /// Executa um comando das telas. `args` é um objeto JSON (`null` vale como `{}`).
    pub async fn chamar(&self, cmd: &str, args: Value) -> Resultado<Value> {
        let args = if args.is_null() { json!({}) } else { args };
        // os comandos do complemento Financeiro vão para ele, como vieram (ADR 0041)
        if cmd.starts_with("fin_") {
            return self.complementos.chamar(cmd, args).await;
        }
        match comandos::registro().chamar(self, cmd, args) {
            Some(f) => f.await,
            None => Err(Erro::ComandoDesconhecido(cmd.into())),
        }
    }
}

impl eng_sistema::contexto::Contexto for App {
    async fn db(&self) -> Resultado<Db> {
        App::db(self).await
    }
    async fn config(&self) -> Config {
        App::config(self).await
    }
    async fn mudar_config<F: FnOnce(&mut Config) + Send>(&self, mudar: F) -> Resultado<Config> {
        App::mudar_config(self, mudar).await
    }
    fn ia(&self) -> Arc<Ia> {
        self.ia.clone()
    }
}
