//! Trabalho em lote nos leads da campanha: a mesma ação para um grupo inteiro (os da seleção ou
//! todos os que casam com o filtro da tela). Cada lead passa pela mesma função da ação feita um
//! a um (transição validada, linha do tempo e auditoria); quem não pode receber a ação fica de
//! fora e o resultado diz quantos e por quê. Também: os erros da fila agrupados pelo motivo e a
//! lista exportada em CSV.

use super::acoes::{
    lead_aprovar, lead_descartar, lead_pedir_mensagens, lead_registrar_contato, lead_reprocessar,
    DadosContatoLead,
};
use super::leads::{email_do_lead, lead_buscar, telefone_do_lead, whatsapp_do_lead, FiltroLead};
use super::modelo::EtapaLead;
use super::repositorio::Leads;
use crate::receita;
use eng_base::cnpj::capitalizar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{auditar_acao, Db};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O maior lote de uma vez (acima disso, filtre mais).
pub const MAXIMO_LOTE: i64 = 5000;

/// O maior número de linhas exportadas.
pub const MAXIMO_EXPORTAR: i64 = 50_000;

enum_texto!(
    /// O que fazer com o grupo de leads.
    AcaoLote {
        Repesquisar => "repesquisar",
        GerarMensagens => "gerar_mensagens",
        Aprovar => "aprovar",
        Descartar => "descartar",
        Priorizar => "priorizar",
        TirarPrioridade => "tirar_prioridade",
        RegistrarContato => "registrar_contato",
    }
);

impl AcaoLote {
    /// O nome da ação para a tela.
    pub fn rotulo(&self) -> &'static str {
        match self {
            AcaoLote::Repesquisar => "Pesquisar de novo",
            AcaoLote::GerarMensagens => "Gerar mensagens",
            AcaoLote::Aprovar => "Aprovar mensagens",
            AcaoLote::Descartar => "Descartar",
            AcaoLote::Priorizar => "Passar na frente da fila",
            AcaoLote::TirarPrioridade => "Tirar da frente da fila",
            AcaoLote::RegistrarContato => "Registrar contato",
        }
    }

    /// A ação manda trabalho para a fila (a tela liga a fila depois).
    pub fn usa_a_fila(&self) -> bool {
        matches!(
            self,
            AcaoLote::Repesquisar | AcaoLote::GerarMensagens | AcaoLote::Priorizar
        )
    }
}

/// A ação em lote e o que ela precisa.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(optional_fields = nullable)]
pub struct DadosLote {
    /// O que fazer.
    pub acao: AcaoLote,
    /// Por que descartou (ação "descartar").
    #[serde(default)]
    pub motivo: Option<String>,
    /// Põe as empresas na lista de não contatar (ação "descartar").
    #[serde(default)]
    pub nao_contatar: Option<bool>,
    /// O contato feito (ação "registrar_contato").
    #[serde(default)]
    pub contato: Option<DadosContatoLead>,
}

/// Quantos leads ficaram de fora por um motivo.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct PuladosDoLote {
    /// Por que ficaram de fora.
    pub motivo: String,
    /// Quantos.
    pub n: u32,
}

/// O que o lote fez.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ResultadoDoLote {
    /// A ação feita.
    pub acao: String,
    /// Leads no grupo.
    pub total: u32,
    /// Leads em que a ação foi feita.
    pub feitos: u32,
    /// Os que ficaram de fora, por motivo.
    pub pulados: Vec<PuladosDoLote>,
    /// A ação mandou trabalho para a fila.
    pub usa_a_fila: bool,
}

impl ResultadoDoLote {
    fn pular(&mut self, motivo: String) {
        match self.pulados.iter_mut().find(|p| p.motivo == motivo) {
            Some(p) => p.n += 1,
            None => self.pulados.push(PuladosDoLote { motivo, n: 1 }),
        }
    }
}

/// Os leads que a ação vai pegar: os do filtro (a campanha é obrigatória), até [`MAXIMO_LOTE`].
pub async fn ids_do_lote(db: &Db, f: &FiltroLead) -> Resultado<Vec<i64>> {
    if f.campanha_id.is_none() {
        return Err(Erro::validacao(
            "campanha_id",
            "O lote é sempre de uma campanha",
        ));
    }
    let ids = Leads::ids_do_filtro(db, f, MAXIMO_LOTE + 1).await?;
    if ids.len() as i64 > MAXIMO_LOTE {
        return Err(Erro::Regra(format!(
            "O grupo passa de {MAXIMO_LOTE} leads. Filtre mais (por etapa, cidade, nota…) e faça em partes."
        )));
    }
    Ok(ids)
}

/// Faz a ação em todos os leads do filtro. Cada lead é uma transação: um que falha não desfaz os
/// outros, e o motivo entra no resultado.
pub async fn executar_lote(db: &Db, f: FiltroLead, d: DadosLote) -> Resultado<ResultadoDoLote> {
    if d.acao == AcaoLote::RegistrarContato && d.contato.as_ref().and_then(|c| c.canal).is_none() {
        return Err(Erro::validacao("canal", "Escolha o canal do contato"));
    }
    let ids = ids_do_lote(db, &f).await?;
    let mut r = ResultadoDoLote {
        acao: d.acao.rotulo().into(),
        total: ids.len() as u32,
        feitos: 0,
        pulados: Vec::new(),
        usa_a_fila: d.acao.usa_a_fila(),
    };
    for id in ids {
        match um_lead(db, id, &d).await {
            Ok(None) => r.feitos += 1,
            Ok(Some(motivo)) => r.pular(motivo.into()),
            Err(e) => r.pular(e.to_string()),
        }
    }
    Ok(r)
}

/// A ação em um lead; `Some(motivo)` quando ele não pode receber a ação.
async fn um_lead(db: &Db, id: i64, d: &DadosLote) -> Resultado<Option<&'static str>> {
    use EtapaLead::*;
    let lead = lead_buscar(db, id).await?;
    let etapa = lead.etapa();
    let pular = match (d.acao, etapa) {
        (_, Convertido) => Some("já convertido em oportunidade"),
        (AcaoLote::Descartar | AcaoLote::RegistrarContato, Descartado) => Some("já descartado"),
        (a, Descartado) if a != AcaoLote::Repesquisar => Some("descartado"),
        (AcaoLote::Repesquisar, Aprovado | Contatado) => {
            Some("já aprovado ou contatado (a pesquisa não é refeita)")
        }
        (AcaoLote::Repesquisar | AcaoLote::GerarMensagens, Pesquisando) => {
            Some("sendo pesquisado agora")
        }
        (AcaoLote::GerarMensagens, Novo) => Some("ainda não pesquisado"),
        (AcaoLote::GerarMensagens, Contatado) => Some("já contatado"),
        (AcaoLote::Aprovar, Aprovado) => Some("já aprovado"),
        (AcaoLote::Aprovar, e) if e != Mensagens => Some("sem mensagens prontas"),
        _ => None,
    };
    if pular.is_some() {
        return Ok(pular);
    }
    match d.acao {
        AcaoLote::Repesquisar => {
            lead_reprocessar(db, id).await?;
        }
        AcaoLote::GerarMensagens => {
            lead_pedir_mensagens(db, id).await?;
        }
        AcaoLote::Aprovar => {
            lead_aprovar(db, id).await?;
        }
        AcaoLote::Descartar => {
            lead_descartar(db, id, d.motivo.clone(), d.nao_contatar.unwrap_or(false)).await?;
        }
        AcaoLote::RegistrarContato => {
            lead_registrar_contato(db, id, d.contato.clone().unwrap_or_default()).await?;
        }
        AcaoLote::Priorizar | AcaoLote::TirarPrioridade => {
            let mut tx = db.begin().await?;
            let mudou = Leads::marcar_urgente(&mut tx, id, d.acao == AcaoLote::Priorizar).await?;
            if !mudou {
                return Ok(Some(if d.acao == AcaoLote::Priorizar {
                    "já urgente ou fora da fila"
                } else {
                    "não estava na frente da fila"
                }));
            }
            auditar_acao(&mut tx, "campanha_lead", id, d.acao.as_str()).await?;
            tx.commit().await?;
        }
    }
    Ok(None)
}

/// Os leads que falharam pelo mesmo motivo.
#[derive(Debug, Clone, Serialize, TS)]
pub struct GrupoDeErro {
    /// O motivo (o começo da mensagem de erro, sem números): é o filtro `erro_tipo`.
    pub grupo: String,
    /// Uma mensagem inteira de exemplo.
    pub exemplo: String,
    /// Leads com este erro.
    pub n: i64,
    /// Destes, os que a fila deixou de tentar (três tentativas).
    pub parados: i64,
}

/// Os erros da fila da campanha, agrupados pelo motivo (os mais comuns primeiro).
pub async fn grupos_de_erro(db: &Db, campanha_id: i64) -> Resultado<Vec<GrupoDeErro>> {
    Ok(Leads::grupos_de_erro(db, campanha_id)
        .await?
        .into_iter()
        .map(|(grupo, exemplo, n, parados)| GrupoDeErro {
            grupo,
            exemplo,
            n,
            parados,
        })
        .collect())
}

/// As colunas do CSV exportado.
const COLUNAS: [&str; 20] = [
    "CNPJ",
    "Razão social",
    "Nome fantasia",
    "CNAE",
    "Atividade",
    "Cidade",
    "UF",
    "Porte",
    "Etapa",
    "Nota",
    "Prioridade",
    "WhatsApp",
    "E-mail",
    "Telefone",
    "Site",
    "Validação",
    "Decisor",
    "Resumo",
    "Último resultado",
    "Erro",
];

/// A lista do filtro em CSV (separado por ponto e vírgula, com BOM, como o Excel abre) e quantas
/// linhas tem.
pub async fn exportar_csv(db: &Db, f: &FiltroLead) -> Resultado<(Vec<u8>, usize)> {
    let leads = Leads::completos_do_filtro(db, f, MAXIMO_EXPORTAR).await?;
    let mut w = csv::WriterBuilder::new()
        .delimiter(b';')
        .from_writer(vec![0xEF, 0xBB, 0xBF]);
    let io = |e: csv::Error| Erro::Io(e.to_string());
    w.write_record(COLUNAS).map_err(io)?;
    for l in &leads {
        let etapa = l.etapa();
        w.write_record([
            l.cnpj.clone(),
            capitalizar(&l.razao_social),
            l.nome_fantasia
                .as_deref()
                .map(capitalizar)
                .unwrap_or_default(),
            l.cnae
                .map(|c| {
                    let s = format!("{c:07}");
                    format!("{}-{}/{}", &s[..4], &s[4..5], &s[5..])
                })
                .unwrap_or_default(),
            l.cnae_descricao.clone().unwrap_or_default(),
            l.cidade.clone().unwrap_or_default(),
            l.uf.clone().unwrap_or_default(),
            receita::porte_texto(l.porte.as_deref()).to_string(),
            etapa.as_str().to_string(),
            l.nota.map(|n| n.to_string()).unwrap_or_default(),
            l.prioridade.to_string(),
            whatsapp_do_lead(l).unwrap_or_default(),
            email_do_lead(l).unwrap_or_default(),
            telefone_do_lead(l).unwrap_or_default(),
            l.site.clone().unwrap_or_default(),
            l.validacao.clone().unwrap_or_default(),
            l.decisor.clone().unwrap_or_default(),
            l.resumo.clone().unwrap_or_default(),
            l.ultimo_resultado.clone().unwrap_or_default(),
            l.erro.clone().unwrap_or_default(),
        ])
        .map_err(io)?;
    }
    let bytes = w.into_inner().map_err(|e| Erro::Io(e.to_string()))?;
    Ok((bytes, leads.len()))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pulados_somam_por_motivo() {
        let mut r = ResultadoDoLote {
            acao: AcaoLote::Aprovar.rotulo().into(),
            total: 3,
            feitos: 0,
            pulados: vec![],
            usa_a_fila: AcaoLote::Aprovar.usa_a_fila(),
        };
        r.pular("sem mensagens prontas".into());
        r.pular("já aprovado".into());
        r.pular("sem mensagens prontas".into());
        assert_eq!(
            r.pulados,
            vec![
                PuladosDoLote {
                    motivo: "sem mensagens prontas".into(),
                    n: 2
                },
                PuladosDoLote {
                    motivo: "já aprovado".into(),
                    n: 1
                }
            ]
        );
        assert!(!r.usa_a_fila);
        assert!(AcaoLote::Repesquisar.usa_a_fila());
        assert_eq!(
            AcaoLote::de_texto("gerar_mensagens").ok(),
            Some(AcaoLote::GerarMensagens)
        );
    }
}
