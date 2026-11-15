//! A conversão do lead em empresa e oportunidade no CRM; avisa [`LeadConvertido`].

use super::leads::{email_do_lead, lead_buscar, telefone_do_lead, whatsapp_do_lead, Lead};
use super::modelo::{formatar_cnae, Campanha, EtapaLead};
use super::repositorio::Leads;
use crate::receita;
use eng_base::cnpj::capitalizar;
use eng_base::empresa::{self, DadosContato, DadosEmpresa};
use eng_crm::crm::{self, DadosOportunidade, Estagio, NovaAtividade, Oportunidade, TipoAtividade};
use eng_plataforma::erro::Resultado;
use eng_plataforma::evento::{self, Evento as EventoDeDominio};
use eng_plataforma::Estado;
use eng_sistema::db::{self, Db};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Como converter o lead (serviço, valor, título, estágio, sócios como contatos).
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosConversao {
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Valor estimado da oportunidade.
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub valor_estimado: Option<Decimal>,
    /// Título da oportunidade (padrão: o serviço e a empresa)
    pub titulo: Option<String>,
    /// Estágio inicial da oportunidade (padrão: qualificação)
    pub estagio: Option<Estagio>,
    /// Cadastrar sócios como contatos.
    pub incluir_socios: Option<bool>,
}

/// O que a conversão criou.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Conversao {
    /// Empresa (id).
    pub empresa_id: i64,
    /// Oportunidade (id).
    pub oportunidade_id: i64,
    /// A empresa já existia no CRM (só ligou o lead a ela)
    pub empresa_existente: bool,
}

/// O lead virou empresa no CRM (avisado por [`lead_converter`]). Quem guardou coisas do lead (o
/// Raio-X, por exemplo) leva para a empresa.
#[derive(Debug, Clone)]
pub struct LeadConvertido {
    /// o lead convertido
    pub lead_id: i64,
    /// a empresa em que ele virou (nova ou a que já tinha o CNPJ)
    pub empresa_id: i64,
}

impl EventoDeDominio for LeadConvertido {
    const NOME: &'static str = "lead convertido";
}

/// Avisa [`LeadConvertido`] numa transação própria (a conversão em si já foi gravada).
async fn avisar_conversao(db: &Db, lead_id: i64, empresa_id: i64) -> Resultado<()> {
    let mut tx = db.begin().await?;
    evento::avisar(
        &mut tx,
        &LeadConvertido {
            lead_id,
            empresa_id,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Transforma o lead em empresa + oportunidade no funil.
pub async fn lead_converter(db: &Db, id: i64, d: DadosConversao) -> Resultado<Conversao> {
    let lead = lead_buscar(db, id).await?;
    lead.etapa().conferir(EtapaLead::Convertido)?;
    let c = super::buscar(db, lead.campanha_id).await?;
    let existente = empresa::empresa_por_cnpj(db, &lead.cnpj)
        .await?
        .map(|e| e.id);
    let empresa_existente = existente.is_some();
    let empresa_id = match existente {
        Some(eid) => eid,
        None => criar_empresa(db, &lead, &c, d.incluir_socios.unwrap_or(true)).await?,
    };
    // quem guarda coisas do lead (o Raio-X) passa para a empresa; falha ali não desfaz a conversão
    if let Err(e) = avisar_conversao(db, id, empresa_id).await {
        tracing::warn!("lead {id} convertido na empresa {empresa_id}: {e}");
    }
    let op = criar_oportunidade(db, &lead, &c, &d, empresa_id).await?;
    let nota = nota_da_conversao(&lead, &c);
    let _ = crm::atividade_registrar(
        db,
        NovaAtividade {
            empresa_id,
            oportunidade_id: Some(op.id),
            tipo: Some(TipoAtividade::Nota),
            descricao: nota,
            ..Default::default()
        },
    )
    .await;
    let mut tx = db.begin().await?;
    super::acoes::mover(
        &mut tx,
        &lead,
        EtapaLead::Convertido,
        &format!("Convertido na oportunidade {}", op.codigo),
    )
    .await?;
    Leads::ligar_conversao(&mut tx, id, empresa_id, op.id).await?;
    tx.commit().await?;
    Ok(Conversao {
        empresa_id,
        oportunidade_id: op.id,
        empresa_existente,
    })
}

/// Cria a empresa com os dados da Receita do lead (e os sócios como contatos, se pedido).
async fn criar_empresa(db: &Db, lead: &Lead, c: &Campanha, incluir_socios: bool) -> Resultado<i64> {
    let telefone = whatsapp_do_lead(lead)
        .or_else(|| telefone_do_lead(lead))
        .filter(|t| eng_base::contato::problema_telefone(t).is_none());
    // cidade só se for município oficial (a base da Receita às vezes traz grafia antiga)
    let cidade = match (&lead.cidade, &lead.uf) {
        (Some(ci), Some(uf)) => eng_base::cadastros::validar_municipio(db, ci, uf)
            .await
            .ok()
            .map(|m| m.nome),
        _ => None,
    };
    let setor_id = setor_do_lead(db, lead, c).await;
    let e =
        empresa::empresa_criar(db, dados_da_empresa(lead, c, (cidade, setor_id, telefone))).await?;
    if incluir_socios {
        contatos_dos_socios(db, lead, e.id).await;
    }
    Ok(e.id)
}

/// O setor da campanha que tem o CNAE do lead (senão, o primeiro da campanha).
async fn setor_do_lead(db: &Db, lead: &Lead, c: &Campanha) -> Option<i64> {
    let mut setor_id = c.filtros.0.setores.first().copied();
    for sid in &c.filtros.0.setores {
        if let Ok(st) = eng_base::cadastros::setor(db, *sid).await {
            if lead
                .cnae
                .is_some_and(|x| st.cnaes.iter().any(|k| k.codigo == x))
            {
                setor_id = Some(*sid);
                break;
            }
        }
    }
    setor_id
}

/// Os dados da empresa nova a partir do lead.
fn dados_da_empresa(
    lead: &Lead,
    c: &Campanha,
    (cidade, setor_id, telefone): (Option<String>, Option<i64>, Option<String>),
) -> DadosEmpresa {
    DadosEmpresa {
        razao_social: capitalizar(&lead.razao_social),
        nome_fantasia: lead.nome_fantasia.as_deref().map(capitalizar),
        cnpj: Some(lead.cnpj.clone()),
        cidade,
        uf: lead.uf.clone(),
        endereco: lead.endereco.as_deref().map(capitalizar),
        bairro: lead.bairro.as_deref().map(capitalizar),
        cep: lead.cep.clone(),
        segmento: None,
        setor_id,
        municipio_ibge: None,
        cliente: Some(true),
        fornecedor: false,
        cnae: match (lead.cnae, &lead.cnae_descricao) {
            (Some(c), Some(d)) => Some(format!("{} - {d}", formatar_cnae(c))),
            (Some(c), None) => Some(formatar_cnae(c)),
            _ => None,
        },
        porte: Some(receita::porte_texto(lead.porte.as_deref()).to_string()),
        data_abertura: lead.data_abertura,
        situacao_receita: Some("Ativa".into()),
        consultado_receita: false,
        origem: Some("campanha".into()),
        telefone,
        email: email_do_lead(lead),
        observacoes: Some(format!(
            "Veio da campanha {} — {}.{}",
            c.codigo,
            c.nome,
            lead.site
                .as_ref()
                .map(|s| format!(" Site: {s}"))
                .unwrap_or_default()
        )),
    }
}

/// Os sócios pessoa física viram contatos (o primeiro é o principal); falha num deles não para.
async fn contatos_dos_socios(db: &Db, lead: &Lead, empresa_id: i64) {
    if let Some(s) = &lead.socios {
        for (i, socio) in
            s.0.iter()
                .filter(|s| s.tipo.unwrap_or(2) == 2)
                .take(5)
                .enumerate()
        {
            let _ = empresa::contato_salvar(
                db,
                None,
                DadosContato {
                    empresa_id,
                    nome: capitalizar(&socio.nome),
                    cargo: Some(receita::qualificacao(socio.qualificacao).into()),
                    telefone: None,
                    whatsapp: None,
                    email: None,
                    principal: i == 0,
                },
            )
            .await;
        }
    }
}

/// A oportunidade no funil: título pelo serviço da campanha e o nome do lead.
async fn criar_oportunidade(
    db: &Db,
    lead: &Lead,
    c: &Campanha,
    d: &DadosConversao,
    empresa_id: i64,
) -> Resultado<Oportunidade> {
    let servico_id = d.servico_id.or(c.servico_id);
    let titulo = db::opcional(&d.titulo).unwrap_or_else(|| {
        format!(
            "{} — {}",
            c.servico_nome
                .clone()
                .or(c.oferta.clone())
                .unwrap_or_else(|| c.nome.clone())
                .chars()
                .take(80)
                .collect::<String>(),
            lead.nome()
        )
    });
    crm::op_criar(
        db,
        DadosOportunidade {
            empresa_id,
            titulo: titulo.chars().take(200).collect(),
            servico_id,
            valor_estimado: d.valor_estimado,
            estagio: Some(d.estagio.unwrap_or(Estagio::Qualificacao)),
            proxima_atividade_em: None,
            origem_comercial: Some(eng_crm::crm::OrigemComercial::Campanha),
            origem_detalhe: Some(format!("{} — {}", c.codigo, c.nome)),
            campanha_id: Some(c.id),
            hipotese_id: c.hipotese_id,
            parceiro_id: None,
        },
    )
    .await
}

/// A nota da oportunidade: campanha, resumo da pesquisa e aderência.
fn nota_da_conversao(lead: &Lead, c: &Campanha) -> String {
    let mut nota = format!("Lead da campanha {} ({}).", c.codigo, c.nome);
    if let Some(r) = &lead.resumo {
        nota.push_str(&format!("\n\nPesquisa: {r}"));
    }
    if let Some(n) = lead.nota {
        nota.push_str(&format!("\nNota de aderência: {n}/100."));
    }
    nota
}
