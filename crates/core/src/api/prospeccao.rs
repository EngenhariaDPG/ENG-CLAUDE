//! Prospecção que depende do estado do [`App`]: as tarefas de fundo (importação da Receita,
//! mapa de mercado com a IA, validação de contatos, Raio-X), a fila de campanhas e o correio.
//!
//! As regras ficam nos módulos (`receita`, `mercado_ia`, `validacao`, `raio_x`, `email`,
//! `campanha`); aqui só se liga a regra ao que o `App` guarda (configuração, IA, tarefas em
//! andamento, fila e correio). Os comandos tipados (`comandos::prospeccao`) chamam estes métodos.

use super::{App, EstadoCorreio};
use crate::config::ConfigReceita;
use crate::erro::{Erro, Resultado};
use crate::fila::EstadoFila;
use crate::progresso::{Progresso, Trabalho};
use crate::receita::{self, UfImportada};
use crate::servidor_postgres as servidor_pg;
use crate::{db, email, ia};
use eng_plataforma::dinheiro::milhar as formatar_milhar;
use serde::Serialize;
use ts_rs::TS;

/// Situação da base da Receita importada e da importação em andamento.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusReceita {
    /// UFs já importadas
    pub importadas: Vec<UfImportada>,
    /// espaço que a base ocupa no banco
    pub tamanho_banco_bytes: u64,
    /// limite configurado para a base
    pub limite_bytes: u64,
    /// espaço livre no disco do banco (quando dá para saber)
    pub disco_livre_bytes: Option<u64>,
    /// importação em andamento (ou a última)
    pub tarefa: Progresso,
    /// configuração da importação
    pub config: ConfigReceita,
}

/// As bases públicas em lote do dossiê e a importação em andamento.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusBasesPublicas {
    /// as bases e a situação de cada uma
    pub bases: Vec<crate::dossie::bases::BasePublica>,
    /// UFs que limitam a dívida ativa (as da base da Receita; vazio = o país todo)
    pub ufs: Vec<String>,
    /// importação em andamento (ou a última)
    pub tarefa: Progresso,
}

/// A fila de campanhas: o que está fazendo, quanto falta e se está rodando.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "StatusFila")]
pub struct SituacaoFila {
    /// o que a fila está fazendo agora
    #[serde(flatten)]
    #[ts(flatten)]
    pub estado: EstadoFila,
    /// leads esperando pesquisa ou mensagem
    pub pendentes: i64,
    /// a fila está ligada neste processo
    pub rodando: bool,
}

/// Situação do e-mail: configuração (sem a senha), fila de envios e o correio.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusEmail {
    /// configuração, sem a senha
    pub config: crate::config::EmailPublico,
    /// envios na fila, de hoje e com erro
    pub contagem: email::Contagem,
    /// o que o correio (envio e leitura em segundo plano) fez por último
    pub correio: EstadoCorreio,
}

/// Uso do Maps e a validação em andamento.
#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusValidacao {
    /// uso do Maps no mês
    #[serde(flatten)]
    #[ts(flatten)]
    pub maps: crate::validacao::StatusMaps,
    /// validação de campanha em andamento (ou a última)
    pub tarefa: Progresso,
}

/// Raio-X gravado de uma empresa e a geração em andamento.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RaioXDaEmpresa {
    /// o último Raio-X gerado, se houver
    pub raio_x: Option<crate::raio_x::RaioXGravado>,
    /// geração em andamento (ou a última)
    pub tarefa: Progresso,
}

impl App {
    // ------------------------------------------------------------------ Receita

    /// Base da Receita importada, espaço em disco e a importação em andamento.
    pub(crate) async fn receita_status(&self) -> Resultado<StatusReceita> {
        let db = self.db().await?;
        let cfg = self.config.read().await.receita.clone();
        Ok(StatusReceita {
            importadas: receita::importadas(&db).await?,
            tamanho_banco_bytes: receita::tamanho_banco(&db).await?,
            limite_bytes: (cfg.limite_disco_gb.max(0.0) * 1024.0 * 1024.0 * 1024.0) as u64,
            disco_livre_bytes: crate::disco::espaco_livre(&servidor_pg::pasta_base()),
            tarefa: self.tarefa_receita.ver(),
            config: cfg,
        })
    }

    /// Começa a importar as UFs em segundo plano (uma importação por vez).
    pub(crate) async fn receita_importar(&self, ufs: Vec<String>) -> Resultado<()> {
        let db = self.db().await?;
        let ufs = receita::validar_ufs(&ufs)?;
        let cfg = self.config.read().await.receita.clone();
        let fila = self.fila.clone();
        let titulo = format!("Importando a base da Receita: {}", ufs.join(", "));
        self.tarefa_receita.rodar(
            &titulo,
            "Já existe uma importação em andamento",
            |t| async move {
                let r = receita::importar(&db, &cfg, &ufs, &t).await;
                // empresas novas na base: a fila pode ter o que pesquisar
                fila.cutucar();
                let n = r.map_err(|e| e.to_string())?;
                Ok(format!(
                    "{} estabelecimentos ativos importados ({})",
                    formatar_milhar(n),
                    ufs.join(", ")
                ))
            },
        )
    }

    /// Pede para a importação em andamento parar (ela para no próximo arquivo).
    pub(crate) fn receita_cancelar(&self) {
        self.tarefa_receita.pedir_cancelamento();
    }

    /// Tira uma UF da base local. Não deixa no meio de uma importação.
    pub(crate) async fn receita_remover(&self, uf: &str) -> Resultado<u64> {
        if self.tarefa_receita.ativa() {
            return Err(Erro::Regra(
                "Espere a importação em andamento terminar".into(),
            ));
        }
        receita::remover_uf(&self.db().await?, uf, None).await
    }

    // ----------------------------------------------------------- bases públicas

    /// As bases públicas em lote e a importação em andamento.
    pub(crate) async fn bases_status(&self) -> Resultado<StatusBasesPublicas> {
        let db = self.db().await?;
        Ok(StatusBasesPublicas {
            bases: crate::dossie::bases::situacao(&db).await?,
            ufs: receita::importadas(&db)
                .await?
                .into_iter()
                .map(|u| u.uf)
                .collect(),
            tarefa: self.tarefa_bases.ver(),
        })
    }

    /// Começa a importar as bases pedidas em segundo plano (uma importação por vez). A dívida
    /// ativa fica limitada às UFs da base da Receita.
    pub(crate) async fn bases_importar(
        &self,
        fontes: Vec<String>,
        nao_previdenciaria: bool,
    ) -> Resultado<()> {
        let db = self.db().await?;
        let fontes = crate::dossie::bases::validar(&fontes)?;
        let ufs: Vec<String> = receita::importadas(&db)
            .await?
            .into_iter()
            .map(|u| u.uf)
            .collect();
        self.tarefa_bases.rodar(
            "Importando as bases públicas",
            "Já existe uma importação de bases em andamento",
            |t| async move {
                crate::dossie::bases::importar(&db, &fontes, &ufs, nao_previdenciaria, &t)
                    .await
                    .map_err(|e| e.to_string())
            },
        )
    }

    /// Começa a buscar os editais abertos no PNCP em segundo plano (uma busca por vez).
    pub(crate) async fn editais_buscar(&self) -> Resultado<Progresso> {
        let db = self.db().await?;
        self.tarefa_editais.rodar(
            "Buscando editais abertos",
            "Já existe uma busca de editais em andamento",
            |t| async move {
                crate::editais::buscar(&db, &t)
                    .await
                    .map(|r| r.texto())
                    .map_err(|e| e.to_string())
            },
        )?;
        Ok(self.tarefa_editais.ver())
    }

    /// A busca de editais em andamento (ou a última); `cancelar` pede para parar.
    pub(crate) fn editais_tarefa(&self, cancelar: bool) -> Progresso {
        if cancelar {
            self.tarefa_editais.pedir_cancelamento();
        }
        self.tarefa_editais.ver()
    }

    /// Pede para a importação das bases parar.
    pub(crate) fn bases_cancelar(&self) {
        self.tarefa_bases.pedir_cancelamento();
    }

    /// Abre o navegador com janela no perfil das redes para você entrar com a conta do escritório.
    pub(crate) async fn redes_entrar(&self) -> Resultado<()> {
        let cfg = self.config.read().await.campanhas.clone();
        crate::dossie::redes::abrir_para_login(&cfg)
    }

    // ------------------------------------------------------------- mercado (IA)

    /// Começa o mapa de mercado com a IA (hipóteses, segmentos e motivos) em segundo plano.
    pub(crate) async fn mercado_sugerir(&self, servicos: Vec<i64>) -> Resultado<Progresso> {
        let db = self.db().await?;
        let cfg = self.config.read().await.clone();
        if let Some(p) = ia::instalacao(&cfg.ia).problema {
            return Err(Erro::Regra(format!(
                "A IA não está disponível ({p}). Cadastre motivos, segmentos e hipóteses à mão, ou instale a IA em Configurações."
            )));
        }
        let ia_srv = self.ia.clone();
        self.tarefa_mercado
            .rodar("Mapa de mercado com a IA", "A sugestão já está em andamento", |t| async move {
                let r = crate::mercado_ia::sugerir(&db, &ia_srv, &cfg.ia, &cfg.vendas, &servicos, &t)
                    .await
                    .map_err(|e| e.to_string())?;
                let avisos = if r.avisos.is_empty() {
                    String::new()
                } else {
                    format!(". Avisos: {}", r.avisos.join("; "))
                };
                Ok(format!(
                    "{} hipótese(s), {} segmento(s) e {} motivo(s) novos para {} serviço(s){avisos}",
                    r.hipoteses_novas, r.segmentos_novos, r.motivos_novos, r.servicos,
                ))
            })?;
        Ok(self.tarefa_mercado.ver())
    }

    /// O mapa de mercado em andamento (ou o último).
    pub(crate) fn mercado_tarefa(&self) -> &Trabalho {
        &self.tarefa_mercado
    }

    // --------------------------------------------------------------- validação

    /// Uso do Maps e a validação em andamento.
    pub(crate) async fn validacao_status(&self) -> Resultado<StatusValidacao> {
        let cfg = self.config.read().await.validacao.clone();
        Ok(StatusValidacao {
            maps: crate::validacao::status(&self.db().await?, &cfg).await?,
            tarefa: self.tarefa_validacao.ver(),
        })
    }

    /// Testa a chave do Maps (a informada ou a salva) com uma consulta; sem consulta, procura o
    /// próprio escritório.
    pub(crate) async fn validacao_testar_maps(
        &self,
        chave: Option<String>,
        consulta: Option<String>,
    ) -> Resultado<crate::validacao::TesteMaps> {
        let db = self.db().await?;
        let mut cfg = self.config.read().await.validacao.clone();
        if let Some(k) = chave.filter(|k| !k.trim().is_empty()) {
            cfg.maps_chave = k.trim().to_string();
        }
        let consulta = match consulta.filter(|c| !c.trim().is_empty()) {
            Some(c) => c,
            None => {
                let esc = crate::escritorio::ver(&db).await?;
                let nome = esc
                    .nome_fantasia
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or(esc.razao_social);
                format!("{nome} {}", esc.cidade.unwrap_or_default())
            }
        };
        crate::validacao::testar_maps(&db, &cfg, consulta.trim()).await
    }

    /// Começa a validar os contatos da campanha em segundo plano (uma validação por vez).
    pub(crate) async fn campanha_validar(
        &self,
        id: i64,
        todos: bool,
        maps: Option<bool>,
        ids: Option<Vec<i64>>,
    ) -> Resultado<Progresso> {
        let db = self.db().await?;
        let geral = self.config.read().await.clone();
        let cfg = geral.validacao;
        let nota_minima = crate::campanha::buscar(&db, id)
            .await?
            .nota_minima
            .unwrap_or(geral.campanhas.nota_minima);
        let usar_maps = maps.unwrap_or(cfg.maps_automatico) && cfg.maps_configurado();
        self.tarefa_validacao.rodar(
            "Validação dos contatos",
            "Já há uma validação em andamento",
            |t| async move {
                let r = match ids {
                    Some(ids) => {
                        crate::validacao::validar_leads(
                            &db,
                            &cfg,
                            id,
                            &ids,
                            usar_maps,
                            nota_minima,
                            &t,
                        )
                        .await
                    }
                    None => {
                        crate::validacao::validar_campanha(
                            &db,
                            &cfg,
                            id,
                            !todos,
                            &[],
                            usar_maps,
                            nota_minima,
                            &t,
                        )
                        .await
                    }
                };
                r.map(|r| r.texto()).map_err(|e| e.to_string())
            },
        )?;
        Ok(self.tarefa_validacao.ver())
    }

    /// A validação de campanha em andamento (ou a última).
    pub(crate) fn validacao_tarefa(&self) -> &Trabalho {
        &self.tarefa_validacao
    }

    // ------------------------------------------------------------------ Raio-X

    /// Raio-X gravado da empresa e a geração em andamento.
    pub(crate) async fn raio_x_empresa(&self, id: i64) -> Resultado<RaioXDaEmpresa> {
        Ok(RaioXDaEmpresa {
            raio_x: crate::raio_x::ver_empresa(&self.db().await?, id).await?,
            tarefa: self.tarefa_raiox.ver(),
        })
    }

    /// Começa a gerar o Raio-X da empresa em segundo plano (com pesquisa na web, se ligada).
    pub(crate) async fn raio_x_empresa_gerar(
        &self,
        id: i64,
        usar_ia: bool,
        pesquisar: bool,
    ) -> Resultado<RaioXDaEmpresa> {
        let db = self.db().await?;
        let cfg = self.config.read().await.clone();
        let (db2, ia_srv) = (db.clone(), self.ia.clone());
        let ocupado = "Já há um Raio-X sendo gerado; espere terminar";
        self.tarefa_raiox
            .rodar("Raio-X do cliente", ocupado, |t| async move {
                let mut pesq = if pesquisar && cfg.campanhas.pesquisar_web {
                    crate::pesquisa::Pesquisador::new(&cfg.campanhas).ok()
                } else {
                    None
                };
                let r = crate::raio_x::gerar_empresa(
                    &db2,
                    &cfg,
                    &ia_srv,
                    pesq.as_mut(),
                    id,
                    usar_ia,
                    &t,
                )
                .await;
                if let Some(mut p) = pesq {
                    p.fechar().await;
                }
                let x = r.map_err(|e| e.to_string())?;
                let modo = if x.ia.is_some() { "com IA" } else { "regras" };
                Ok(format!("Raio-X pronto ({modo})"))
            })?;
        self.raio_x_empresa(id).await
    }

    /// Gera (na hora) o Raio-X do lead da campanha.
    pub(crate) async fn raio_x_lead_gerar(
        &self,
        id: i64,
        usar_ia: bool,
    ) -> Resultado<Option<crate::raio_x::RaioXGravado>> {
        let db = self.db().await?;
        let cfg = self.config.read().await.clone();
        crate::raio_x::gerar_lead(&db, &cfg, &self.ia, id, None, usar_ia).await?;
        crate::raio_x::ver_lead(&db, id).await
    }

    // -------------------------------------------------------------------- fila

    /// O que a fila está fazendo, quantos leads esperam e se ela está ligada.
    pub(crate) async fn fila_status(&self) -> Resultado<SituacaoFila> {
        Ok(SituacaoFila {
            estado: self.fila.ver(),
            pendentes: crate::fila::pendentes(&self.db().await?).await?,
            rodando: self.fila.rodando(),
        })
    }

    // ------------------------------------------------------------------ correio

    /// Acorda o correio para mandar o que entrou na fila de envios agora.
    pub(crate) fn acordar_correio(&self) {
        self.correio_acordar.notify_one();
    }

    /// Tira a pausa do correio (depois de um erro de envio) e o acorda.
    pub(crate) fn retomar_correio(&self) {
        if let Ok(mut g) = self.correio.lock() {
            g.pausado_ate = None;
        }
        self.acordar_correio();
    }

    /// Configuração (sem a senha), fila de envios e o que o correio fez por último.
    pub(crate) async fn email_status(&self) -> Resultado<StatusEmail> {
        let cfg = self.config.read().await.email.clone();
        Ok(StatusEmail {
            contagem: email::contagem(&self.db().await?, &cfg).await?,
            config: cfg.publico(),
            correio: self.correio.lock().map(|g| g.clone()).unwrap_or_default(),
        })
    }

    /// Lê a caixa agora (com a IA classificando as respostas, se instalada).
    pub(crate) async fn email_ler_agora(&self) -> Resultado<email::ResultadoLeitura> {
        let db = self.db().await?;
        let cfg = self.config.read().await.clone();
        let ia_ok = ia::disponivel(&cfg.ia);
        let r = email::ler_respostas(
            &db,
            &cfg.email,
            ia_ok.then_some((self.ia.as_ref(), &cfg.ia)),
        )
        .await?;
        if let Ok(mut g) = self.correio.lock() {
            g.ultima_leitura = Some(db::agora());
            g.respostas_na_ultima_leitura = r.respostas;
        }
        Ok(r)
    }

    /// Põe na fila de envios os leads aprovados da campanha; os ainda sem validação são
    /// validados antes (com o Maps só se ele for automático).
    pub(crate) async fn email_enfileirar_campanha(
        &self,
        id: i64,
    ) -> Resultado<email::ResultadoLote> {
        let db = self.db().await?;
        let cfg = self.config.read().await.clone();
        let t = Trabalho::default();
        t.comecar("validação antes do envio");
        crate::validacao::validar_campanha(
            &db,
            &cfg.validacao,
            id,
            true,
            &["aprovado"],
            cfg.validacao.maps_automatico,
            0,
            &t,
        )
        .await?;
        let r = email::enfileirar_campanha(&db, &cfg.email, id).await?;
        self.acordar_correio();
        Ok(r)
    }

    /// Testa a conta de e-mail (a informada no formulário ou a salva).
    pub(crate) async fn email_testar(
        &self,
        email_cfg: Option<crate::config::ConfigEmail>,
    ) -> Resultado<email::TesteEmail> {
        let mut cfg = self.config.read().await.email.clone();
        if let Some(mut e) = email_cfg {
            // senha vazia no formulário = a que já está salva
            if e.senha_app.trim().is_empty() {
                e.senha_app = cfg.senha_app.clone();
            }
            e.endereco = e.endereco.trim().to_lowercase();
            e.senha_app = e.senha_app.replace(' ', "");
            cfg = e;
        }
        if let Ok(mut g) = self.correio.lock() {
            g.pausado_ate = None;
        }
        email::testar(&cfg).await
    }
}
