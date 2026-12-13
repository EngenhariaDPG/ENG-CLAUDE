//! Modelo do Raio-X: quem é, onde aparece, evidências, necessidades, serviços e a parte da IA.

use super::*;
pub use crate::dossie::{Consulta, Evidencia, LinkConsulta};

/// Quem é a empresa (dados da Receita e da base local)
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct Perfil {
    /// Nome para mostrar.
    pub nome: String,
    /// Razão social.
    pub razao_social: String,
    /// CNPJ.
    pub cnpj: Option<String>,
    /// Cidade.
    pub cidade: Option<String>,
    /// UF (sigla do estado).
    pub uf: Option<String>,
    /// Porte da empresa na Receita.
    pub porte: Option<String>,
    /// Capital social.
    #[ts(type = "string | null")]
    pub capital_social: Option<Decimal>,
    /// Data de abertura.
    pub abertura: Option<NaiveDate>,
    /// Idade em anos.
    pub idade_anos: Option<i64>,
    /// Atividade principal.
    pub atividade: Option<String>,
    /// Atividades secundárias.
    pub atividades_secundarias: Vec<String>,
    /// Estabelecimentos ativos com a mesma raiz de CNPJ (matriz + filiais) na base local.
    pub estabelecimentos: Option<i64>,
    /// Sócios.
    pub socios: Vec<String>,
    /// Quem provavelmente decide a compra.
    pub decisor: Option<String>,
}

/// Onde a empresa aparece na internet.
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct Presenca {
    /// Site.
    pub site: Option<String>,
    /// Perfis em redes sociais.
    pub redes: Vec<String>,
    /// Endereço no Google Maps.
    pub maps: Option<String>,
    /// Situação da validação dos contatos (confirmado, divergente, …).
    pub contatos: Option<String>,
    /// Telefone.
    pub telefone: Option<String>,
    /// WhatsApp.
    pub whatsapp: Option<String>,
    /// E-mail.
    pub email: Option<String>,
    /// Páginas lidas.
    pub paginas_lidas: usize,
}

/// Um sinal achado nos textos (o trecho que indica um tema)
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Sinal {
    /// Código do tema.
    pub tema: String,
    /// O trecho.
    pub texto: String,
    /// "Receita", URL da página ou "IA".
    pub fonte: Option<String>,
}

/// Um serviço do catálogo indicado para a empresa.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ServicoIndicado {
    /// Serviço do catálogo (id).
    pub servico_id: i64,
    /// Nome do serviço.
    pub nome: String,
    /// Por que (os temas e sinais que levaram a ele)
    pub motivos: Vec<String>,
}

/// O que a IA acrescentou (já conferido).
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct ParteIa {
    /// O que a empresa faz, em poucas linhas.
    pub resumo: String,
    /// Observações livres.
    pub observacoes: Vec<String>,
    /// Aderência ao escritório (0–100)
    pub aderencia: Option<i32>,
    /// Por que a aderência.
    pub justificativa: Option<String>,
    /// Temas que a IA confirmou.
    pub temas: Vec<String>,
    /// Necessidades que a IA achou, cada uma com as evidências citadas (já conferidas).
    #[serde(default)]
    pub necessidades: Vec<Necessidade>,
    /// Serviços do catálogo ligados às necessidades da IA (id, motivo), pelo catálogo.
    pub servicos: Vec<(i64, String)>,
    /// Perguntas para a conversa.
    pub perguntas: Vec<String>,
    /// Como abordar.
    pub abordagem: Option<String>,
    /// Quem decide a compra.
    pub decisor: Option<String>,
}

/// O Raio-X de uma empresa ou lead.
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct RaioX {
    /// O que a empresa faz.
    pub resumo: String,
    /// "ia" ou "regras"
    pub resumo_origem: String,
    /// Aderência ao escritório (0–100)
    pub aderencia: Option<i32>,
    /// Por que a aderência.
    pub justificativa: Option<String>,
    /// Quem é.
    pub perfil: Perfil,
    /// Onde aparece.
    pub presenca: Presenca,
    /// Sinais achados nos textos.
    pub sinais: Vec<Sinal>,
    /// Temas (código, rótulo)
    pub temas: Vec<(String, String)>,
    /// Serviços indicados.
    pub servicos: Vec<ServicoIndicado>,
    /// Pontos de atenção (empresa fechada, contato de contador…)
    pub atencao: Vec<String>,
    /// Observações livres.
    pub observacoes: Vec<String>,
    /// Perguntas para a conversa.
    pub perguntas: Vec<String>,
    /// Como abordar.
    pub abordagem: String,
    /// O que a IA acrescentou, quando foi usada.
    #[serde(default)]
    pub ia: Option<ParteIa>,
    /// Evidências numeradas (E1, E2…) de todas as fontes (2.23; antes, `sinais`).
    #[serde(default)]
    pub evidencias: Vec<Evidencia>,
    /// Necessidades: temas com evidência, com a norma e os números das evidências.
    #[serde(default)]
    pub necessidades: Vec<Necessidade>,
    /// O que foi consultado em cada fonte e como terminou.
    #[serde(default)]
    pub consultas: Vec<Consulta>,
    /// Consultas que você abre (captcha, login): Bombeiros, CNDT, CEAT, redes…
    #[serde(default)]
    pub links: Vec<LinkConsulta>,
}

/// Necessidade: tema com evidência (regras e IA conferida).
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct Necessidade {
    /// Código do tema.
    pub tema: String,
    /// Nome do tema.
    pub rotulo: String,
    /// Norma ou lei ligada.
    pub norma: String,
    /// Números das evidências que a sustentam.
    pub evidencias: Vec<u32>,
    /// Por que (a IA explica; nas regras, as evidências bastam).
    pub motivo: Option<String>,
}

/// Serviço do catálogo com os temas que atende.
#[derive(Debug, Clone, Default)]
pub struct ServicoCatalogo {
    /// Identificador.
    pub id: i64,
    /// Nome.
    pub nome: String,
    /// Temas que o serviço atende (o que você marcou no catálogo).
    pub temas: Vec<String>,
}

/// O Raio-X como fica guardado.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RaioXGravado {
    /// Identificador no banco.
    pub id: i64,
    /// Feito por regras ou com IA.
    pub origem: String,
    /// Quando foi gerado.
    pub gerado_em: NaiveDateTime,
    /// O Raio-X.
    pub dados: RaioX,
    /// As páginas lidas.
    pub fontes: Vec<FonteTexto>,
}

/// Página lida (para os sinais e para a IA).
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct FonteTexto {
    /// Site, busca ou rede social.
    pub tipo: String,
    /// Endereço.
    pub url: String,
    /// Título.
    pub titulo: String,
    /// Texto.
    pub texto: String,
}

/// Tudo o que o Raio-X sabe da empresa.
#[derive(Debug, Clone, Default)]
pub struct Entrada {
    /// Quem é.
    pub perfil: Perfil,
    /// Onde aparece.
    pub presenca: Presenca,
    /// Páginas lidas.
    pub fontes: Vec<FonteTexto>,
    /// CNAE principal.
    pub cnae: Option<i32>,
    /// CNAEs secundários.
    pub secundarios: Vec<i32>,
    /// Serviço da campanha (lead).
    pub servico_campanha: Option<(i64, String)>,
    /// Notas da validação dos contatos (contador, fechada…).
    pub alertas_contato: Vec<String>,
    /// A empresa não tem site achado.
    pub sem_site: bool,
    /// Evidências da atividade: grau de risco da NR-4 e regras da tabela de obrigações (ADR 0028).
    pub obrigacoes: Vec<Evidencia>,
    /// Evidências das fontes públicas (Maps, CNES, autocompletar…), já coletadas.
    pub extras: Vec<Evidencia>,
    /// As consultas feitas nas fontes públicas.
    pub consultas: Vec<Consulta>,
    /// Links para você abrir.
    pub links: Vec<LinkConsulta>,
    /// O endereço (rua e número, bairro e CEP), para a planta do prédio no Raio-X (fase 23, F23-R08).
    pub endereco: (Option<String>, Option<String>, Option<String>),
}
