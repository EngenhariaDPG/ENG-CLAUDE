//! O que cada mudança do celular grava quando o RT aceita (F8-R13 passos 3 a 5). Tudo dentro da transação
//! de quem chama ([`crate::mudancas_servico::aceitar`]) e pelas mesmas funções das telas (`*_na_transacao`),
//! que conferem e auditam como na tela.

use crate::inspecoes;
use crate::modelo::{Ajustes, DadosEquipamento, IdaParaObra};
use crate::mudancas::{ArquivoDoCelular, ContatoDoCliente, Mudanca, Referencia};
use crate::mudancas_repositorio::Mudancas;
use crate::repositorio::{Equipamentos, Obras, Tipos};
use crate::{obras, servico};
use eng_erp_cadastro::empresa::modelo::Empresa;
use eng_erp_cadastro::parceiro::modelo::{DadosParceiro, TipoPessoa};
use eng_erp_documentos::modelo::{AlvoDocumento, DadosDocumento};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Tx;
use eng_sistema::arquivos::{self, Guardado};
use std::collections::BTreeMap;

/// O que a inspeção precisa e é lido antes da transação (o RT e os ajustes do relatório).
pub struct Contexto {
    /// O banco (o laudo lê a inspeção já gravada; fase 16).
    pub db: eng_sistema::db::Db,
    /// A empresa, com o RT e o CREA.
    pub empresa: Empresa,
    /// Os ajustes das inspeções (o relatório).
    pub ajustes: Ajustes,
}

/// O tamanho do arquivo anexado no celular, lido do cofre (o documento guarda o tamanho da revisão).
pub async fn tamanho_no_cofre(a: &ArquivoDoCelular) -> Resultado<u64> {
    if a.sha256.len() != 64 || !a.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(Erro::validacao("arquivo", "Arquivo do celular inválido"));
    }
    tokio::fs::metadata(arquivos::caminho(&a.sha256, &a.extensao))
        .await
        .map(|m| m.len())
        .map_err(|_| {
            Erro::Regra(format!(
                "O arquivo {} não chegou ao ERP: sincronize o celular de novo",
                a.nome_arquivo
            ))
        })
}

/// O id do ERP de uma referência: o próprio (positivo) ou o gravado quando a coisa nova foi aceita.
pub(crate) async fn resolver(tx: &mut Tx<'_>, r: Referencia) -> Resultado<i64> {
    if r > 0 {
        return Ok(r);
    }
    match Mudancas::do_local(tx, r).await? {
        Some((s, Some(id))) if s == "aceita" => Ok(id),
        Some((s, _)) if s == "recusada" => Err(Erro::Regra(
            "A coisa nova do celular que esta mudança cita foi recusada".into(),
        )),
        _ => Err(Erro::Regra(
            "Aceite antes a coisa nova do celular que esta mudança cita".into(),
        )),
    }
}

/// Grava a mudança e devolve o id gravado (o cliente, a obra, o equipamento, o documento ou a inspeção).
/// `mesmo_que`: a ficha do ERP que já é a coisa nova (não cria). `tamanho`: o do arquivo, para o anexo.
pub async fn aplicar(
    tx: &mut Tx<'_>,
    m: &Mudanca,
    mesmo_que: Option<i64>,
    tamanho: u64,
    ctx: &Contexto,
) -> Resultado<i64> {
    match m {
        Mudanca::ClienteNovo { .. }
        | Mudanca::ObraNova { .. }
        | Mudanca::EquipamentoNovo { .. } => aplicar_nova(tx, m, mesmo_que).await,
        // fase 16 (F16-R02 e F16-R03): o modelo, o tipo e o laudo do celular
        Mudanca::ModeloNovo { .. }
        | Mudanca::ModeloEditado { .. }
        | Mudanca::TipoNovo { .. }
        | Mudanca::Laudo { .. } => crate::mudancas_modelos::aplicar(tx, m, mesmo_que, ctx).await,
        Mudanca::Ida {
            equipamento,
            obra,
            liberacao_inicial,
            entrada,
            periodicidade,
        } => {
            let (eq, obra_id) = (
                resolver(tx, *equipamento).await?,
                resolver(tx, *obra).await?,
            );
            if Equipamentos::travar(tx, eq).await?.obra_id == Some(obra_id) {
                return Ok(eq); // já está nesta obra (a ficha "é a mesma que" uma que já estava lá)
            }
            let ida = IdaParaObra {
                obra_id,
                entrada: *entrada,
                liberacao_inicial: *liberacao_inicial,
                periodicidade: *periodicidade,
            };
            servico::levar_na_transacao(tx, eq, ida, None).await?;
            Ok(eq)
        }
        Mudanca::Saida { equipamento, saida } => {
            let eq = resolver(tx, *equipamento).await?;
            servico::retirar_na_transacao(tx, eq, *saida).await?;
            Ok(eq)
        }
        Mudanca::ObraEditada { .. }
        | Mudanca::EquipamentoEditado { .. }
        | Mudanca::ClienteEditado { .. }
        | Mudanca::InspecaoCorrigida { .. } => aplicar_correcao(tx, m, ctx).await,
        Mudanca::Arquivo {
            equipamento,
            arquivo,
        } => {
            let eq = resolver(tx, *equipamento).await?;
            anexar(tx, eq, arquivo, tamanho).await
        }
        Mudanca::Inspecao {
            equipamento,
            inspecao,
        } => {
            let mut nova = inspecao.clone();
            nova.equipamento_id = resolver(tx, *equipamento).await?;
            // F13-R03: a inspeção feita com o modelo pronto do celular (id não positivo) fica com o modelo do tipo
            if nova.modelo_id.is_some_and(|m| m <= 0) {
                let tipo = Equipamentos::travar(tx, nova.equipamento_id).await?.tipo_id;
                nova.modelo_id = Tipos::travar(tx, tipo).await?.dados()?.modelo_id;
            }
            inspecoes::registrar_na_transacao(tx, nova, "celular", &ctx.empresa, &ctx.ajustes).await
        }
    }
}

/// As correções do celular: a obra, o equipamento (F8-R12; a troca do dono, F15-R04), o cliente (F15-R02) e a
/// inspeção já gravada (F15-R05).
async fn aplicar_correcao(tx: &mut Tx<'_>, m: &Mudanca, ctx: &Contexto) -> Resultado<i64> {
    match m {
        Mudanca::ObraEditada { obra, dados } => {
            let id = resolver(tx, *obra).await?;
            obras::salvar_na_transacao(tx, Some(id), dados.clone()).await
        }
        Mudanca::EquipamentoEditado {
            equipamento,
            dados: c,
        } => {
            let eq = resolver(tx, *equipamento).await?;
            let mut d = Equipamentos::travar(tx, eq).await?.dados();
            d.identificacao = c.identificacao.clone();
            d.fabricante = c.fabricante.clone();
            d.modelo = c.modelo.clone();
            d.numero_serie = c.numero_serie.clone();
            d.capacidade = c.capacidade.clone();
            d.observacoes = c.observacoes.clone();
            // F15-R04: a troca do dono
            if let Some(cliente) = c.cliente {
                d.parceiro_id = resolver(tx, cliente).await?;
            }
            servico::salvar_na_transacao(tx, Some(eq), d).await
        }
        Mudanca::ClienteEditado {
            cliente,
            nome,
            contato,
        } => {
            // F15-R02: o nome que o celular mostra é o fantasia, quando o cadastro tem
            let id = resolver(tx, *cliente).await?;
            eng_erp_cadastro::parceiro::corrigir_na_transacao(tx, id, |d| {
                match &mut d.nome_fantasia {
                    Some(f) if !f.trim().is_empty() => *f = nome.clone(),
                    _ => d.nome = nome.clone(),
                }
                com_contato(d, contato);
            })
            .await
        }
        Mudanca::InspecaoCorrigida {
            equipamento,
            inspecao,
        } => {
            let mut nova = inspecao.clone();
            nova.equipamento_id = resolver(tx, *equipamento).await?;
            crate::inspecoes_correcao::corrigir_na_transacao(tx, nova, &ctx.empresa, &ctx.ajustes)
                .await
        }
        _ => Err(Erro::Regra("Não é uma correção do celular".into())),
    }
}

/// O cliente, a obra ou o equipamento novos: cria, ou liga à ficha do ERP que já é a mesma (`mesmo_que`).
async fn aplicar_nova(tx: &mut Tx<'_>, m: &Mudanca, mesmo_que: Option<i64>) -> Resultado<i64> {
    match (m, mesmo_que) {
        (Mudanca::ClienteNovo { .. }, Some(id)) => {
            if !Equipamentos::cliente_existe(tx, id).await? {
                return Err(Erro::validacao("mesmo_que", "Escolha um cliente do ERP"));
            }
            Ok(id)
        }
        (Mudanca::ClienteNovo { nome, contato, .. }, None) => {
            let mut d = DadosParceiro {
                nome: nome.clone(),
                cliente: true,
                ..Default::default()
            };
            com_contato(&mut d, contato);
            eng_erp_cadastro::parceiro::criar_na_transacao(tx, d).await
        }
        (Mudanca::ObraNova { .. }, Some(id)) => Obras::travar(tx, id).await.map(|o| o.id),
        (Mudanca::ObraNova { obra, .. }, None) => {
            obras::salvar_na_transacao(tx, None, obra.clone()).await
        }
        (Mudanca::EquipamentoNovo { .. }, Some(id)) => {
            Equipamentos::travar(tx, id).await.map(|e| e.id)
        }
        (Mudanca::EquipamentoNovo { equipamento: e, .. }, None) => {
            // F13-R03: o tipo de modelo pronto do celular vira o tipo do ERP com esse modelo
            let tipo_id = match (e.tipo_id, e.modelo_pronto.as_deref()) {
                (id, _) if id > 0 => id,
                (_, Some(chave)) => crate::modelos::tipo_do_pronto(tx, chave).await?,
                // F16-R03: o tipo novo do celular, já aceito
                (id, None) if id < 0 => resolver(tx, id).await?,
                _ => {
                    return Err(Erro::validacao(
                        "tipo_id",
                        "O tipo do equipamento não é do ERP",
                    ))
                }
            };
            let d = DadosEquipamento {
                parceiro_id: resolver(tx, e.cliente).await?,
                tipo_id,
                identificacao: e.identificacao.clone(),
                fabricante: e.fabricante.clone(),
                modelo: e.modelo.clone(),
                numero_serie: e.numero_serie.clone(),
                capacidade: e.capacidade.clone(),
                campos: BTreeMap::new(),
                observacoes: e.observacoes.clone(),
            };
            servico::salvar_na_transacao(tx, None, d).await
        }
        _ => Err(Erro::Regra("Não é uma coisa nova do celular".into())),
    }
}

/// O arquivo anexado no celular vira documento do equipamento (F8-R14), com o arquivo que já está no cofre.
async fn anexar(tx: &mut Tx<'_>, eq: i64, a: &ArquivoDoCelular, tamanho: u64) -> Resultado<i64> {
    let ficha = DadosDocumento {
        tipo: a.tipo.clone(),
        titulo: a.titulo.clone(),
        numero: None,
        emitido_em: None,
        validade: None,
        alvo: AlvoDocumento::Equipamento,
        alvo_id: Some(eq),
        observacoes: Some("Anexado no Eng Campo (celular)".into()),
    };
    let g = Guardado {
        sha256: a.sha256.clone(),
        tamanho,
        extensao: a.extensao.clone(),
    };
    eng_erp_documentos::servico::criar_na_transacao(tx, ficha, &a.nome_arquivo, &g).await
}

/// O contato do celular no cadastro (F15-R02): o CNPJ só no cadastro de empresa (o celular não guarda CPF); o
/// telefone, o e-mail, a cidade e a UF como vieram.
fn com_contato(d: &mut DadosParceiro, c: &ContatoDoCliente) {
    if let Some(cnpj) = &c.cnpj {
        if d.documento.is_none() || d.tipo_pessoa == TipoPessoa::Pj {
            d.tipo_pessoa = TipoPessoa::Pj;
            d.documento = Some(cnpj.clone());
        }
    }
    d.telefone = c.telefone.clone();
    d.email = c.email.clone();
    d.cidade = c.cidade.clone();
    d.uf = c.uf.clone();
}
