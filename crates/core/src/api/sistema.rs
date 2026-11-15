//! Sistema: situação do Eng, preferências, supervisor, IA local, atualização, backups e a ligação
//! com o banco. É o que a tela de Configurações e a barra de situação mostram.
//!
//! As regras de cada parte da configuração ficam em `config` (e em `ia`/`email`); aqui o [`App`]
//! junta o que só ele sabe (banco ligado, tarefas, fila, supervisor) e grava a configuração.

use super::{App, EstadoBanco, EstadoSupervisor};
use crate::config::{
    ConfigAgenda, ConfigAtualizacao, ConfigBackup, ConfigCampanhas, ConfigConexao, ConfigEmail,
    ConfigIa, ConfigReceita, ConfigValidacao, ConfigVendas, Preferencias,
};
use crate::erro::{Erro, Resultado};
use crate::ia;
use crate::manutencao::{self, ArquivoBackup, Manifesto};
use crate::progresso::Progresso;
use crate::servidor_postgres as servidor_pg;
use crate::{db, VERSAO};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Conexão com o banco, sem a senha.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ConexaoPublica {
    /// servidor
    pub host: String,
    /// porta
    pub porta: u16,
    /// usuário
    pub usuario: String,
    /// nome do banco
    pub banco: String,
}

/// Situação do Eng: versão, banco, pasta dos arquivos e disco.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusSistema {
    /// versão instalada
    pub versao: &'static str,
    /// há uma conexão configurada
    pub configurado: bool,
    /// o banco está conectado agora
    pub conectado: bool,
    /// a conexão configurada (sem a senha)
    pub conexao: Option<ConexaoPublica>,
    /// pasta dos arquivos do Eng
    pub pasta_arquivos: String,
    /// onde fica o arquivo de configuração
    pub arquivo_config: String,
    /// último erro ao ligar o banco
    pub erro: Option<String>,
    /// o Eng está ligando o banco
    pub iniciando: bool,
    /// etapa da partida (para a tela de abertura)
    pub etapa: Option<String>,
    /// usa o PostgreSQL embutido
    pub embutido: bool,
    /// o PostgreSQL embutido está instalado
    pub embutido_disponivel: bool,
    /// motor do banco (sempre "postgres")
    pub motor: &'static str,
    /// o que o vigia do banco viu
    pub banco: EstadoBanco,
    /// espaço livre no disco do banco
    pub disco: Option<crate::disco::SituacaoDisco>,
}

/// Uma peça do Eng vista pelo supervisor.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ItemSupervisor {
    /// identificador da peça
    pub id: &'static str,
    /// nome para a tela
    pub nome: &'static str,
    /// está funcionando
    pub ok: bool,
    /// situação em uma frase
    pub texto: String,
}

/// Situação de cada peça do Eng (Configurações → Sistema).
#[derive(Debug, Clone, Serialize, TS)]
pub struct SituacaoSupervisor {
    /// versão instalada
    pub versao: &'static str,
    /// banco, fila, IA, navegador, backup, agenda e Receita
    pub itens: Vec<ItemSupervisor>,
    /// o que o supervisor fez por último
    pub supervisor: EstadoSupervisor,
    /// cada tarefa de fundo: voltas, a última e o último erro
    pub tarefas: Vec<eng_plataforma::tarefa::SituacaoTarefa>,
}

/// Situação da atualização do Eng.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusAtualizacao {
    /// versão instalada
    pub versao_atual: &'static str,
    /// versão nova achada, se houver
    pub disponivel: Option<Manifesto>,
    /// quando foi a última verificação
    pub verificada_em: Option<chrono::NaiveDateTime>,
    /// erro da última verificação
    pub erro: Option<String>,
    /// instalador baixado e conferido, pronto para rodar
    pub pronta: Option<String>,
    /// download em andamento (ou o último)
    pub tarefa: Progresso,
}

/// Resposta ao pedido de instalar a atualização: o Eng fecha para o instalador rodar.
#[derive(Debug, Clone, Serialize, TS)]
pub struct InstalacaoIniciada {
    /// o instalador foi aberto
    pub ok: bool,
    /// a tela deve fechar o Eng
    pub fechar: bool,
}

/// Situação da IA local (o tipo é o do painel comum da IA, ADR 0040).
pub use eng_sistema::painel_ia::StatusIa;

/// Backups guardados.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Backups {
    /// pasta dos backups
    pub pasta: String,
    /// arquivos, do mais novo para o mais velho
    pub arquivos: Vec<ArquivoBackup>,
    /// configuração do backup
    pub config: ConfigBackup,
}

/// Arquivo gerado (backup, diagnóstico).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ArquivoGerado {
    /// caminho completo do arquivo
    pub arquivo: String,
}

/// Preferências mudadas na tela; cada parte que vier substitui a atual depois de conferida.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosPreferencias {
    /// IA local
    pub ia: Option<ConfigIa>,
    /// base da Receita
    pub receita: Option<ConfigReceita>,
    /// campanhas e fila
    pub campanhas: Option<ConfigCampanhas>,
    /// agenda
    pub agenda: Option<ConfigAgenda>,
    /// vendas
    pub vendas: Option<ConfigVendas>,
    /// backup
    pub backup: Option<ConfigBackup>,
    /// atualizações
    pub atualizacao: Option<ConfigAtualizacao>,
    /// e-mail (senha vazia mantém a atual)
    pub email: Option<ConfigEmail>,
    /// validação (chave vazia mantém a atual; "-" apaga)
    pub validacao: Option<ConfigValidacao>,
}

impl App {
    /// Situação do Eng: versão, banco, pasta dos arquivos e disco.
    pub(crate) async fn status(&self) -> Resultado<StatusSistema> {
        let cfg = self.config.read().await.clone();
        Ok(StatusSistema {
            versao: VERSAO,
            configurado: cfg.conexao.is_some(),
            conectado: self.db.read().await.is_some(),
            conexao: cfg.conexao.as_ref().map(|c| ConexaoPublica {
                host: c.host.clone(),
                porta: c.porta,
                usuario: c.usuario.clone(),
                banco: c.banco.clone(),
            }),
            pasta_arquivos: cfg.pasta_arquivos().display().to_string(),
            arquivo_config: crate::config::caminho_config().display().to_string(),
            erro: self.ultimo_erro.read().await.clone(),
            iniciando: *self.iniciando.read().await,
            etapa: self.etapa.lock().ok().and_then(|e| e.clone()),
            embutido: cfg.embutido,
            embutido_disponivel: servidor_pg::pasta_pg().is_some(),
            motor: "postgres",
            banco: self.banco.lock().map(|b| b.clone()).unwrap_or_default(),
            disco: servidor_pg::situacao_disco(),
        })
    }

    /// As preferências para a tela (sem segredos).
    pub(crate) async fn preferencias(&self) -> Preferencias {
        self.config.read().await.preferencias()
    }

    /// Confere e grava as preferências mudadas; acorda a fila e o correio para usarem as novas.
    pub(crate) async fn salvar_preferencias(
        &self,
        d: DadosPreferencias,
    ) -> Resultado<Preferencias> {
        {
            let mut c = self.config.write().await;
            // confere tudo antes de mexer: um erro não deixa a configuração pela metade
            let ia_cfg = d.ia.map(ia::conferir_config).transpose()?;
            let receita = d.receita.map(ConfigReceita::conferir).transpose()?;
            let campanhas = d.campanhas.map(ConfigCampanhas::conferir).transpose()?;
            let agenda = d.agenda.map(ConfigAgenda::conferir).transpose()?;
            let vendas = d.vendas.map(ConfigVendas::conferir).transpose()?;
            let backup = d.backup.map(ConfigBackup::conferir).transpose()?;
            let atualizacao = d.atualizacao.map(ConfigAtualizacao::conferir).transpose()?;
            let email = d
                .email
                .map(|e| crate::email::conferir_config(e, &c.email))
                .transpose()?;
            let validacao = d.validacao.map(|v| v.conferir(&c.validacao)).transpose()?;
            if let Some(x) = ia_cfg {
                c.ia = x;
            }
            if let Some(x) = receita {
                c.receita = x;
            }
            if let Some(x) = campanhas {
                c.campanhas = x;
            }
            if let Some(x) = agenda {
                c.agenda = x;
            }
            if let Some(x) = vendas {
                c.vendas = x;
            }
            if let Some(x) = backup {
                c.backup = x;
            }
            if let Some(x) = atualizacao {
                c.atualizacao = x;
            }
            if let Some(x) = email {
                c.email = x;
            }
            if let Some(x) = validacao {
                c.validacao = x;
            }
            c.salvar()?;
        }
        self.fila.cutucar();
        self.correio_acordar.notify_one();
        Ok(self.preferencias().await)
    }

    /// Pausa ou retoma a fila das campanhas (o mesmo que a caixa nas Configurações → Campanhas).
    pub(crate) async fn pausar_fila(&self, pausada: bool) -> Resultado<()> {
        {
            let mut c = self.config.write().await;
            c.campanhas.fila_pausada = pausada;
            c.salvar()?;
        }
        self.fila.cutucar();
        Ok(())
    }

    // ---------------------------------------------------------------- atualização

    /// Situação da atualização (a versão nova, se achada, e o download).
    pub(crate) fn atualizacao_status(&self) -> StatusAtualizacao {
        let s = self.sup();
        StatusAtualizacao {
            versao_atual: VERSAO,
            disponivel: s.atualizacao_disponivel,
            verificada_em: s.atualizacao_verificada_em,
            erro: s.atualizacao_erro,
            pronta: s.atualizacao_pronta,
            tarefa: self.tarefa_atualizacao.ver(),
        }
    }

    /// Procura agora uma versão nova no endereço das atualizações.
    pub(crate) async fn atualizacao_verificar(&self) -> Resultado<StatusAtualizacao> {
        let url = self.config.read().await.atualizacao.url.clone();
        let r = manutencao::buscar_manifesto(&url).await;
        if let Ok(mut g) = self.supervisor.lock() {
            g.atualizacao_verificada_em = Some(db::agora());
            match &r {
                Ok(m) => {
                    g.atualizacao_erro = None;
                    g.atualizacao_disponivel =
                        manutencao::versao_maior(&m.versao, VERSAO).then(|| m.clone());
                }
                Err(e) => g.atualizacao_erro = Some(e.to_string()),
            }
        }
        r?;
        Ok(self.atualizacao_status())
    }

    /// Começa a baixar (e conferir) a versão nova em segundo plano.
    pub(crate) fn atualizacao_baixar(&self) -> Resultado<StatusAtualizacao> {
        let m = self
            .sup()
            .atualizacao_disponivel
            .ok_or_else(|| Erro::Regra("Nenhuma versão nova encontrada".into()))?;
        let estado = self.supervisor.clone();
        let titulo = format!("Baixando o Eng {}", m.versao);
        self.tarefa_atualizacao.rodar(
            &titulo,
            "O download já está em andamento",
            |t| async move {
                let p = manutencao::baixar_atualizacao(&m, &t)
                    .await
                    .map_err(|e| e.to_string())?;
                if let Ok(mut g) = estado.lock() {
                    g.atualizacao_pronta = Some(p.display().to_string());
                }
                Ok(format!("Eng {} baixado e conferido", m.versao))
            },
        )?;
        Ok(self.atualizacao_status())
    }

    /// Faz um backup e abre o instalador baixado; a tela fecha o Eng em seguida.
    pub(crate) async fn atualizacao_instalar(&self) -> Resultado<InstalacaoIniciada> {
        let p = self
            .sup()
            .atualizacao_pronta
            .ok_or_else(|| Erro::Regra("Baixe a atualização primeiro".into()))?;
        // backup antes de trocar de versão
        if self.db.read().await.is_some() {
            if let Err(e) = self.backup_com(false).await {
                tracing::warn!("backup antes da atualização: {e}");
            }
        }
        manutencao::executar_instalador(std::path::Path::new(&p))?;
        Ok(InstalacaoIniciada {
            ok: true,
            fechar: true,
        })
    }

    // ------------------------------------------------------------------ backups

    /// Pasta, arquivos e configuração dos backups.
    pub(crate) async fn backups(&self) -> Backups {
        let cfg = self.config.read().await.clone();
        Backups {
            pasta: manutencao::pasta_backups(&cfg).display().to_string(),
            arquivos: manutencao::listar_backups(&cfg),
            config: cfg.backup,
        }
    }

    /// Gera o arquivo de diagnóstico (situação, configuração sem segredos e o log).
    pub(crate) async fn diagnostico(&self) -> Resultado<ArquivoGerado> {
        let cfg = self.config.read().await.clone();
        let situacao = match self.supervisor_status().await {
            Ok(s) => serde_json::to_value(s).unwrap_or_default(),
            Err(_) => serde_json::Value::Null,
        };
        let arq = manutencao::gerar_diagnostico(&cfg, &situacao)?;
        Ok(ArquivoGerado {
            arquivo: arq.display().to_string(),
        })
    }

    // ----------------------------------------------------------------------- IA

    /// Situação da IA local (o painel comum: o hardware é detectado uma vez por sessão).
    pub(crate) async fn ia_status(&self) -> Resultado<StatusIa> {
        Ok(self.painel_ia.status().await)
    }

    /// Passa a usar um modelo que o Eng ERP já baixou (sem baixar de novo; ADR 0040).
    pub(crate) async fn ia_usar_de_outro(&self, modelo: &str) -> Resultado<StatusIa> {
        let r = self.painel_ia.usar_de_outro(modelo).await?;
        self.fila.cutucar();
        Ok(r)
    }

    /// Busca modelos GGUF no Hugging Face.
    pub(crate) async fn ia_hf_buscar(&self, texto: &str) -> Resultado<Vec<ia::RepoHf>> {
        let cfg = self.config.read().await.ia.clone();
        ia::buscar_hf(&cfg, texto).await
    }

    /// Os arquivos GGUF de um repositório do Hugging Face.
    pub(crate) async fn ia_hf_arquivos(&self, repo: &str) -> Resultado<Vec<ia::ArquivoHf>> {
        let cfg = self.config.read().await.ia.clone();
        ia::arquivos_hf(&cfg, repo).await
    }

    /// Adiciona um arquivo do Hugging Face à lista de modelos (conferido lá antes). Não baixa:
    /// baixar e instalar é o mesmo botão dos outros modelos.
    pub(crate) async fn ia_hf_adicionar(&self, repo: &str, arquivo: &str) -> Resultado<StatusIa> {
        let cfg = self.config.read().await.ia.clone();
        let novo = ia::conferir_hf(&cfg, repo, arquivo).await?;
        {
            let mut c = self.config.write().await;
            if !c
                .ia
                .modelos_hf
                .iter()
                .any(|m| m.repo == novo.repo && m.arquivo == novo.arquivo)
            {
                c.ia.modelos_hf.push(novo);
                c.salvar()?;
            }
        }
        self.ia_status().await
    }

    /// Pede para a instalação da IA parar.
    pub(crate) fn ia_cancelar(&self) {
        self.painel_ia.cancelar();
    }

    /// Instala a IA em segundo plano (padrão: o recomendado para este computador; o que o Eng ERP
    /// já baixou é aproveitado). No fim a fila das campanhas é acordada para voltar a escrever.
    pub(crate) async fn ia_instalar(
        &self,
        modelo: Option<String>,
        backend: Option<String>,
    ) -> Resultado<StatusIa> {
        let fila = self.fila.clone();
        self.painel_ia
            .instalar(modelo, backend, move || fila.cutucar())
            .await
    }

    /// Liga o Eng a um PostgreSQL próprio (desliga o embutido, se estava ligado).
    pub(crate) async fn configurar(
        &self,
        mut conexao: ConfigConexao,
        pasta: Option<String>,
    ) -> Resultado<StatusSistema> {
        conexao.host = conexao.host.trim().to_string();
        conexao.usuario = conexao.usuario.trim().to_string();
        conexao.banco = conexao.banco.trim().to_string();
        // senha vazia + mesma conexão já salva = mantém a senha atual
        {
            let atual = self.config.read().await;
            if let Some(c) = &atual.conexao {
                if conexao.senha.is_empty()
                    && c.host == conexao.host
                    && c.usuario == conexao.usuario
                    && c.porta == conexao.porta
                {
                    conexao.senha = c.senha.clone();
                }
            }
        }
        let pool = db::conectar(&conexao).await?;
        // trocar para um PostgreSQL próprio desliga o embutido que estiver ligado
        let processo = self.processo.lock().ok().and_then(|mut p| p.take());
        if let Some(filho) = processo {
            if let Some(c) = self.config.read().await.conexao.clone() {
                servidor_pg::desligar(&c, filho).await;
            }
        }
        {
            let mut cfg = self.config.write().await;
            cfg.embutido = false;
            cfg.conexao = Some(conexao);
            if let Some(p) = pasta {
                cfg.pasta_arquivos = Some(p).filter(|s| !s.trim().is_empty());
            }
            cfg.salvar()?;
        }
        if let Some(antigo) = self.db.write().await.replace(pool) {
            antigo.close().await;
        }
        *self.ultimo_erro.write().await = None;
        self.status().await
    }

    // ------------------------------------------------------------------ supervisor

    /// Situação de cada peça do Eng (banco, fila, IA, navegador, backup, agenda, Receita).
    pub(crate) async fn supervisor_status(&self) -> Resultado<SituacaoSupervisor> {
        let cfg = self.config.read().await.clone();
        let sup = self.sup();
        let itens = vec![
            self.item_banco(cfg.embutido).await,
            self.item_fila(),
            item_ia(&cfg),
            self.item_navegador(&cfg),
            item_backup(&cfg, &sup),
            item_agenda(&sup),
            self.item_receita(),
        ];
        Ok(SituacaoSupervisor {
            versao: VERSAO,
            itens,
            supervisor: sup,
            tarefas: self.situacao_tarefas(),
        })
    }

    async fn item_banco(&self, embutido: bool) -> ItemSupervisor {
        let (ok, texto) = match self.db.read().await.clone() {
            Some(db) => match eng_plataforma::banco::responde(&db).await {
                Ok(_) if embutido => (true, "Banco de dados do Eng ligado".to_string()),
                Ok(_) => (true, "Conectado ao PostgreSQL".to_string()),
                Err(e) => (false, format!("Banco não responde: {e}")),
            },
            None => (
                false,
                self.ultimo_erro
                    .read()
                    .await
                    .clone()
                    .unwrap_or_else(|| "Sem conexão com o banco".into()),
            ),
        };
        ItemSupervisor {
            id: "banco",
            nome: "Banco de dados",
            ok,
            texto,
        }
    }

    fn item_fila(&self) -> ItemSupervisor {
        let fila = self.fila.ver();
        // na CLI de um comando só a fila não roda: não é problema
        let auto = self.tarefas_ligadas();
        let rodando = self.fila.rodando();
        let texto = match (rodando, &fila.ultimo_erro) {
            (false, _) if auto => "Parada".to_string(),
            (false, _) => "Roda com o app aberto (ou eng serve)".to_string(),
            (true, Some(e)) => format!("Último erro: {e}"),
            (true, None) => format!(
                "{} · {} lead(s) nesta sessão",
                fila.situacao, fila.processados
            ),
        };
        ItemSupervisor {
            id: "fila",
            nome: "Fila de campanhas",
            ok: (rodando || !auto) && fila.ultimo_erro.is_none(),
            texto,
        }
    }

    fn item_navegador(&self, cfg: &crate::config::Config) -> ItemSupervisor {
        let texto = if self.fila.ver().navegador {
            "Aberto (pesquisando)"
        } else if cfg.campanhas.usar_navegador {
            "Fechado (abre quando precisa)"
        } else {
            "Desligado nas configurações"
        };
        ItemSupervisor {
            id: "navegador",
            nome: "Navegador da pesquisa",
            ok: true,
            texto: texto.into(),
        }
    }

    fn item_receita(&self) -> ItemSupervisor {
        let tr = self.tarefa_receita.ver();
        let texto = if tr.ativo {
            tr.titulo.clone()
        } else if let Some(e) = &tr.erro {
            format!("Última falhou: {e}")
        } else {
            "Parada".to_string()
        };
        ItemSupervisor {
            id: "receita",
            nome: "Importação da Receita",
            ok: tr.erro.is_none(),
            texto,
        }
    }
}

fn item_ia(cfg: &crate::config::Config) -> ItemSupervisor {
    let inst = ia::instalacao(&cfg.ia);
    let texto = match &inst.problema {
        Some(p) => format!("{p} (as campanhas seguem com modelos de mensagem e pesquisa manual)"),
        None => "Instalada".into(),
    };
    ItemSupervisor {
        id: "ia",
        nome: "IA local",
        ok: inst.problema.is_none(),
        texto,
    }
}

fn item_backup(cfg: &crate::config::Config, sup: &EstadoSupervisor) -> ItemSupervisor {
    let ultimo = manutencao::listar_backups(cfg).into_iter().next();
    let texto = match (&sup.ultimo_backup_erro, &ultimo) {
        (Some(e), _) => format!("Falhou: {e}"),
        (None, Some(b)) if b.bytes >= 1 << 20 => {
            format!("Último: {} ({} MB)", b.nome, b.bytes >> 20)
        }
        (None, Some(b)) => format!("Último: {} ({} KB)", b.nome, (b.bytes >> 10).max(1)),
        (None, None) if cfg.backup.automatico => "Ainda não feito hoje".into(),
        (None, None) => "Automático desligado".into(),
    };
    let ok = !cfg.backup.automatico
        || manutencao::tem_backup_hoje(cfg)
        || sup.ultimo_backup_erro.is_none();
    ItemSupervisor {
        id: "backup",
        nome: "Backup diário",
        ok,
        texto,
    }
}

fn item_agenda(sup: &EstadoSupervisor) -> ItemSupervisor {
    let texto = match (&sup.ultima_varredura_erro, sup.ultima_varredura) {
        (Some(e), _) => e.clone(),
        (None, Some(d)) => format!(
            "Revisada às {} ({} nova(s))",
            d.format("%H:%M"),
            sup.ultima_varredura_criadas
        ),
        (None, None) => "Ainda não revisada nesta sessão".into(),
    };
    ItemSupervisor {
        id: "agenda",
        nome: "Agenda",
        ok: sup.ultima_varredura_erro.is_none(),
        texto,
    }
}
