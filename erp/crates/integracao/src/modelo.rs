//! As regras da conversa com o Eng CRM que não precisam de banco: conferir a conexão, transformar o
//! que vem do Eng CRM em cadastro do ERP (cliente → parceiro, serviço → catálogo) e as vendas e
//! pedidos de orçamento em rascunhos de contrato, OS e orçamento. O engenheiro revisa e confirma
//! cada rascunho no ERP: nada vira contrato ativo sozinho.

use chrono::{Datelike, Months, NaiveDate};
use eng_erp_cadastro::parceiro::modelo::{Contato, DadosParceiro, TipoPessoa};
use eng_erp_catalogo::servico::modelo::{DadosServico, ItemChecklist};
use eng_erp_contrato::modelo::{DadosContrato, ItemContrato, ParcelaPlano, TipoContrato};
use eng_erp_os::modelo::DadosOs;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::texto::so_digitos;
use eng_protocolo::integracao_v1::{ClienteV1, ItemVendaV1, ServicoV1, VendaV1};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// O que se grava na conexão com o Eng CRM.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosConexao {
    /// O endereço que a tela do Eng CRM mostra (`http://computador:8794`).
    pub endereco: String,
    /// A chave que a tela do Eng CRM mostra.
    pub chave: String,
    /// Conversar (buscar e avisar a cada minuto).
    pub ligada: bool,
}

/// Confere a conexão: endereço `http://` ou `https://` (sem barra no fim) e, ligada, a chave.
pub fn conferir_conexao(mut d: DadosConexao) -> Resultado<DadosConexao> {
    d.endereco = d.endereco.trim().trim_end_matches('/').to_string();
    if d.endereco.is_empty() {
        d.endereco = "http://127.0.0.1:8794".into();
    }
    if !d.endereco.contains("://") {
        d.endereco = format!("http://{}", d.endereco);
    }
    if !(d.endereco.starts_with("http://") || d.endereco.starts_with("https://")) {
        return Err(Erro::validacao(
            "endereco",
            "Use o endereço que o Eng CRM mostra (http://…)",
        ));
    }
    d.chave = d.chave.trim().to_string();
    if d.ligada && d.chave.is_empty() {
        return Err(Erro::validacao(
            "chave",
            "Copie a chave da tela de integração do Eng CRM",
        ));
    }
    Ok(d)
}

/// Texto vazio vira nada.
fn opcional(s: &Option<String>) -> Option<String> {
    s.as_ref()
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
}

/// O cliente do Eng CRM como parceiro do ERP. `atual` (o cadastro que já existe) mantém o que é só
/// do ERP: observações, situação na Receita e os contatos que não vieram do Eng CRM.
pub fn parceiro_de(c: &ClienteV1, atual: Option<&DadosParceiro>) -> DadosParceiro {
    let base = atual.cloned().unwrap_or_default();
    let doc = c.cnpj.as_deref().map(so_digitos).filter(|d| !d.is_empty());
    let mut contatos: Vec<Contato> = c
        .contatos
        .iter()
        .map(|k| Contato {
            id: base
                .contatos
                .iter()
                .find(|x| x.nome.eq_ignore_ascii_case(&k.nome))
                .and_then(|x| x.id),
            nome: k.nome.clone(),
            cargo: opcional(&k.cargo),
            telefone: opcional(&k.whatsapp).or_else(|| opcional(&k.telefone)),
            email: opcional(&k.email),
            principal: k.principal,
        })
        .collect();
    for x in &base.contatos {
        if !contatos
            .iter()
            .any(|k| k.nome.eq_ignore_ascii_case(&x.nome))
        {
            contatos.push(Contato {
                principal: false,
                ..x.clone()
            });
        }
    }
    DadosParceiro {
        tipo_pessoa: match doc.as_deref().map(str::len) {
            Some(11) => TipoPessoa::Pf,
            _ => TipoPessoa::Pj,
        },
        documento: doc.or(base.documento),
        nome: c.razao_social.trim().to_string(),
        nome_fantasia: opcional(&c.nome_fantasia),
        cliente: c.cliente || base.cliente,
        fornecedor: c.fornecedor || base.fornecedor,
        telefone: opcional(&c.telefone).or(base.telefone),
        email: opcional(&c.email).or(base.email),
        endereco: opcional(&c.endereco).or(base.endereco),
        bairro: opcional(&c.bairro).or(base.bairro),
        cidade: opcional(&c.cidade).or(base.cidade),
        uf: opcional(&c.uf).or(base.uf),
        cep: opcional(&c.cep).or(base.cep),
        observacoes: base.observacoes,
        situacao_receita: base.situacao_receita,
        contatos,
    }
}

/// O checklist do Eng CRM (lista de textos ou de `{texto|descricao, obrigatorio}`) no do catálogo.
fn checklist_de(v: &serde_json::Value) -> Vec<ItemChecklist> {
    v.as_array()
        .map(|l| {
            l.iter()
                .filter_map(|x| {
                    let texto = x
                        .as_str()
                        .or_else(|| x["texto"].as_str())
                        .or_else(|| x["descricao"].as_str())?;
                    let texto = texto.trim();
                    (!texto.is_empty()).then(|| ItemChecklist {
                        texto: texto.to_string(),
                        obrigatorio: x["obrigatorio"].as_bool().unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// O serviço do Eng CRM no catálogo do ERP. `atual` mantém o que é só do ERP: o código, a
/// categoria, a composição de custo, os documentos e o checklist (se já tinha).
pub fn servico_de(s: &ServicoV1, atual: Option<&DadosServico>) -> DadosServico {
    let base = atual.cloned().unwrap_or_default();
    let checklist = if base.checklist.is_empty() {
        checklist_de(&s.checklist)
    } else {
        base.checklist.clone()
    };
    DadosServico {
        nome: s.nome.trim().to_string(),
        descricao: opcional(&s.descricao).or(base.descricao.clone()),
        preco_base: Some(s.preco_base)
            .filter(|p| !p.is_zero())
            .or(base.preco_base),
        exige_art: s.exige_art,
        recorrente: s.recorrente,
        validade_meses: s.validade_meses.and_then(|v| i16::try_from(v).ok()),
        periodicidade_meses: if s.recorrente {
            base.periodicidade_meses.or(Some(1))
        } else {
            None
        },
        checklist,
        ..base
    }
}

/// O primeiro dia do mês de `d`.
fn mes(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}

/// O contrato (rascunho) da venda fechada no Eng CRM: os itens recorrentes viram o valor mensal de um
/// contrato de 12 meses começando no mês seguinte ao fechamento; os avulsos, parcelas para 30 dias. O
/// engenheiro confere o rascunho e ativa. `servicos`: o id no ERP de cada serviço do Eng CRM.
pub fn contrato_da_venda(
    v: &VendaV1,
    parceiro_id: i64,
    servicos: &dyn Fn(i64) -> Option<i64>,
    padrao: DadosContrato,
    hoje: NaiveDate,
) -> DadosContrato {
    let fechada = v.fechada_em.map(|f| f.date()).unwrap_or(hoje);
    // venda fechada no CRM sem itens de proposta (só o valor da oportunidade): vira um item e uma
    // parcela com o valor da venda, para o rascunho abrir; o engenheiro ajusta (pedido do Denys, 1.0)
    let sem_itens;
    let v = if v.itens.iter().all(|i| i.subtotal.is_zero()) && v.valor > Decimal::ZERO {
        sem_itens = VendaV1 {
            itens: vec![ItemVendaV1 {
                descricao: v.titulo.clone(),
                quantidade: Decimal::ONE,
                valor_unitario: v.valor,
                subtotal: v.valor,
                servico_id_eng: None,
                servico_nome: None,
                recorrente: false,
                validade_meses: None,
            }],
            ..v.clone()
        };
        &sem_itens
    } else {
        v
    };
    let recorrente: Decimal = v
        .itens
        .iter()
        .filter(|i| i.recorrente)
        .map(|i| i.subtotal)
        .sum();
    let avulso: Decimal = v
        .itens
        .iter()
        .filter(|i| !i.recorrente)
        .map(|i| i.subtotal)
        .sum();
    let itens = v
        .itens
        .iter()
        .map(|i| ItemContrato {
            servico_id: i.servico_id_eng.and_then(servicos),
            descricao: i.descricao.clone(),
            quantidade: i.quantidade.normalize(),
            preco_unitario: Some(i.valor_unitario),
            recorrente: i.recorrente,
            periodicidade_meses: i.recorrente.then_some(1),
            ..Default::default()
        })
        .collect();
    let inicio = mes(fechada) + Months::new(1);
    let tipo = if recorrente > Decimal::ZERO {
        TipoContrato::Recorrente
    } else {
        TipoContrato::Avulso
    };
    let parcelas_avulsas = if avulso > Decimal::ZERO {
        vec![ParcelaPlano {
            descricao: v.titulo.clone(),
            valor: avulso,
            vencimento: Some(fechada + chrono::Duration::days(30)),
        }]
    } else {
        Vec::new()
    };
    DadosContrato {
        parceiro_id,
        titulo: v.titulo.clone(),
        tipo,
        inicio: Some(if tipo == TipoContrato::Recorrente {
            inicio
        } else {
            fechada
        }),
        fim: (tipo == TipoContrato::Recorrente)
            .then(|| inicio + Months::new(12) - chrono::Duration::days(1)),
        valor_periodo: (recorrente > Decimal::ZERO).then_some(recorrente),
        parcelas_avulsas,
        itens,
        condicoes: opcional(&v.condicoes_pagamento),
        observacoes: Some(format!(
            "Venda {} fechada no Eng CRM ({}){}",
            v.oportunidade_codigo,
            v.proposta_codigo.as_deref().unwrap_or("sem proposta"),
            v.prazo_execucao
                .as_deref()
                .map(|p| format!("; prazo: {p}"))
                .unwrap_or_default()
        )),
        ..padrao
    }
}

/// A OS avulsa (aberta) da venda fechada: um serviço só, com o valor da venda a faturar.
pub fn os_da_venda(v: &VendaV1, parceiro_id: i64, padrao: DadosOs) -> DadosOs {
    let descricao = v
        .itens
        .iter()
        .map(|i| format!("{} × {}", i.quantidade.normalize(), i.descricao))
        .collect::<Vec<_>>()
        .join("\n");
    DadosOs {
        parceiro_id,
        titulo: v.titulo.clone(),
        descricao: (!descricao.is_empty()).then_some(descricao),
        valor_a_faturar: Some(v.valor),
        observacoes: Some(format!(
            "Venda {} fechada no Eng CRM",
            v.oportunidade_codigo
        )),
        ..padrao
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::NaiveDateTime;
    use eng_protocolo::integracao_v1::{ContatoV1, ItemVendaV1};
    use rust_decimal_macros::dec;

    fn cliente() -> ClienteV1 {
        ClienteV1 {
            id_eng: 12,
            codigo: "EMP-0012".into(),
            cnpj: Some("11.222.333/0001-99".into()),
            razao_social: "Condomínio Exemplo".into(),
            nome_fantasia: None,
            endereco: None,
            bairro: None,
            cidade: Some("Juiz de Fora".into()),
            uf: Some("MG".into()),
            cep: None,
            municipio_ibge: None,
            telefone: None,
            email: None,
            cliente: true,
            fornecedor: false,
            arquivado: false,
            contatos: vec![ContatoV1 {
                id_eng: 30,
                nome: "Síndica Exemplo".into(),
                cargo: Some("Síndica".into()),
                telefone: None,
                whatsapp: Some("32999990000".into()),
                email: None,
                principal: true,
            }],
        }
    }

    #[test]
    fn cliente_vira_parceiro_sem_perder_o_que_e_do_erp() {
        let atual = DadosParceiro {
            observacoes: Some("Portaria só até as 17h".into()),
            contatos: vec![Contato {
                id: Some(5),
                nome: "Zelador".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let p = parceiro_de(&cliente(), Some(&atual));
        assert_eq!(p.documento.as_deref(), Some("11222333000199"));
        assert_eq!(p.observacoes.as_deref(), Some("Portaria só até as 17h"));
        assert_eq!(p.contatos.len(), 2, "o contato que é só do ERP fica");
        assert_eq!(p.contatos[0].telefone.as_deref(), Some("32999990000"));
    }

    fn item(desc: &str, valor: Decimal, recorrente: bool) -> ItemVendaV1 {
        ItemVendaV1 {
            servico_id_eng: Some(4),
            servico_nome: None,
            descricao: desc.into(),
            quantidade: dec!(1),
            valor_unitario: valor,
            subtotal: valor,
            recorrente,
            validade_meses: None,
        }
    }

    #[test]
    fn venda_vira_contrato_rascunho() {
        let v = VendaV1 {
            oportunidade_id_eng: 57,
            oportunidade_codigo: "OP-2026-0057".into(),
            titulo: "PMOC da sede".into(),
            cliente: cliente(),
            valor: dec!(1400),
            fechada_em: NaiveDateTime::parse_from_str("2026-11-13 10:00:00", "%Y-%m-%d %H:%M:%S")
                .ok(),
            proposta_codigo: Some("PR-2026-0031".into()),
            proposta_revisao: Some(1),
            condicoes_pagamento: Some("30 dias".into()),
            prazo_execucao: None,
            observacoes: None,
            itens: vec![
                item("PMOC mensal", dec!(900), true),
                item("Implantação", dec!(500), false),
            ],
            aceite: None,
        };
        let hoje = NaiveDate::from_ymd_opt(2026, 11, 15).unwrap();
        let c = contrato_da_venda(
            &v,
            7,
            &|id| (id == 4).then_some(40),
            eng_erp_contrato::modelo::padrao(),
            hoje,
        );
        assert_eq!(c.tipo, TipoContrato::Recorrente);
        assert_eq!(c.inicio, NaiveDate::from_ymd_opt(2026, 12, 1));
        assert_eq!(c.fim, NaiveDate::from_ymd_opt(2027, 11, 30));
        assert_eq!(c.valor_periodo, Some(dec!(900)));
        assert_eq!(c.parcelas_avulsas[0].valor, dec!(500));
        assert_eq!(c.itens[0].servico_id, Some(40));
        // venda sem itens (só o valor da oportunidade): um item e uma parcela com o valor
        let sem = contrato_da_venda(
            &VendaV1 {
                itens: vec![],
                valor: dec!(4500),
                ..v.clone()
            },
            7,
            &|_| None,
            eng_erp_contrato::modelo::padrao(),
            hoje,
        );
        assert_eq!(sem.tipo, TipoContrato::Avulso);
        assert_eq!(
            (sem.itens.len(), sem.parcelas_avulsas[0].valor),
            (1, dec!(4500))
        );
        assert!(
            eng_erp_contrato::modelo::conferir(sem).is_ok(),
            "o rascunho abre"
        );
        assert!(conferir_conexao(DadosConexao {
            ligada: true,
            ..Default::default()
        })
        .is_err());
        let ok = conferir_conexao(DadosConexao {
            endereco: "192.168.0.5:8794/".into(),
            chave: "x".into(),
            ligada: true,
        })
        .unwrap();
        assert_eq!(ok.endereco, "http://192.168.0.5:8794");
    }
}
