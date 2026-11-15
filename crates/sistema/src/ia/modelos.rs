//! Os modelos de IA: a lista que o Eng conhece (conferida no Hugging Face) e os que você acha na
//! busca do Hugging Face e adiciona (qualquer repositório público com arquivos GGUF).
//!
//! Todo modelo roda no mesmo llama.cpp: a conversa é montada pelo modelo de chat que vem dentro do
//! GGUF (`/apply-template`) e a resposta é presa à gramática JSON, então qualquer modelo de
//! instrução (Llama, Qwen, Gemma, Phi, Mistral…) serve. Modelo só de imagem ou dividido em partes
//! fica de fora da busca.

use super::*;
use crate::config::ModeloHf;

/// Modelo de IA que o Eng sabe instalar.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct Modelo {
    /// Identificador no banco ("hf:dono/repositorio/arquivo.gguf" para os do Hugging Face).
    pub id: String,
    /// Nome para a tela.
    pub nome: String,
    /// Família (Llama, Qwen, Gemma…), para agrupar na tela.
    pub familia: String,
    /// Repositório no Hugging Face.
    pub repo: String,
    /// Arquivo GGUF no repositório.
    pub arquivo: String,
    /// Tamanho aproximado do download.
    pub tamanho_bytes: u64,
    /// Memória livre necessária para rodar (GB).
    pub memoria_gb: f64,
    /// Para que computador ele serve.
    pub descricao: String,
    /// "lista" (conferido pelo Eng) ou "hugging_face" (você adicionou).
    pub origem: String,
}

struct Fixo {
    id: &'static str,
    nome: &'static str,
    familia: &'static str,
    repo: &'static str,
    arquivo: &'static str,
    tamanho_bytes: u64,
    memoria_gb: f64,
    descricao: &'static str,
}

/// A lista do Eng (do menor para o maior). Repositório, arquivo e tamanho conferidos na API do
/// Hugging Face em 06/11/2026; todos Q4_K_M, abertos (sem aceite de licença).
const LISTA: [Fixo; 12] = [
    Fixo {
        id: "llama-3.2-1b",
        nome: "Llama 3.2 1B",
        familia: "Llama (Meta)",
        repo: "bartowski/Llama-3.2-1B-Instruct-GGUF",
        arquivo: "Llama-3.2-1B-Instruct-Q4_K_M.gguf",
        tamanho_bytes: 808_000_000,
        memoria_gb: 2.0,
        descricao: "Leve e rápido. Para computadores com pouca memória; textos mais simples.",
    },
    Fixo {
        id: "gemma-3-1b",
        nome: "Gemma 3 1B",
        familia: "Gemma (Google)",
        repo: "bartowski/google_gemma-3-1b-it-GGUF",
        arquivo: "google_gemma-3-1b-it-Q4_K_M.gguf",
        tamanho_bytes: 806_058_496,
        memoria_gb: 2.0,
        descricao: "Leve, do Google. Escreve bem em português para o tamanho.",
    },
    Fixo {
        id: "qwen-2.5-1.5b",
        nome: "Qwen 2.5 1.5B",
        familia: "Qwen (Alibaba)",
        repo: "bartowski/Qwen2.5-1.5B-Instruct-GGUF",
        arquivo: "Qwen2.5-1.5B-Instruct-Q4_K_M.gguf",
        tamanho_bytes: 986_048_768,
        memoria_gb: 2.5,
        descricao: "Leve. Segue bem o formato pedido; bom para resumos curtos.",
    },
    Fixo {
        id: "llama-3.2-3b",
        nome: "Llama 3.2 3B",
        familia: "Llama (Meta)",
        repo: "bartowski/Llama-3.2-3B-Instruct-GGUF",
        arquivo: "Llama-3.2-3B-Instruct-Q4_K_M.gguf",
        tamanho_bytes: 2_020_000_000,
        memoria_gb: 4.0,
        descricao:
            "Equilibrado. Bom resultado na maioria dos computadores, mesmo sem placa de vídeo.",
    },
    Fixo {
        id: "qwen-2.5-3b",
        nome: "Qwen 2.5 3B",
        familia: "Qwen (Alibaba)",
        repo: "bartowski/Qwen2.5-3B-Instruct-GGUF",
        arquivo: "Qwen2.5-3B-Instruct-Q4_K_M.gguf",
        tamanho_bytes: 1_929_903_264,
        memoria_gb: 4.0,
        descricao: "Equilibrado, do mesmo tamanho do Llama 3B; melhor em seguir instruções.",
    },
    Fixo {
        id: "qwen-3-4b",
        nome: "Qwen 3 4B (2507)",
        familia: "Qwen (Alibaba)",
        repo: "bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF",
        arquivo: "Qwen_Qwen3-4B-Instruct-2507-Q4_K_M.gguf",
        tamanho_bytes: 2_497_280_736,
        memoria_gb: 5.0,
        descricao:
            "O mais forte entre os médios. Cabe numa placa de 4 GB com contexto de até 4096.",
    },
    Fixo {
        id: "gemma-3-4b",
        nome: "Gemma 3 4B",
        familia: "Gemma (Google)",
        repo: "bartowski/google_gemma-3-4b-it-GGUF",
        arquivo: "google_gemma-3-4b-it-Q4_K_M.gguf",
        tamanho_bytes: 2_489_758_112,
        memoria_gb: 5.0,
        descricao: "Médio, do Google. Texto natural em português; bom para mensagens.",
    },
    Fixo {
        id: "phi-4-mini",
        nome: "Phi 4 mini",
        familia: "Phi (Microsoft)",
        repo: "bartowski/microsoft_Phi-4-mini-instruct-GGUF",
        arquivo: "microsoft_Phi-4-mini-instruct-Q4_K_M.gguf",
        tamanho_bytes: 2_491_874_688,
        memoria_gb: 5.0,
        descricao: "Médio, da Microsoft. Forte em raciocínio; português mais duro.",
    },
    Fixo {
        id: "llama-3.1-8b",
        nome: "Llama 3.1 8B",
        familia: "Llama (Meta)",
        repo: "bartowski/Meta-Llama-3.1-8B-Instruct-GGUF",
        arquivo: "Meta-Llama-3.1-8B-Instruct-Q4_K_M.gguf",
        tamanho_bytes: 4_920_000_000,
        memoria_gb: 7.0,
        descricao: "Melhor qualidade. Recomendado com placa de vídeo de 6 GB ou mais.",
    },
    Fixo {
        id: "qwen-2.5-7b",
        nome: "Qwen 2.5 7B",
        familia: "Qwen (Alibaba)",
        repo: "bartowski/Qwen2.5-7B-Instruct-GGUF",
        arquivo: "Qwen2.5-7B-Instruct-Q4_K_M.gguf",
        tamanho_bytes: 4_683_074_240,
        memoria_gb: 7.0,
        descricao: "Grande. Muito bom em português; pede placa de 6 GB ou mais.",
    },
    Fixo {
        id: "mistral-7b",
        nome: "Mistral 7B v0.3",
        familia: "Mistral",
        repo: "bartowski/Mistral-7B-Instruct-v0.3-GGUF",
        arquivo: "Mistral-7B-Instruct-v0.3-Q4_K_M.gguf",
        tamanho_bytes: 4_372_812_000,
        memoria_gb: 7.0,
        descricao: "Grande, europeu. Alternativa ao Llama 8B no mesmo tamanho.",
    },
    Fixo {
        id: "gemma-3-12b",
        nome: "Gemma 3 12B",
        familia: "Gemma (Google)",
        repo: "bartowski/google_gemma-3-12b-it-GGUF",
        arquivo: "google_gemma-3-12b-it-Q4_K_M.gguf",
        tamanho_bytes: 7_300_575_264,
        memoria_gb: 10.0,
        descricao:
            "O de melhor texto da lista. Pede placa de 8 GB ou mais; no processador fica lento.",
    },
];

impl Fixo {
    fn modelo(&self) -> Modelo {
        Modelo {
            id: self.id.into(),
            nome: self.nome.into(),
            familia: self.familia.into(),
            repo: self.repo.into(),
            arquivo: self.arquivo.into(),
            tamanho_bytes: self.tamanho_bytes,
            memoria_gb: self.memoria_gb,
            descricao: self.descricao.into(),
            origem: "lista".into(),
        }
    }
}

/// Prefixo do id dos modelos adicionados do Hugging Face.
pub const PREFIXO_HF: &str = "hf:";

/// Memória para rodar um GGUF do tamanho dado (o arquivo + contexto e folga), em passos de 0,5 GB.
pub fn memoria_para(tamanho_bytes: u64) -> f64 {
    let gb = tamanho_bytes as f64 / 1e9;
    ((gb * 1.25 + 1.0) * 2.0).ceil() / 2.0
}

/// O modelo de um arquivo do Hugging Face que você adicionou.
pub fn modelo_hf(h: &ModeloHf) -> Modelo {
    let quant = quantizacao(&h.arquivo).unwrap_or_default();
    let nome_repo = h.repo.split('/').next_back().unwrap_or(&h.repo);
    let nome = nome_repo
        .trim_end_matches("-GGUF")
        .trim_end_matches("-gguf")
        .replace('_', " ");
    Modelo {
        id: format!("{PREFIXO_HF}{}/{}", h.repo, h.arquivo),
        nome: if quant.is_empty() {
            nome
        } else {
            format!("{nome} ({quant})")
        },
        familia: "Hugging Face".into(),
        repo: h.repo.clone(),
        arquivo: h.arquivo.clone(),
        tamanho_bytes: h.tamanho_bytes,
        memoria_gb: memoria_para(h.tamanho_bytes),
        descricao: format!("Adicionado por você: {}", h.repo),
        origem: "hugging_face".into(),
    }
}

/// Todos os modelos: a lista do Eng e os que você adicionou do Hugging Face.
pub fn modelos(cfg: &ConfigIa) -> Vec<Modelo> {
    let mut v: Vec<Modelo> = LISTA.iter().map(Fixo::modelo).collect();
    v.extend(cfg.modelos_hf.iter().map(modelo_hf));
    v
}

/// O modelo pelo id (da lista ou adicionado do Hugging Face).
pub fn modelo(cfg: &ConfigIa, id: &str) -> Option<Modelo> {
    modelos(cfg).into_iter().find(|m| m.id == id)
}

/// A quantização pelo nome do arquivo ("…-Q4_K_M.gguf" → "Q4_K_M").
pub fn quantizacao(arquivo: &str) -> Option<String> {
    let nome = arquivo.rsplit('/').next()?;
    let base = nome.strip_suffix(".gguf").or(nome.strip_suffix(".GGUF"))?;
    let ultimo = base.rsplit(['-', '.']).next()?.to_uppercase();
    let ok = ultimo.starts_with('Q') && ultimo.chars().nth(1).is_some_and(|c| c.is_ascii_digit())
        || ultimo.starts_with("IQ")
        || ["F16", "BF16", "F32"].contains(&ultimo.as_str());
    ok.then_some(ultimo)
}

/// Repositório no formato "dono/nome" (letras, números, ponto, hífen e sublinhado).
pub fn repo_valido(repo: &str) -> bool {
    let ok = |s: &str| {
        !s.is_empty()
            && s != "."
            && s != ".."
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    matches!(repo.split_once('/'), Some((a, b)) if ok(a) && ok(b))
}

/// Um repositório achado na busca do Hugging Face.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct RepoHf {
    /// "dono/nome"
    pub repo: String,
    /// Downloads no último mês.
    pub downloads: u64,
    /// Curtidas.
    pub curtidas: u64,
    /// Última atualização (AAAA-MM-DD).
    pub atualizado: Option<String>,
    /// O repositório é de modelo de imagem e texto (o Eng só usa o texto).
    pub imagem: bool,
}

/// Um arquivo GGUF de um repositório.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct ArquivoHf {
    /// Caminho no repositório.
    pub arquivo: String,
    /// Tamanho.
    pub tamanho_bytes: u64,
    /// Quantização (Q4_K_M, Q8_0…), quando o nome diz.
    pub quantizacao: Option<String>,
    /// Memória para rodar (GB).
    pub memoria_gb: f64,
    /// É o equilíbrio de tamanho e qualidade que o Eng sugere (Q4_K_M).
    pub sugerido: bool,
}

/// Os repositórios da busca (resposta de `/api/models`).
pub fn ler_busca_hf(v: &Value) -> Vec<RepoHf> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    let repo = x["id"].as_str()?.to_string();
                    let tags: Vec<&str> = x["tags"]
                        .as_array()
                        .map(|t| t.iter().filter_map(Value::as_str).collect())
                        .unwrap_or_default();
                    Some(RepoHf {
                        downloads: x["downloads"].as_u64().unwrap_or(0),
                        curtidas: x["likes"].as_u64().unwrap_or(0),
                        atualizado: x["lastModified"]
                            .as_str()
                            .or(x["createdAt"].as_str())
                            .map(|d| d.chars().take(10).collect()),
                        imagem: x["pipeline_tag"].as_str() == Some("image-text-to-text")
                            || tags.contains(&"image-text-to-text"),
                        repo,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Os arquivos GGUF de um repositório (resposta de `/tree/main`), sem os de imagem (`mmproj`) e
/// sem os divididos em partes, do menor para o maior.
pub fn ler_arquivos_hf(v: &Value) -> Vec<ArquivoHf> {
    let mut l: Vec<ArquivoHf> = v
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|x| x["type"].as_str() == Some("file"))
                .filter_map(|x| {
                    let arquivo = x["path"].as_str()?.to_string();
                    let n = arquivo.to_lowercase();
                    if !n.ends_with(".gguf") || n.contains("mmproj") || n.contains("-of-0") {
                        return None;
                    }
                    let tamanho = x["lfs"]["size"].as_u64().or(x["size"].as_u64())?;
                    let quant = quantizacao(&arquivo);
                    Some(ArquivoHf {
                        sugerido: quant.as_deref() == Some("Q4_K_M"),
                        quantizacao: quant,
                        memoria_gb: memoria_para(tamanho),
                        tamanho_bytes: tamanho,
                        arquivo,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    l.sort_by_key(|a| a.tamanho_bytes);
    l
}

fn base_hf(cfg: &ConfigIa) -> String {
    cfg.url_modelos.trim_end_matches('/').to_string()
}

async fn pegar_json(url: &str) -> Resultado<Value> {
    let r = http()?
        .get(url)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| Erro::Regra(format!("Hugging Face: {}", e.without_url())))?;
    match r.status().as_u16() {
        200 => r
            .json()
            .await
            .map_err(|e| Erro::Regra(format!("Hugging Face: {}", e.without_url()))),
        401 | 403 => Err(Erro::Regra(
            "Este repositório pede login ou aceite de licença no Hugging Face. Escolha outro \
             (os do bartowski e do unsloth costumam ser abertos)."
                .into(),
        )),
        404 => Err(Erro::Regra(
            "Repositório não encontrado no Hugging Face".into(),
        )),
        s => Err(Erro::Regra(format!("O Hugging Face respondeu {s}"))),
    }
}

/// Busca repositórios com arquivos GGUF (os mais baixados primeiro).
pub async fn buscar_hf(cfg: &ConfigIa, texto: &str) -> Resultado<Vec<RepoHf>> {
    let t = texto.trim();
    if t.chars().count() < 2 {
        return Err(Erro::validacao("texto", "Digite pelo menos 2 letras"));
    }
    let url = reqwest::Url::parse_with_params(
        &format!("{}/api/models", base_hf(cfg)),
        &[
            ("search", t),
            ("filter", "gguf"),
            ("sort", "downloads"),
            ("direction", "-1"),
            ("limit", "25"),
        ],
    )
    .map_err(|e| Erro::Regra(e.to_string()))?;
    Ok(ler_busca_hf(&pegar_json(url.as_str()).await?))
}

/// Os arquivos GGUF que dá para instalar de um repositório.
pub async fn arquivos_hf(cfg: &ConfigIa, repo: &str) -> Resultado<Vec<ArquivoHf>> {
    let repo = repo.trim().trim_matches('/');
    if !repo_valido(repo) {
        return Err(Erro::validacao(
            "repo",
            "Use o nome do repositório no formato dono/nome",
        ));
    }
    let v = pegar_json(&format!(
        "{}/api/models/{repo}/tree/main?recursive=true",
        base_hf(cfg)
    ))
    .await?;
    Ok(ler_arquivos_hf(&v))
}

/// Confere no Hugging Face o arquivo escolhido e devolve o modelo para guardar na configuração.
pub async fn conferir_hf(cfg: &ConfigIa, repo: &str, arquivo: &str) -> Resultado<ModeloHf> {
    let repo = repo.trim().trim_matches('/');
    let lista = arquivos_hf(cfg, repo).await?;
    let a = lista
        .into_iter()
        .find(|a| a.arquivo == arquivo)
        .ok_or_else(|| {
            Erro::validacao("arquivo", "Arquivo GGUF não encontrado neste repositório")
        })?;
    Ok(ModeloHf {
        repo: repo.to_string(),
        arquivo: a.arquivo,
        tamanho_bytes: a.tamanho_bytes,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lista_sem_ids_repetidos_e_hf_pelo_id() {
        let mut cfg = ConfigIa::default();
        let l = modelos(&cfg);
        assert_eq!(l.len(), LISTA.len());
        for (i, m) in l.iter().enumerate() {
            assert!(l[i + 1..].iter().all(|o| o.id != m.id), "{}", m.id);
            assert_eq!(
                quantizacao(&m.arquivo).as_deref(),
                Some("Q4_K_M"),
                "{}",
                m.id
            );
            assert!(repo_valido(&m.repo));
        }
        assert!(modelo(&cfg, "qwen-3-4b").is_some());
        cfg.modelos_hf.push(ModeloHf {
            repo: "unsloth/Qwen3-8B-GGUF".into(),
            arquivo: "Qwen3-8B-Q5_K_M.gguf".into(),
            tamanho_bytes: 5_850_000_000,
        });
        let m = modelo(&cfg, "hf:unsloth/Qwen3-8B-GGUF/Qwen3-8B-Q5_K_M.gguf").unwrap();
        assert_eq!(m.nome, "Qwen3-8B (Q5_K_M)");
        assert_eq!(m.origem, "hugging_face");
        assert_eq!(m.memoria_gb, 8.5);
        assert!(modelo(&cfg, "hf:outro/repo/x.gguf").is_none());
    }

    #[test]
    fn quantizacao_e_repo() {
        assert_eq!(
            quantizacao("a/Qwen3-8B-UD-Q4_K_XL.gguf").as_deref(),
            Some("Q4_K_XL")
        );
        assert_eq!(quantizacao("model.IQ4_XS.gguf").as_deref(), Some("IQ4_XS"));
        assert_eq!(
            quantizacao("gemma-3-4b-it-BF16.gguf").as_deref(),
            Some("BF16")
        );
        assert_eq!(quantizacao("modelo.gguf"), None);
        assert!(repo_valido("bartowski/Qwen2.5-7B-Instruct-GGUF"));
        assert!(!repo_valido("bartowski"));
        assert!(!repo_valido("../x"));
        assert!(!repo_valido("a/b/c"));
    }

    #[test]
    fn le_respostas_do_hugging_face() {
        // formatos reais (06/11/2026), cortados
        let busca = serde_json::json!([
            {"id":"Qwen/Qwen3-VL-8B-Instruct-GGUF","likes":209,"downloads":1725606,
             "tags":["gguf","image-text-to-text"],"pipeline_tag":"image-text-to-text",
             "createdAt":"2025-10-31T02:50:31.000Z"},
            {"id":"Qwen/Qwen3-8B-GGUF","likes":371,"downloads":795168,"tags":["gguf","text-generation"],
             "pipeline_tag":"text-generation","createdAt":"2025-05-03T06:33:59.000Z"}
        ]);
        let r = ler_busca_hf(&busca);
        assert_eq!(r.len(), 2);
        assert!(r[0].imagem && !r[1].imagem);
        assert_eq!(r[1].atualizado.as_deref(), Some("2025-05-03"));
        let arvore = serde_json::json!([
            {"type":"file","path":"README.md","size":100},
            {"type":"file","path":"Qwen3-8B-Q8_0.gguf","size":135,"lfs":{"size":8709519072u64}},
            {"type":"file","path":"Qwen3-8B-Q4_K_M.gguf","size":135,"lfs":{"size":5027783264u64}},
            {"type":"file","path":"mmproj-F16.gguf","size":135,"lfs":{"size":800000000}},
            {"type":"directory","path":"BF16"},
            {"type":"file","path":"BF16/Qwen3-8B-BF16-00001-of-00002.gguf","size":135,"lfs":{"size":9000000000u64}}
        ]);
        let a = ler_arquivos_hf(&arvore);
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].arquivo, "Qwen3-8B-Q4_K_M.gguf");
        assert!(a[0].sugerido && !a[1].sugerido);
    }

    /// Rede: a busca e a lista de arquivos no Hugging Face de verdade, e os arquivos da lista do Eng.
    #[tokio::test]
    #[ignore]
    async fn hugging_face_real() {
        let cfg = ConfigIa::default();
        let r = buscar_hf(&cfg, "qwen3 8b").await.unwrap();
        assert!(!r.is_empty());
        println!(
            "busca: {:?}",
            r.iter().take(3).map(|x| &x.repo).collect::<Vec<_>>()
        );
        let a = arquivos_hf(&cfg, "Qwen/Qwen3-8B-GGUF").await.unwrap();
        assert!(a.iter().any(|x| x.sugerido), "{a:?}");
        let h = conferir_hf(&cfg, "Qwen/Qwen3-8B-GGUF", "Qwen3-8B-Q4_K_M.gguf")
            .await
            .unwrap();
        assert!(h.tamanho_bytes > 4_000_000_000);
        for f in LISTA.iter() {
            let l = arquivos_hf(&cfg, f.repo).await.unwrap();
            let x = l
                .iter()
                .find(|x| x.arquivo == f.arquivo)
                .unwrap_or_else(|| panic!("{}", f.id));
            let dif = x.tamanho_bytes.abs_diff(f.tamanho_bytes) as f64 / f.tamanho_bytes as f64;
            assert!(
                dif < 0.05,
                "{}: {} x {}",
                f.id,
                x.tamanho_bytes,
                f.tamanho_bytes
            );
        }
    }
}
