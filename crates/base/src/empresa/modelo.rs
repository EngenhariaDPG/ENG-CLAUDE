//! Modelo das empresas e contatos: os tipos e as regras que não dependem do banco.

use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::{self, obrigatorio, opcional, validar_cnpj, validar_email, validar_uf};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

/// Uma empresa (cliente e/ou fornecedor), como as telas a veem.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
pub struct Empresa {
    /// Identificador no banco.
    pub id: i64,
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: String,
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// CNPJ.
    pub cnpj: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Endereço (rua, número, complemento).
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// CEP.
    pub cep: Option<String>,
    /// Segmento antigo (texto livre), de antes dos setores.
    pub segmento: Option<String>,
    /// Setor (id).
    pub setor_id: Option<i64>,
    /// Código IBGE do município.
    pub municipio_ibge: Option<i32>,
    /// É cliente (já comprou do escritório)
    pub cliente: bool,
    /// É fornecedor (contas a pagar)
    pub fornecedor: bool,
    /// CNAE principal.
    pub cnae: Option<String>,
    /// Porte da empresa na Receita.
    pub porte: Option<String>,
    /// Data de abertura na Receita.
    pub data_abertura: Option<NaiveDate>,
    /// Situação na Receita na última consulta (ATIVA, BAIXADA…)
    pub situacao_receita: Option<String>,
    /// Quando os dados da Receita foram consultados.
    pub consultado_receita_em: Option<NaiveDateTime>,
    /// De onde veio o contato (indicação, site, campanha…)
    pub origem: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
    /// Quando foi arquivado (`None` = ativo).
    pub arquivado_em: Option<NaiveDateTime>,
}

/// O que a tela (ou a importação, ou a conversão de um lead) manda para criar ou editar uma empresa.
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
#[serde(default)]
pub struct DadosEmpresa {
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// CNPJ.
    pub cnpj: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Endereço (rua, número, complemento).
    pub endereco: Option<String>,
    /// Bairro.
    pub bairro: Option<String>,
    /// CEP.
    pub cep: Option<String>,
    /// Texto do setor (preenchido pelo Eng a partir de `setor_id`; não aceita texto solto).
    pub segmento: Option<String>,
    /// Setor cadastrado (Campanhas → Setores).
    pub setor_id: Option<i64>,
    /// Município oficial (preenchido pelo Eng a partir de cidade + UF).
    #[serde(skip_deserializing)]
    #[ts(skip)]
    pub municipio_ibge: Option<i32>,
    /// É cliente (padrão) e/ou fornecedor (contas a pagar).
    pub cliente: Option<bool>,
    /// É fornecedor (contas a pagar)
    pub fornecedor: bool,
    /// CNAE principal.
    pub cnae: Option<String>,
    /// Porte da empresa na Receita.
    pub porte: Option<String>,
    /// Data de abertura na Receita.
    pub data_abertura: Option<NaiveDate>,
    /// Situação na Receita.
    pub situacao_receita: Option<String>,
    /// `true` quando os dados vieram da consulta à Receita agora.
    pub consultado_receita: bool,
    /// De onde veio o contato.
    pub origem: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Observações livres.
    pub observacoes: Option<String>,
}

impl DadosEmpresa {
    /// Confere e limpa o que não depende do banco: razão social, CNPJ, UF, CEP, origem, telefone e
    /// e-mail. O que depende do banco (município, setor, nome repetido) o serviço confere depois.
    pub fn normalizar(&self) -> Resultado<DadosEmpresa> {
        Ok(DadosEmpresa {
            razao_social: obrigatorio("razao_social", "Razão social", &self.razao_social)?,
            nome_fantasia: opcional(&self.nome_fantasia),
            cnpj: match opcional(&self.cnpj) {
                Some(c) => Some(validar_cnpj(&c)?),
                None => None,
            },
            cidade: opcional(&self.cidade),
            uf: validar_uf(&self.uf)?,
            endereco: opcional(&self.endereco),
            bairro: opcional(&self.bairro),
            cep: match opcional(&self.cep).map(|c| db::so_digitos(&c)) {
                Some(c) if c.len() == 8 => Some(c),
                Some(_) => return Err(Erro::validacao("cep", "CEP deve ter 8 dígitos")),
                None => None,
            },
            segmento: opcional(&self.segmento),
            setor_id: self.setor_id,
            municipio_ibge: None,
            cliente: Some(self.cliente.unwrap_or(true)),
            fornecedor: self.fornecedor,
            cnae: opcional(&self.cnae),
            porte: opcional(&self.porte),
            data_abertura: self.data_abertura,
            situacao_receita: opcional(&self.situacao_receita),
            consultado_receita: self.consultado_receita,
            origem: match opcional(&self.origem) {
                Some(o) if ORIGENS.contains(&o.as_str()) => Some(o),
                Some(o) => {
                    return Err(Erro::validacao(
                        "origem",
                        format!("Origem \"{o}\" desconhecida: escolha uma da lista"),
                    ))
                }
                None => None,
            },
            telefone: validar_telefone("telefone", &self.telefone)?,
            email: validar_email(&self.email)?,
            observacoes: opcional(&self.observacoes),
        })
    }
}

/// Origens de cliente aceitas (as mesmas da tela).
pub const ORIGENS: [&str; 10] = [
    "indicacao",
    "google_ads",
    "site",
    "whatsapp",
    "instaladores",
    "prospeccao_ativa",
    "cliente_antigo",
    "importacao",
    "campanha",
    "outro",
];

/// Telefone com DDD válido (10 ou 11 dígitos). Grava só os dígitos.
pub fn validar_telefone(campo: &str, t: &Option<String>) -> Resultado<Option<String>> {
    match opcional(t) {
        None => Ok(None),
        Some(t) => match crate::contato::problema_telefone(&t) {
            None => Ok(crate::contato::normalizar_telefone(&t)),
            Some(p) => Err(Erro::validacao(
                campo,
                format!("Telefone inválido: {p}. Use DDD + número"),
            )),
        },
    }
}

/// Item da lista de empresas, com contagens úteis para a tela.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct EmpresaLista {
    /// Identificador no banco.
    pub id: i64,
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: String,
    /// Razão social.
    pub razao_social: String,
    /// Nome fantasia.
    pub nome_fantasia: Option<String>,
    /// CNPJ.
    pub cnpj: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Segmento antigo (texto livre)
    pub segmento: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// Nome do contato principal.
    pub contato_principal: Option<String>,
    /// Oportunidades em aberto no funil.
    pub oportunidades_abertas: i64,
    /// Quando foi arquivado (`None` = ativo).
    pub arquivado_em: Option<NaiveDateTime>,
}

/// Filtro da lista de empresas.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroEmpresa {
    /// Busca por nome, CNPJ ou cidade.
    pub texto: Option<String>,
    /// "cliente" ou "fornecedor" (vazio = todas).
    pub papel: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// Só deste segmento.
    pub segmento: Option<String>,
    /// Mostra as arquivadas em vez das ativas.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub arquivadas: bool,
    /// Linhas por página.
    pub limite: Option<i64>,
    /// Página (começa em 1)
    pub pagina: Option<i64>,
}

/// Empresa já cadastrada com um CNPJ (para a tela avisar antes de cadastrar de novo).
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct EmpresaExistente {
    /// id da empresa
    pub id: i64,
    /// nome fantasia, ou a razão social
    pub nome: String,
}

/// Um contato de uma empresa.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
pub struct Contato {
    /// Identificador no banco.
    pub id: i64,
    /// Empresa (id).
    pub empresa_id: i64,
    /// Nome.
    pub nome: String,
    /// Cargo ou função.
    pub cargo: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// WhatsApp.
    pub whatsapp: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// É o contato principal da empresa.
    pub principal: bool,
}

/// O que a tela manda para criar ou editar um contato.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosContato {
    /// Empresa (id).
    #[ts(optional = nullable, as = "Option<i64>")]
    pub empresa_id: i64,
    /// Nome.
    #[ts(optional = nullable, as = "Option<String>")]
    pub nome: String,
    /// Cargo ou função.
    pub cargo: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// WhatsApp.
    pub whatsapp: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// É o contato principal da empresa.
    #[ts(optional = nullable, as = "Option<bool>")]
    pub principal: bool,
}
