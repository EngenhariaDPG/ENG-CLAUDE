//! O catálogo do Eng ERP no CRM (2.44, fase 5 do acabamento, `docs/acabamento/fase-5.md`). Com a
//! integração ligada e o catálogo já recebido, o **ERP é o dono**: o CRM guarda uma cópia só para
//! ler (F5-R02), a conferência junta os serviços do CRM aos do ERP com a confirmação do Denys
//! (F5-R01) e salvar um serviço aqui é recusado. Com a integração desligada, nada disto vale e o
//! CRM é o dono de tudo, como antes (F5-R08).
//!
//! As gravações vindas do ERP são auditadas com a ação `do_erp`, que **não** vira aviso para o ERP
//! (o `tipo_do_aviso` da integração pula essa ação): a cópia não volta para lá como serviço novo.

use super::modelo::Servico;
use super::repositorio::Servicos;
use super::erp_repositorio::{textos, ServicosDoErp};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Repositorio;
use eng_protocolo::integracao_v2::{CatalogoV2, LigacaoV2, RecebidoV2, ServicoErpV2};
use eng_sistema::db::{auditar, Db};
use serde::Serialize;
use ts_rs::TS;

/// A ação de auditoria das gravações que vêm do ERP (não vira aviso de volta).
pub const ACAO_DO_ERP: &str = "do_erp";

/// O ERP é o dono do catálogo? Sim quando a integração está ligada (`ligada`) e o ERP já mandou o
/// catálogo alguma vez. Desligada, o CRM volta a ser o dono (F5-R08).
pub async fn erp_e_dono(db: &Db, ligada: bool) -> Resultado<bool> {
    Ok(ligada && ServicosDoErp::tem_copia(db).await?)
}

/// Recusa a edição do catálogo quando o ERP é o dono (F5-R02).
pub async fn conferir_edicao(db: &Db, ligada: bool) -> Resultado<()> {
    if erp_e_dono(db, ligada).await? {
        return Err(Erro::Regra(
            "O catálogo é do Eng ERP: edite o serviço lá (Configurações → Catálogo de serviços do ERP)".into(),
        ));
    }
    Ok(())
}

/// A cópia já está igual ao que veio do ERP?
fn igual(s: &Servico, e: &ServicoErpV2) -> bool {
    s.codigo_erp.as_deref() == Some(e.codigo.as_str())
        && s.nome == e.nome
        && s.unidade == e.unidade
        && s.preco_base == e.preco_base
        && s.exige_art == e.exige_art
        && s.recorrente == e.recorrente
        && s.validade_meses == e.validade_meses
        && s.descricao_padrao == e.descricao
        && s.checklist_padrao.0 == textos(&e.checklist)
        && s.docs_obrigatorios.0 == textos(&e.documentos)
        && s.arquivado_em.is_none()
}

/// Recebe o catálogo inteiro do ERP (`PUT /integracao/v2/catalogo`, F5-R02). Para cada serviço: a
/// cópia que já existe é atualizada; o serviço do CRM de onde ele veio (`id_eng`) vira a cópia (sem
/// repetir); o resto vira cópia nova. A cópia que não veio fica arquivada. Só o que muda é gravado
/// e auditado.
pub async fn receber(db: &Db, c: CatalogoV2) -> Resultado<RecebidoV2> {
    let mut r = RecebidoV2 {
        recebidos: c.servicos.len(),
        ..Default::default()
    };
    let mut tx = db.begin().await?;
    for e in &c.servicos {
        let atual = match ServicosDoErp::por_id_erp(&mut tx, e.id_erp).await? {
            Some(s) => Some(s),
            None => match e.id_eng {
                Some(id) => ServicosDoErp::do_crm_sem_ligacao(&mut tx, id).await?,
                None => None,
            },
        };
        let id = match atual {
            Some(s) if igual(&s, e) => continue,
            Some(s) => {
                ServicosDoErp::gravar(&mut tx, s.id, e).await?;
                s.id
            }
            None => ServicosDoErp::inserir(&mut tx, e).await?,
        };
        let novo = Servicos::travar(&mut tx, id).await?;
        auditar(&mut tx, "servico_catalogo", id, ACAO_DO_ERP, None::<&()>, Some(&novo)).await?;
        r.mudaram += 1;
    }
    let vieram: Vec<i64> = c.servicos.iter().map(|s| s.id_erp).collect();
    for id in ServicosDoErp::arquivar_as_que_sumiram(&mut tx, &vieram).await? {
        eng_sistema::db::auditar_acao(&mut tx, "servico_catalogo", id, ACAO_DO_ERP).await?;
        r.arquivados += 1;
    }
    r.ligacoes = ServicosDoErp::ligacoes(&mut tx)
        .await?
        .into_iter()
        .map(|(id_erp, id_eng)| LigacaoV2 { id_erp, id_eng })
        .collect();
    tx.commit().await?;
    Ok(r)
}

/// Um serviço na conferência (o bastante para a linha da tela).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ServicoNaConferencia {
    /// Id no CRM.
    pub id: i64,
    /// Nome.
    pub nome: String,
    /// Preço base.
    #[ts(type = "string")]
    pub preco_base: rust_decimal::Decimal,
    /// Código no ERP (só na cópia do ERP).
    pub codigo_erp: Option<String>,
}

impl From<&Servico> for ServicoNaConferencia {
    fn from(s: &Servico) -> Self {
        Self {
            id: s.id,
            nome: s.nome.clone(),
            preco_base: s.preco_base,
            codigo_erp: s.codigo_erp.clone(),
        }
    }
}

/// Um par da conferência: o serviço do CRM e a cópia do ERP de mesmo nome.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ParDoCatalogo {
    /// O serviço do CRM (fica arquivado ao juntar).
    pub crm: ServicoNaConferencia,
    /// A cópia do serviço do ERP (fica no lugar).
    pub erp: ServicoNaConferencia,
}

/// A tela da conferência (F5-R01).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ConferenciaCatalogo {
    /// O ERP é o dono do catálogo agora.
    pub erp_e_dono: bool,
    /// Os pares de mesmo nome, para confirmar um a um.
    pub pares: Vec<ParDoCatalogo>,
    /// Os serviços do CRM ainda sem par no ERP (continuam valendo nas oportunidades antigas).
    pub sem_par: Vec<ServicoNaConferencia>,
}

/// A conferência: os pares de mesmo nome e os serviços do CRM sem par.
pub async fn conferencia(db: &Db, ligada: bool) -> Resultado<ConferenciaCatalogo> {
    let todos = Servicos::listar(db, false).await?;
    let por_id = |id: i64| todos.iter().find(|s| s.id == id);
    let mut pares = Vec::new();
    for (c, e) in ServicosDoErp::pares(db).await? {
        if let (Some(c), Some(e)) = (por_id(c), por_id(e)) {
            pares.push(ParDoCatalogo { crm: c.into(), erp: e.into() });
        }
    }
    let sem_par = todos
        .iter()
        .filter(|s| s.id_erp.is_none() && !pares.iter().any(|p| p.crm.id == s.id))
        .map(ServicoNaConferencia::from)
        .collect();
    Ok(ConferenciaCatalogo {
        erp_e_dono: erp_e_dono(db, ligada).await?,
        pares,
        sem_par,
    })
}

/// Junta o serviço do CRM `crm` à cópia do ERP `erp`, depois da confirmação do Denys (F5-R01). O do
/// CRM fica arquivado com a ligação (nada é apagado). Só junta um par da conferência.
pub async fn juntar(db: &Db, ligada: bool, crm: i64, erp: i64) -> Resultado<ConferenciaCatalogo> {
    if !ServicosDoErp::pares(db).await?.contains(&(crm, erp)) {
        return Err(Erro::Regra(
            "Este par não está na conferência (o nome mudou ou já foi juntado)".into(),
        ));
    }
    let mut tx = db.begin().await?;
    ServicosDoErp::juntar(&mut tx, crm, erp).await?;
    let ligacao = serde_json::json!({ "substituido_por": erp });
    auditar(&mut tx, "servico_catalogo", crm, "juntar_ao_erp", None::<&()>, Some(&ligacao)).await?;
    tx.commit().await?;
    conferencia(db, ligada).await
}

/// O catálogo ativo para o Raio-X, com os temas das obrigações que apontam para um serviço do ERP
/// pelo código (F5-R03): a obrigação ligada ao código do ERP indica aquele serviço mesmo que ele não
/// tenha o tema marcado. Sem o ERP (nenhuma obrigação com código), é o catálogo de sempre.
pub async fn com_obrigacoes(db: &Db) -> Resultado<Vec<Servico>> {
    let mut lista = super::listar(db, false).await?;
    let regras = super::exigencias::listar(db, false).await?;
    acrescentar_temas(&mut lista, &regras);
    Ok(lista)
}

/// Põe o tema de cada obrigação ligada a um código do ERP no serviço com esse código.
pub fn acrescentar_temas(lista: &mut [Servico], regras: &[super::exigencias::Exigencia]) {
    for r in regras {
        let Some(codigo) = r.servico_codigo_erp.as_deref() else {
            continue;
        };
        for s in lista.iter_mut().filter(|s| s.codigo_erp.as_deref() == Some(codigo)) {
            if !s.temas.contains(&r.tema) {
                s.temas.push(r.tema.clone());
            }
        }
    }
}
