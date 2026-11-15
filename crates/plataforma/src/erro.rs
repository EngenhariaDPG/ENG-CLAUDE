//! Erro padrão do Eng. Toda função pública dos módulos devolve [`Resultado<T>`].
//!
//! As telas recebem sempre `{ tipo, mensagem, campo? }` ([`ErroApi`], contrato em `eng-protocolo`).
//! As mensagens são escritas para o engenheiro ler: dizem o que houve e o que fazer.

/// Resultado padrão de toda operação do Eng.
pub type Resultado<T> = Result<T, Erro>;

/// Os erros que uma operação do Eng pode devolver.
#[derive(Debug, thiserror::Error)]
pub enum Erro {
    /// Registro procurado não existe (ou está arquivado). O texto é o nome da entidade. A mensagem
    /// não depende do gênero do nome ("Ordem de serviço não encontrado(a)" ficava estranho; 0.9).
    #[error("Não achei este registro ({0}); ele pode ter sido arquivado")]
    NaoEncontrado(String),
    /// Um campo do formulário está errado; `campo` diz qual (a tela destaca ele).
    #[error("{mensagem}")]
    Validacao {
        /// Nome do campo como a tela conhece (vazio quando não é um campo só).
        campo: String,
        /// Mensagem para o engenheiro.
        mensagem: String,
    },
    /// Mudança de estado proibida pela máquina de estados da entidade ([`crate::Estado`]).
    #[error("Transição inválida: não é possível passar de \"{de}\" para \"{para}\"")]
    TransicaoInvalida {
        /// Estado atual.
        de: String,
        /// Estado pedido.
        para: String,
    },
    /// Regra de negócio que impede a operação, com a explicação.
    #[error("{0}")]
    Regra(String),
    /// O Eng ainda não tem banco configurado ou conectado.
    #[error("Banco de dados não configurado ou sem conexão")]
    SemConexao,
    /// O banco não respondeu (caiu, está religando ou o disco encheu).
    #[error("{0}")]
    BancoFora(String),
    /// Nome de comando que nenhum módulo registrou.
    #[error("Comando desconhecido: {0}")]
    ComandoDesconhecido(String),
    /// Argumentos de um comando com tipo ou formato errado.
    #[error("Parâmetros inválidos: {0}")]
    Parametros(String),
    /// Falha ao ler ou gravar arquivo.
    #[error("Erro de arquivo: {0}")]
    Io(String),
    /// Erro do banco que não é de conexão nem de chave duplicada (fica no log com detalhes).
    #[error("Erro de banco de dados: {0}")]
    Banco(sqlx::Error),
    /// Falha ao aplicar uma migração do esquema.
    #[error("Erro ao atualizar a estrutura do banco: {0}")]
    Migracao(#[from] sqlx::migrate::MigrateError),
}

impl From<sqlx::Error> for Erro {
    /// Traduz o erro do banco para o que o engenheiro entende: banco fora do ar, disco cheio,
    /// registro duplicado; o resto vira [`Erro::Banco`].
    fn from(e: sqlx::Error) -> Self {
        // servidor fora do ar: conexão recusada, caiu no meio, pool sem conexão
        let fora = match &e {
            sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => true,
            sqlx::Error::Tls(_) => false,
            // 57P01..57P03: servidor desligando, reiniciando ou ainda não aceitando conexões
            sqlx::Error::Database(d) => d.code().is_some_and(|c| c.starts_with("57P")),
            _ => false,
        };
        if fora {
            tracing::warn!("banco fora do ar: {e}");
            return Erro::BancoFora(
                "O banco de dados do Eng não está respondendo. O Eng está tentando religá-lo; \
                 aguarde alguns segundos e tente de novo."
                    .into(),
            );
        }
        if erro_de_disco_cheio(&e.to_string()) {
            tracing::error!("disco cheio: {e}");
            return Erro::BancoFora(
                "O disco do computador encheu e o banco de dados não consegue gravar. Libere espaço \
                 (apague arquivos, esvazie a lixeira ou remova estados da base da Receita) e tente de novo."
                    .into(),
            );
        }
        if let sqlx::Error::Database(db) = &e {
            // 23505 = chave única duplicada; o nome da restrição diz qual campo
            if db.is_unique_violation() {
                let msg = db.constraint().unwrap_or_else(|| db.message());
                let campo = if msg.contains("cnpj") {
                    "cnpj"
                } else if msg.contains("nome") {
                    "nome"
                } else {
                    ""
                };
                return Erro::Validacao {
                    campo: campo.into(),
                    mensagem: "Já existe um registro com esse valor".into(),
                };
            }
        }
        Erro::Banco(e)
    }
}

impl From<std::io::Error> for Erro {
    fn from(e: std::io::Error) -> Self {
        Erro::Io(e.to_string())
    }
}

impl Erro {
    /// Atalho para [`Erro::Validacao`].
    pub fn validacao(campo: &str, mensagem: impl Into<String>) -> Self {
        Erro::Validacao {
            campo: campo.into(),
            mensagem: mensagem.into(),
        }
    }

    /// Código estável do tipo de erro, usado pelas telas para decidir o que mostrar.
    pub fn tipo(&self) -> &'static str {
        match self {
            Erro::NaoEncontrado(_) => "nao_encontrado",
            Erro::Validacao { .. } => "validacao",
            Erro::TransicaoInvalida { .. } => "transicao_invalida",
            Erro::Regra(_) => "regra",
            Erro::SemConexao | Erro::BancoFora(_) => "sem_conexao",
            Erro::ComandoDesconhecido(_) => "comando_desconhecido",
            Erro::Parametros(_) => "parametros",
            Erro::Io(_) => "arquivo",
            Erro::Banco(_) => "banco",
            Erro::Migracao(_) => "migracao",
        }
    }

    /// O status HTTP de cada tipo de erro, o mesmo nos servidores dos dois produtos: 404 para o que
    /// não existe, 503 sem banco, 500 para falha do banco ou do disco, 422 para regra e validação.
    pub fn status_http(&self) -> u16 {
        match self {
            Erro::NaoEncontrado(_) | Erro::ComandoDesconhecido(_) => 404,
            Erro::Banco(_) | Erro::Io(_) | Erro::Migracao(_) => 500,
            Erro::SemConexao | Erro::BancoFora(_) => 503,
            _ => 422,
        }
    }
}

/// O texto de erro (do banco ou do sistema) diz que o disco encheu?
///
/// Cobre as mensagens do PostgreSQL, do Windows (`os error 112`) e do Linux (`errno 28`).
pub fn erro_de_disco_cheio(texto: &str) -> bool {
    let t = texto.to_lowercase();
    t.contains("no space left")
        || t.contains("disk full")
        || t.contains("errno: 28")
        || t.contains("errno 28")
        || t.contains("os error 112")
        || (t.contains("table") && t.contains("is full"))
}

/// Forma serializada do erro, entregue às telas e à CLI (contrato em `eng-protocolo`).
pub use eng_protocolo::ErroApi;

impl From<&Erro> for ErroApi {
    fn from(e: &Erro) -> Self {
        if let Erro::Banco(inner) = e {
            tracing::error!("erro de banco: {inner:?}");
        }
        ErroApi {
            tipo: e.tipo().into(),
            mensagem: e.to_string(),
            campo: match e {
                Erro::Validacao { campo, .. } if !campo.is_empty() => Some(campo.clone()),
                _ => None,
            },
        }
    }
}

impl From<Erro> for ErroApi {
    fn from(e: Erro) -> Self {
        ErroApi::from(&e)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn disco_cheio_nas_mensagens_conhecidas() {
        assert!(erro_de_disco_cheio(
            "could not extend file: No space left on device"
        ));
        assert!(erro_de_disco_cheio("os error 112"));
        assert!(!erro_de_disco_cheio("syntax error at or near"));
    }

    #[test]
    fn erro_para_a_tela() {
        let api = ErroApi::from(Erro::validacao("cnpj", "CNPJ inválido"));
        assert_eq!(api.tipo, "validacao");
        assert_eq!(api.campo.as_deref(), Some("cnpj"));
        let api = ErroApi::from(Erro::Regra("não pode".into()));
        assert_eq!(api.campo, None);
    }
}
