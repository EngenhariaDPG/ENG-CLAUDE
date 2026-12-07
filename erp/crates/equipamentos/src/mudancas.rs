//! O que o Eng Campo criou ou mudou na rua, sem o computador (F8-R11, F8-R12 e F8-R14), e as regras da
//! importação revisada pelo RT (F8-R13). Sem banco: só o formato e as regras.
//!
//! **Ids provisórios.** Uma coisa nova do celular (cliente, obra, equipamento) tem um id negativo, sorteado no
//! celular. Uma [`Referencia`] positiva é um id do ERP; negativa é a coisa nova de uma mudança "nova" que ainda
//! espera a importação. Quando a mudança nova é aceita, o ERP troca o negativo pelo id gravado.
//!
//! **Dependências.** Uma mudança só pode ser aceita depois das que ela cita (a obra nova antes da ida para
//! ela) e das mudanças anteriores do mesmo equipamento (a ida antes da inspeção na obra nova). Recusar uma
//! mudança recusa junto as que dependem dela.

use crate::inspecao::NovaInspecao;
use crate::modelo::DadosObra;
use crate::periodicidade::Periodicidade;
use chrono::{NaiveDate, NaiveDateTime};
use eng_erp_inspecao_base::modelos_prontos;
use eng_plataforma::erro::{Erro, Resultado};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Um id do ERP (positivo) ou o id provisório de uma coisa nova do celular (negativo).
pub type Referencia = i64;

/// O equipamento novo como o celular manda (os campos próprios do tipo ficam para o ERP).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct EquipamentoDoCelular {
    /// O dono (a locadora): um cliente do ERP ou um cliente novo do celular.
    pub cliente: Referencia,
    /// O tipo (só os tipos do ERP).
    pub tipo_id: i64,
    /// Como o RT chama o equipamento ("Elevador 3").
    pub identificacao: String,
    /// Fabricante.
    pub fabricante: Option<String>,
    /// Modelo.
    pub modelo: Option<String>,
    /// Número de série.
    pub numero_serie: Option<String>,
    /// Capacidade.
    pub capacidade: Option<String>,
    /// Observações.
    pub observacoes: Option<String>,
    /// O modelo pronto (fase 13, F13-R03), quando o tipo é um dos modelos prontos do celular (`tipo_id`
    /// negativo): o ERP usa o tipo que já tem esse modelo, ou cria o modelo e o tipo.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub modelo_pronto: Option<String>,
}

/// A correção da ficha do equipamento no celular (F8-R12 passo 4): troca só estes campos.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct CorrecaoEquipamento {
    /// Como o RT chama o equipamento.
    pub identificacao: String,
    /// Fabricante.
    pub fabricante: Option<String>,
    /// Modelo.
    pub modelo: Option<String>,
    /// Número de série.
    pub numero_serie: Option<String>,
    /// Capacidade.
    pub capacidade: Option<String>,
    /// Observações.
    pub observacoes: Option<String>,
}

/// Um arquivo anexado no celular (F8-R14 passo 5); o conteúdo já subiu para o cofre (`POST /campo/arquivo`).
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ArquivoDoCelular {
    /// O tipo do documento ("art", "manual", "livro", "foto" ou um nome escrito).
    pub tipo: String,
    /// O título.
    pub titulo: String,
    /// O nome original do arquivo.
    pub nome_arquivo: String,
    /// O SHA-256 no cofre.
    pub sha256: String,
    /// A extensão no cofre.
    pub extensao: String,
}

/// Uma mudança feita no celular. No JSON: `{"tipo": "obra_nova", "dados": {…}}`.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
#[serde(tag = "tipo", content = "dados", rename_all = "snake_case")]
#[ts(rename = "MudancaCampo")]
pub enum Mudanca {
    /// Um cliente novo, só com o nome (o dono de um equipamento novo).
    ClienteNovo {
        /// O id provisório (negativo).
        local_id: i64,
        /// O nome que o RT digitou.
        nome: String,
    },
    /// Uma obra nova.
    ObraNova {
        /// O id provisório (negativo).
        local_id: i64,
        /// A ficha da obra.
        obra: DadosObra,
    },
    /// Um equipamento novo.
    EquipamentoNovo {
        /// O id provisório (negativo).
        local_id: i64,
        /// A ficha do equipamento.
        equipamento: EquipamentoDoCelular,
    },
    /// O equipamento vai para uma obra, com a liberação inicial (a obra anterior fecha na entrada).
    Ida {
        /// O equipamento.
        equipamento: Referencia,
        /// A obra.
        obra: Referencia,
        /// A liberação inicial: a periodicidade conta daqui.
        liberacao_inicial: NaiveDate,
        /// A entrada na obra (vazia = a liberação inicial).
        #[ts(optional = nullable)]
        entrada: Option<NaiveDate>,
        /// A periodicidade (vazia = a do tipo).
        #[ts(optional = nullable)]
        periodicidade: Option<Periodicidade>,
    },
    /// O equipamento saiu da obra.
    Saida {
        /// O equipamento.
        equipamento: Referencia,
        /// O dia da saída.
        saida: NaiveDate,
    },
    /// A ficha da obra corrigida.
    ObraEditada {
        /// A obra.
        obra: Referencia,
        /// A ficha nova inteira.
        dados: DadosObra,
    },
    /// A ficha do equipamento corrigida.
    EquipamentoEditado {
        /// O equipamento.
        equipamento: Referencia,
        /// Os campos corrigidos.
        dados: CorrecaoEquipamento,
    },
    /// Um arquivo anexado ao equipamento.
    Arquivo {
        /// O equipamento.
        equipamento: Referencia,
        /// O arquivo.
        arquivo: ArquivoDoCelular,
    },
    /// A inspeção de um equipamento novo ou com uma mudança que espera (gravada quando ela é aceita).
    Inspecao {
        /// O equipamento (o `equipamento_id` da inspeção é trocado por este, já resolvido).
        equipamento: Referencia,
        /// A inspeção.
        inspecao: NovaInspecao,
    },
}

/// Uma mudança como chega do celular.
#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct MudancaRecebida {
    /// O identificador que o celular deu (a mesma mudança entra uma vez só).
    pub uuid: String,
    /// Quando o RT fez a mudança.
    pub feita_em: NaiveDateTime,
    /// A mudança.
    pub mudanca: Mudanca,
}

impl Mudanca {
    /// O nome do tipo, como a coluna `tipo` guarda.
    pub fn tipo(&self) -> &'static str {
        match self {
            Mudanca::ClienteNovo { .. } => "cliente_novo",
            Mudanca::ObraNova { .. } => "obra_nova",
            Mudanca::EquipamentoNovo { .. } => "equipamento_novo",
            Mudanca::Ida { .. } => "ida",
            Mudanca::Saida { .. } => "saida",
            Mudanca::ObraEditada { .. } => "obra_editada",
            Mudanca::EquipamentoEditado { .. } => "equipamento_editado",
            Mudanca::Arquivo { .. } => "arquivo",
            Mudanca::Inspecao { .. } => "inspecao",
        }
    }

    /// A ordem do "Aceitar tudo" (F8-R13 passo 7): clientes, obras, equipamentos, idas, saídas, correções,
    /// arquivos e inspeções.
    pub fn ordem(&self) -> u8 {
        match self {
            Mudanca::ClienteNovo { .. } => 1,
            Mudanca::ObraNova { .. } => 2,
            Mudanca::EquipamentoNovo { .. } => 3,
            Mudanca::Ida { .. } => 4,
            Mudanca::Saida { .. } => 5,
            Mudanca::ObraEditada { .. } | Mudanca::EquipamentoEditado { .. } => 6,
            Mudanca::Arquivo { .. } => 7,
            Mudanca::Inspecao { .. } => 8,
        }
    }

    /// O id provisório da coisa nova (só nas mudanças "nova").
    pub fn local_id(&self) -> Option<i64> {
        match self {
            Mudanca::ClienteNovo { local_id, .. }
            | Mudanca::ObraNova { local_id, .. }
            | Mudanca::EquipamentoNovo { local_id, .. } => Some(*local_id),
            _ => None,
        }
    }

    /// O equipamento que a mudança toca (o novo, pelo id provisório; os outros pela referência).
    pub fn equipamento(&self) -> Option<Referencia> {
        match self {
            Mudanca::EquipamentoNovo { local_id, .. } => Some(*local_id),
            Mudanca::Ida { equipamento, .. }
            | Mudanca::Saida { equipamento, .. }
            | Mudanca::EquipamentoEditado { equipamento, .. }
            | Mudanca::Arquivo { equipamento, .. }
            | Mudanca::Inspecao { equipamento, .. } => Some(*equipamento),
            _ => None,
        }
    }

    /// As referências a coisas novas do celular (negativas) que precisam ser aceitas antes.
    pub fn provisorias(&self) -> Vec<i64> {
        let mut r = match self {
            Mudanca::EquipamentoNovo { equipamento, .. } => vec![equipamento.cliente],
            Mudanca::Ida {
                equipamento, obra, ..
            } => vec![*equipamento, *obra],
            Mudanca::ObraEditada { obra, .. } => vec![*obra],
            Mudanca::ClienteNovo { .. } | Mudanca::ObraNova { .. } => vec![],
            _ => self.equipamento().into_iter().collect(),
        };
        r.retain(|x| *x < 0);
        r
    }

    /// A mudança é "nova" (cria uma ficha e aceita o "É o mesmo que").
    pub fn e_nova(&self) -> bool {
        self.local_id().is_some()
    }

    /// Confere o que veio do celular antes de guardar.
    pub fn conferir(&self) -> Resultado<()> {
        if let Some(l) = self.local_id() {
            if l >= 0 {
                return Err(Erro::validacao(
                    "local_id",
                    "O id provisório do celular é negativo",
                ));
            }
        }
        let vazio = |t: &str| t.trim().is_empty();
        match self {
            Mudanca::ClienteNovo { nome, .. } if vazio(nome) => {
                Err(Erro::validacao("nome", "Diga o nome do cliente"))
            }
            Mudanca::ObraNova { obra, .. } if vazio(&obra.nome) => {
                Err(Erro::validacao("nome", "Diga o nome da obra"))
            }
            Mudanca::EquipamentoNovo { equipamento, .. } if vazio(&equipamento.identificacao) => {
                Err(Erro::validacao(
                    "identificacao",
                    "Diga como o equipamento se chama",
                ))
            }
            // F13-R03: o tipo do celular (id não positivo) só vale com um modelo pronto conhecido
            Mudanca::EquipamentoNovo { equipamento: e, .. }
                if e.tipo_id <= 0
                    && e.modelo_pronto
                        .as_deref()
                        .and_then(modelos_prontos::pela_chave)
                        .is_none() =>
            {
                Err(Erro::validacao(
                    "tipo_id",
                    "O tipo do equipamento não é do ERP nem um modelo pronto",
                ))
            }
            Mudanca::Arquivo { arquivo, .. } if arquivo.sha256.len() != 64 => Err(Erro::validacao(
                "arquivo",
                "O arquivo não chegou ao ERP: sincronize de novo",
            )),
            _ => Ok(()),
        }
    }

    /// O texto da lista "Vindos do celular".
    pub fn descricao(&self) -> String {
        match self {
            Mudanca::ClienteNovo { nome, .. } => format!("Cliente novo: {nome}"),
            Mudanca::ObraNova { obra, .. } => format!("Obra nova: {}", obra.nome),
            Mudanca::EquipamentoNovo { equipamento: e, .. } => {
                let serie = e
                    .numero_serie
                    .as_deref()
                    .map(|s| format!(" (série {s})"))
                    .unwrap_or_default();
                format!("Equipamento novo: {}{serie}", e.identificacao)
            }
            Mudanca::Ida {
                liberacao_inicial, ..
            } => {
                format!(
                    "Ida para a obra, liberação inicial em {}",
                    liberacao_inicial.format("%d/%m/%Y")
                )
            }
            Mudanca::Saida { saida, .. } => {
                format!("Saída da obra em {}", saida.format("%d/%m/%Y"))
            }
            Mudanca::ObraEditada { dados, .. } => format!("Correção da obra {}", dados.nome),
            Mudanca::EquipamentoEditado { dados, .. } => {
                format!("Correção do equipamento {}", dados.identificacao)
            }
            Mudanca::Arquivo { arquivo, .. } => {
                format!("Arquivo: {} ({})", arquivo.titulo, arquivo.nome_arquivo)
            }
            Mudanca::Inspecao { inspecao, .. } => {
                format!("Inspeção de {}", inspecao.data.format("%d/%m/%Y"))
            }
        }
    }
}

/// Uma mudança guardada, para as regras de dependência (o id, a mudança).
pub struct Guardada<'a> {
    /// O id da linha.
    pub id: i64,
    /// A mudança.
    pub mudanca: &'a Mudanca,
}

/// As mudanças em espera que precisam ser aceitas antes de `m` (F8-R13): a mudança nova de cada referência
/// provisória e as mudanças anteriores (id menor) do mesmo equipamento. `espera` é a lista das que esperam.
pub fn dependencias(m: &Guardada<'_>, espera: &[Guardada<'_>]) -> Vec<i64> {
    let provisorias = m.mudanca.provisorias();
    let equipamento = m.mudanca.equipamento().filter(|_| !m.mudanca.e_nova());
    let mut d: Vec<i64> = espera
        .iter()
        .filter(|o| o.id != m.id)
        .filter(|o| {
            let nova_citada = o
                .mudanca
                .local_id()
                .is_some_and(|l| provisorias.contains(&l));
            let antes_no_mesmo =
                o.id < m.id && equipamento.is_some() && o.mudanca.equipamento() == equipamento;
            nova_citada || antes_no_mesmo
        })
        .map(|o| o.id)
        .collect();
    d.sort_unstable();
    d
}

/// As mudanças em espera que caem junto com a recusa de `id` (as que dependem dela, direta ou indiretamente).
pub fn recusadas_junto(id: i64, espera: &[Guardada<'_>]) -> Vec<i64> {
    let mut caem = vec![id];
    loop {
        let novas: Vec<i64> = espera
            .iter()
            .filter(|o| !caem.contains(&o.id))
            .filter(|o| dependencias(o, espera).iter().any(|d| caem.contains(d)))
            .map(|o| o.id)
            .collect();
        if novas.is_empty() {
            break;
        }
        caem.extend(novas);
    }
    caem.sort_unstable();
    caem
}

#[cfg(test)]
#[path = "mudancas_testes.rs"]
mod testes;
