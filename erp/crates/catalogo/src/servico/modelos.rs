//! Modelos prontos de serviços comuns em empresas de engenharia: pontos de partida que você
//! ajusta e salva (nada é gravado sozinho). O checklist é geral — confira com a norma e com o seu
//! jeito de trabalhar antes de usar.

use super::modelo::{
    DadosServico, DocumentoServico, ItemChecklist, ItemComposicao, TipoDocumento, TipoItemCusto,
    UnidadeServico,
};
use rust_decimal::Decimal;

fn checklist(itens: &[&str]) -> Vec<ItemChecklist> {
    itens
        .iter()
        .map(|t| ItemChecklist {
            texto: (*t).into(),
            obrigatorio: true,
        })
        .collect()
}

fn docs(gera: &[&str], exige: &[&str]) -> Vec<DocumentoServico> {
    let um = |n: &&str, tipo| DocumentoServico {
        nome: (*n).into(),
        tipo,
    };
    exige
        .iter()
        .map(|n| um(n, TipoDocumento::Exige))
        .chain(gera.iter().map(|n| um(n, TipoDocumento::Gera)))
        .collect()
}

/// A composição típica: horas (no custo da hora padrão, se houver), deslocamento e, se exige ART,
/// a taxa. Os valores em zero são para você preencher.
fn composicao(horas: i64, km: i64, art: bool, custo_hora: Option<i64>) -> Vec<ItemComposicao> {
    let mut l = vec![ItemComposicao {
        tipo: TipoItemCusto::Hora,
        descricao: "Horas (campo e escritório)".into(),
        quantidade: Decimal::from(horas),
        unidade: Some("h".into()),
        custo_unitario: custo_hora.is_none().then_some(Decimal::ZERO),
        custo_hora_id: custo_hora,
    }];
    if km > 0 {
        l.push(ItemComposicao {
            tipo: TipoItemCusto::Deslocamento,
            descricao: "Deslocamento (ida e volta)".into(),
            quantidade: Decimal::from(km),
            unidade: Some("km".into()),
            custo_unitario: Some(Decimal::ZERO),
            custo_hora_id: None,
        });
    }
    if art {
        l.push(ItemComposicao {
            tipo: TipoItemCusto::Art,
            descricao: "Taxa da ART".into(),
            quantidade: Decimal::ONE,
            unidade: Some("un".into()),
            custo_unitario: Some(Decimal::ZERO),
            custo_hora_id: None,
        });
    }
    l
}

/// Os modelos prontos. `custo_hora` é o custo da hora padrão do Cadastro (entra nas horas).
pub fn modelos(custo_hora: Option<i64>) -> Vec<DadosServico> {
    [pmoc, vaso_nr13, linha_de_vida, rigging, laudo, visita]
        .iter()
        .map(|m| m(custo_hora))
        .collect()
}

/// PMOC mensal (climatização).
fn pmoc(custo_hora: Option<i64>) -> DadosServico {
    DadosServico {
    codigo: Some("PMOC-M".into()),
    nome: "PMOC — manutenção preventiva mensal".into(),
    descricao: Some("Execução mensal do Plano de Manutenção, Operação e Controle dos sistemas de climatização, com registro das atividades e responsabilidade técnica.".into()),
    categoria: Some("Climatização".into()),
    unidade: UnidadeServico::Mes,
    exige_art: true,
    recorrente: true,
    periodicidade_meses: Some(1),
    checklist: checklist(&[
        "Limpar ou trocar os filtros de ar",
        "Limpar as bandejas de condensado e conferir o dreno",
        "Conferir serpentinas e gabinetes (sujeira, corrosão)",
        "Medir a temperatura de insuflamento e de retorno",
        "Medir corrente e tensão de compressores e ventiladores",
        "Verificar ruídos, vibrações e fixações",
        "Registrar as atividades no PMOC",
    ]),
    documentos: docs(
        &["Relatório da visita", "Registro das atividades do PMOC", "ART de responsabilidade técnica"],
        &["Lista dos equipamentos com a localização"],
    ),
    composicao: composicao(3, 30, true, custo_hora),
    ..Default::default()
}
}

/// Inspeção de vaso de pressão (NR-13).
fn vaso_nr13(custo_hora: Option<i64>) -> DadosServico {
    DadosServico {
    codigo: Some("NR13-VP".into()),
    nome: "Inspeção de segurança de vaso de pressão (NR-13)".into(),
    descricao: Some("Inspeção de segurança do vaso de pressão conforme a NR-13, com relatório, recomendações e a data da próxima inspeção.".into()),
    categoria: Some("NR-13".into()),
    unidade: UnidadeServico::Unidade,
    exige_art: true,
    checklist: checklist(&[
        "Conferir o prontuário do vaso",
        "Conferir a placa de identificação e a categoria",
        "Inspeção externa",
        "Inspeção interna (quando aplicável)",
        "Medição de espessura",
        "Conferir os dispositivos de segurança (válvula de segurança e manômetro)",
        "Registrar no Registro de Segurança",
        "Emitir o relatório com as recomendações e a próxima inspeção",
    ]),
    documentos: docs(&["Relatório de inspeção de segurança", "ART"], &["Prontuário do vaso"]),
    composicao: composicao(6, 40, true, custo_hora),
    ..Default::default()
}
}

/// Projeto de linha de vida (NR-35).
fn linha_de_vida(custo_hora: Option<i64>) -> DadosServico {
    DadosServico {
    codigo: Some("LV-PROJ".into()),
    nome: "Linha de vida — projeto (NR-35)".into(),
    descricao: Some("Projeto do sistema de ancoragem para trabalho em altura, com memorial de cálculo, especificação dos componentes e procedimento de uso e inspeção.".into()),
    categoria: Some("Trabalho em altura".into()),
    exige_art: true,
    checklist: checklist(&[
        "Levantamento no local (estrutura, vãos, pontos de fixação)",
        "Definir o sistema (rígido ou flexível) e o número de usuários",
        "Memorial de cálculo dos esforços nas ancoragens",
        "Projeto com os detalhes de fixação",
        "Especificar os componentes certificados",
        "Procedimento de uso e de inspeção",
    ]),
    documentos: docs(
        &["Projeto", "Memorial de cálculo", "ART", "Manual de uso e inspeção"],
        &["Planta ou croqui da cobertura"],
    ),
    composicao: composicao(12, 40, true, custo_hora),
    ..Default::default()
}
}

/// Plano de rigging.
fn rigging(custo_hora: Option<i64>) -> DadosServico {
    DadosServico {
    codigo: Some("RIG".into()),
    nome: "Plano de rigging (içamento de carga)".into(),
    descricao: Some("Planejamento do içamento: escolha do guindaste e dos acessórios, verificação do solo e das interferências, e o plano assinado.".into()),
    categoria: Some("Içamento".into()),
    exige_art: true,
    checklist: checklist(&[
        "Peso e centro de gravidade da carga",
        "Escolher o guindaste e conferir a tabela de carga (raio e lança)",
        "Escolher e conferir os acessórios (cintas, manilhas, cabos)",
        "Verificar o solo e o patolamento",
        "Distância de redes elétricas",
        "Isolar a área e definir a sinalização",
        "Conferir a documentação do equipamento e do operador",
        "Conversa com a equipe antes do içamento",
    ]),
    documentos: docs(
        &["Plano de rigging", "ART"],
        &["Documentação do guindaste", "Documentos do operador e do sinaleiro"],
    ),
    composicao: composicao(8, 40, true, custo_hora),
    ..Default::default()
}
}

/// Laudo técnico.
fn laudo(custo_hora: Option<i64>) -> DadosServico {
    DadosServico {
        codigo: Some("LAUDO".into()),
        nome: "Laudo técnico".into(),
        descricao: Some("Vistoria, análise e laudo técnico com conclusão e recomendações.".into()),
        categoria: Some("Laudos".into()),
        exige_art: true,
        validade_meses: Some(12),
        checklist: checklist(&[
            "Vistoria no local com fotos",
            "Ensaios e medições necessários",
            "Análise e conclusão",
            "Recomendações e prazos",
        ]),
        documentos: docs(&["Laudo técnico", "ART"], &[]),
        composicao: composicao(6, 40, true, custo_hora),
        ..Default::default()
    }
}

/// Visita técnica.
fn visita(custo_hora: Option<i64>) -> DadosServico {
    DadosServico {
        codigo: Some("VISITA".into()),
        nome: "Visita técnica".into(),
        descricao: Some(
            "Visita ao local para avaliação, com relatório do que foi visto e as orientações."
                .into(),
        ),
        categoria: Some("Visitas".into()),
        unidade: UnidadeServico::Visita,
        checklist: checklist(&[
            "Registrar o que foi visto, com fotos",
            "Orientações ao cliente",
            "Próximos passos",
        ]),
        documentos: docs(&["Relatório da visita"], &[]),
        composicao: composicao(2, 30, false, custo_hora),
        ..Default::default()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::servico::modelo::conferir;

    #[test]
    fn todo_modelo_passa_nas_regras_com_e_sem_custo_da_hora() {
        for padrao in [None, Some(7)] {
            for m in modelos(padrao) {
                let nome = m.nome.clone();
                let c = conferir(m).unwrap_or_else(|e| panic!("{nome}: {e}"));
                assert!(!c.checklist.is_empty(), "{nome}");
                assert_eq!(c.composicao[0].custo_hora_id, padrao, "{nome}");
            }
        }
    }
}
