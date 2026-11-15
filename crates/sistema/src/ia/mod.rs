//! IA local: escolhe o modelo pelo hardware, instala o llama.cpp + modelo GGUF
//! e mantém o `llama-server` ligado só enquanto há trabalho.
//!
//! As respostas são sempre JSON: o formato é imposto por uma gramática (GBNF),
//! então até modelos pequenos devolvem campos válidos.

use crate::config::ConfigIa;
use crate::servidor_postgres::pasta_base;
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};
use ts_rs::TS;

mod esquema;
mod hardware;
mod instalacao;
mod modelos;
mod servidor;

pub use esquema::*;
pub use hardware::*;
pub use instalacao::*;
pub use modelos::*;
pub use servidor::*;

/// Confere a configuração da IA vinda da tela (contexto e modelo conhecidos).
pub fn conferir_config(mut i: ConfigIa) -> Resultado<ConfigIa> {
    if !(1024..=131072).contains(&i.contexto) {
        return Err(Erro::validacao(
            "contexto",
            "Contexto entre 1024 e 131072 tokens",
        ));
    }
    if let Some(m) = &i.modelo {
        if modelo(&i, m).is_none() {
            return Err(Erro::validacao("modelo", "Modelo desconhecido"));
        }
    }
    i.url_externa = i.url_externa.filter(|u| !u.trim().is_empty());
    Ok(i)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_falta_de_memoria_para_o_contexto() {
        let log = "llama_init_from_model: failed to initialize the context: failed to allocate buffer for kv cache\n\
                   common_init_: failed to create context with model 'x.gguf'";
        assert!(faltou_memoria(log));
        assert!(!faltou_memoria(
            "error loading model: unknown model architecture"
        ));
        let a = aviso_contexto(4096, 8192, false);
        assert!(a.contains("4096") && a.contains("8192") && a.contains("no computador"));
    }

    #[test]
    fn recomenda_por_hardware() {
        let mut hw = Hardware {
            ram_gb: 16.0,
            nucleos: 8,
            avx2: true,
            ..Default::default()
        };
        assert_eq!(recomendar(&hw).modelo, "llama-3.2-3b");
        assert_eq!(recomendar(&hw).backend, "cpu");
        hw.gpus.push(Gpu {
            nome: "NVIDIA GeForce RTX 3060".into(),
            fabricante: "nvidia".into(),
            vram_mb: 12288,
        });
        let r = recomendar(&hw);
        assert_eq!((r.modelo, r.backend), ("llama-3.1-8b", "cuda"));
        let hw = Hardware {
            ram_gb: 4.0,
            nucleos: 2,
            avx2: true,
            gpus: vec![Gpu {
                nome: "Intel UHD Graphics".into(),
                fabricante: "intel".into(),
                vram_mb: 128,
            }],
            ..Default::default()
        };
        assert_eq!(recomendar(&hw).modelo, "llama-3.2-1b");
    }

    #[test]
    fn gramatica_de_objeto() {
        let e = Esquema::Objeto(vec![
            ("resumo", Esquema::Texto),
            ("nota", Esquema::Inteiro { min: 0, max: 3 }),
            ("pontos", Esquema::ListaTexto { max: 3 }),
        ]);
        let g = e.gramatica();
        assert!(g.starts_with("root ::= obj\n"));
        assert!(g.contains(r#"root-nota-int ::= "3" | "2" | "1" | "0""#));
        assert!(g.contains(r#""\"resumo\"" ws ":" ws string"#));
        assert!(g.contains("{0,2}"));
        assert_eq!(
            e.exemplo(),
            r#"{"nota":1,"pontos":["texto"],"resumo":"texto"}"#
        );
    }

    /// Com `ENG_LLAMA_SERVER` e `ENG_LLAMA_MODELO` apontando para um llama.cpp real.
    #[tokio::test]
    async fn gera_json_com_llama_real() {
        if std::env::var_os("ENG_LLAMA_SERVER").is_none()
            || std::env::var_os("ENG_LLAMA_MODELO").is_none()
        {
            return;
        }
        let cfg = ConfigIa {
            modelo: Some("llama-3.2-1b".into()),
            contexto: 2048,
            ..Default::default()
        };
        let ia = Ia::new();
        let e = Esquema::Objeto(vec![
            ("resumo", Esquema::Texto),
            ("nota", Esquema::Inteiro { min: 0, max: 100 }),
            ("pontos", Esquema::ListaTexto { max: 3 }),
        ]);
        let g = ia
            .gerar(
                &cfg,
                "Você é um analista.",
                "Resuma: a Construtora Alfa faz obras em BH.",
                &e,
                120,
            )
            .await
            .unwrap();
        println!("{} ({:.1} tok/s)", g.json, g.tokens_por_segundo);
        assert!(g.json["resumo"].is_string());
        assert!(g.json["nota"].as_u64().unwrap() <= 100);
        assert!(ia.ligado().await);
        ia.desligar().await;
        assert!(!ia.ligado().await);
    }

    #[test]
    fn interpreta_json_com_ruido() {
        let v = interpretar_json("```json\n{\"a\": 1}\n```").unwrap();
        assert_eq!(v["a"], 1);
        assert!(interpretar_json("nada").is_err());
    }
}
