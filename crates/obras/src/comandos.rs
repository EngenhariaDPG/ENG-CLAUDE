//! Os comandos que a tela chama (o mesmo `Registro` tipado do Eng, ADR 0022): cada comando é um tipo, e os tipos
//! da tela (`app/src/obras/gerado/api.ts`) saem daqui.

use crate::atualizar;
use crate::modelo::{
    Config, EstadoBase, Filtro, Marcacao, Obra, Ordem, Pessoa, RecorteArea, Rota, RotaPronta,
};
use crate::repositorio::Banco;
use crate::rotas;
use eng_plataforma::comando::{Comando, Feito, Modulo, Registro};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::tarefa::Trabalho;
use eng_plataforma::tempo::{agora, hoje};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use ts_rs::TS;

/// O que os comandos recebem: o banco, as pastas e a atualização em andamento.
pub struct Dados {
    /// O banco (arquivo SQLite na pasta de dados).
    pub banco: Arc<Banco>,
    /// A pasta de dados (ao lado do programa).
    pub pasta: PathBuf,
    /// Onde fica o `cno.zip` (a cópia do computador, a mesma do Eng CRM e do Eng ERP).
    pub pasta_cno: PathBuf,
    /// A atualização (uma por vez).
    pub trabalho: Trabalho,
}

impl Dados {
    /// Abre (ou cria) a pasta de dados e o banco.
    pub fn abrir(pasta: &Path) -> Resultado<Dados> {
        std::fs::create_dir_all(pasta)?;
        Ok(Dados {
            banco: Arc::new(Banco::abrir(&pasta.join("eng-obras.db"))?),
            pasta: pasta.to_path_buf(),
            pasta_cno: eng_cno::pasta_compartilhada(),
            trabalho: Trabalho::default(),
        })
    }
}

/// Os comandos do JF Obras.
pub struct ComandosObras;

impl Modulo<Dados> for ComandosObras {
    const NOME: &'static str = "obras";
    fn comandos(r: &mut Registro<Dados>) {
        r.registrar::<ObrasEstado>(Self::NOME)
            .registrar::<ConfigLer>(Self::NOME)
            .registrar::<ConfigSalvar>(Self::NOME)
            .registrar::<ObrasAtualizar>(Self::NOME)
            .registrar::<ObrasParar>(Self::NOME)
            .registrar::<ObrasListar>(Self::NOME)
            .registrar::<ObraMarcar>(Self::NOME)
            .registrar::<ObraAcertarPonto>(Self::NOME)
            .registrar::<RotasListar>(Self::NOME)
            .registrar::<RotaSalvar>(Self::NOME)
            .registrar::<RotaAbrir>(Self::NOME)
            .registrar::<RotaApagar>(Self::NOME);
    }
}

/// O registro dos comandos (montado uma vez).
pub fn registro() -> &'static Registro<Dados> {
    static R: LazyLock<Registro<Dados>> = LazyLock::new(|| {
        let mut r = Registro::novo();
        r.modulo::<ComandosObras>();
        r
    });
    &R
}

/// Como está a base.
#[derive(Debug, Deserialize, TS)]
pub struct ObrasEstado {}

impl Comando<Dados> for ObrasEstado {
    const NOME: &'static str = "obras_estado";
    type Saida = EstadoBase;
    async fn executar(self, d: &Dados) -> Resultado<EstadoBase> {
        let (obras, aproximadas, por_procurar) = d.banco.totais()?;
        Ok(EstadoBase {
            atualizado_em: d
                .banco
                .parametro("atualizado_em")?
                .and_then(|t| t.parse().ok()),
            obras,
            aproximadas,
            por_procurar,
            tarefa: d.trabalho.ver(),
            pasta: d.pasta.display().to_string(),
        })
    }
}

/// A configuração.
#[derive(Debug, Deserialize, TS)]
pub struct ConfigLer {}

impl Comando<Dados> for ConfigLer {
    const NOME: &'static str = "config_ler";
    type Saida = Config;
    async fn executar(self, d: &Dados) -> Resultado<Config> {
        d.banco.config()
    }
}

/// Guarda a configuração.
#[derive(Debug, Deserialize, TS)]
pub struct ConfigSalvar {
    /// A configuração nova.
    pub config: Config,
}

impl Comando<Dados> for ConfigSalvar {
    const NOME: &'static str = "config_salvar";
    type Saida = Config;
    async fn executar(self, d: &Dados) -> Resultado<Config> {
        let cfg = self.config.conferir()?;
        d.banco.guardar_config(&cfg)?;
        Ok(cfg)
    }
}

/// Começa a atualização em segundo plano (a tela acompanha pelo `obras_estado`).
#[derive(Debug, Deserialize, TS)]
pub struct ObrasAtualizar {
    /// Só continua a pôr as obras no mapa (sem baixar a base).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub so_pontos: Option<bool>,
}

impl Comando<Dados> for ObrasAtualizar {
    const NOME: &'static str = "obras_atualizar";
    type Saida = Feito;
    async fn executar(self, d: &Dados) -> Resultado<Feito> {
        let (banco, pasta, so) = (
            d.banco.clone(),
            d.pasta_cno.clone(),
            self.so_pontos.unwrap_or(false),
        );
        let titulo = if so {
            "Achando as obras no mapa"
        } else {
            "Atualizando as obras do CNO"
        };
        d.trabalho.rodar(
            titulo,
            "A atualização já está rodando",
            move |t| async move {
                atualizar::atualizar(banco, pasta, so, t)
                    .await
                    .map_err(|e| e.to_string())
            },
        )?;
        Ok(Feito { ok: true })
    }
}

/// Pede para a atualização parar (o que já foi feito fica).
#[derive(Debug, Deserialize, TS)]
pub struct ObrasParar {}

impl Comando<Dados> for ObrasParar {
    const NOME: &'static str = "obras_parar";
    type Saida = Feito;
    async fn executar(self, d: &Dados) -> Resultado<Feito> {
        d.trabalho.pedir_cancelamento();
        Ok(Feito { ok: true })
    }
}

/// Quantas obras num filtro (as abas da lista).
#[derive(Debug, Serialize, TS)]
pub struct Contagem {
    /// O filtro.
    pub filtro: Filtro,
    /// Quantas obras.
    pub n: i64,
}

/// A lista e as contagens.
#[derive(Debug, Serialize, TS)]
pub struct ListaObras {
    /// As obras do filtro (até 5.000).
    pub obras: Vec<Obra>,
    /// Quantas em cada filtro.
    pub contagens: Vec<Contagem>,
}

/// As obras de um filtro, com a busca.
#[derive(Debug, Deserialize, TS)]
pub struct ObrasListar {
    /// O filtro (padrão: todas).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub filtro: Option<Filtro>,
    /// A busca (nome, construtora, CNPJ, endereço, número do CNO).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub busca: Option<String>,
    /// O recorte por área (m²): a faixa de tamanho ou os limites escolhidos.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub area: Option<RecorteArea>,
    /// Só pessoa jurídica ou só pessoa física (vazio = as duas).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub pessoa: Option<Pessoa>,
    /// A ordem (padrão: as novas primeiro).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub ordem: Option<Ordem>,
}

impl Comando<Dados> for ObrasListar {
    const NOME: &'static str = "obras_listar";
    type Saida = ListaObras;
    async fn executar(self, d: &Dados) -> Resultado<ListaObras> {
        let extra = format!(
            "{}{}",
            self.area.unwrap_or_default().condicao(),
            Pessoa::condicao(self.pessoa)
        );
        let obras = d.banco.listar(
            self.filtro.unwrap_or_default(),
            self.busca.as_deref().unwrap_or(""),
            &extra,
            self.ordem.unwrap_or_default(),
        )?;
        let contagens = d
            .banco
            .contagens(&extra)?
            .into_iter()
            .map(|(filtro, n)| Contagem { filtro, n })
            .collect();
        Ok(ListaObras { obras, contagens })
    }
}

/// A obra depois de mudar (erro se ela não existe).
fn uma(d: &Dados, cno: &str) -> Resultado<Obra> {
    d.banco
        .obras(&[cno.to_string()])?
        .pop()
        .ok_or_else(|| Erro::NaoEncontrado("obra".into()))
}

/// Marca a visita, a anotação, o interesse ou o descarte.
#[derive(Debug, Deserialize, TS)]
pub struct ObraMarcar {
    /// O número do CNO.
    pub cno: String,
    /// As marcações (trocam as anteriores).
    pub marcacao: Marcacao,
}

impl Comando<Dados> for ObraMarcar {
    const NOME: &'static str = "obra_marcar";
    type Saida = Obra;
    async fn executar(self, d: &Dados) -> Resultado<Obra> {
        let m = self.marcacao.conferir(hoje())?;
        d.banco.marcar(&self.cno, &m, agora())?;
        uma(d, &self.cno)
    }
}

/// Acerta o ponto da obra no mapa (o Denys arrastou ou clicou).
#[derive(Debug, Deserialize, TS)]
pub struct ObraAcertarPonto {
    /// O número do CNO.
    pub cno: String,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
}

impl Comando<Dados> for ObraAcertarPonto {
    const NOME: &'static str = "obra_acertar_ponto";
    type Saida = Obra;
    async fn executar(self, d: &Dados) -> Resultado<Obra> {
        if !(-34.0..=6.0).contains(&self.lat) || !(-74.0..=-28.0).contains(&self.lon) {
            return Err(Erro::validacao("lat", "O ponto precisa ficar no Brasil"));
        }
        d.banco.acertar_ponto(&self.cno, self.lat, self.lon)?;
        uma(d, &self.cno)
    }
}

/// As rotas salvas.
#[derive(Debug, Deserialize, TS)]
pub struct RotasListar {}

impl Comando<Dados> for RotasListar {
    const NOME: &'static str = "rotas_listar";
    type Saida = Vec<Rota>;
    async fn executar(self, d: &Dados) -> Resultado<Vec<Rota>> {
        d.banco.rotas()
    }
}

/// O ponto da obra, se ela tem.
fn ponto(o: &Obra) -> Option<rotas::Ponto> {
    Some((o.lat?, o.lon?))
}

/// A rota pronta para a tela: as paradas, a distância e os trechos do Google Maps.
fn pronta(d: &Dados, rota: Rota) -> Resultado<RotaPronta> {
    let partida = d.banco.config()?.partida.map(|p| (p.lat, p.lon));
    let paradas = d.banco.obras(&rota.obras)?;
    let pontos: Vec<rotas::Ponto> = paradas.iter().filter_map(ponto).collect();
    Ok(RotaPronta {
        km_linha_reta: (rotas::comprimento(partida, &pontos) * 10.0).round() / 10.0,
        trechos: if pontos.is_empty() {
            vec![]
        } else {
            rotas::trechos(partida, &pontos)
        },
        paradas,
        rota,
    })
}

/// Salva a rota (nova ou não); com `ordenar`, põe as obras na ordem boa a partir do ponto de saída.
#[derive(Debug, Deserialize, TS)]
pub struct RotaSalvar {
    /// A rota (id 0 = nova).
    pub rota: Rota,
    /// Reordenar as obras pela distância.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub ordenar: Option<bool>,
}

impl Comando<Dados> for RotaSalvar {
    const NOME: &'static str = "rota_salvar";
    type Saida = RotaPronta;
    async fn executar(self, d: &Dados) -> Resultado<RotaPronta> {
        let mut rota = self.rota.conferir()?;
        let obras = d.banco.obras(&rota.obras)?;
        if obras.len() != rota.obras.len() {
            return Err(Erro::validacao(
                "obras",
                "Alguma obra da rota não existe mais na base",
            ));
        }
        if self.ordenar.unwrap_or(false) {
            let partida = d.banco.config()?.partida.map(|p| (p.lat, p.lon));
            let (com, sem): (Vec<&Obra>, Vec<&Obra>) =
                obras.iter().partition(|o| ponto(o).is_some());
            let pontos: Vec<rotas::Ponto> = com.iter().filter_map(|o| ponto(o)).collect();
            // as obras sem ponto vão para o fim, na ordem em que vieram
            rota.obras = rotas::ordenar(partida, &pontos)
                .into_iter()
                .map(|i| com[i].cno.clone())
                .chain(sem.iter().map(|o| o.cno.clone()))
                .collect();
        }
        let id = d.banco.salvar_rota(&rota, agora())?;
        pronta(d, d.banco.rota(id)?)
    }
}

/// Abre uma rota salva.
#[derive(Debug, Deserialize, TS)]
pub struct RotaAbrir {
    /// O id.
    pub id: i64,
}

impl Comando<Dados> for RotaAbrir {
    const NOME: &'static str = "rota_abrir";
    type Saida = RotaPronta;
    async fn executar(self, d: &Dados) -> Resultado<RotaPronta> {
        pronta(d, d.banco.rota(self.id)?)
    }
}

/// Apaga uma rota (as obras e as marcações ficam).
#[derive(Debug, Deserialize, TS)]
pub struct RotaApagar {
    /// O id.
    pub id: i64,
}

impl Comando<Dados> for RotaApagar {
    const NOME: &'static str = "rota_apagar";
    type Saida = Feito;
    async fn executar(self, d: &Dados) -> Resultado<Feito> {
        d.banco.apagar_rota(self.id)?;
        Ok(Feito { ok: true })
    }
}
