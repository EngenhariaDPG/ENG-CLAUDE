//! A prévia do relatório (F11-R03) e do laudo (F12-R02): os dados de exemplo de uma inspeção feita com o modelo, para o Denys ver o PDF a
//! cada mudança antes de usar o modelo na obra. Tudo fictício (LGPD): a obra, o cliente, o RT e as assinaturas.

use super::layout::CHAVES;
use super::relatorio::{
    AssinaturaDoRelatorio, ConclusaoDoRelatorio, DadosRelatorio, ItemDoRelatorio,
    PendenciaDoRelatorio, Valor,
};
use crate::checklist::{resposta_do_valor, valor_para_ler, DefinicaoItem, Formato};
use crate::inspecao::Resposta;
use crate::laudo::sugerir;
use crate::modelo_checklist::DadosModelo;

/// A assinatura de exemplo (um traço à mão, PNG).
const ASSINATURA: &[u8] = include_bytes!("exemplo/assinatura_exemplo.png");
/// O logo do cliente de exemplo (uma caixa cinza escrita "LOGO DO CLIENTE", PNG).
const LOGO_CLIENTE: &[u8] = include_bytes!("exemplo/logo_cliente_exemplo.png");

/// O valor de exemplo de cada dado.
fn valor_de_exemplo(chave: &str) -> &'static str {
    match chave {
        "cliente" => "Locadora Exemplo Ltda",
        "obra" => "Residencial Exemplo, torre B",
        "construtora" => "Construtora Exemplo",
        "endereco" => "Rua Exemplo, 100 — Juiz de Fora/MG",
        "equipamento" => "Equipamento de exemplo",
        "tipo" => "Tipo de exemplo",
        "codigo" => "EQP-2026-0001",
        "fabricante" => "Fabricante Exemplo",
        "modelo" => "Modelo X",
        "numero_serie" => "SN-000000",
        "capacidade" => "1.000 kg",
        "data" => "01/12/2026",
        "inspecao" => "INS-2026-0001",
        "inspetor" => "Eng. Fulano de Tal",
        "crea" => "CREA-MG 000000/D",
        "empresa" => "Sua empresa",
        "proxima" => "01/01/2027",
        "observacoes" => "Observações gerais de exemplo.",
        "laudo" => "LAU-2026-0001",
        _ => "",
    }
}

/// O valor que a pergunta recebe no exemplo: a medição no meio da faixa, o sim ou não certo, a primeira opção.
fn resposta_de_exemplo(d: &DefinicaoItem, k: usize) -> (Option<Resposta>, Option<String>) {
    let valor = match d.formato {
        // a cada quatro perguntas de conformidade, uma não conforme: a prévia mostra as duas cores e as pendências
        Formato::Conformidade => {
            let r = if k % 4 == 3 {
                Resposta::NaoConforme
            } else {
                Resposta::Conforme
            };
            return (Some(r), None);
        }
        Formato::Medicao => {
            let n = match (d.minimo, d.maximo) {
                (Some(a), Some(b)) => (a + b) / 2.0,
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => 10.0,
            };
            format!("{}", (n * 100.0).round() / 100.0).replace('.', ",")
        }
        Formato::SimNao => if d.esperado == Some(false) {
            "nao"
        } else {
            "sim"
        }
        .to_string(),
        Formato::Lista => d.opcoes.first().cloned().unwrap_or_default(),
        Formato::Texto => "Resposta escrita de exemplo".into(),
    };
    (
        resposta_do_valor(d, &valor),
        valor_para_ler(d, Some(&valor)),
    )
}

/// Os dados de exemplo pela chave (com a empresa dos ajustes e a norma do modelo) e a conclusão do laudo de exemplo
/// (F12-R02): a sugerida pelas não conformidades de exemplo.
fn valores_e_conclusao(
    m: &DadosModelo,
    empresa: &str,
    itens: &[ItemDoRelatorio],
) -> (Vec<Valor>, ConclusaoDoRelatorio) {
    let mut valores: Vec<Valor> = CHAVES
        .iter()
        .map(|(c, r)| Valor {
            chave: c.to_string(),
            rotulo: r.to_string(),
            valor: valor_de_exemplo(c).to_string(),
        })
        .collect();
    // a empresa dos ajustes; sem cadastro, fica a de exemplo (quem chama já trocou o vazio)
    if let Some(v) = valores.iter_mut().find(|v| v.chave == "empresa") {
        v.valor = empresa.to_string();
    }
    // o laudo de exemplo (F12-R02): a conclusão sugerida pelas não conformidades de exemplo e a norma do modelo
    let abertas: Vec<String> = itens
        .iter()
        .filter(|i| i.resposta == Some(Resposta::NaoConforme))
        .map(|i| i.texto.clone())
        .collect();
    let (situacao, parecer, recomendacoes) = sugerir(&abertas);
    for (chave, valor) in [
        ("conclusao", situacao.rotulo().to_string()),
        ("norma", m.norma.clone().unwrap_or_default()),
    ] {
        if let Some(v) = valores.iter_mut().find(|v| v.chave == chave) {
            v.valor = valor;
        }
    }
    valores.retain(|v| !v.valor.is_empty());
    (
        valores,
        ConclusaoDoRelatorio {
            situacao,
            parecer,
            recomendacoes,
        },
    )
}

/// Os dados de uma inspeção de exemplo feita com o modelo. `titulo`, `empresa` e `logo` são os dos ajustes.
pub fn dados_de_exemplo(
    m: &DadosModelo,
    titulo: &str,
    empresa: &str,
    logo: Option<Vec<u8>>,
) -> DadosRelatorio {
    let itens: Vec<ItemDoRelatorio> = m
        .itens
        .iter()
        .enumerate()
        .map(|(k, i)| {
            let (resposta, valor) = resposta_de_exemplo(&i.definicao, k);
            ItemDoRelatorio {
                texto: i.texto.clone(),
                resposta,
                secao: i.definicao.secao.clone(),
                referencia: i.definicao.referencia.clone(),
                valor,
                observacao: (resposta == Some(Resposta::NaoConforme))
                    .then(|| "Observação de exemplo".to_string()),
                fotos: vec![],
                responsavel: i.definicao.responsavel,
            }
        })
        .collect();
    let novas = itens
        .iter()
        .filter(|i| i.resposta == Some(Resposta::NaoConforme))
        .map(|i| PendenciaDoRelatorio {
            texto: i.texto.clone(),
            observacao: i.observacao.clone(),
            responsavel: i.responsavel,
            ..Default::default()
        })
        .collect();
    let empresa = if empresa.trim().is_empty() {
        valor_de_exemplo("empresa")
    } else {
        empresa
    };
    let (valores, conclusao) = valores_e_conclusao(m, empresa, &itens);
    let ficha = valores
        .iter()
        // a ficha de sempre: sem as observações (têm bloco próprio) e sem os dados do laudo
        .filter(|v| !["observacoes", "laudo", "conclusao", "norma"].contains(&v.chave.as_str()))
        .map(|v| (v.rotulo.clone(), v.valor.clone()))
        .collect();
    let assinaturas = m
        .assinaturas
        .iter()
        .map(|a| AssinaturaDoRelatorio {
            papel: a.papel.clone(),
            nome: "Nome de exemplo".into(),
            cargo: Some("Cargo de exemplo".into()),
            imagem: ASSINATURA.to_vec(),
        })
        .collect();
    DadosRelatorio {
        titulo: titulo.to_string(),
        empresa: empresa.to_string(),
        logo,
        ficha,
        itens,
        novas,
        observacoes: Some(valor_de_exemplo("observacoes").into()),
        valores,
        imagens: vec![("logo_cliente".into(), LOGO_CLIENTE.to_vec())],
        assinaturas,
        conclusao: Some(conclusao),
        ..Default::default()
    }
}
