//! Configuração local (`eng.toml`) em `%APPDATA%\eng\` no Windows
//! (`~/.config/eng/` no Linux). Pode ser sobrescrita pela variável `ENG_CONFIG`.

use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;

/// Configuração de e-mail sem a senha (só diz se há uma salva).
#[derive(Debug, Clone, Serialize, TS)]
pub struct EmailPublico {
    /// a configuração, com `senha_app` vazia
    #[serde(flatten)]
    #[ts(flatten)]
    pub config: ConfigEmail,
    /// há uma senha de app salva
    pub tem_senha: bool,
}

/// Configuração da validação sem a chave do Google (só os 4 últimos caracteres).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ValidacaoPublica {
    /// a configuração, com `maps_chave` vazia
    #[serde(flatten)]
    #[ts(flatten)]
    pub config: ConfigValidacao,
    /// "…abcd", para o engenheiro reconhecer a chave salva
    pub chave_final: Option<String>,
    /// Há chave do Portal da Transparência salva (fase 24, F24-R01).
    pub tem_transparencia: bool,
}

impl ConfigEmail {
    /// Versão para a tela: a senha não sai do computador.
    pub fn publico(&self) -> EmailPublico {
        EmailPublico {
            tem_senha: !self.senha_app.is_empty(),
            config: ConfigEmail {
                senha_app: String::new(),
                ..self.clone()
            },
        }
    }
}

impl ConfigValidacao {
    /// Versão para a tela: a chave do Google não sai do computador.
    pub fn publica(&self) -> ValidacaoPublica {
        let k = self.maps_chave.trim();
        ValidacaoPublica {
            chave_final: (k.chars().count() >= 4).then(|| {
                format!(
                    "…{}",
                    k.chars().skip(k.chars().count() - 4).collect::<String>()
                )
            }),
            tem_transparencia: !self.transparencia_chave.trim().is_empty(),
            config: ConfigValidacao {
                maps_chave: String::new(),
                transparencia_chave: String::new(),
                ..self.clone()
            },
        }
    }
}

/// Conexão com o PostgreSQL.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
pub struct ConfigConexao {
    /// Endereço do servidor do banco.
    pub host: String,
    /// Porta.
    pub porta: u16,
    /// Usuário.
    pub usuario: String,
    /// Senha (vazia no banco embutido, que confia na conexão local)
    #[serde(default)]
    pub senha: String,
    /// Nome do banco.
    pub banco: String,
}

impl Default for ConfigConexao {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            porta: 5432,
            usuario: "postgres".into(),
            senha: String::new(),
            banco: "eng".into(),
        }
    }
}

impl ConfigConexao {
    /// URL de conexão sem selecionar banco (usada para criar o banco).
    pub fn url_servidor(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}",
            codificar(&self.usuario),
            codificar(&self.senha),
            self.host,
            self.porta
        )
    }

    /// URL de conexão (`postgres://…`)
    pub fn url(&self) -> String {
        format!("{}/{}", self.url_servidor(), self.banco)
    }

    /// URL no banco de manutenção `postgres` (usada para criar o banco do Eng).
    pub fn url_manutencao(&self) -> String {
        format!("{}/postgres", self.url_servidor())
    }
}

/// Codifica caracteres especiais de usuário/senha para a URL.
fn codificar(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Configuração do Eng (`%APPDATA%\eng\eng.toml`)
#[derive(Debug, Clone, Serialize, Deserialize, Default, TS)]
pub struct Config {
    /// Conexão com o banco (`None` = PostgreSQL embutido)
    pub conexao: Option<ConfigConexao>,
    /// Pasta raiz de arquivos (anexos, PDFs, backups).
    #[serde(default)]
    pub pasta_arquivos: Option<String>,
    /// Caminho do `pg_dump` (opcional; padrão: o do PostgreSQL embutido, o PATH ou a instalação padrão).
    #[serde(default)]
    pub pg_dump: Option<String>,
    /// `true` = usa o PostgreSQL que vem com o Eng (ligado/desligado pelo próprio app).
    #[serde(default)]
    pub embutido: bool,
    /// IA local.
    #[serde(default)]
    pub ia: ConfigIa,
    /// Base local da Receita.
    #[serde(default)]
    pub receita: ConfigReceita,
    /// Campanhas de prospecção.
    #[serde(default)]
    pub campanhas: ConfigCampanhas,
    /// Regras da agenda.
    #[serde(default)]
    pub agenda: ConfigAgenda,
    /// Metas e regras de vendas.
    #[serde(default)]
    pub vendas: ConfigVendas,
    /// Atualização do Eng.
    #[serde(default)]
    pub atualizacao: ConfigAtualizacao,
    /// Backup automático.
    #[serde(default)]
    pub backup: ConfigBackup,
    /// E-mail.
    #[serde(default)]
    pub email: ConfigEmail,
    /// Validação dos contatos dos leads.
    #[serde(default)]
    pub validacao: ConfigValidacao,
    /// Integração com o Eng ERP (ADR 0039).
    #[serde(default)]
    pub integracao: ConfigIntegracao,
    /// A primeira abertura (fase 7, F7-R05 e F7-R06): o assistente foi feito ou pulado.
    #[serde(default)]
    pub primeira_abertura: ConfigPrimeiraAbertura,
    /// Os mapas e o satélite da ficha da obra no Eng ERP (fase 22, F22-R03). Fora dos tipos da tela: as chaves
    /// não vão para o front; a tela recebe só se cada uma existe.
    #[serde(default)]
    #[ts(skip)]
    pub mapas: ConfigMapas,
}

/// O satélite da ficha da obra (fase 22, F22-R03): o fornecedor padrão e as chaves de cada um. O Esri funciona sem
/// chave; a chave da conta gratuita do Esri é opcional. O Mapbox (gratuito) e o Google (com cartão) pedem chave.
/// Chave vazia = sem chave.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ConfigMapas {
    /// `esri`, `mapbox` ou `google`.
    pub fornecedor: String,
    /// A chave de API da conta gratuita do Esri (ArcGIS Location Platform), opcional.
    pub esri_chave: String,
    /// O token público do Mapbox.
    pub mapbox_chave: String,
    /// A chave do Google Maps Platform (Map Tiles API).
    pub google_chave: String,
}

impl Default for ConfigMapas {
    fn default() -> Self {
        ConfigMapas {
            fornecedor: "esri".into(),
            esri_chave: String::new(),
            mapbox_chave: String::new(),
            google_chave: String::new(),
        }
    }
}

/// O assistente da primeira abertura (fase 7 do acabamento, `docs/acabamento/fase-7.md`). Ele abre
/// enquanto `feita` é falso; terminar ou pular marca como feita. A engrenagem pode abrir de novo.
/// Uma configuração antiga, sem o campo, lê como "não feita": quem decide se mostra é a tela, que
/// também olha se o programa já está preparado (aí só marca, sem abrir o assistente).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigPrimeiraAbertura {
    /// O assistente foi feito ou pulado.
    pub feita: bool,
}

/// Integração com o Eng ERP: a porta por onde o ERP conversa com o Comercial (ADR 0039).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigIntegracao {
    /// A porta de integração está aberta.
    pub ativo: bool,
    /// Porta TCP.
    pub porta: u16,
    /// Aceita o ERP de outro computador da rede (senão, só deste computador).
    pub na_rede: bool,
    /// A chave que o ERP manda em `Authorization: Bearer …` (gerada ao ligar).
    pub chave: String,
}

impl Default for ConfigIntegracao {
    fn default() -> Self {
        Self {
            ativo: false,
            porta: 8794,
            na_rede: false,
            chave: String::new(),
        }
    }
}

impl ConfigIntegracao {
    /// A chave confere (comparação em tempo constante; chave vazia nunca confere).
    pub fn chave_confere(&self, recebida: &str) -> bool {
        let (a, b) = (self.chave.as_bytes(), recebida.as_bytes());
        !a.is_empty()
            && a.len() == b.len()
            && a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
    }
}

/// Validação dos contatos da Receita (site, busca, Google Maps opcional, DNS do e-mail).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigValidacao {
    /// Chave da API do Google (Places API New). Vazio = valida sem o Maps.
    pub maps_chave: String,
    /// Endereço da API (trocado só em testes).
    pub maps_url: String,
    /// Consultas ao Maps por mês (o Google dá 1.000 grátis por mês nesta faixa).
    pub maps_limite_mes: u32,
    /// Consulta o Maps sozinho para os leads que passam da nota mínima.
    pub maps_automatico: bool,
    /// Telefone/e-mail em mais empresas que isto = provável contador ou escritório.
    pub limite_compartilhado: u32,
    /// Confere se o domínio do e-mail recebe e-mail (registro MX).
    pub verificar_email_dominio: bool,
    /// Serviço de DNS por HTTPS usado para o MX.
    pub dns_url: String,
    /// A chave gratuita do Portal da Transparência (fase 24, F24-R01): os contratos federais no Raio-X.
    /// Vazio = o Raio-X pula essa fonte. Como a do Google: em branco mantém, "-" apaga, não vai para a tela.
    pub transparencia_chave: String,
}

impl Default for ConfigValidacao {
    fn default() -> Self {
        Self {
            maps_chave: String::new(),
            maps_url: "https://places.googleapis.com".into(),
            maps_limite_mes: 900,
            maps_automatico: true,
            limite_compartilhado: 5,
            verificar_email_dominio: true,
            dns_url: "https://dns.google/resolve".into(),
            transparencia_chave: String::new(),
        }
    }
}

impl ConfigValidacao {
    /// Há chave da API do Google Maps?
    pub fn maps_configurado(&self) -> bool {
        self.maps_chave.trim().len() >= 20
    }

    /// "-" no campo da chave = apagar a chave salva.
    pub fn remover_chave(&self) -> bool {
        self.maps_chave.trim() == "-"
    }
}

/// E-mail (Gmail com senha de app): envio com ritmo seguro e leitura das respostas.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigEmail {
    /// Envio e leitura ligados.
    pub ativo: bool,
    /// Endereço que envia e recebe (ex.: fulano@gmail.com).
    pub endereco: String,
    /// Senha de app do Google (16 letras), não a senha da conta.
    pub senha_app: String,
    /// Nome que aparece para quem recebe (vazio = responsável do escritório).
    pub nome_remetente: Option<String>,
    /// Servidor SMTP (envio)
    pub smtp_host: String,
    /// Porta do SMTP.
    pub smtp_porta: u16,
    /// Servidor IMAP (leitura)
    pub imap_host: String,
    /// Porta do IMAP.
    pub imap_porta: u16,
    /// "tls" (padrão do Gmail), "starttls" ou "nenhuma" (só para testes locais).
    pub seguranca: String,
    /// Primeiros contatos por dia no começo; sobe `aumento_semanal` por semana até `limite_maximo`.
    pub limite_inicial: u32,
    /// Teto de primeiros contatos por dia.
    pub limite_maximo: u32,
    /// Quanto o limite sobe por semana.
    pub aumento_semanal: u32,
    /// Janela de envio (horas, dias úteis).
    pub hora_inicio: u32,
    /// Hora em que os envios param (exclusiva)
    pub hora_fim: u32,
    /// Segundos mínimos entre dois envios.
    pub intervalo_min_s: u64,
    /// Acrescenta "responda SAIR" no primeiro contato.
    pub rodape_sair: bool,
    /// Lê a caixa de entrada atrás de respostas aos e-mails enviados pelo Eng.
    pub ler_respostas: bool,
    /// Remetentes dos e-mails do formulário do site (ex.: "wordpress@meusite.com.br"): cada e-mail
    /// deles vira um contato que chegou.
    pub formulario_remetentes: Vec<String>,
    /// Trecho do assunto que marca o e-mail do formulário (ex.: "Novo contato"); vazio = só pelo
    /// remetente.
    pub formulario_assunto: String,
}

impl Default for ConfigEmail {
    fn default() -> Self {
        Self {
            ativo: false,
            endereco: String::new(),
            senha_app: String::new(),
            nome_remetente: None,
            smtp_host: "smtp.gmail.com".into(),
            smtp_porta: 465,
            imap_host: "imap.gmail.com".into(),
            imap_porta: 993,
            seguranca: "tls".into(),
            limite_inicial: 20,
            limite_maximo: 40,
            aumento_semanal: 5,
            hora_inicio: 8,
            hora_fim: 18,
            intervalo_min_s: 120,
            rodape_sair: true,
            ler_respostas: true,
            formulario_remetentes: Vec::new(),
            formulario_assunto: String::new(),
        }
    }
}

impl ConfigEmail {
    /// O e-mail veio do formulário do site? (remetente da lista e, se configurado, o trecho no
    /// assunto; sem remetentes, só o assunto).
    pub fn eh_formulario(&self, de: &str, assunto: &str) -> bool {
        let de = de.trim().to_lowercase();
        let remetente = self
            .formulario_remetentes
            .iter()
            .map(|r| r.trim().to_lowercase())
            .filter(|r| !r.is_empty())
            .collect::<Vec<_>>();
        let trecho = eng_plataforma::texto::normalizar(self.formulario_assunto.trim());
        let no_assunto =
            !trecho.is_empty() && eng_plataforma::texto::normalizar(assunto).contains(&trecho);
        match (remetente.is_empty(), trecho.is_empty()) {
            (true, true) => false,
            (true, false) => no_assunto,
            (false, true) => remetente.contains(&de),
            (false, false) => remetente.contains(&de) && no_assunto,
        }
    }

    /// Endereço e senha de app preenchidos?
    pub fn configurado(&self) -> bool {
        self.endereco.contains('@') && !self.senha_app.trim().is_empty()
    }
}

/// Regras da agenda (tarefas que o Eng marca para o engenheiro).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigAgenda {
    /// Máximo de tarefas automáticas por dia (as urgentes não contam).
    pub limite_diario: u32,
    /// Dias depois do envio da proposta para cobrar retorno.
    pub followup_dias: Vec<i64>,
    /// Dias de atraso para cobrar um título (sem uso desde a 2.22; o valor fica guardado).
    pub cobranca_dias: Vec<i64>,
    /// Dias antes do vencimento de um item da carteira para lembrar da renovação (60 e 30).
    pub renovacao_dias: Vec<i64>,
    /// Dias depois da entrega para pedir a avaliação e uma indicação.
    pub indicacao_dias: i64,
    /// Dias depois da entrega para oferecer os serviços relacionados ao que foi comprado.
    pub relacionado_dias: i64,
    /// Lembrete semanal do questionário de uso (sexta-feira).
    pub questionario_semanal: bool,
    /// Dias sem resposta para o follow-up do lead (sem uso desde a 2.32: cada campanha tem a sua
    /// cadência de toques, ADR 0035; o valor fica guardado).
    pub followup_lead_dias: i64,
}

impl Default for ConfigAgenda {
    fn default() -> Self {
        Self {
            limite_diario: 8,
            followup_dias: vec![3, 7, 15],
            cobranca_dias: vec![10, 30],
            renovacao_dias: vec![60, 30],
            indicacao_dias: 7,
            relacionado_dias: 30,
            questionario_semanal: true,
            followup_lead_dias: 4,
        }
    }
}

/// Parâmetros do sistema de vendas (taxas esperadas, piloto).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigVendas {
    /// Taxa esperada de fechamento (%) pela força do melhor motivo: [força 1, 2, 3, 4, 5].
    pub taxa_por_forca: [f64; 5],
    /// Amostra padrão do piloto.
    pub amostra_piloto: i32,
    /// Meta de resposta do piloto (%).
    pub meta_resposta_pct: i32,
    /// Meta de propostas do piloto.
    pub meta_propostas: i32,
    /// Prazo do piloto (dias).
    pub prazo_piloto_dias: i64,
    /// Abaixo desta taxa de resposta (%), sugere abandonar.
    pub abandonar_abaixo_pct: f64,
    /// Margem mínima do escritório (% do preço): a composição do preço avisa quando a proposta fica
    /// abaixo.
    pub margem_minima_pct: f64,
}

impl Default for ConfigVendas {
    fn default() -> Self {
        Self {
            taxa_por_forca: [0.2, 0.5, 1.0, 2.0, 3.0],
            amostra_piloto: 25,
            meta_resposta_pct: 15,
            meta_propostas: 1,
            prazo_piloto_dias: 21,
            abandonar_abaixo_pct: 5.0,
            margem_minima_pct: 15.0,
        }
    }
}

/// Atualização automática do Eng.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigAtualizacao {
    /// Procurar versão nova ao abrir o app.
    pub verificar: bool,
    /// Endereço do manifesto de versões (JSON). Vazio = não procura.
    pub url: String,
}

impl Default for ConfigAtualizacao {
    fn default() -> Self {
        Self {
            verificar: true,
            url: String::new(),
        }
    }
}

/// Backup automático diário.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigBackup {
    /// Faz o backup sozinho uma vez por dia.
    pub automatico: bool,
    /// Backups diários mantidos.
    pub manter_diarios: usize,
    /// Backups mensais mantidos (o primeiro de cada mês).
    pub manter_mensais: usize,
}

impl Default for ConfigBackup {
    fn default() -> Self {
        Self {
            automatico: true,
            manter_diarios: 14,
            manter_mensais: 1,
        }
    }
}

/// IA local (llama.cpp + modelo GGUF).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigIa {
    /// Id do modelo instalado (ver `ia::modelos`). `None` = ainda não instalado.
    pub modelo: Option<String>,
    /// "cpu", "vulkan" ou "cuda".
    pub backend: Option<String>,
    /// Threads de CPU (0 = automático: metade dos núcleos).
    pub threads: u32,
    /// Tamanho do contexto em tokens.
    pub contexto: u32,
    /// Servidor compatível com OpenAI já existente (Ollama, LM Studio…). Se preenchido, não usa o llama.cpp embutido.
    pub url_externa: Option<String>,
    /// Nome do modelo no servidor externo.
    pub modelo_externo: Option<String>,
    /// Versão do llama.cpp a baixar.
    pub versao_llama: String,
    /// Onde baixar o llama.cpp (releases do GitHub)
    pub url_llama: String,
    /// Onde baixar os modelos (Hugging Face)
    pub url_modelos: String,
    /// Modelos que você achou na busca do Hugging Face e adicionou (além da lista do Eng).
    pub modelos_hf: Vec<ModeloHf>,
    /// Usar o modelo e o motor que o outro produto (Eng Comercial ou Eng ERP) já baixou, em vez de
    /// baixar de novo (ADR 0040). Ligado por padrão.
    pub aproveitar_outros: bool,
}

/// Um arquivo GGUF do Hugging Face que você adicionou à lista de modelos.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default, TS)]
#[serde(default)]
pub struct ModeloHf {
    /// Repositório ("dono/nome").
    pub repo: String,
    /// Caminho do arquivo GGUF no repositório.
    pub arquivo: String,
    /// Tamanho do arquivo (conferido no Hugging Face ao adicionar).
    pub tamanho_bytes: u64,
}

impl Default for ConfigIa {
    fn default() -> Self {
        Self {
            modelo: None,
            backend: None,
            threads: 0,
            contexto: 8192,
            url_externa: None,
            modelo_externo: None,
            versao_llama: "b11669".into(),
            url_llama: "https://github.com/ggml-org/llama.cpp/releases/download".into(),
            url_modelos: "https://huggingface.co".into(),
            modelos_hf: Vec::new(),
            aproveitar_outros: true,
        }
    }
}

/// Base da Receita Federal (dados abertos do CNPJ) importada localmente.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigReceita {
    /// Espaço máximo que a base local pode ocupar no banco (GB).
    pub limite_disco_gb: f64,
    /// Endereço WebDAV dos dados abertos.
    pub url: String,
    /// Endereço de download (`{token}`, `{mes}` e `{arquivo}` são substituídos).
    pub url_download: String,
    /// Código de compartilhamento da pasta pública da Receita.
    pub token: String,
    /// Mês fixo ("2026-09"). Vazio = o mais recente.
    pub mes: Option<String>,
    /// Manter os .zip baixados (acelera importar outra UF no mesmo mês).
    pub manter_arquivos: bool,
    /// Arquivos baixados ao mesmo tempo (1 a 6).
    pub downloads_simultaneos: u32,
}

impl Default for ConfigReceita {
    fn default() -> Self {
        Self {
            limite_disco_gb: 20.0,
            url: "https://arquivos.receitafederal.gov.br/public.php/webdav/Dados/Cadastros/CNPJ"
                .into(),
            url_download: "https://arquivos.receitafederal.gov.br/public.php/dav/files/{token}/Dados/Cadastros/CNPJ/{mes}/{arquivo}".into(),
            token: "gn672Ad4CF8N6TK".into(),
            mes: None,
            manter_arquivos: false,
            downloads_simultaneos: 3,
        }
    }
}

/// Comportamento das campanhas e da pesquisa na internet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(default)]
pub struct ConfigCampanhas {
    /// Nota mínima (0–100) para gerar mensagens de contato.
    pub nota_minima: i32,
    /// Fila pausada (nenhuma campanha é processada).
    pub fila_pausada: bool,
    /// Usar navegador sem janela (Edge/Chrome). Desligado = só download simples das páginas.
    pub usar_navegador: bool,
    /// Caminho do navegador (vazio = procura Edge e Chrome).
    pub navegador: Option<String>,
    /// Segundos mínimos entre dois acessos ao mesmo site.
    pub intervalo_site_s: u64,
    /// Páginas lidas por site (início + sobre/serviços/contato).
    pub paginas_por_site: u32,
    /// Busca na web: modelo de URL com `{q}` (vazio = o buscador escolhido).
    pub url_busca: Option<String>,
    /// Buscador: "google" (padrão, lido da página no navegador; sem navegador cai no DuckDuckGo),
    /// "duckduckgo" ou "bing".
    pub buscador: String,
    /// Mostrar a janela do navegador enquanto pesquisa (vê a busca e resolve verificações).
    pub mostrar_navegador: bool,
    /// Quantos dos primeiros resultados da busca abrir, além do site da empresa (0 a 5).
    pub resultados_lidos: u32,
    /// Ler o Google Maps pela página (sem a API) durante a pesquisa.
    pub ler_maps: bool,
    /// Pesquisar na internet. Desligado = resumo só com os dados da Receita.
    pub pesquisar_web: bool,
    /// Ler o Instagram e o Facebook da empresa no Raio-X com a conta do escritório (o login é
    /// feito por você no perfil de navegador das redes). Desligado = só o link.
    pub redes_com_login: bool,
}

impl Default for ConfigCampanhas {
    fn default() -> Self {
        Self {
            nota_minima: 50,
            fila_pausada: false,
            usar_navegador: true,
            navegador: None,
            intervalo_site_s: 3,
            paginas_por_site: 3,
            url_busca: None,
            buscador: "google".into(),
            mostrar_navegador: false,
            resultados_lidos: 3,
            ler_maps: true,
            pesquisar_web: true,
            redes_com_login: false,
        }
    }
}

/// Pasta da configuração (`%APPDATA%\eng`)
pub fn pasta_config() -> PathBuf {
    eng_protocolo::pasta_config()
}

/// Caminho do arquivo de configuração (`eng.toml` no Comercial, `eng-erp.toml` no ERP)
pub fn caminho_config() -> PathBuf {
    if let Ok(p) = std::env::var("ENG_CONFIG") {
        return PathBuf::from(p);
    }
    pasta_config().join(eng_protocolo::identidade::atual().arquivo_config)
}

impl Config {
    /// Lê a configuração do disco (padrão se não existe ou não lê)
    pub fn carregar() -> Config {
        let caminho = caminho_config();
        match std::fs::read_to_string(&caminho) {
            Ok(txt) => toml::from_str(&txt).unwrap_or_else(|e| {
                tracing::warn!("eng.toml inválido ({e}); usando padrão");
                Config::default()
            }),
            Err(_) => Config::default(),
        }
    }

    /// Grava a configuração no disco.
    pub fn salvar(&self) -> Resultado<()> {
        let caminho = caminho_config();
        if let Some(pasta) = caminho.parent() {
            std::fs::create_dir_all(pasta)?;
        }
        let txt = toml::to_string_pretty(self).map_err(|e| Erro::Io(e.to_string()))?;
        std::fs::write(&caminho, txt)?;
        Ok(())
    }

    /// Pasta dos arquivos do escritório (cofre, projetos, backups)
    pub fn pasta_arquivos(&self) -> PathBuf {
        match &self.pasta_arquivos {
            Some(p) if !p.trim().is_empty() => PathBuf::from(p),
            _ => dirs::document_dir()
                .or_else(|| dirs::home_dir().map(|h| h.join("Documents")))
                .unwrap_or_else(|| PathBuf::from("."))
                .join(eng_protocolo::identidade::atual().pasta_dados),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// F24-R01: a chave do Portal da Transparência: em branco mantém, "-" apaga, curta recusa, não vai para a tela.
    #[test]
    fn f24_r01_chave_do_portal_da_transparencia() {
        let atual = ConfigValidacao {
            transparencia_chave: "a".repeat(32),
            ..Default::default()
        };
        let mantem = ConfigValidacao::default().conferir(&atual).unwrap();
        assert_eq!(mantem.transparencia_chave, "a".repeat(32));
        let apaga = ConfigValidacao {
            transparencia_chave: "-".into(),
            ..Default::default()
        }
        .conferir(&atual)
        .unwrap();
        assert_eq!(apaga.transparencia_chave, "");
        let curta = ConfigValidacao {
            transparencia_chave: "abc".into(),
            ..Default::default()
        };
        assert!(curta.conferir(&atual).is_err());
        let p = atual.publica();
        assert!(p.tem_transparencia && p.config.transparencia_chave.is_empty());
    }

    #[test]
    fn url_codifica_senha_com_caracteres_especiais() {
        let c = ConfigConexao {
            senha: "a@b:c/d".into(),
            ..Default::default()
        };
        assert_eq!(
            c.url(),
            "postgres://postgres:a%40b%3Ac%2Fd@127.0.0.1:5432/eng"
        );
    }

    #[test]
    fn configuracao_antiga_com_chaves_que_sairam_ainda_abre() {
        // eng.toml de versões anteriores pode ter `motor` e `legado_mysql`: são ignorados
        let txt = r#"
            motor = "postgres"
            embutido = true
            [legado_mysql]
            embutido = true
            [legado_mysql.conexao]
            host = "127.0.0.1"
            porta = 3307
            usuario = "root"
            senha = ""
            banco = "eng"
        "#;
        let c: Config = toml::from_str(txt).unwrap();
        assert!(c.embutido);
    }
}

// ===================================================================== conferência das preferências
// Cada parte da configuração confere (e normaliza) o que veio da tela antes de ser gravada. A IA e o
// e-mail conferem nos próprios módulos (`ia::conferir_config`, `email::conferir_config`), que sabem
// os modelos e o formato dos endereços.

impl ConfigReceita {
    /// Confere limite de disco, downloads simultâneos e o endereço da Receita.
    pub fn conferir(self) -> Resultado<Self> {
        if self.limite_disco_gb < 0.0 {
            return Err(Erro::validacao(
                "limite_disco_gb",
                "Limite não pode ser negativo",
            ));
        }
        if !(1..=6).contains(&self.downloads_simultaneos) {
            return Err(Erro::validacao(
                "downloads_simultaneos",
                "De 1 a 6 downloads ao mesmo tempo",
            ));
        }
        if self.url.trim().is_empty() || self.token.trim().is_empty() {
            return Err(Erro::validacao(
                "url",
                "Endereço e código da Receita são obrigatórios",
            ));
        }
        Ok(self)
    }
}

impl ConfigCampanhas {
    /// Confere a nota mínima (0 a 100).
    pub fn conferir(self) -> Resultado<Self> {
        if !(0..=100).contains(&self.nota_minima) {
            return Err(Erro::validacao("nota_minima", "Nota mínima entre 0 e 100"));
        }
        if !matches!(self.buscador.as_str(), "google" | "duckduckgo" | "bing") {
            return Err(Erro::validacao(
                "buscador",
                "Buscador: Google, DuckDuckGo ou Bing",
            ));
        }
        Ok(ConfigCampanhas {
            resultados_lidos: self.resultados_lidos.min(5),
            ..self
        })
    }
}

impl ConfigAgenda {
    /// Confere o limite diário e arruma as listas de dias (1 a 365, sem repetir, em ordem).
    pub fn conferir(mut self) -> Resultado<Self> {
        if self.limite_diario > 100 {
            return Err(Erro::validacao(
                "limite_diario",
                "Limite diário até 100 tarefas",
            ));
        }
        for l in [
            &mut self.followup_dias,
            &mut self.cobranca_dias,
            &mut self.renovacao_dias,
        ] {
            l.retain(|d| (1..=365).contains(d));
            l.sort_unstable();
            l.dedup();
        }
        Ok(self)
    }
}

impl ConfigVendas {
    /// Confere as taxas por força do motivo (0 a 100%), a amostra do piloto (5 a 500) e a margem
    /// mínima (0 a 90%).
    pub fn conferir(self) -> Resultado<Self> {
        if self
            .taxa_por_forca
            .iter()
            .any(|t| !(0.0..=100.0).contains(t))
        {
            return Err(Erro::validacao("taxa_por_forca", "Taxas entre 0% e 100%"));
        }
        if !(5..=500).contains(&self.amostra_piloto) {
            return Err(Erro::validacao("amostra_piloto", "Amostra entre 5 e 500"));
        }
        if !(0.0..=90.0).contains(&self.margem_minima_pct) {
            return Err(Erro::validacao(
                "margem_minima_pct",
                "Margem mínima entre 0% e 90%",
            ));
        }
        Ok(self)
    }
}

impl ConfigBackup {
    /// Exige ao menos um backup diário guardado.
    pub fn conferir(self) -> Resultado<Self> {
        if self.manter_diarios == 0 {
            return Err(Erro::validacao(
                "manter_diarios",
                "Mantenha ao menos 1 backup diário",
            ));
        }
        Ok(self)
    }
}

impl ConfigAtualizacao {
    /// Confere o endereço das atualizações (http ou https; vazio desliga).
    pub fn conferir(mut self) -> Resultado<Self> {
        self.url = self.url.trim().to_string();
        if !self.url.is_empty()
            && !self.url.starts_with("https://")
            && !self.url.starts_with("http://")
        {
            return Err(Erro::validacao("url", "Endereço deve começar com https://"));
        }
        Ok(self)
    }
}

impl ConfigValidacao {
    /// Confere a chave e os limites do Maps. Chave vazia mantém a atual; "-" apaga.
    pub fn conferir(mut self, atual: &ConfigValidacao) -> Resultado<Self> {
        self.maps_chave = self.maps_chave.trim().to_string();
        if self.maps_chave.is_empty() && !self.remover_chave() {
            self.maps_chave = atual.maps_chave.clone();
        }
        if self.maps_chave == "-" {
            self.maps_chave.clear();
        }
        if !self.maps_chave.is_empty() && !self.maps_configurado() {
            return Err(Erro::validacao("maps_chave", "Chave do Google muito curta"));
        }
        // F24-R01: a chave do Portal da Transparência segue a mesma regra (32 letras e números)
        self.transparencia_chave = match self.transparencia_chave.trim() {
            "" => atual.transparencia_chave.clone(),
            "-" => String::new(),
            k if k.len() < 20 => {
                return Err(Erro::validacao(
                    "transparencia_chave",
                    "Chave do Portal da Transparência muito curta",
                ))
            }
            k => k.to_string(),
        };
        if self.maps_limite_mes > 100_000 {
            return Err(Erro::validacao(
                "maps_limite_mes",
                "Limite até 100.000 por mês",
            ));
        }
        if !(2..=100).contains(&self.limite_compartilhado) {
            return Err(Erro::validacao(
                "limite_compartilhado",
                "Entre 2 e 100 empresas",
            ));
        }
        Ok(self)
    }
}

/// Preferências como a tela as mostra: a configuração inteira, sem a senha do e-mail e sem a
/// chave do Google.
#[derive(Debug, Clone, Serialize, TS)]
pub struct Preferencias {
    /// IA local
    pub ia: ConfigIa,
    /// base da Receita
    pub receita: ConfigReceita,
    /// campanhas e fila
    pub campanhas: ConfigCampanhas,
    /// agenda e lembretes
    pub agenda: ConfigAgenda,
    /// vendas (taxas, pilotos)
    pub vendas: ConfigVendas,
    /// backup
    pub backup: ConfigBackup,
    /// atualizações
    pub atualizacao: ConfigAtualizacao,
    /// e-mail, sem a senha
    pub email: EmailPublico,
    /// validação de contatos, sem a chave
    pub validacao: ValidacaoPublica,
}

impl Config {
    /// As preferências para a tela.
    pub fn preferencias(&self) -> Preferencias {
        Preferencias {
            ia: self.ia.clone(),
            receita: self.receita.clone(),
            campanhas: self.campanhas.clone(),
            agenda: self.agenda.clone(),
            vendas: self.vendas.clone(),
            backup: self.backup.clone(),
            atualizacao: self.atualizacao.clone(),
            email: self.email.publico(),
            validacao: self.validacao.publica(),
        }
    }
}
