//! Um cliente FTP mínimo (F24-R06): os microdados da RAIS e do Novo Caged só saem pelo FTP do Ministério do Trabalho
//! (`ftp://ftp.mtps.gov.br/pdet/microdados/`), sem endereço HTTP. O `reqwest` não fala FTP, então aqui vai o pouco
//! que basta: entrar como anônimo, perguntar o tamanho (`SIZE`) e baixar em modo binário e passivo (`PASV`).
//!
//! É bloqueante (roda em `spawn_blocking`, junto com a leitura do 7z). A conexão de dados vai sempre para o mesmo
//! servidor do controle: o endereço que o `PASV` devolve às vezes é o interno, atrás do NAT do órgão.

use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::time::Duration;

/// Espera máxima por uma resposta do servidor.
const ESPERA: Duration = Duration::from_secs(120);

/// Separa `ftp://servidor[:porta]/caminho` em servidor, porta e caminho (com a barra do começo).
pub fn partes(url: &str) -> Resultado<(String, u16, String)> {
    let resto = url
        .strip_prefix("ftp://")
        .ok_or_else(|| Erro::Regra(format!("Endereço FTP estranho: {url}")))?;
    let (servidor, caminho) = resto.split_once('/').unwrap_or((resto, ""));
    let (host, porta) = match servidor.rsplit_once(':') {
        Some((h, p)) => (
            h.to_string(),
            p.parse()
                .map_err(|_| Erro::Regra(format!("Porta FTP estranha: {url}")))?,
        ),
        None => (servidor.to_string(), 21),
    };
    Ok((host, porta, format!("/{caminho}")))
}

/// Uma conexão de controle aberta e já com o login anônimo feito.
struct Sessao {
    /// O canal de comandos.
    controle: BufReader<TcpStream>,
    /// O servidor (a conexão de dados vai para ele).
    host: String,
}

impl Sessao {
    /// Conecta, entra como anônimo e passa para o modo binário.
    fn abrir(host: &str, porta: u16) -> Resultado<Self> {
        let endereco = (host, porta)
            .to_socket_addrs()
            .ok()
            .and_then(|mut a| a.next())
            .ok_or_else(|| Erro::Regra(format!("FTP: não achei o servidor {host}")))?;
        let tcp = TcpStream::connect_timeout(&endereco, Duration::from_secs(30))
            .map_err(|e| Erro::Regra(format!("FTP: {host} não respondeu ({e})")))?;
        tcp.set_read_timeout(Some(ESPERA))?;
        let mut s = Sessao {
            controle: BufReader::new(tcp),
            host: host.to_string(),
        };
        s.esperar(&[220])?;
        if s.comando("USER anonymous", &[230, 331])?.0 == 331 {
            s.comando("PASS eng@", &[230, 202])?;
        }
        s.comando("TYPE I", &[200])?;
        Ok(s)
    }

    /// Lê uma resposta inteira (a de várias linhas termina na linha que começa com "NNN ").
    fn resposta(&mut self) -> Resultado<(u16, String)> {
        let mut linha = String::new();
        self.ler_linha(&mut linha)?;
        let codigo: u16 = linha
            .get(..3)
            .and_then(|c| c.parse().ok())
            .ok_or_else(|| Erro::Regra(format!("FTP: resposta estranha ({})", linha.trim())))?;
        if linha.as_bytes().get(3) == Some(&b'-') {
            let fim = format!("{codigo} ");
            loop {
                let mut l = String::new();
                self.ler_linha(&mut l)?;
                if l.starts_with(&fim) {
                    break;
                }
            }
        }
        Ok((codigo, linha.get(4..).unwrap_or("").trim().to_string()))
    }

    /// Uma linha do canal de comandos (erro se o servidor fechou).
    fn ler_linha(&mut self, linha: &mut String) -> Resultado<()> {
        let mut b = Vec::new();
        if self.controle.read_until(b'\n', &mut b)? == 0 {
            return Err(Erro::Regra("FTP: o servidor fechou a conexão".into()));
        }
        *linha = String::from_utf8_lossy(&b).into_owned();
        Ok(())
    }

    /// Espera uma resposta com um dos códigos.
    fn esperar(&mut self, aceitos: &[u16]) -> Resultado<(u16, String)> {
        let (c, t) = self.resposta()?;
        if !aceitos.contains(&c) {
            return Err(Erro::Regra(format!("FTP respondeu {c} {t}")));
        }
        Ok((c, t))
    }

    /// Manda um comando e espera uma resposta com um dos códigos.
    fn comando(&mut self, cmd: &str, aceitos: &[u16]) -> Resultado<(u16, String)> {
        self.controle
            .get_mut()
            .write_all(format!("{cmd}\r\n").as_bytes())?;
        self.esperar(aceitos)
            .map_err(|e| Erro::Regra(format!("{e} (pedido: {cmd})")))
    }

    /// Abre a conexão de dados no modo passivo.
    fn dados(&mut self) -> Resultado<TcpStream> {
        let (_, texto) = self.comando("PASV", &[227])?;
        let porta = porta_do_pasv(&texto)
            .ok_or_else(|| Erro::Regra(format!("FTP: resposta do PASV estranha ({texto})")))?;
        let endereco = (self.host.as_str(), porta)
            .to_socket_addrs()
            .ok()
            .and_then(|mut a| a.next())
            .ok_or_else(|| Erro::Regra("FTP: sem endereço para os dados".into()))?;
        let d = TcpStream::connect_timeout(&endereco, Duration::from_secs(30))
            .map_err(|e| Erro::Regra(format!("FTP: a conexão de dados falhou ({e})")))?;
        d.set_read_timeout(Some(ESPERA))?;
        Ok(d)
    }

    /// O tamanho do arquivo (`None` quando ele não existe).
    fn tamanho(&mut self, caminho: &str) -> Option<u64> {
        let (_, t) = self.comando(&format!("SIZE {caminho}"), &[213]).ok()?;
        t.trim().parse().ok()
    }
}

/// A porta da resposta "227 Entering Passive Mode (h1,h2,h3,h4,p1,p2)".
fn porta_do_pasv(texto: &str) -> Option<u16> {
    let dentro = texto.split_once('(')?.1.split_once(')')?.0;
    let n: Vec<u16> = dentro
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    (n.len() == 6).then(|| n[4] * 256 + n[5])
}

/// O tamanho do arquivo no servidor (`None` quando ele não existe ou o servidor não responde).
pub fn tamanho(url: &str) -> Option<u64> {
    let (host, porta, caminho) = partes(url).ok()?;
    Sessao::abrir(&host, porta).ok()?.tamanho(&caminho)
}

/// Baixa o arquivo para `destino`, com a barra de progresso e o cancelamento do trabalho. Devolve os bytes.
pub fn baixar(url: &str, destino: &Path, t: &Trabalho) -> Resultado<u64> {
    let (host, porta, caminho) = partes(url)?;
    let mut s = Sessao::abrir(&host, porta)?;
    let total = s.tamanho(&caminho).unwrap_or(0);
    let nome = caminho.rsplit('/').next().unwrap_or(&caminho).to_string();
    t.etapa(format!("Baixando {nome}"), total, "bytes");
    let mut dados = s.dados()?;
    s.comando(&format!("RETR {caminho}"), &[125, 150])?;
    if let Some(p) = destino.parent() {
        std::fs::create_dir_all(p)?;
    }
    let mut f = std::io::BufWriter::new(std::fs::File::create(destino)?);
    let mut buf = vec![0u8; 64 * 1024];
    let mut feito = 0u64;
    loop {
        if t.cancelado() {
            return Err(Erro::Regra("Importação cancelada".into()));
        }
        let n = dados.read(&mut buf)?;
        if n == 0 {
            break;
        }
        f.write_all(&buf[..n])?;
        feito += n as u64;
        t.avancar(feito);
    }
    f.flush()?;
    drop(dados);
    s.esperar(&[226, 250])?;
    if total > 0 && feito != total {
        return Err(Erro::Regra(format!(
            "FTP: {nome} veio incompleto ({feito} de {total} bytes)"
        )));
    }
    Ok(feito)
}

/// Um servidor FTP falso para os testes: atende um cliente por vez e serve os arquivos do mapa.
#[cfg(test)]
pub(crate) mod falso {
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    /// Sobe o servidor numa porta livre e devolve o endereço `ftp://127.0.0.1:porta`.
    pub fn servidor(arquivos: HashMap<String, Vec<u8>>) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                atender(c, &arquivos);
            }
        });
        format!("ftp://127.0.0.1:{porta}")
    }

    /// Uma sessão: login, TYPE, SIZE, PASV e RETR.
    fn atender(c: std::net::TcpStream, arquivos: &HashMap<String, Vec<u8>>) {
        let mut w = c.try_clone().unwrap();
        let mut r = BufReader::new(c);
        let _ = w.write_all(b"220-Bem-vindo\r\n220 Pronto\r\n");
        let mut dados: Option<TcpListener> = None;
        let mut linha = String::new();
        while r.read_line(&mut linha).unwrap_or(0) > 0 {
            let (cmd, arg) = linha
                .trim_end()
                .split_once(' ')
                .unwrap_or((linha.trim_end(), ""));
            let resposta = match cmd {
                "USER" => "331 Senha".to_string(),
                "PASS" => "230 Ok".into(),
                "TYPE" => "200 Ok".into(),
                "SIZE" => match arquivos.get(arg) {
                    Some(b) => format!("213 {}", b.len()),
                    None => "550 Não existe".into(),
                },
                "PASV" => {
                    let l = TcpListener::bind("127.0.0.1:0").unwrap();
                    let p = l.local_addr().unwrap().port();
                    dados = Some(l);
                    format!(
                        "227 Entering Passive Mode (10,0,0,9,{},{})",
                        p / 256,
                        p % 256
                    )
                }
                "RETR" => match (arquivo_pedido(arquivos, arg), dados.take()) {
                    (Some(b), Some(l)) => {
                        let _ = w.write_all(b"150 Abrindo\r\n");
                        let (mut d, _) = l.accept().unwrap();
                        let _ = d.write_all(b);
                        drop(d);
                        "226 Fim".into()
                    }
                    _ => "550 Não existe".into(),
                },
                _ => "502 Não sei".into(),
            };
            let _ = w.write_all(format!("{resposta}\r\n").as_bytes());
            linha.clear();
        }
    }

    /// O arquivo pedido.
    fn arquivo_pedido<'a>(a: &'a HashMap<String, Vec<u8>>, caminho: &str) -> Option<&'a [u8]> {
        a.get(caminho).map(Vec::as_slice)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// [F24-R06] o endereço do FTP do Ministério do Trabalho, com espaço no caminho, e a porta do PASV.
    #[test]
    fn f24_r06_endereco_e_pasv() {
        assert_eq!(
            partes("ftp://ftp.mtps.gov.br/pdet/microdados/NOVO CAGED/2026").unwrap(),
            (
                "ftp.mtps.gov.br".into(),
                21,
                "/pdet/microdados/NOVO CAGED/2026".into()
            )
        );
        assert_eq!(partes("ftp://127.0.0.1:2121").unwrap().1, 2121);
        assert_eq!(
            porta_do_pasv("Entering Passive Mode (200,152,1,2,195,80)."),
            Some(195 * 256 + 80)
        );
        assert!(partes("http://x").is_err());
    }

    /// [F24-R06] baixa pelo servidor falso: login, tamanho, PASV (com endereço interno) e o arquivo inteiro.
    #[test]
    fn f24_r06_baixa_pelo_ftp() {
        let conteudo = vec![7u8; 200_000];
        let url = falso::servidor(
            [("/pdet/a b.7z".to_string(), conteudo.clone())]
                .into_iter()
                .collect(),
        );
        assert_eq!(tamanho(&format!("{url}/pdet/a b.7z")), Some(200_000));
        assert_eq!(tamanho(&format!("{url}/pdet/nao.7z")), None);
        let dir = std::env::temp_dir().join(format!("eng-ftp-{}", std::process::id()));
        let destino = dir.join("a.7z");
        let t = Trabalho::default();
        assert_eq!(
            baixar(&format!("{url}/pdet/a b.7z"), &destino, &t).unwrap(),
            200_000
        );
        assert_eq!(std::fs::read(&destino).unwrap(), conteudo);
        assert!(baixar(&format!("{url}/pdet/nao.7z"), &destino, &t).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
