//! Modelo das entradas: o contato que chegou (por onde, quem, o que pediu), a situação, o filtro,
//! os números por canal e o custo dos anúncios.

use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Estado;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

enum_texto!(
    /// Por onde o contato chegou.
    CanalEntrada {
        Site => "site",
        Whatsapp => "whatsapp",
        Telefone => "telefone",
        Email => "email",
        Instagram => "instagram",
        Google => "google",
        Indicacao => "indicacao",
        Outro => "outro",
    }
);

impl CanalEntrada {
    /// O nome do canal para a tela.
    pub fn rotulo(&self) -> &'static str {
        match self {
            CanalEntrada::Site => "Formulário do site",
            CanalEntrada::Whatsapp => "WhatsApp",
            CanalEntrada::Telefone => "Telefone",
            CanalEntrada::Email => "E-mail",
            CanalEntrada::Instagram => "Instagram/Facebook",
            CanalEntrada::Google => "Google (perfil/Maps)",
            CanalEntrada::Indicacao => "Indicação",
            CanalEntrada::Outro => "Outro",
        }
    }
}

enum_texto!(
    /// Situação do contato que chegou.
    SituacaoEntrada {
        Nova => "nova",
        Respondida => "respondida",
        Oportunidade => "oportunidade",
        Descartada => "descartada",
    }
);

/// Nova → respondida → oportunidade; nova ou respondida → descartada; descartada volta a nova.
impl Estado for SituacaoEntrada {
    fn pode_ir_para(&self, para: Self) -> bool {
        use SituacaoEntrada::*;
        matches!(
            (*self, para),
            (Nova, Respondida)
                | (Nova, Oportunidade)
                | (Nova, Descartada)
                | (Respondida, Oportunidade)
                | (Respondida, Descartada)
                | (Descartada, Nova)
        )
    }
}

/// Um contato que chegou.
#[derive(Debug, Clone, Serialize, FromRow, TS)]
pub struct Entrada {
    /// Identificador no banco.
    pub id: i64,
    /// Quando chegou.
    pub recebido_em: NaiveDateTime,
    /// Por onde chegou.
    #[ts(as = "CanalEntrada")]
    pub canal: String,
    /// Anúncio ou campanha que trouxe (ex.: "Google Ads PMOC").
    pub anuncio: Option<String>,
    /// Quem escreveu ou ligou.
    pub nome: Option<String>,
    /// A empresa dela.
    pub empresa_nome: Option<String>,
    /// CNPJ, se informou.
    pub cnpj: Option<String>,
    /// Telefone ou WhatsApp.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// O que pediu.
    pub mensagem: Option<String>,
    /// Serviço do catálogo que pediu (id).
    pub servico_id: Option<i64>,
    /// Nome do serviço.
    pub servico_nome: Option<String>,
    /// Situação.
    #[ts(as = "SituacaoEntrada")]
    pub situacao: String,
    /// Quando foi respondida.
    pub respondida_em: Option<NaiveDateTime>,
    /// Minutos até a resposta.
    pub minutos_resposta: Option<i64>,
    /// Empresa cadastrada (id).
    pub empresa_id: Option<i64>,
    /// Oportunidade criada (id).
    pub oportunidade_id: Option<i64>,
    /// Código da oportunidade.
    pub oportunidade_codigo: Option<String>,
    /// Estágio da oportunidade.
    pub oportunidade_estagio: Option<String>,
    /// Por que foi descartada.
    pub motivo: Option<String>,
    /// A tarefa "responder" (id).
    pub tarefa_id: Option<i64>,
    /// Quando foi registrada.
    pub criado_em: NaiveDateTime,
}

/// O que a tela (ou a leitura do formulário do site) manda para registrar um contato.
#[derive(Debug, Clone, Deserialize, Default, TS, PartialEq)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosEntrada {
    /// Por onde chegou.
    pub canal: Option<CanalEntrada>,
    /// Quando chegou (padrão: agora).
    pub recebido_em: Option<NaiveDateTime>,
    /// Anúncio ou campanha que trouxe.
    pub anuncio: Option<String>,
    /// Quem.
    pub nome: Option<String>,
    /// A empresa dela.
    pub empresa_nome: Option<String>,
    /// CNPJ.
    pub cnpj: Option<String>,
    /// Telefone ou WhatsApp.
    pub telefone: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// O que pediu.
    pub mensagem: Option<String>,
    /// Serviço do catálogo.
    pub servico_id: Option<i64>,
    /// Identificador do e-mail do formulário (evita registrar duas vezes).
    #[serde(skip)]
    #[ts(skip)]
    pub email_message_id: Option<String>,
}

/// Texto limpo e cortado (vazio vira `None`).
fn limpo(s: &Option<String>, max: usize) -> Option<String> {
    s.as_deref()
        .map(|x| x.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|x| !x.is_empty())
        .map(|x| x.chars().take(max).collect())
}

impl DadosEntrada {
    /// Confere e limpa: canal obrigatório; nome, telefone, e-mail ou mensagem (algum); telefone
    /// só com dígitos (10 ou 11, sem o 55); e-mail com @; CNPJ com 14 dígitos.
    pub fn conferir(&self) -> Resultado<DadosEntrada> {
        let canal = self
            .canal
            .ok_or_else(|| Erro::validacao("canal", "Por onde o contato chegou?"))?;
        let mut telefone = self
            .telefone
            .as_deref()
            .map(eng_plataforma::texto::so_digitos)
            .filter(|t| !t.is_empty());
        if let Some(t) = &telefone {
            let t = t.strip_prefix("55").filter(|r| r.len() >= 10).unwrap_or(t);
            if !(10..=11).contains(&t.len()) {
                return Err(Erro::validacao(
                    "telefone",
                    "Telefone com DDD (10 ou 11 dígitos)",
                ));
            }
            telefone = Some(t.to_string());
        }
        let email = limpo(&self.email, 200).map(|e| e.to_lowercase());
        if email.as_deref().is_some_and(|e| !e.contains('@')) {
            return Err(Erro::validacao("email", "E-mail inválido"));
        }
        let cnpj = self
            .cnpj
            .as_deref()
            .map(eng_plataforma::texto::so_digitos)
            .filter(|c| !c.is_empty());
        if cnpj.as_deref().is_some_and(|c| c.len() != 14) {
            return Err(Erro::validacao("cnpj", "CNPJ com 14 dígitos"));
        }
        let d = DadosEntrada {
            canal: Some(canal),
            recebido_em: self.recebido_em,
            anuncio: limpo(&self.anuncio, 120),
            nome: limpo(&self.nome, 150),
            empresa_nome: limpo(&self.empresa_nome, 200),
            cnpj,
            telefone,
            email,
            cidade: limpo(&self.cidade, 100),
            mensagem: self
                .mensagem
                .as_deref()
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .map(|m| m.chars().take(4000).collect()),
            servico_id: self.servico_id,
            email_message_id: self.email_message_id.clone(),
        };
        if d.nome.is_none() && d.telefone.is_none() && d.email.is_none() && d.mensagem.is_none() {
            return Err(Erro::validacao(
                "nome",
                "Informe ao menos o nome, o telefone, o e-mail ou a mensagem",
            ));
        }
        Ok(d)
    }

    /// Quem é, para títulos ("Maria — Padaria Boa", ou o telefone).
    pub fn quem(&self) -> String {
        match (&self.nome, &self.empresa_nome) {
            (Some(n), Some(e)) => format!("{n} — {e}"),
            (Some(n), None) => n.clone(),
            (None, Some(e)) => e.clone(),
            (None, None) => self
                .telefone
                .clone()
                .or(self.email.clone())
                .unwrap_or_else(|| "contato".into()),
        }
    }
}

/// Os campos de um e-mail de formulário de site ("Nome: …", "Telefone: …", "Mensagem: …").
/// Linhas sem rótulo depois de "Mensagem" continuam a mensagem.
pub fn ler_formulario(texto: &str) -> DadosEntrada {
    let mut d = DadosEntrada {
        canal: Some(CanalEntrada::Site),
        ..Default::default()
    };
    let mut na_mensagem = false;
    let mut msg: Vec<String> = Vec::new();
    for linha in texto.lines() {
        let linha = linha.trim().trim_start_matches(['*', '-', '•']).trim();
        let rotulo = linha.split_once(':').and_then(|(k, v)| {
            let chave = eng_plataforma::texto::normalizar(k).replace(['*', '_', '-'], " ");
            campo_do_rotulo(chave.trim()).map(|c| (c, v.trim().to_string()))
        });
        match rotulo {
            Some(("mensagem", v)) => {
                na_mensagem = true;
                if !v.is_empty() {
                    msg.push(v);
                }
            }
            Some((campo, v)) => {
                na_mensagem = false;
                let v = (!v.is_empty()).then_some(v);
                match campo {
                    "nome" => d.nome = d.nome.or(v),
                    "email" => d.email = d.email.or(v),
                    "telefone" => d.telefone = d.telefone.or(v),
                    "empresa" => d.empresa_nome = d.empresa_nome.or(v),
                    "cidade" => d.cidade = d.cidade.or(v),
                    "cnpj" => d.cnpj = d.cnpj.or(v),
                    "servico" => msg.insert(0, format!("Serviço: {}", v.unwrap_or_default())),
                    _ => d.anuncio = d.anuncio.or(v),
                }
            }
            None if na_mensagem && !linha.is_empty() => msg.push(linha.to_string()),
            None => {}
        }
    }
    d.mensagem = (!msg.is_empty()).then(|| msg.join("\n"));
    d
}

/// O campo de cada rótulo comum dos formulários (WordPress, Wix, Elementor, RD Station…).
fn campo_do_rotulo(k: &str) -> Option<&'static str> {
    Some(match k {
        "nome" | "seu nome" | "nome completo" | "name" | "your name" => "nome",
        "e mail" | "email" | "seu e mail" | "seu email" | "your email" => "email",
        "telefone" | "celular" | "whatsapp" | "fone" | "tel" | "phone" | "seu telefone"
        | "telefone whatsapp" | "telefone/whatsapp" => "telefone",
        "empresa" | "razao social" | "company" | "nome da empresa" => "empresa",
        "cidade" | "cidade/uf" | "city" => "cidade",
        "cnpj" => "cnpj",
        "servico" | "servico desejado" | "interesse" | "assunto" => "servico",
        "mensagem" | "message" | "sua mensagem" | "descricao" | "como podemos ajudar" => "mensagem",
        "utm campaign" | "campanha" | "origem" | "utm source" => "anuncio",
        _ => return None,
    })
}

/// Filtro dos contatos que chegaram.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroEntrada {
    /// Situação (vazio = todas menos as descartadas).
    pub situacao: Option<SituacaoEntrada>,
    /// Canal.
    pub canal: Option<CanalEntrada>,
    /// Nome, empresa, telefone, e-mail ou mensagem.
    pub texto: Option<String>,
    /// Chegaram nos últimos tantos dias (padrão 90).
    pub dias: Option<i64>,
    /// Só estes (a seleção).
    pub ids: Option<Vec<i64>>,
}

/// O que vira a oportunidade (o resto vem do contato).
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosConversaoEntrada {
    /// Serviço do catálogo (vazio: o que o contato pediu).
    pub servico_id: Option<i64>,
    /// Valor estimado.
    #[ts(type = "string | null")]
    pub valor_estimado: Option<Decimal>,
    /// Título (vazio: serviço — quem).
    pub titulo: Option<String>,
    /// Empresa já cadastrada (vazio: acha pelo CNPJ ou cadastra).
    pub empresa_id: Option<i64>,
}

/// Os números de um canal no período.
#[derive(Debug, Clone, Serialize, TS, FromRow, Default)]
pub struct NumerosCanal {
    /// Canal.
    pub canal: String,
    /// Contatos que chegaram.
    pub entradas: i64,
    /// Respondidos.
    pub respondidas: i64,
    /// Respondidos em até 2 horas.
    pub rapidas: i64,
    /// Minutos médios até a resposta.
    pub minutos_medio: Option<f64>,
    /// Viraram oportunidade.
    pub oportunidades: i64,
    /// Vendas fechadas.
    pub ganhas: i64,
    /// Valor vendido.
    #[ts(type = "string")]
    pub valor_ganho: Decimal,
    /// Custo dos anúncios do canal no período.
    #[ts(type = "string")]
    pub custo: Decimal,
}

/// O custo de anúncio de um canal num mês.
#[derive(Debug, Clone, Serialize, Deserialize, TS, FromRow)]
pub struct CustoCanal {
    /// Mês (o primeiro dia).
    pub mes: NaiveDate,
    /// Canal.
    pub canal: String,
    /// Anúncio ou campanha (vazio = o canal todo).
    #[serde(default)]
    pub anuncio: String,
    /// Quanto gastou.
    #[ts(type = "string")]
    pub valor: Decimal,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_formulario_do_site() {
        let d = ler_formulario(
            "Novo contato pelo site\n\nNome: Maria Souza\nE-mail: MARIA@padariaboa.com.br\nTelefone/WhatsApp: (32) 99988-7766\n\
             Empresa: Padaria Boa\nCidade: Juiz de Fora\nServiço desejado: PMOC\nMensagem: Preciso do PMOC da loja.\n\
             Temos 6 aparelhos split.\n\n--\nutm_campaign: pmoc-jf\n",
        );
        assert_eq!(d.nome.as_deref(), Some("Maria Souza"));
        assert_eq!(d.empresa_nome.as_deref(), Some("Padaria Boa"));
        assert_eq!(d.anuncio.as_deref(), Some("pmoc-jf"));
        assert_eq!(
            d.mensagem.as_deref(),
            Some("Serviço: PMOC\nPreciso do PMOC da loja.\nTemos 6 aparelhos split.")
        );
        let c = d.conferir().unwrap();
        assert_eq!(c.telefone.as_deref(), Some("32999887766"));
        assert_eq!(c.email.as_deref(), Some("maria@padariaboa.com.br"));
        assert_eq!(c.quem(), "Maria Souza — Padaria Boa");
        assert!(DadosEntrada {
            canal: Some(CanalEntrada::Whatsapp),
            ..Default::default()
        }
        .conferir()
        .is_err());
        assert!(DadosEntrada {
            canal: Some(CanalEntrada::Telefone),
            telefone: Some("5532988887777".into()),
            ..Default::default()
        }
        .conferir()
        .is_ok());
        use SituacaoEntrada::*;
        assert!(Nova.conferir(Oportunidade).is_ok());
        assert!(Oportunidade.conferir(Nova).is_err());
    }
}
