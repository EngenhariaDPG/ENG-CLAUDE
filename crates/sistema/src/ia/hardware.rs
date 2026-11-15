//! O hardware: placa de vídeo, memória e processador, e a recomendação de modelo e backend.

use super::*;

/// Placa de vídeo do computador.
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Gpu {
    /// Nome da placa.
    pub nome: String,
    /// "nvidia", "amd", "intel" ou "outro".
    pub fabricante: String,
    /// Memória de vídeo (MB)
    pub vram_mb: u64,
}

/// O que o computador tem (para escolher modelo e motor)
#[derive(Debug, Clone, Serialize, Default, TS)]
pub struct Hardware {
    /// Memória RAM total (GB)
    pub ram_gb: f64,
    /// Memória RAM livre (GB)
    pub ram_livre_gb: f64,
    /// Núcleos físicos do processador.
    pub nucleos: usize,
    /// O processador tem AVX2 (variantes rápidas do llama.cpp)
    pub avx2: bool,
    /// Placas de vídeo.
    pub gpus: Vec<Gpu>,
    /// Sistema operacional.
    pub sistema: String,
}

/// Modelo e motor recomendados para o computador.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Recomendacao {
    /// Id do modelo recomendado.
    pub modelo: &'static str,
    /// Motor: `cpu`, `vulkan` ou `cuda`
    pub backend: &'static str,
    /// Por que esta escolha, para a tela.
    pub motivo: String,
}

#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn fabricante(nome: &str) -> &'static str {
    let n = nome.to_lowercase();
    if n.contains("nvidia") || n.contains("geforce") || n.contains("quadro") || n.contains("rtx") {
        "nvidia"
    } else if n.contains("amd") || n.contains("radeon") {
        "amd"
    } else if n.contains("intel") {
        "intel"
    } else {
        "outro"
    }
}

pub(super) async fn saida(prog: &str, args: &[&str]) -> Option<String> {
    let mut c = Command::new(prog);
    c.args(args).stdin(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        c.creation_flags(0x0800_0000);
    }
    let o = tokio::time::timeout(Duration::from_secs(20), c.output())
        .await
        .ok()?
        .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Detecta memória, processador e placas de vídeo.
pub async fn detectar_hardware() -> Hardware {
    let mut s = sysinfo::System::new();
    s.refresh_memory();
    let gb = |b: u64| (b as f64 / 1024.0 / 1024.0 / 1024.0 * 10.0).round() / 10.0;
    let mut hw = Hardware {
        ram_gb: gb(s.total_memory()),
        ram_livre_gb: gb(s.available_memory()),
        nucleos: s
            .physical_core_count()
            .or_else(|| std::thread::available_parallelism().ok().map(|n| n.get()))
            .unwrap_or(4),
        avx2: tem_avx2(),
        gpus: Vec::new(),
        sistema: format!(
            "{} {}",
            sysinfo::System::name().unwrap_or_default(),
            sysinfo::System::os_version().unwrap_or_default()
        )
        .trim()
        .to_string(),
    };
    hw.gpus.extend(gpus_nvidia().await);
    #[cfg(windows)]
    outras_placas_windows(&mut hw.gpus).await;
    hw
}

/// As placas NVIDIA, pelo `nvidia-smi` (dá a VRAM exata).
async fn gpus_nvidia() -> Vec<Gpu> {
    let mut gpus = Vec::new();
    if let Some(txt) = saida(
        "nvidia-smi",
        &[
            "--query-gpu=name,memory.total",
            "--format=csv,noheader,nounits",
        ],
    )
    .await
    {
        for l in txt.lines() {
            let mut p = l.split(',');
            let nome = p.next().unwrap_or("").trim().to_string();
            let vram = p.next().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
            if !nome.is_empty() {
                gpus.push(Gpu {
                    nome,
                    fabricante: "nvidia".into(),
                    vram_mb: vram,
                });
            }
        }
    }
    gpus
}

/// As demais placas no Windows: o nome pelo WMI e a VRAM pelo registro (o WMI limita a 4 GB). Pula a
/// NVIDIA já achada, o adaptador básico e os virtuais.
#[cfg(windows)]
async fn outras_placas_windows(gpus: &mut Vec<Gpu>) {
    // demais placas: nome pelo WMI, VRAM pelo registro (o WMI limita a 4 GB)
    let script = r#"$ErrorActionPreference='SilentlyContinue';
$r=@(); Get-ItemProperty 'HKLM:\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*' | ForEach-Object {
 if ($_.DriverDesc) { $m=$_.'HardwareInformation.qwMemorySize'; if (-not $m) { $m=$_.'HardwareInformation.MemorySize' };
 if ($m -is [byte[]]) { $m=[BitConverter]::ToUInt32($m,0) }; $r+=[pscustomobject]@{n=$_.DriverDesc;m=[uint64]$m} } };
$r | ConvertTo-Json -Compress"#;
    if let Some(txt) = saida(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
    .await
    {
        let v: Value = serde_json::from_str(txt.trim()).unwrap_or(Value::Null);
        let itens = match v {
            Value::Array(a) => a,
            Value::Object(_) => vec![v],
            _ => vec![],
        };
        for i in itens {
            let nome = i["n"].as_str().unwrap_or("").trim().to_string();
            let vram = i["m"].as_u64().unwrap_or(0) / 1024 / 1024;
            let fab = fabricante(&nome);
            if nome.is_empty() || fab == "nvidia" && !gpus.is_empty() {
                continue;
            }
            if nome.to_lowercase().contains("basic") || nome.to_lowercase().contains("virtual") {
                continue;
            }
            gpus.push(Gpu {
                nome,
                fabricante: fab.into(),
                vram_mb: vram,
            });
        }
    }
}

pub(super) fn tem_avx2() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        false
    }
}

/// Escolhe modelo e backend. Regra simples e explicável:
/// placa de vídeo com ≥ 6 GB → 8B na GPU; com 3–6 GB → 3B na GPU;
/// sem placa útil → 3B no processador se houver ≥ 6 GB de RAM e AVX2; senão 1B.
pub fn recomendar(hw: &Hardware) -> Recomendacao {
    let melhor = hw
        .gpus
        .iter()
        .filter(|g| {
            // placas integradas Intel compartilham a RAM: não ajudam
            g.fabricante == "nvidia"
                || g.fabricante == "amd" && g.vram_mb >= 3000
                || g.fabricante == "intel"
                    && g.nome.to_lowercase().contains("arc")
                    && g.vram_mb >= 3000
        })
        .max_by_key(|g| g.vram_mb);
    if let Some(g) = melhor {
        let backend = if g.fabricante == "nvidia" {
            "cuda"
        } else {
            "vulkan"
        };
        let vram_gb = g.vram_mb as f64 / 1024.0;
        if g.vram_mb >= 6000 && hw.ram_gb >= 8.0 {
            return Recomendacao {
                modelo: "llama-3.1-8b",
                backend,
                motivo: format!(
                    "Placa de vídeo {} com {vram_gb:.0} GB: cabe o modelo de melhor qualidade.",
                    g.nome
                ),
            };
        }
        if g.vram_mb >= 3000 {
            return Recomendacao {
                modelo: "llama-3.2-3b",
                backend,
                motivo: format!(
                    "Placa de vídeo {} com {vram_gb:.0} GB: modelo equilibrado na placa.",
                    g.nome
                ),
            };
        }
    }
    if hw.ram_gb >= 6.0 && hw.avx2 && hw.nucleos >= 4 {
        Recomendacao {
            modelo: "llama-3.2-3b",
            backend: "cpu",
            motivo: format!(
                "Sem placa de vídeo dedicada; {:.0} GB de RAM e {} núcleos rodam bem o modelo equilibrado no processador.",
                hw.ram_gb, hw.nucleos
            ),
        }
    } else {
        Recomendacao {
            modelo: "llama-3.2-1b",
            backend: "cpu",
            motivo: format!(
                "Computador com {:.0} GB de RAM e {} núcleos{}: o modelo leve é o que roda com folga.",
                hw.ram_gb,
                hw.nucleos,
                if hw.avx2 { "" } else { ", processador sem AVX2" }
            ),
        }
    }
}
