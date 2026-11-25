//! O pareamento com o Eng Campo (fase 8, F8-R07): ligar o servidor de campo, a porta, a chave e o
//! código QR que o celular lê. O servidor em si (a porta HTTP na rede local) mora no `eng-erp-campo`;
//! aqui ficam os ajustes (gravados com a auditoria) e o que a tela de pareamento mostra.

use crate::repositorio::LinhaAjustes;
use eng_plataforma::banco::auditar;
use eng_plataforma::erro::{Erro, Resultado};
use eng_sistema::db::Db;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, UdpSocket};
use ts_rs::TS;

/// Os ajustes do servidor de campo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::FromRow)]
pub struct ConfigCampo {
    /// O servidor de campo está ligado.
    pub ligado: bool,
    /// A porta na rede local (8797 por padrão).
    pub porta: i32,
    /// A chave do pareamento (vazia = ainda não pareou).
    pub chave: String,
}

/// O que a tela de pareamento mostra.
#[derive(Debug, Clone, Serialize, TS, PartialEq)]
pub struct PareamentoCampo {
    /// O servidor de campo está ligado.
    pub ligado: bool,
    /// A porta.
    pub porta: i32,
    /// O endereço deste computador na rede local (vazio = sem rede).
    pub endereco: Option<String>,
    /// O código QR em SVG (só ligado e com rede).
    pub qr_svg: Option<String>,
    /// O link do calendário das inspeções (.ics) para o Mitra ou outro calendário assinar (F8-R10).
    pub link_ics: Option<String>,
}

/// O que vai dentro do código QR: o endereço e a chave.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConteudoQr {
    /// `http://<ip>:<porta>`.
    pub url: String,
    /// A chave do pareamento.
    pub chave: String,
}

/// O endereço deste computador na rede local: o do caminho para fora (nenhum pacote sai: o UDP só
/// escolhe a placa de rede).
pub fn ip_da_rede() -> Option<IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:80").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

/// Uma chave nova: 24 bytes sorteados pelo sistema, em hexadecimal (48 letras).
pub fn nova_chave() -> Resultado<String> {
    let mut b = [0u8; 24];
    getrandom::getrandom(&mut b)
        .map_err(|e| Erro::Regra(format!("Não consegui sortear a chave: {e}")))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// Compara a chave que chegou com a certa sem dar pista pelo tempo (todas as letras são lidas).
pub fn chave_confere(certa: &str, dada: &str) -> bool {
    if certa.is_empty() || certa.len() != dada.len() {
        return false;
    }
    certa
        .bytes()
        .zip(dada.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

/// O código QR do texto, em SVG.
pub fn qr_svg(texto: &str) -> Resultado<String> {
    let codigo = qrcode::QrCode::new(texto.as_bytes())
        .map_err(|e| Erro::Regra(format!("Código QR: {e}")))?;
    Ok(codigo
        .render::<qrcode::render::svg::Color<'_>>()
        .min_dimensions(220, 220)
        .build())
}

/// Os ajustes do servidor de campo.
pub async fn config(db: &Db) -> Resultado<ConfigCampo> {
    LinhaAjustes::campo(db).await
}

/// A tela de pareamento: ligado, a porta, o endereço e o QR com a chave.
pub async fn ver(db: &Db) -> Resultado<PareamentoCampo> {
    let c = config(db).await?;
    let endereco = ip_da_rede().map(|ip| ip.to_string());
    let (mut qr, mut link_ics) = (None, None);
    if let (Some(ip), true) = (&endereco, c.ligado && !c.chave.is_empty()) {
        let url = format!("http://{ip}:{}", c.porta);
        link_ics = Some(format!("{url}/calendario/inspecoes.ics?chave={}", c.chave));
        let conteudo = ConteudoQr {
            url,
            chave: c.chave.clone(),
        };
        qr = Some(qr_svg(
            &serde_json::to_string(&conteudo).unwrap_or_default(),
        )?);
    }
    Ok(PareamentoCampo {
        ligado: c.ligado,
        porta: c.porta,
        endereco,
        qr_svg: qr,
        link_ics,
    })
}

/// Liga ou desliga o servidor de campo e muda a porta; ao ligar sem chave, sorteia uma. A chave não
/// entra na auditoria (só que mudou).
pub async fn salvar(
    db: &Db,
    ligado: bool,
    porta: i32,
    trocar_chave: bool,
) -> Resultado<PareamentoCampo> {
    if !(1024..=65535).contains(&porta) {
        return Err(Erro::validacao("porta", "A porta vai de 1024 a 65535"));
    }
    let mut tx = db.begin().await?;
    let antes = LinhaAjustes::travar_campo(&mut tx).await?;
    let chave = if trocar_chave || (ligado && antes.chave.is_empty()) {
        nova_chave()?
    } else {
        antes.chave.clone()
    };
    let depois = ConfigCampo {
        ligado,
        porta,
        chave,
    };
    LinhaAjustes::gravar_campo(&mut tx, &depois).await?;
    let registro = |c: &ConfigCampo| serde_json::json!({ "ligado": c.ligado, "porta": c.porta, "tem_chave": !c.chave.is_empty() });
    let acao = if trocar_chave {
        "campo_chave_nova"
    } else {
        "campo"
    };
    auditar(
        &mut tx,
        "equipamento_ajuste",
        1,
        acao,
        Some(&registro(&antes)),
        Some(&registro(&depois)),
    )
    .await?;
    tx.commit().await?;
    ver(db).await
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F8-R07] a chave tem 48 letras sorteadas; a comparação aceita só a certa; o QR sai em SVG.
    #[test]
    fn f8_r07_chave_e_qr() {
        let (a, b) = (nova_chave().unwrap(), nova_chave().unwrap());
        assert_eq!(a.len(), 48);
        assert_ne!(a, b);
        assert!(chave_confere(&a, &a));
        assert!(!chave_confere(&a, &b));
        assert!(!chave_confere("", ""), "sem chave, ninguém entra");
        assert!(!chave_confere(&a, &a[..47]));
        let svg = qr_svg(r#"{"url":"http://192.168.0.10:8797","chave":"x"}"#).unwrap();
        assert!(svg.contains("<svg") && svg.contains("</svg>"));
    }
}
