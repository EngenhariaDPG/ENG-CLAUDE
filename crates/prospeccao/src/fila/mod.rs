//! Fila das campanhas: roda em segundo plano enquanto o Eng está aberto.
//! Pega o lead de maior prioridade das campanhas ativas, pesquisa na internet,
//! pede a análise à IA local e, se a nota passar do mínimo, escreve as mensagens.
//!
//! Tudo fica no banco, então fechar o programa no meio não perde nada: ao abrir
//! de novo, quem estava "pesquisando" volta para a fila.

mod analise;
mod mensagens;

use crate::campanha::{self, Campanha, Canal, Lead, Leads, PesquisaFeita, Tom};
use crate::pesquisa::{Alvo, Coleta, Pesquisador};
use crate::receita;
use analise::pesquisar_e_analisar;
pub use analise::prompt_analise;
use eng_base::cnpj::capitalizar;
use eng_base::escritorio::{self, Escritorio};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::Config;
use eng_sistema::db::Db;
use eng_sistema::ia::{self, Esquema, Ia};
use mensagens::gerar_mensagens;
pub use mensagens::renderizar;
use serde::Serialize;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{Notify, RwLock};
use ts_rs::TS;

/// O que a fila das campanhas está fazendo (para a tela)
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct EstadoFila {
    /// "parada", "aguardando", "trabalhando", "pausada", "sem_ia", "sem_banco"
    pub situacao: String,
    /// Mensagem para a tela.
    pub mensagem: Option<String>,
    /// Lead (id).
    pub lead_id: Option<i64>,
    /// Nome do lead (para mostrar).
    pub lead_nome: Option<String>,
    /// Código da campanha do lead atual.
    pub campanha: Option<String>,
    /// "pesquisando na internet", "analisando com a IA", "escrevendo mensagens"
    pub passo: Option<String>,
    /// Leads processados nesta sessão.
    pub processados: u64,
    /// O último erro.
    pub ultimo_erro: Option<String>,
    /// Média de segundos por lead nesta sessão.
    pub segundos_por_lead: Option<f64>,
    /// A pesquisa está usando o navegador (sites que só abrem com JavaScript)
    pub navegador: bool,
    /// O buscador em uso ("Google", "DuckDuckGo (o Google pediu verificação)"…); vazio = ainda
    /// não pesquisou nesta sessão.
    pub buscador: Option<String>,
    /// Quando um buscador pediu verificação ("não sou um robô") pela última vez nesta sessão.
    #[ts(type = "string | null")]
    pub verificacao_em: Option<chrono::NaiveDateTime>,
}

/// A fila das campanhas: roda em segundo plano enquanto o Eng está aberto.
#[derive(Default)]
pub struct Fila {
    estado: Mutex<EstadoFila>,
    acordar: Notify,
    rodando: AtomicBool,
    parar: AtomicBool,
}

impl Fila {
    /// Fila parada.
    pub fn new() -> Fila {
        Fila {
            estado: Mutex::new(EstadoFila {
                situacao: "parada".into(),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    /// O que a fila está fazendo agora.
    pub fn ver(&self) -> EstadoFila {
        self.estado.lock().map(|e| e.clone()).unwrap_or_default()
    }

    fn mudar(&self, f: impl FnOnce(&mut EstadoFila)) {
        if let Ok(mut e) = self.estado.lock() {
            f(&mut e);
        }
    }

    /// Avisa a fila que há trabalho novo (campanha criada, lead reenviado…).
    pub fn cutucar(&self) {
        self.acordar.notify_one();
    }

    /// A fila está rodando?
    pub fn rodando(&self) -> bool {
        self.rodando.load(Ordering::SeqCst)
    }

    /// Pede para a fila parar depois do lead atual.
    pub fn pedir_parada(&self) {
        self.parar.store(true, Ordering::SeqCst);
        self.acordar.notify_one();
    }

    /// Liga o laço da fila (uma vez só).
    pub fn iniciar(self: &Arc<Self>, db: Db, config: Arc<RwLock<Config>>, ia: Arc<Ia>) {
        if self.rodando.swap(true, Ordering::SeqCst) {
            return;
        }
        self.parar.store(false, Ordering::SeqCst);
        let fila = self.clone();
        tokio::spawn(async move {
            fila.laco(db, config, ia).await;
            fila.rodando.store(false, Ordering::SeqCst);
            fila.mudar(|e| e.situacao = "parada".into());
        });
    }

    async fn laco(&self, db: Db, config: Arc<RwLock<Config>>, ia: Arc<Ia>) {
        // quem ficou "pesquisando" numa sessão interrompida volta para a fila
        let _ = Leads::devolver_interrompidos(&db).await;
        let mut pesquisador: Option<Pesquisador> = None;
        let mut tempos: Vec<f64> = Vec::new();
        let mut ocioso_desde = Instant::now();
        while !self.parar.load(Ordering::SeqCst) {
            let cfg = config.read().await.clone();
            if cfg.campanhas.fila_pausada {
                self.esperando(
                    "pausada",
                    Some("Fila pausada em Configurações → Campanhas".into()),
                );
                self.dormir(&mut pesquisador, &ia, &mut ocioso_desde).await;
                continue;
            }
            let proximo = match proximo_lead(&db).await {
                Ok(p) => p,
                Err(e) => {
                    self.esperando("sem_banco", Some(e.to_string()));
                    self.dormir(&mut pesquisador, &ia, &mut ocioso_desde).await;
                    continue;
                }
            };
            let Some(lead_id) = proximo else {
                self.esperando(
                    "aguardando",
                    Some("Nenhum lead esperando nas campanhas ativas".into()),
                );
                self.dormir(&mut pesquisador, &ia, &mut ocioso_desde).await;
                continue;
            };
            ocioso_desde = Instant::now();
            if pesquisador.is_none() {
                pesquisador = Pesquisador::new(&cfg.campanhas).ok();
            }
            let Some(pesq) = pesquisador.as_mut() else {
                self.esperando(
                    "aguardando",
                    Some("Não consegui preparar a pesquisa".into()),
                );
                self.dormir(&mut pesquisador, &ia, &mut ocioso_desde).await;
                continue;
            };
            pesq.atualizar_config(&cfg.campanhas);
            self.mudar(|e| {
                e.situacao = "trabalhando".into();
                e.mensagem = None;
                e.lead_id = Some(lead_id);
            });
            let inicio = Instant::now();
            match processar(&db, &cfg, &ia, pesq, lead_id, self).await {
                Ok(()) => self.contar_feito(&mut tempos, inicio),
                Err(e) => {
                    tracing::warn!("lead {lead_id}: {e}");
                    let msg = e.to_string();
                    self.mudar(|est| est.ultimo_erro = Some(msg));
                    // a IA caiu: espera um pouco antes de tentar o próximo
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            }
            let usando = pesq.usando_navegador();
            let buscador = pesq.buscador_em_uso();
            let verificacao = pesq.ultima_verificacao();
            self.mudar(|e| {
                e.navegador = usando;
                e.buscador = Some(buscador);
                e.verificacao_em = verificacao;
            });
        }
        if let Some(mut p) = pesquisador.take() {
            p.fechar().await;
        }
        ia.desligar().await;
    }

    /// A fila está parada esperando (pausada, sem banco, sem lead…), com o motivo.
    fn esperando(&self, situacao: &str, mensagem: Option<String>) {
        let s = situacao.to_string();
        self.mudar(move |e| {
            e.situacao = s;
            e.mensagem = mensagem;
            e.lead_id = None;
            e.lead_nome = None;
            e.campanha = None;
            e.passo = None;
        })
    }

    /// Mais um lead processado: atualiza a média dos últimos 20.
    fn contar_feito(&self, tempos: &mut Vec<f64>, inicio: Instant) {
        tempos.push(inicio.elapsed().as_secs_f64());
        if tempos.len() > 20 {
            tempos.remove(0);
        }
        let media = tempos.iter().sum::<f64>() / tempos.len() as f64;
        self.mudar(|e| {
            e.processados += 1;
            e.segundos_por_lead = Some(media);
        });
    }

    /// Espera trabalho novo (ou 30 s). Parado há muito tempo, libera navegador e IA.
    async fn dormir(
        &self,
        pesquisador: &mut Option<Pesquisador>,
        ia: &Ia,
        ocioso_desde: &mut Instant,
    ) {
        if ocioso_desde.elapsed() > Duration::from_secs(60) {
            if let Some(mut p) = pesquisador.take() {
                p.fechar().await;
                self.mudar(|e| e.navegador = false);
            }
        }
        ia.desligar_se_ocioso(Duration::from_secs(5 * 60)).await;
        let _ = tokio::time::timeout(Duration::from_secs(30), self.acordar.notified()).await;
    }
}

async fn proximo_lead(db: &Db) -> Resultado<Option<i64>> {
    Leads::proximo_da_fila(db).await
}

/// Quantos leads esperam na fila (todas as campanhas ativas).
pub async fn pendentes(db: &Db) -> Resultado<i64> {
    Leads::pendentes_na_fila(db).await
}

/// Processa um lead: pesquisa + análise (se novo) e mensagens (se a nota permitir).
pub async fn processar(
    db: &Db,
    cfg: &Config,
    ia: &Ia,
    pesq: &mut Pesquisador,
    lead_id: i64,
    fila: &Fila,
) -> Resultado<()> {
    let lead = campanha::lead_buscar(db, lead_id).await?;
    let camp = campanha::buscar(db, lead.campanha_id).await?;
    let nome = lead.nome();
    let codigo = camp.codigo.clone();
    fila.mudar(|e| {
        e.lead_nome = Some(nome.clone());
        e.campanha = Some(codigo);
    });
    let esc = escritorio::ver(db).await?;

    if lead.etapa == "novo" {
        if !Leads::comecar_pesquisa(db, lead_id).await? {
            return Ok(());
        }
        match pesquisar_e_analisar(db, cfg, ia, pesq, &lead, &camp, fila).await {
            Ok(()) => {}
            Err(e) => {
                let tentativas = lead.tentativas + 1;
                Leads::falhou_a_pesquisa(db, lead_id, &e.to_string()).await?;
                campanha::evento_db(
                    db,
                    lead_id,
                    "erro",
                    &format!(
                        "Falha na pesquisa ({tentativas}ª tentativa{}): {e}",
                        if tentativas >= 3 { "; desistindo" } else { "" }
                    ),
                )
                .await?;
                return Err(e);
            }
        }
    }

    // mensagens
    let lead = campanha::lead_buscar(db, lead_id).await?;
    if lead.etapa == "pesquisado" && lead.forcar_mensagens {
        fila.mudar(|e| e.passo = Some("escrevendo mensagens".into()));
        if let Err(e) = gerar_mensagens(db, cfg, ia, &lead, &camp, &esc).await {
            Leads::falharam_as_mensagens(db, lead_id, &e.to_string()).await?;
            campanha::evento_db(
                db,
                lead_id,
                "erro",
                &format!("Falha ao escrever as mensagens: {e}"),
            )
            .await?;
            return Err(e);
        }
    }
    Ok(())
}

/// Teste rápido da IA: mede a velocidade e mostra um exemplo.
/// Resultado do teste da IA: uma frase de exemplo e a velocidade.
#[derive(Debug, Clone, Serialize, TS)]
pub struct TesteIa {
    /// frase gerada
    pub exemplo: Option<String>,
    /// velocidade da geração
    pub tokens_por_segundo: f64,
    /// tempo total
    pub segundos: f64,
}

/// Gera uma frase curta para conferir que a IA responde (e com que velocidade).
pub async fn testar_ia(cfg: &Config, ia: &Ia) -> Resultado<TesteIa> {
    let esquema = Esquema::Objeto(vec![("frase", Esquema::Mensagem)]);
    let g = ia
        .gerar(
            &cfg.ia,
            "Você é um assistente de uma empresa de engenharia. Responda em português do Brasil.",
            "Escreva uma frase curta convidando uma construtora para conhecer nossos serviços de laudos técnicos.",
            &esquema,
            80,
        )
        .await?;
    Ok(TesteIa {
        exemplo: g.json["frase"].as_str().map(String::from),
        tokens_por_segundo: (g.tokens_por_segundo * 10.0).round() / 10.0,
        segundos: (g.segundos * 10.0).round() / 10.0,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn renderiza_roteiro_de_ligacao_e_email() {
        let j = json!({
            "abertura": "Bom dia, aqui é o Denys.",
            "perguntas": ["Vocês têm laudo de NR-12?", "- Quem cuida da manutenção?"],
            "objecoes": [{ "objecao": "Já temos fornecedor", "resposta": "Posso enviar uma segunda opinião?" }],
            "fechamento": "Agendar visita técnica."
        });
        let (_, t) = renderizar(Canal::Ligacao, &j, &Escritorio::default());
        assert!(t.starts_with("ABERTURA\nBom dia"));
        assert!(t.contains("• Quem cuida da manutenção?"));
        assert!(t.contains("• \"Já temos fornecedor\" → Posso enviar"));
        assert!(t.ends_with("Agendar visita técnica."));
        let (a, c) = renderizar(
            Canal::Email,
            &json!({ "assunto": "Laudos", "corpo": "Olá" }),
            &Escritorio::default(),
        );
        assert_eq!(a.as_deref(), Some("Laudos"));
        assert!(c.ends_with("não envio mais mensagens."));
    }
}
