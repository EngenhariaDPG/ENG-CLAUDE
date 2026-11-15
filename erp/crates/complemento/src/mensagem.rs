//! As mensagens entre o ERP e o complemento: uma linha JSON por mensagem, o ERP escreve na entrada
//! padrão do complemento e lê a saída padrão dele (o que o complemento escreve no erro padrão é log).
//!
//! O primeiro pedido é sempre `iniciar` (com a conexão do banco); depois, os comandos `fin_*` que as
//! telas chamam, repassados como vieram.

use eng_plataforma::erro::{Erro, ErroApi};
use eng_sistema::config::ConfigConexao;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// O nome do primeiro pedido.
pub const INICIAR: &str = "iniciar";

/// Um pedido do ERP ao complemento.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Pedido {
    /// Número do pedido (a resposta volta com o mesmo).
    pub id: u64,
    /// O comando (`iniciar` ou `fin_...`).
    pub cmd: String,
    /// Os argumentos (objeto JSON).
    #[serde(default)]
    pub args: Value,
}

/// A resposta do complemento: `ok` com o resultado ou `erro` (o mesmo formato que as telas recebem).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Resposta {
    /// O número do pedido.
    pub id: u64,
    /// O resultado, quando deu certo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ok: Option<Value>,
    /// O erro, quando não deu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erro: Option<ErroApi>,
}

impl Resposta {
    /// A resposta de um resultado.
    pub fn de(id: u64, r: Result<Value, Erro>) -> Self {
        match r {
            Ok(v) => Resposta {
                id,
                ok: Some(v),
                erro: None,
            },
            Err(e) => Resposta {
                id,
                ok: None,
                erro: Some(ErroApi::from(&e)),
            },
        }
    }

    /// O resultado de volta como `Resultado` do lado do ERP: validação continua validação (a tela
    /// marca o campo); o resto vira erro de regra com a mensagem do complemento.
    pub fn resultado(self) -> Result<Value, Erro> {
        match (self.ok, self.erro) {
            (_, Some(e)) if e.tipo == "validacao" => {
                Err(Erro::validacao(&e.campo.unwrap_or_default(), e.mensagem))
            }
            (_, Some(e)) => Err(Erro::Regra(e.mensagem)),
            (Some(v), None) => Ok(v),
            (None, None) => Ok(Value::Null),
        }
    }
}

/// Os argumentos do `iniciar`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Iniciar {
    /// A conexão com o banco (o usuário próprio do complemento, só com o schema dele).
    pub conexao: ConfigConexao,
    /// A versão do ERP (para o log e para o complemento saber com quem fala).
    pub versao_erp: String,
    /// A versão do contrato que o ERP fala.
    pub contrato: u32,
}

/// O que o `iniciar` devolve.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Iniciado {
    /// A versão do complemento.
    pub versao: String,
    /// A versão do contrato que ele fala.
    pub contrato: u32,
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn ida_e_volta_numa_linha() {
        let p = Pedido {
            id: 7,
            cmd: "fin_listar".into(),
            args: json!({ "tipo": "receber" }),
        };
        let linha = serde_json::to_string(&p).unwrap();
        assert!(!linha.contains('\n'));
        assert_eq!(serde_json::from_str::<Pedido>(&linha).unwrap(), p);
        let r = Resposta::de(7, Err(Erro::validacao("valor", "Valor negativo")));
        let linha = serde_json::to_string(&r).unwrap();
        let e = serde_json::from_str::<Resposta>(&linha)
            .unwrap()
            .resultado()
            .unwrap_err();
        assert!(
            matches!(e, Erro::Validacao { ref campo, .. } if campo == "valor"),
            "{e:?}"
        );
        let ok = Resposta::de(8, Ok(json!([1, 2])));
        assert_eq!(ok.resultado().unwrap(), json!([1, 2]));
        let regra = Resposta::de(9, Err(Erro::Regra("Título pago".into())))
            .resultado()
            .unwrap_err();
        assert_eq!(regra.to_string(), "Título pago");
    }
}
