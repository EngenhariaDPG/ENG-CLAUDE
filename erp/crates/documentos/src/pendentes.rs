//! O que falta: os documentos que os serviços do contrato, da OS ou do orçamento geram ou exigem
//! (vêm do catálogo para os itens) e se já tem um anexado que atende. A ART entra quando o item
//! "exige ART". Só lê os outros módulos; a regra de casar fica em [`crate::modelo::casar`].
//!
//! Onde procurar o anexado: no contrato, os do contrato e das suas OS; na OS, os da OS, do seu
//! contrato e do seu orçamento; no orçamento, os do orçamento; no projeto (1.2), os do projeto e de
//! tudo o que pertence a ele.

use crate::modelo::{casar, AlvoDocumento, DocumentoPedido};
use crate::repositorio::Documentos;
use eng_erp_catalogo::servico::modelo::DocumentoServico;
use eng_plataforma::erro::Resultado;
use eng_sistema::db::Db;

/// (nome, gera/exige, serviço) de um item: os documentos dele e a ART, se exige.
fn pedidos_do_item(
    descricao: &str,
    exige_art: bool,
    docs: &[DocumentoServico],
    l: &mut Vec<(String, String, String)>,
) {
    for d in docs {
        l.push((
            d.nome.clone(),
            d.tipo.as_str().to_string(),
            descricao.to_string(),
        ));
    }
    let tem_art = docs
        .iter()
        .any(|d| d.nome.trim().eq_ignore_ascii_case("art"));
    if exige_art && !tem_art {
        l.push(("ART".into(), "gera".into(), descricao.to_string()));
    }
}

/// O que os itens do contrato pedem.
async fn do_contrato(db: &Db, id: i64) -> Resultado<Vec<(String, String, String)>> {
    let c = eng_erp_contrato::servico::ver(db, id).await?;
    let mut l = Vec::new();
    for i in &c.dados.itens {
        pedidos_do_item(&i.descricao, i.exige_art, &i.documentos, &mut l);
    }
    Ok(l)
}

/// O que os itens do orçamento pedem: a opção aceita ou, antes do aceite, todas.
async fn do_orcamento(db: &Db, id: i64) -> Resultado<Vec<(String, String, String)>> {
    let o = eng_erp_orcamento::servico::ver(db, id).await?;
    let aceita = o.aceite.as_ref().map(|a| a.opcao);
    let mut l = Vec::new();
    for (n, op) in o.dados.opcoes.iter().enumerate() {
        if aceita.is_none_or(|a| a == n) {
            for i in &op.itens {
                pedidos_do_item(&i.descricao, i.exige_art, &i.documentos, &mut l);
            }
        }
    }
    Ok(l)
}

/// Os documentos pedidos para o contrato, a OS ou o orçamento, com o anexado que atende.
pub async fn do_alvo(db: &Db, alvo: AlvoDocumento, id: i64) -> Resultado<Vec<DocumentoPedido>> {
    let mut projetos = vec![];
    let (pedidos, contratos, ordens, orcamentos) = match alvo {
        AlvoDocumento::Contrato => {
            let f = eng_erp_os::repositorio::Filtro {
                contrato_id: Some(id),
                ..Default::default()
            };
            let os: Vec<i64> = eng_erp_os::servico::listar(db, &f)
                .await?
                .iter()
                .map(|o| o.id)
                .collect();
            (do_contrato(db, id).await?, vec![id], os, vec![])
        }
        AlvoDocumento::Os => {
            let o = eng_erp_os::servico::ver(db, id).await?;
            let mut p = match o.dados.contrato_id {
                Some(c) => do_contrato(db, c).await?,
                None => vec![],
            };
            if let Some(x) = o.dados.orcamento_id {
                p.extend(do_orcamento(db, x).await?);
            }
            let c = o.dados.contrato_id.into_iter().collect();
            (p, c, vec![id], o.dados.orcamento_id.into_iter().collect())
        }
        AlvoDocumento::Orcamento => (do_orcamento(db, id).await?, vec![], vec![], vec![id]),
        AlvoDocumento::Projeto => {
            projetos.push(id);
            let (orc, ctr, os) = Documentos::do_projeto(db, id).await?;
            let mut p = Vec::new();
            for c in &ctr {
                p.extend(do_contrato(db, *c).await?);
            }
            // os orçamentos com todas as revisões: o pedido repetido conta uma vez (`casar`)
            for o in &orc {
                p.extend(do_orcamento(db, *o).await?);
            }
            (p, ctr, os, orc)
        }
        // o cliente e o equipamento não têm serviços que peçam documentos
        AlvoDocumento::Empresa | AlvoDocumento::Parceiro | AlvoDocumento::Equipamento => return Ok(vec![]),
    };
    let anexados = Documentos::anexados(db, &contratos, &ordens, &orcamentos, &projetos).await?;
    Ok(casar(pedidos, &anexados))
}
