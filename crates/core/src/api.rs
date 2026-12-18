//! Porta única de entrada: `App::chamar("modulo_verbo", args)`.
//!
//! O app desktop (comando Tauri `chamar`) e o servidor local (`eng serve`, POST
//! `/api/<comando>`) usam exatamente esta função, então as regras são as mesmas.

mod integracao;
mod ligado;
mod prospeccao;
mod prumo;
mod relatorio;
mod sistema;

pub use integracao::{EstadoPorta, IntegracaoTela};
pub use ligado::{EstadoFuncao, FuncaoLigada};
pub use prospeccao::{
    RaioXDaEmpresa, SituacaoFila, StatusBasesPublicas, StatusEmail, StatusReceita, StatusValidacao,
};
pub use sistema::{
    ArquivoGerado, Backups, DadosPreferencias, InstalacaoIniciada, SituacaoSupervisor,
    StatusAtualizacao, StatusIa, StatusSistema,
};

use crate::config::Config;
use crate::db::{self, Db};
use crate::erro::{Erro, Resultado};
use crate::fila::Fila;
use crate::ia::Ia;
use crate::progresso::Trabalho;
use crate::servidor_postgres as servidor_pg;
use eng_plataforma::tarefa::Agendador;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::RwLock;
use ts_rs::TS;

/// O Eng Servidor em execução: banco, configuração, IA, fila das campanhas, trabalhos sob pedido e o estado que as telas leem (ADR 0022: as tarefas de fundo moram em `tarefas/`)
pub struct App {
    db: RwLock<Option<Db>>,
    config: Arc<RwLock<Config>>,
    ultimo_erro: RwLock<Option<String>>,
    /// Processo do PostgreSQL embutido, quando fomos nós que o ligamos.
    processo: Arc<Mutex<Option<servidor_pg::Processo>>>,
    /// O que o vigia do banco viu por último (tarefa `tarefas::banco`).
    banco: Arc<Mutex<EstadoBanco>>,
    encerrando: Arc<AtomicBool>,
    iniciando: RwLock<bool>,
    etapa: Mutex<Option<String>>,
    ia: Arc<Ia>,
    fila: Arc<Fila>,
    tarefa_receita: Trabalho,
    tarefa_ia: Trabalho,
    tarefa_atualizacao: Trabalho,
    tarefa_mercado: Trabalho,
    tarefa_validacao: Trabalho,
    tarefa_raiox: Trabalho,
    tarefa_bases: Trabalho,
    tarefa_editais: Trabalho,
    /// A geração do relatório de funcionamento (fase 26) e o último relatório gerado.
    tarefa_relatorio: Trabalho,
    relatorio: relatorio::Guardado,
    /// A tela da IA local (status, instalar, usar o modelo do Eng ERP): o painel comum aos produtos.
    painel_ia: eng_sistema::painel_ia::PainelIa,
    /// O que as tarefas do supervisor (agenda, backup, fila, atualização) fizeram por último.
    supervisor: Arc<Mutex<EstadoSupervisor>>,
    correio: Arc<Mutex<EstadoCorreio>>,
    correio_acordar: Arc<tokio::sync::Notify>,
    /// Tarefas de fundo (ligadas só no Eng Servidor e no `eng serve`).
    tarefas: Agendador<App>,
    /// A porta de integração com o Eng ERP como o servidor HTTP a deixou (ADR 0039).
    porta_integracao: Arc<Mutex<integracao::EstadoPorta>>,
}

/// Situação do banco vista pelo vigia.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct EstadoBanco {
    /// "ok", "religando", "falhou" (vazio = vigia ainda não olhou)
    pub situacao: String,
    /// Mensagem para a faixa de aviso.
    pub mensagem: Option<String>,
    /// Quedas do banco desde que o servidor ligou.
    pub quedas: u32,
    /// Quando o banco caiu pela última vez.
    pub ultima_queda: Option<chrono::NaiveDateTime>,
    /// Quando o banco voltou pela última vez.
    pub religado_em: Option<chrono::NaiveDateTime>,
}

/// Situação do envio e da leitura de e-mails.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct EstadoCorreio {
    /// "desligado", "aguardando", "fora_do_horario", "pausado", "enviando", "lendo"
    pub situacao: String,
    /// Último e-mail enviado.
    pub ultimo_envio: Option<chrono::NaiveDateTime>,
    /// Última leitura da caixa de entrada.
    pub ultima_leitura: Option<chrono::NaiveDateTime>,
    /// O último erro do correio.
    pub ultimo_erro: Option<String>,
    /// Envios pausados até (depois de erro de login no Gmail)
    pub pausado_ate: Option<chrono::NaiveDateTime>,
    /// Respostas achadas na última leitura.
    pub respostas_na_ultima_leitura: u32,
}

/// O que o supervisor fez por último (aparece em Configurações → Sistema).
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct EstadoSupervisor {
    /// Última volta do supervisor.
    pub ultima_volta: Option<chrono::NaiveDateTime>,
    /// Último backup automático.
    pub ultimo_backup: Option<chrono::NaiveDateTime>,
    /// Arquivo do último backup.
    pub ultimo_backup_arquivo: Option<String>,
    /// Erro do último backup.
    pub ultimo_backup_erro: Option<String>,
    /// Última varredura da agenda.
    pub ultima_varredura: Option<chrono::NaiveDateTime>,
    /// Tarefas criadas na última varredura.
    pub ultima_varredura_criadas: u32,
    /// Erro da última varredura.
    pub ultima_varredura_erro: Option<String>,
    /// Quando a fila das campanhas foi religada (depois de travar)
    pub fila_reiniciada_em: Option<chrono::NaiveDateTime>,
    /// Quando a atualização foi conferida.
    pub atualizacao_verificada_em: Option<chrono::NaiveDateTime>,
    /// A versão nova disponível, se houver.
    pub atualizacao_disponivel: Option<crate::manutencao::Manifesto>,
    /// Erro da conferência da atualização.
    pub atualizacao_erro: Option<String>,
    /// Instalador baixado e pronto para instalar.
    pub atualizacao_pronta: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    /// O estado do programa, ainda sem banco (o `iniciar` conecta). Instala as reações aos eventos
    /// de domínio (`crate::reacoes`).
    pub fn new() -> Self {
        crate::reacoes::instalar();
        let config = Arc::new(RwLock::new(Config::carregar()));
        let ia = Arc::new(Ia::new());
        let tarefa_ia = Trabalho::default();
        App {
            db: RwLock::new(None),
            painel_ia: eng_sistema::painel_ia::PainelIa::new(
                config.clone(),
                ia.clone(),
                tarefa_ia.clone(),
            ),
            config,
            ultimo_erro: RwLock::new(None),
            processo: Arc::new(Mutex::new(None)),
            banco: Arc::new(Mutex::new(EstadoBanco::default())),
            encerrando: Arc::new(AtomicBool::new(false)),
            // começa "iniciando" até a primeira chamada de `iniciar` terminar
            iniciando: RwLock::new(true),
            etapa: Mutex::new(None),
            ia,
            fila: Arc::new(Fila::new()),
            tarefa_receita: Trabalho::default(),
            tarefa_ia,
            tarefa_atualizacao: Trabalho::default(),
            tarefa_mercado: Trabalho::default(),
            tarefa_validacao: Trabalho::default(),
            tarefa_bases: Trabalho::default(),
            tarefa_editais: Trabalho::default(),
            tarefa_raiox: Trabalho::default(),
            tarefa_relatorio: Trabalho::default(),
            relatorio: Default::default(),
            supervisor: Arc::new(Mutex::new(EstadoSupervisor::default())),
            correio: Arc::new(Mutex::new(EstadoCorreio::default())),
            correio_acordar: Arc::new(tokio::sync::Notify::new()),
            tarefas: Agendador::novo(),
            porta_integracao: Arc::new(Mutex::new(integracao::EstadoPorta::default())),
        }
    }

    /// Liga as tarefas de fundo (`crate::tarefas`): só o Eng Servidor e o `eng serve` chamam, uma vez
    /// para a suíte inteira. Elas esperam o banco ficar pronto sozinhas.
    pub fn ligar_tarefas(app: &Arc<App>) {
        crate::tarefas::registrar(&app.tarefas, app);
        app.tarefas.ligar(app.clone());
    }

    /// As tarefas de fundo estão ligadas neste processo?
    pub(crate) fn tarefas_ligadas(&self) -> bool {
        self.tarefas.ligado()
    }

    /// Situação de cada tarefa de fundo.
    pub(crate) fn situacao_tarefas(&self) -> Vec<eng_plataforma::tarefa::SituacaoTarefa> {
        self.tarefas.situacao()
    }

    /// O banco, quando já está conectado e a partida terminou (as tarefas de fundo esperam por ele).
    pub(crate) async fn banco_pronto(&self) -> Option<Db> {
        if self.em_partida().await {
            return None;
        }
        self.db.read().await.clone()
    }

    /// O `iniciar` ainda está ligando o banco.
    pub(crate) async fn em_partida(&self) -> bool {
        *self.iniciando.read().await || self.encerrando.load(Ordering::SeqCst)
    }

    /// O processo do PostgreSQL embutido, quando fomos nós que o ligamos (vigia do banco).
    pub(crate) fn processo_pg(&self) -> &Mutex<Option<servidor_pg::Processo>> {
        &self.processo
    }

    /// O que o vigia do banco viu por último.
    pub(crate) fn estado_banco(&self) -> &Mutex<EstadoBanco> {
        &self.banco
    }

    /// O que as tarefas do supervisor fizeram por último.
    pub(crate) fn estado_supervisor(&self) -> &Mutex<EstadoSupervisor> {
        &self.supervisor
    }

    /// O que o correio fez por último.
    pub(crate) fn estado_correio(&self) -> &Mutex<EstadoCorreio> {
        &self.correio
    }

    /// Aviso que acorda o correio (e-mail novo na fila).
    pub(crate) fn acordador_correio(&self) -> Arc<tokio::sync::Notify> {
        self.correio_acordar.clone()
    }

    fn sup(&self) -> EstadoSupervisor {
        self.supervisor
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    /// Liga a fila agora (se houver banco).
    pub async fn ligar_fila(&self) -> bool {
        match self.db.read().await.clone() {
            Some(db) => {
                self.fila.iniciar(db, self.config.clone(), self.ia.clone());
                true
            }
            None => false,
        }
    }

    /// A fila das campanhas.
    pub fn fila(&self) -> Arc<Fila> {
        self.fila.clone()
    }

    /// A IA local.
    pub fn ia(&self) -> Arc<Ia> {
        self.ia.clone()
    }

    /// O trabalho de importação da base da Receita.
    pub fn tarefa_receita(&self) -> Trabalho {
        self.tarefa_receita.clone()
    }

    /// O trabalho de instalação da IA.
    pub fn tarefa_ia(&self) -> Trabalho {
        self.tarefa_ia.clone()
    }

    fn definir_etapa(&self, e: Option<&str>) {
        if let Ok(mut g) = self.etapa.lock() {
            *g = e.map(String::from);
        }
    }

    /// Liga o PostgreSQL embutido (se for o caso) e conecta. Erros ficam em `sistema_status`.
    pub async fn iniciar(&self) {
        *self.iniciando.write().await = true;
        self.iniciar_interno().await;
        self.definir_etapa(None);
        *self.iniciando.write().await = false;
    }

    async fn iniciar_interno(&self) {
        let mut cfg = self.config.read().await.clone();
        // o instalador baixa o PostgreSQL; se não conseguiu (sem internet), baixa agora
        if servidor_pg::pasta_pg().is_none() && cfg.conexao.as_ref().is_none_or(|_| cfg.embutido) {
            self.definir_etapa(Some("Baixando o banco de dados (PostgreSQL)…"));
            let t = Trabalho::default();
            if let Err(e) = crate::componentes::instalar_postgres(&t).await {
                tracing::error!("download do PostgreSQL: {e}");
            }
        }
        let disponivel = servidor_pg::pasta_pg();
        if cfg.embutido || (cfg.conexao.is_none() && disponivel.is_some()) {
            let Some(base) = disponivel else {
                *self.ultimo_erro.write().await = Some(
                    "O banco de dados que vem com o Eng (PostgreSQL) não foi encontrado na pasta do programa. Reinstale o Eng."
                        .into(),
                );
                return;
            };
            let porta = cfg
                .conexao
                .as_ref()
                .filter(|_| cfg.embutido)
                .map(|c| c.porta)
                .unwrap_or_else(servidor_pg::porta_padrao);
            let etapa = |m: &str| self.definir_etapa(Some(m));
            match servidor_pg::garantir(&base, porta, &etapa).await {
                Ok(e) => {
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
                }
                Err(e) => {
                    tracing::error!("PostgreSQL embutido: {e}");
                    *self.ultimo_erro.write().await = Some(e.to_string());
                    return;
                }
            }
            self.definir_etapa(Some("Conectando…"));
        }
        if let Some(c) = cfg.conexao.clone() {
            match db::conectar(&c).await {
                Ok(pool) => {
                    // uma vez: campanhas e segmentos antigos passam a usar setores cadastrados
                    match crate::publico::migrar_filtros_para_setores(&pool).await {
                        Ok(n) if n > 0 => {
                            tracing::info!("{n} setor(es) criados a partir das campanhas antigas")
                        }
                        Ok(_) => {}
                        Err(e) => tracing::warn!("setores a partir das campanhas: {e}"),
                    }
                    *self.db.write().await = Some(pool);
                    *self.ultimo_erro.write().await = None;
                }
                Err(e) => {
                    tracing::warn!("falha ao conectar: {e}");
                    *self.ultimo_erro.write().await = Some(e.to_string());
                }
            }
        }
    }

    /// Fecha a conexão e desliga o PostgreSQL embutido, se fomos nós que o ligamos.
    pub async fn encerrar(&self) {
        self.encerrando.store(true, Ordering::SeqCst);
        self.tarefas.parar();
        self.fila.pedir_parada();
        self.tarefa_receita.pedir_cancelamento();
        self.tarefa_bases.pedir_cancelamento();
        self.tarefa_editais.pedir_cancelamento();
        self.tarefa_ia.pedir_cancelamento();
        self.ia.desligar().await;
        if let Some(pool) = self.db.write().await.take() {
            pool.close().await;
        }
        let processo = self.processo.lock().ok().and_then(|mut p| p.take());
        if let Some(filho) = processo {
            if let Some(c) = self.config.read().await.conexao.clone() {
                servidor_pg::desligar(&c, filho).await;
            }
        }
    }

    /// Só o Eng Servidor chama, depois de `encerrar`: ele é o único dono do banco embutido na suíte.
    /// Desliga o PostgreSQL embutido mesmo que não tenha sido ligado por esta instância (parada no
    /// meio da inicialização, sobra de uma queda), para não ficar banco ligado sem dono — o
    /// instalador não conseguiria atualizar o PostgreSQL.
    pub async fn desligar_bancos_sem_dono(&self) {
        let cfg = self.config.read().await.clone();
        if cfg.embutido || cfg.conexao.is_none() {
            let porta = cfg
                .conexao
                .as_ref()
                .filter(|_| cfg.embutido)
                .map(|c| c.porta)
                .unwrap_or_else(servidor_pg::porta_padrao);
            if servidor_pg::desligar_na_porta(porta).await {
                tracing::warn!("PostgreSQL embutido estava ligado sem dono; desliguei");
            }
        }
    }

    /// Usa um pool já aberto (testes e ferramentas).
    pub async fn com_db(db: Db) -> Self {
        let app = App::new();
        *app.db.write().await = Some(db);
        *app.iniciando.write().await = false;
        app
    }

    /// A conexão com o banco (erro se ainda não conectou)
    pub async fn db(&self) -> Resultado<Db> {
        self.db.read().await.clone().ok_or(Erro::SemConexao)
    }

    /// A configuração atual (uma cópia)
    pub async fn config(&self) -> Config {
        self.config.read().await.clone()
    }

    /// Executa um comando. `args` é sempre um objeto JSON (pode ser `null`).
    pub async fn chamar(&self, cmd: &str, args: Value) -> Resultado<Value> {
        self.despachar(cmd, args).await
    }

    /// Acha o comando no registro dos módulos (ADR 0022) e o executa. Em caixa: cada comando roda
    /// no seu próprio quadro de pilha (o Prumo chama comandos de dentro de comandos).
    fn despachar<'a>(&'a self, cmd: &'a str, args: Value) -> crate::comandos::Futuro<'a> {
        let args = if args.is_null() { json!({}) } else { args };
        match crate::comandos::registro().chamar(self, cmd, args) {
            Some(f) => f,
            None => Box::pin(async move { Err(Erro::ComandoDesconhecido(cmd.into())) }),
        }
    }

    /// Comando do Eng pedido de dentro de outro (o Prumo); no heap: o despacho é um future
    /// grande.
    pub(crate) fn chamar_aninhado<'a>(
        &'a self,
        cmd: &'a str,
        args: Value,
    ) -> crate::comandos::Futuro<'a> {
        self.despachar(cmd, args)
    }

    /// Backup com `pg_dump` em `<pasta_arquivos>/backups/` (sem os dados da base da Receita,
    /// que pode ser baixada de novo).
    pub async fn backup(&self) -> Resultado<PathBuf> {
        self.backup_com(false).await
    }

    /// Backup; o `automatico` entra no rodízio de 14 diários + 1 mensal.
    pub async fn backup_com(&self, automatico: bool) -> Resultado<PathBuf> {
        let cfg = self.config.read().await.clone();
        crate::manutencao::fazer_backup(&cfg, automatico).await
    }
}

/// Abre um link no programa padrão (agora na base comum: [`eng_sistema::abrir::link`]).
pub(crate) fn abrir_externo(url: &str) -> Resultado<()> {
    eng_sistema::abrir::link(url)
}

/// Abre uma pasta (ou mostra um arquivo) no Explorador ([`eng_sistema::abrir::pasta`]).
pub(crate) fn abrir_pasta(caminho: &str) -> Resultado<()> {
    eng_sistema::abrir::pasta(caminho)
}

impl eng_sistema::contexto::Contexto for App {
    async fn db(&self) -> Resultado<Db> {
        App::db(self).await
    }

    async fn config(&self) -> Config {
        App::config(self).await
    }

    async fn mudar_config<F: FnOnce(&mut Config) + Send>(&self, mudar: F) -> Resultado<Config> {
        let mut c = self.config.write().await;
        mudar(&mut c);
        c.salvar()?;
        Ok(c.clone())
    }

    fn ia(&self) -> Arc<Ia> {
        App::ia(self)
    }
}
