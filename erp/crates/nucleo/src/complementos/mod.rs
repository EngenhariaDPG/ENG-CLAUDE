//! Os complementos do Eng ERP (ADR 0041): hoje, o Financeiro. O núcleo acha a pasta do complemento,
//! confere o pacote assinado, prepara o usuário próprio dele no banco, liga o programa e repassa os
//! comandos `fin_*` das telas. Também monta o que o ERP manda cobrar (as **origens**: parcelas e OS a
//! faturar) e entrega as telas do pacote para a janela do ERP.
//!
//! Sem o complemento (ou com o pacote recusado), o ERP funciona igual; o menu Financeiro mostra o
//! que está a faturar e o motivo.

pub mod processo;
pub mod repositorio;

use eng_erp_complemento::manifesto::{self, Manifesto};
use eng_erp_complemento::mensagem::{Iniciado, Iniciar, Pedido, INICIAR};
use eng_erp_complemento::origem::{
    chave_os, chave_parcela, ClienteOrigem, Origem, ResultadoSincronizacao, Sincronizacao,
};
use eng_erp_complemento::{CHAVE_PUBLICA, CONTRATO};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::config::ConfigConexao;
use eng_sistema::db::{hoje, Db};
use processo::{Atendente, Processo};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;
use ts_rs::TS;

/// O nome (e a pasta) do complemento Financeiro.
pub const FINANCEIRO: &str = "financeiro";

/// A situação do complemento, para as telas.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct SituacaoComplemento {
    /// A pasta dele existe.
    pub instalado: bool,
    /// Está ligado e respondendo.
    pub ligado: bool,
    /// A versão (do manifesto).
    pub versao: Option<String>,
    /// Por que não ligou.
    pub erro: Option<String>,
    /// Traz telas para a janela do ERP.
    pub telas: bool,
}

/// As telas do complemento, já conferidas contra o manifesto.
#[derive(Debug, Clone, Serialize, TS)]
pub struct TelaComplemento {
    /// O módulo JavaScript (exporta `montar(elemento, contexto)`).
    pub js: String,
    /// O CSS.
    pub css: Option<String>,
}

/// O complemento Financeiro no ERP em execução.
#[derive(Default)]
pub struct Complementos {
    atendente: RwLock<Option<Arc<dyn Atendente>>>,
    manifesto: RwLock<Option<(PathBuf, Manifesto)>>,
    situacao: RwLock<SituacaoComplemento>,
    proximo: AtomicU64,
}

/// Onde procurar os complementos: `ENG_COMPLEMENTOS_DIR`, ou `complementos` ao lado do executável
/// (ou da pasta de cima, para a linha de comando em `cli\`).
pub fn pasta_do_complemento(nome: &str) -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ENG_COMPLEMENTOS_DIR") {
        return Some(PathBuf::from(p).join(nome));
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    [dir.join("complementos"), dir.parent()?.join("complementos")]
        .into_iter()
        .map(|p| p.join(nome))
        .find(|p| p.is_dir())
}

/// Uma senha nova (hexadecimal) para o usuário do complemento.
fn senha() -> String {
    let mut b = [0u8; 16];
    let _ = getrandom::getrandom(&mut b);
    manifesto::hex(&b)
}

impl Complementos {
    /// A situação de agora.
    pub async fn situacao(&self) -> SituacaoComplemento {
        self.situacao.read().await.clone()
    }

    /// Procura, confere e liga o Financeiro sobre o banco `db` (conexão `erp`). O motivo de não ligar
    /// fica na situação; nunca derruba o ERP.
    pub async fn ligar(&self, db: &Db, erp: &ConfigConexao) {
        let r = self.tentar_ligar(db, erp).await;
        let mut s = self.situacao.write().await;
        match r {
            Ok(Some((m, iniciado))) => {
                *s = SituacaoComplemento {
                    instalado: true,
                    ligado: true,
                    versao: Some(iniciado.versao),
                    erro: None,
                    telas: m.telas.is_some(),
                };
            }
            Ok(None) => *s = SituacaoComplemento::default(),
            Err(e) => {
                tracing::warn!("complemento financeiro: {e}");
                *s = SituacaoComplemento {
                    instalado: true,
                    erro: Some(e.to_string()),
                    ..Default::default()
                };
            }
        }
    }

    async fn tentar_ligar(
        &self,
        db: &Db,
        erp: &ConfigConexao,
    ) -> Resultado<Option<(Manifesto, Iniciado)>> {
        let Some(pasta) = pasta_do_complemento(FINANCEIRO).filter(|p| p.is_dir()) else {
            return Ok(None);
        };
        let p = pasta.clone();
        let m =
            tokio::task::spawn_blocking(move || manifesto::conferir(&p, &CHAVE_PUBLICA, CONTRATO))
                .await
                .map_err(|e| Erro::Regra(e.to_string()))??;
        let processo = Processo::abrir(&pasta.join(&m.executavel))?;
        let iniciado = self.ligar_com(db, erp, Arc::new(processo)).await?;
        *self.manifesto.write().await = Some((pasta, m.clone()));
        Ok(Some((m, iniciado)))
    }

    /// Prepara o usuário próprio do complemento no banco e passa a usar o `atendente` (o programa já
    /// aberto; nos testes, a biblioteca do complemento no mesmo processo).
    pub async fn ligar_com(
        &self,
        db: &Db,
        erp: &ConfigConexao,
        atendente: Arc<dyn Atendente>,
    ) -> Resultado<Iniciado> {
        let conexao = self.conexao_do_complemento(db, erp).await;
        self.usar(atendente, conexao).await
    }

    /// O usuário próprio do complemento (`<banco>_financeiro`); se o usuário do ERP não puder criar
    /// usuários (banco externo), o complemento usa a conexão do ERP e o log avisa.
    async fn conexao_do_complemento(&self, db: &Db, erp: &ConfigConexao) -> ConfigConexao {
        let usuario: String = format!("{}_{FINANCEIRO}", erp.banco.to_lowercase())
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .take(63)
            .collect();
        let senha = senha();
        match repositorio::preparar_usuario(db, &usuario, &senha, FINANCEIRO, &erp.banco).await {
            Ok(()) => ConfigConexao {
                usuario,
                senha,
                ..erp.clone()
            },
            Err(e) => {
                tracing::warn!(
                    "complemento financeiro sem usuário próprio ({e}): usa a conexão do ERP"
                );
                erp.clone()
            }
        }
    }

    /// Passa a usar o `atendente` (o programa, ou a biblioteca nos testes): manda o `iniciar` com a
    /// conexão e confere a versão do contrato.
    pub async fn usar(
        &self,
        atendente: Arc<dyn Atendente>,
        conexao: ConfigConexao,
    ) -> Resultado<Iniciado> {
        let args = Iniciar {
            conexao,
            versao_erp: crate::VERSAO.into(),
            contrato: CONTRATO,
        };
        let id = self.proximo.fetch_add(1, Ordering::SeqCst);
        let r = atendente
            .pedir(Pedido {
                id,
                cmd: INICIAR.into(),
                args: serde_json::to_value(args).unwrap_or_default(),
            })
            .await?
            .resultado()?;
        let i: Iniciado =
            serde_json::from_value(r).map_err(|e| Erro::Regra(format!("Complemento: {e}")))?;
        *self.atendente.write().await = Some(atendente);
        let mut s = self.situacao.write().await;
        s.ligado = true;
        s.instalado = true;
        s.versao = Some(i.versao.clone());
        Ok(i)
    }

    /// Repassa um comando `fin_*` ao complemento.
    pub async fn chamar(&self, cmd: &str, args: Value) -> Resultado<Value> {
        let Some(a) = self.atendente.read().await.clone() else {
            return Err(Erro::Regra(
                "O complemento Financeiro não está instalado ou não ligou".into(),
            ));
        };
        let id = self.proximo.fetch_add(1, Ordering::SeqCst);
        a.pedir(Pedido {
            id,
            cmd: cmd.into(),
            args,
        })
        .await?
        .resultado()
    }

    /// Desliga (o programa sai quando a entrada fecha).
    pub async fn desligar(&self) {
        *self.atendente.write().await = None;
        self.situacao.write().await.ligado = false;
    }

    /// As telas do pacote, conferidas de novo contra o manifesto (um arquivo mexido depois de ligar
    /// não entra na janela).
    pub async fn tela(&self) -> Resultado<TelaComplemento> {
        let (pasta, m) = self
            .manifesto
            .read()
            .await
            .clone()
            .ok_or_else(|| Erro::Regra("O complemento Financeiro não está ligado".into()))?;
        let t = m
            .telas
            .clone()
            .ok_or_else(|| Erro::Regra("O complemento não traz telas".into()))?;
        let ler = |arquivo: &str| -> Resultado<String> {
            let caminho = pasta.join(arquivo);
            if m.arquivos.get(arquivo) != Some(&manifesto::sha256_arquivo(&caminho)?) {
                return Err(Erro::Regra(format!(
                    "O arquivo {arquivo} do complemento foi alterado"
                )));
            }
            Ok(std::fs::read_to_string(caminho)?)
        };
        Ok(TelaComplemento {
            js: ler(&t.js)?,
            css: t.css.as_deref().map(ler).transpose()?,
        })
    }

    /// Manda ao complemento o que cobrar (ver [`origens`]).
    pub async fn sincronizar(&self, db: &Db) -> Resultado<ResultadoSincronizacao> {
        let s = origens(db).await?;
        let r = self
            .chamar("fin_sincronizar", json!({ "sincronizacao": s }))
            .await?;
        serde_json::from_value(r).map_err(|e| Erro::Regra(format!("Complemento: {e}")))
    }
}

/// O que o ERP manda cobrar: as parcelas previstas com data dos contratos ativados e as OS concluídas
/// com valor a faturar (vencimento no dia da execução); e as parcelas canceladas, para cancelar.
pub async fn origens(db: &Db) -> Resultado<Sincronizacao> {
    let mut s = Sincronizacao::default();
    for p in eng_erp_contrato::servico::parcelas_para_cobrar(db).await? {
        let chave = chave_parcela(p.id);
        match (p.status.as_str(), p.vencimento) {
            ("cancelada", _) => s.canceladas.push(chave),
            (_, Some(vencimento)) => s.origens.push(Origem {
                chave,
                referencia: p.contrato_codigo,
                descricao: p.descricao,
                cliente: ClienteOrigem {
                    id: p.parceiro_id,
                    nome: p.cliente,
                    documento: p.documento,
                },
                vencimento,
                valor: p.valor,
                retencoes_percentual: p.retencoes.0.total(),
                competencia: p.competencia,
            }),
            _ => {}
        }
    }
    for o in eng_erp_os::servico::a_faturar(db).await? {
        let vencimento = o
            .conclusao
            .as_ref()
            .and_then(|c| c.0.executada_em)
            .unwrap_or_else(hoje);
        s.origens.push(Origem {
            chave: chave_os(o.id),
            referencia: o.codigo,
            descricao: o.titulo,
            cliente: ClienteOrigem {
                id: o.parceiro_id,
                nome: o.cliente,
                documento: o.documento,
            },
            vencimento,
            valor: o.valor_a_faturar,
            retencoes_percentual: Default::default(),
            competencia: None,
        });
    }
    Ok(s)
}
