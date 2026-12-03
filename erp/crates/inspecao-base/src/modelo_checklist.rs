//! O modelo de checklist (fase 11, F11-R02): o nome, a norma, as perguntas, as assinaturas pedidas e o relatório
//! montado com blocos. O ERP guarda e muda; o celular recebe na sincronia e segue. As regras ficam aqui, sem banco,
//! iguais nos dois lados.

use crate::checklist::{conferir_lista, ItemChecklist};
use crate::pdf::layout::{Bloco, Layout};
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Uma assinatura que o modelo pede no fim da inspeção.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct AssinaturaPedida {
    /// O papel ("Responsável técnico", "Responsável na obra").
    pub papel: String,
    /// Sem ela a inspeção não conclui.
    pub obrigatoria: bool,
}

/// O modelo de checklist.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct DadosModelo {
    /// O nome ("Betoneira — NR-12").
    pub nome: String,
    /// A norma ou as normas de referência ("NR-12, NR-18").
    #[serde(default)]
    #[ts(optional = nullable)]
    pub norma: Option<String>,
    /// Para que serve o modelo.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub descricao: Option<String>,
    /// As perguntas, na ordem (a seção fica em cada pergunta).
    pub itens: Vec<ItemChecklist>,
    /// As assinaturas pedidas.
    #[serde(default)]
    pub assinaturas: Vec<AssinaturaPedida>,
    /// O relatório.
    #[serde(default)]
    pub relatorio: Layout,
    /// O laudo técnico (fase 12, F12-R02); o modelo antigo ganha o laudo padrão.
    #[serde(default = "Layout::laudo_padrao")]
    pub laudo: Layout,
}

/// Confere o modelo: o nome, ao menos uma pergunta, as perguntas pelo formato, as assinaturas e o relatório.
pub fn conferir_modelo(mut d: DadosModelo) -> Resultado<DadosModelo> {
    d.nome = d.nome.trim().chars().take(160).collect();
    if d.nome.is_empty() {
        return Err(Erro::validacao("nome", "Dê um nome ao modelo"));
    }
    let curto = |t: Option<String>, max: usize| {
        t.map(|t| t.trim().chars().take(max).collect::<String>())
            .filter(|t| !t.is_empty())
    };
    d.norma = curto(d.norma, 200);
    d.descricao = curto(d.descricao, 1000);
    d.itens = conferir_lista(d.itens)?;
    if d.itens.is_empty() {
        return Err(Erro::validacao(
            "itens",
            "O modelo precisa de ao menos uma pergunta",
        ));
    }
    let mut papeis = Vec::new();
    for a in &mut d.assinaturas {
        a.papel = a.papel.trim().chars().take(80).collect();
        if a.papel.is_empty() {
            return Err(Erro::validacao(
                "assinaturas",
                "Dê o papel de cada assinatura",
            ));
        }
        if papeis.contains(&a.papel) {
            return Err(Erro::validacao(
                "assinaturas",
                format!("A assinatura \"{}\" está repetida", a.papel),
            ));
        }
        papeis.push(a.papel.clone());
    }
    if d.assinaturas.len() > 6 {
        return Err(Erro::validacao("assinaturas", "No máximo seis assinaturas"));
    }
    d.relatorio = d.relatorio.conferir()?;
    // o bloco de conclusão é só do laudo (o relatório vai para o Eng Campo, que não conhece o bloco)
    if d.relatorio.tem_conclusao() {
        return Err(Erro::validacao(
            "relatorio",
            "O bloco Conclusão é só do laudo",
        ));
    }
    d.laudo = d.laudo.conferir()?;
    Ok(d)
}

impl DadosModelo {
    /// As imagens da biblioteca que o relatório usa (os ids de "biblioteca:ID").
    pub fn imagens_da_biblioteca(&self) -> Vec<i64> {
        let mut ids: Vec<i64> = self
            .relatorio
            .blocos
            .iter()
            .chain(&self.laudo.blocos)
            .flat_map(|b| match b {
                Bloco::Imagens { imagens, .. } => {
                    imagens.iter().map(|i| i.origem.clone()).collect()
                }
                Bloco::Cabecalho {
                    imagem: Some(o), ..
                } => vec![o.clone()],
                _ => vec![],
            })
            .filter_map(|o| o.strip_prefix("biblioteca:").and_then(|id| id.parse().ok()))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::checklist::{DefinicaoItem, Formato};
    use crate::pdf::layout::{Alinhamento, ImagemDoBloco};

    fn modelo() -> DadosModelo {
        DadosModelo {
            nome: "  Betoneira  ".into(),
            norma: Some("NR-12".into()),
            descricao: None,
            itens: vec![
                ItemChecklist::simples("", "Proteção da correia"),
                ItemChecklist::simples("", "   "),
                ItemChecklist {
                    definicao: DefinicaoItem {
                        formato: Formato::Medicao,
                        unidade: Some("ohm".into()),
                        maximo: Some(10.0),
                        ..Default::default()
                    },
                    ..ItemChecklist::simples("t", "Resistência do aterramento")
                },
            ],
            assinaturas: vec![AssinaturaPedida {
                papel: "Responsável na obra".into(),
                obrigatoria: true,
            }],
            relatorio: Layout::padrao(),
            laudo: Layout::laudo_padrao(),
        }
    }

    /// [F11-R02] o modelo conferido: o nome aparado, a pergunta vazia fora, os ids dados, as assinaturas únicas.
    #[test]
    fn f11_r02_conferir_modelo() {
        let m = conferir_modelo(modelo()).unwrap();
        assert_eq!(m.nome, "Betoneira");
        assert_eq!(m.itens.len(), 2);
        assert_eq!(
            (m.itens[0].id.as_str(), m.itens[1].id.as_str()),
            ("c1", "t")
        );
        let mut sem = modelo();
        sem.itens.truncate(0);
        assert!(conferir_modelo(sem).is_err());
        let mut dupla = modelo();
        dupla.assinaturas.push(dupla.assinaturas[0].clone());
        assert!(conferir_modelo(dupla).is_err());
        let mut com_imagens = modelo();
        let img = |o: &str| ImagemDoBloco {
            origem: o.into(),
            altura: 30.0,
        };
        com_imagens.relatorio.blocos.push(Bloco::Imagens {
            imagens: vec![
                img("biblioteca:4"),
                img("logo_cliente"),
                img("biblioteca:2"),
            ],
            alinhamento: Alinhamento::Centro,
        });
        assert_eq!(com_imagens.imagens_da_biblioteca(), vec![2, 4]);
    }
}
