//! Clientes e fornecedores: o modelo e as regras para gravar (sem banco, testável sozinho).

use eng_plataforma::campos::{opcional, validar_cnpj, validar_cpf, validar_email, validar_uf};
use eng_plataforma::enum_texto;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::texto::so_digitos;
use eng_sistema::cnpj::DadosReceita;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

enum_texto! {
    /// Empresa (CNPJ) ou pessoa (CPF).
    #[derive(Default)]
    TipoPessoa {
        /// Pessoa jurídica: empresa, com CNPJ.
        #[default]
        Pj => "pj",
        /// Pessoa física, com CPF.
        Pf => "pf",
    }
}

/// Uma pessoa de contato do cliente ou fornecedor (é também a linha lida de `cadastro.contato`).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS, sqlx::FromRow)]
#[serde(default)]
pub struct Contato {
    /// Id do contato já gravado; vazio = contato novo.
    pub id: Option<i64>,
    /// Nome (obrigatório).
    pub nome: String,
    /// Cargo ou função (síndico, gerente de manutenção…).
    pub cargo: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// O contato principal (aparece primeiro; só um por cadastro).
    pub principal: bool,
}

/// O que se edita num cliente ou fornecedor.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, TS)]
#[serde(default)]
pub struct DadosParceiro {
    /// Empresa ou pessoa.
    pub tipo_pessoa: TipoPessoa,
    /// CNPJ (empresa) ou CPF (pessoa), só os números (e as letras do CNPJ novo).
    pub documento: Option<String>,
    /// Razão social ou nome completo (obrigatório).
    pub nome: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// É cliente (compra os seus serviços).
    pub cliente: bool,
    /// É fornecedor (você compra dele).
    pub fornecedor: bool,
    /// Telefone geral.
    pub telefone: Option<String>,
    /// E-mail geral.
    pub email: Option<String>,
    /// Rua, número e complemento.
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF.
    pub uf: Option<String>,
    /// CEP (só os 8 números).
    pub cep: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
    /// Situação na Receita da última consulta (ATIVA, BAIXADA…).
    pub situacao_receita: Option<String>,
    /// As pessoas de contato.
    pub contatos: Vec<Contato>,
}

/// Confere e arruma um cliente ou fornecedor antes de gravar:
///
/// - nome obrigatório; precisa ser cliente, fornecedor ou os dois;
/// - documento conferido pelos dígitos (CNPJ na empresa, CPF na pessoa), guardado sem pontuação;
/// - UF, e-mail e CEP (8 números) válidos; texto vazio vira "sem valor";
/// - contato totalmente vazio sai da lista; contato com dados precisa de nome e e-mail válido;
/// - um contato principal só: se ninguém marcou, o primeiro vira o principal.
pub fn conferir(mut d: DadosParceiro) -> Resultado<DadosParceiro> {
    d.nome = d.nome.trim().to_string();
    if d.nome.is_empty() {
        return Err(Erro::validacao(
            "nome",
            "Preencha o nome (ou a razão social)",
        ));
    }
    if !d.cliente && !d.fornecedor {
        return Err(Erro::validacao(
            "cliente",
            "Marque se é cliente, fornecedor ou os dois",
        ));
    }
    d.documento = match (d.tipo_pessoa, opcional(&d.documento)) {
        (_, None) => None,
        (TipoPessoa::Pj, Some(c)) => {
            Some(validar_cnpj(&c).map_err(|_| Erro::validacao("documento", "CNPJ inválido"))?)
        }
        (TipoPessoa::Pf, Some(c)) => {
            Some(validar_cpf(&c).map_err(|_| Erro::validacao("documento", "CPF inválido"))?)
        }
    };
    d.uf = validar_uf(&d.uf)?;
    d.email = validar_email(&d.email)?;
    d.cep = match opcional(&d.cep).map(|c| so_digitos(&c)) {
        Some(c) if c.len() != 8 => return Err(Erro::validacao("cep", "O CEP tem 8 números")),
        outro => outro,
    };
    for campo in [
        &mut d.nome_fantasia,
        &mut d.telefone,
        &mut d.endereco,
        &mut d.bairro,
        &mut d.cidade,
        &mut d.observacoes,
        &mut d.situacao_receita,
    ] {
        *campo = opcional(campo);
    }
    d.contatos = conferir_contatos(std::mem::take(&mut d.contatos))?;
    Ok(d)
}

/// Os contatos arrumados (ver [`conferir`]).
fn conferir_contatos(lista: Vec<Contato>) -> Resultado<Vec<Contato>> {
    let mut saida: Vec<Contato> = Vec::new();
    for mut c in lista {
        c.nome = c.nome.trim().to_string();
        for campo in [&mut c.cargo, &mut c.telefone] {
            *campo = opcional(campo);
        }
        c.email = validar_email(&c.email).map_err(|_| {
            Erro::validacao("contatos", format!("E-mail inválido no contato {}", c.nome))
        })?;
        let vazio =
            c.nome.is_empty() && c.cargo.is_none() && c.telefone.is_none() && c.email.is_none();
        if vazio {
            continue;
        }
        if c.nome.is_empty() {
            return Err(Erro::validacao(
                "contatos",
                "Todo contato precisa de um nome",
            ));
        }
        saida.push(c);
    }
    // um principal só: o primeiro marcado (ou o primeiro da lista)
    let principal = saida.iter().position(|c| c.principal).unwrap_or(0);
    for (i, c) in saida.iter_mut().enumerate() {
        c.principal = i == principal;
    }
    Ok(saida)
}

/// O cadastro sugerido a partir da consulta do CNPJ na Receita (o usuário confere e salva).
pub fn dados_da_receita(r: &DadosReceita) -> DadosParceiro {
    DadosParceiro {
        tipo_pessoa: TipoPessoa::Pj,
        documento: Some(r.cnpj.clone()),
        nome: r.razao_social.clone(),
        nome_fantasia: r.nome_fantasia.clone(),
        cliente: true,
        telefone: r.telefone.clone(),
        email: r.email.clone().map(|e| e.to_lowercase()),
        endereco: r.endereco.clone(),
        bairro: r.bairro.clone(),
        cidade: r.cidade.clone(),
        uf: r.uf.clone(),
        cep: r.cep.as_deref().map(so_digitos),
        situacao_receita: r.situacao.clone(),
        ..Default::default()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn base() -> DadosParceiro {
        DadosParceiro {
            nome: " Condomínio Exemplo ".into(),
            cliente: true,
            ..Default::default()
        }
    }

    #[test]
    fn nome_e_papel_obrigatorios() {
        assert!(conferir(DadosParceiro::default()).is_err());
        let mut d = base();
        d.cliente = false;
        assert!(conferir(d)
            .unwrap_err()
            .to_string()
            .contains("cliente, fornecedor"));
        assert_eq!(conferir(base()).unwrap().nome, "Condomínio Exemplo");
    }

    #[test]
    fn documento_pelo_tipo_de_pessoa() {
        let mut d = base();
        d.documento = Some("11.222.333/0001-81".into());
        assert_eq!(
            conferir(d.clone()).unwrap().documento.as_deref(),
            Some("11222333000181")
        );
        // o mesmo número como CPF não vale
        d.tipo_pessoa = TipoPessoa::Pf;
        assert!(conferir(d.clone()).is_err());
        d.documento = Some("529.982.247-25".into());
        assert_eq!(
            conferir(d).unwrap().documento.as_deref(),
            Some("52998224725")
        );
    }

    #[test]
    fn cep_com_8_numeros() {
        let mut d = base();
        d.cep = Some("36010-000".into());
        assert_eq!(
            conferir(d.clone()).unwrap().cep.as_deref(),
            Some("36010000")
        );
        d.cep = Some("3601".into());
        assert!(conferir(d).is_err());
    }

    #[test]
    fn contatos_vazios_saem_e_um_principal_so() {
        let mut d = base();
        d.contatos = vec![
            Contato::default(),
            Contato {
                nome: "Ana".into(),
                ..Default::default()
            },
            Contato {
                nome: "Bruno".into(),
                principal: true,
                ..Default::default()
            },
            Contato {
                nome: "Caio".into(),
                principal: true,
                ..Default::default()
            },
        ];
        let c = conferir(d).unwrap().contatos;
        assert_eq!(c.len(), 3);
        let principais: Vec<_> = c
            .iter()
            .filter(|c| c.principal)
            .map(|c| c.nome.as_str())
            .collect();
        assert_eq!(principais, ["Bruno"]);
    }

    #[test]
    fn contato_sem_nome_ou_com_email_ruim_recusa() {
        let mut d = base();
        d.contatos = vec![Contato {
            telefone: Some("32 99999-0000".into()),
            ..Default::default()
        }];
        assert!(conferir(d.clone()).is_err());
        d.contatos = vec![Contato {
            nome: "Ana".into(),
            email: Some("ana@".into()),
            ..Default::default()
        }];
        assert!(conferir(d).is_err());
    }

    #[test]
    fn sugestao_da_receita() {
        let r = DadosReceita {
            cnpj: "11222333000181".into(),
            razao_social: "EXEMPLO LTDA".into(),
            cep: Some("36.010-000".into()),
            email: Some("CONTATO@EXEMPLO.COM".into()),
            situacao: Some("ATIVA".into()),
            ..Default::default()
        };
        let d = dados_da_receita(&r);
        assert_eq!(d.nome, "EXEMPLO LTDA");
        assert_eq!(d.cep.as_deref(), Some("36010000"));
        assert_eq!(d.email.as_deref(), Some("contato@exemplo.com"));
        assert!(d.cliente);
        assert!(conferir(d).is_ok());
    }
}
