//! Modelo do CRM: atividades, oportunidades, estágios do funil e as regras sem banco.

use chrono::{NaiveDate, NaiveDateTime};
use eng_plataforma::erro::{Erro, Resultado};
use eng_plataforma::Estado;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

// ==================================================================== atividades

enum_texto!(
    /// Tipo de interação registrada na timeline.
    TipoAtividade {
        Ligacao => "ligacao",
        Whatsapp => "whatsapp",
        Email => "email",
        Visita => "visita",
        Reuniao => "reuniao",
        Tarefa => "tarefa",
        Nota => "nota",
    }
);

/// Uma atividade na história da empresa (ligação, visita, nota…).
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
pub struct Atividade {
    /// Identificador no banco.
    pub id: i64,
    /// Empresa (id).
    pub empresa_id: i64,
    /// Nome da empresa (para mostrar).
    pub empresa_nome: Option<String>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Código da oportunidade (para mostrar).
    pub oportunidade_codigo: Option<String>,
    /// Projeto (id).
    pub projeto_id: Option<i64>,
    /// Código do projeto (para mostrar).
    pub projeto_codigo: Option<String>,
    /// Ligação, e-mail, WhatsApp, visita, reunião ou nota.
    #[ts(as = "TipoAtividade")]
    pub tipo: String,
    /// O que aconteceu.
    pub descricao: String,
    /// Quando.
    pub data: NaiveDateTime,
    /// Já aconteceu (ou ainda está marcada)
    pub concluida: bool,
}

/// O que a tela manda para registrar uma atividade.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct NovaAtividade {
    /// Empresa (id).
    #[ts(optional = nullable, as = "Option<i64>")]
    pub empresa_id: i64,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Projeto (id).
    pub projeto_id: Option<i64>,
    /// Ligação, e-mail, WhatsApp, visita, reunião ou nota (padrão: nota)
    pub tipo: Option<TipoAtividade>,
    /// O que aconteceu.
    #[ts(optional = nullable, as = "Option<String>")]
    pub descricao: String,
    /// Padrão: agora.
    pub data: Option<NaiveDateTime>,
    /// `false` = atividade agendada (follow-up). Padrão: `true`.
    pub concluida: Option<bool>,
    /// Data do próximo follow-up da oportunidade (opcional).
    pub proxima_atividade_em: Option<NaiveDate>,
}

impl NovaAtividade {
    /// A data do próximo contato da oportunidade: a informada, ou a da própria atividade quando ela é
    /// um agendamento (não concluída).
    pub fn proxima_da_oportunidade(
        &self,
        data: NaiveDateTime,
        concluida: bool,
    ) -> Option<NaiveDate> {
        match (self.proxima_atividade_em, concluida) {
            (Some(d), _) => Some(d),
            (None, false) => Some(data.date()),
            _ => None,
        }
    }
}

/// Filtro da lista de atividades.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroAtividade {
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Oportunidade (id).
    pub oportunidade_id: Option<i64>,
    /// Projeto (id).
    pub projeto_id: Option<i64>,
    /// Só agendadas não concluídas até esta data (inclusive).
    pub pendentes_ate: Option<NaiveDate>,
    /// Máximo de linhas.
    pub limite: Option<i64>,
}

// ==================================================================== oportunidades

enum_texto!(
    /// Estágio da oportunidade no funil.
    Estagio {
        Prospeccao => "prospeccao",
        Qualificacao => "qualificacao",
        VisitaTecnica => "visita_tecnica",
        Proposta => "proposta",
        Negociacao => "negociacao",
        Ganha => "ganha",
        Perdida => "perdida",
    }
);

/// Oportunidade aberta vai para qualquer estágio; fechada (ganha ou perdida) só volta a um aberto
/// (reabrir). O motivo da perda é conferido em `op_transicao`.
impl Estado for Estagio {
    fn pode_ir_para(&self, para: Self) -> bool {
        self.aberto() || para.aberto()
    }
}

impl Estagio {
    /// Ainda no funil (nem ganha nem perdida).
    pub fn aberto(&self) -> bool {
        !matches!(self, Estagio::Ganha | Estagio::Perdida)
    }

    /// A posição da coluna no funil.
    pub fn ordem(&self) -> u8 {
        match self {
            Estagio::Prospeccao => 0,
            Estagio::Qualificacao => 1,
            Estagio::VisitaTecnica => 2,
            Estagio::Proposta => 3,
            Estagio::Negociacao => 4,
            Estagio::Ganha => 5,
            Estagio::Perdida => 6,
        }
    }

    /// Probabilidade (%) com a nota da qualificação (0 a 100): cada estágio tem uma faixa e a nota
    /// põe a oportunidade dentro dela (sem ficha, a probabilidade padrão do estágio). Uma
    /// oportunidade bem qualificada ainda em prospecção chega a 30%; mal qualificada em negociação
    /// cai a 50%.
    pub fn probabilidade_com_nota(&self, nota: Option<i32>) -> Decimal {
        let Some(n) = nota else {
            return self.probabilidade();
        };
        let (min, max) = match self {
            Estagio::Prospeccao => (5, 30),
            Estagio::Qualificacao => (10, 45),
            Estagio::VisitaTecnica => (20, 55),
            Estagio::Proposta => (30, 70),
            Estagio::Negociacao => (50, 90),
            Estagio::Ganha => return Decimal::from(100),
            Estagio::Perdida => return Decimal::ZERO,
        };
        let n = n.clamp(0, 100);
        Decimal::from(min * 100 + (max - min) * n) / Decimal::from(100)
    }

    /// Probabilidade padrão (%) usada no valor ponderado do funil.
    pub fn probabilidade(&self) -> Decimal {
        Decimal::from(match self {
            Estagio::Prospeccao => 10,
            Estagio::Qualificacao => 25,
            Estagio::VisitaTecnica => 35,
            Estagio::Proposta => 50,
            Estagio::Negociacao => 75,
            Estagio::Ganha => 100,
            Estagio::Perdida => 0,
        })
    }
}

enum_texto!(
    /// Motivo obrigatório ao perder uma oportunidade.
    MotivoPerda {
        Preco => "preco",
        Prazo => "prazo",
        Concorrente => "concorrente",
        Desistencia => "desistencia",
        SemRetorno => "sem_retorno",
        Outro => "outro",
    }
);

enum_texto!(
    /// De onde veio a oportunidade (obrigatório: é o que mostra qual canal vende).
    OrigemComercial {
        Campanha => "campanha",
        Indicacao => "indicacao",
        Parceiro => "parceiro",
        Procura => "procura",
        ClienteAntigo => "cliente_antigo",
        Renovacao => "renovacao",
        Recorrente => "recorrente",
        Licitacao => "licitacao",
        /// Uma obra nova do Cadastro Nacional de Obras da Receita (fase 9, F9-R04).
        ObraCno => "obra_cno",
        Outro => "outro",
    }
);

impl OrigemComercial {
    /// O nome para mostrar.
    pub fn rotulo(&self) -> &'static str {
        match self {
            OrigemComercial::Campanha => "Campanha",
            OrigemComercial::Indicacao => "Indicação",
            OrigemComercial::Parceiro => "Parceiro",
            OrigemComercial::Procura => "Cliente procurou",
            OrigemComercial::ClienteAntigo => "Cliente antigo",
            OrigemComercial::Renovacao => "Renovação",
            OrigemComercial::Recorrente => "Contrato recorrente",
            OrigemComercial::Licitacao => "Licitação",
            OrigemComercial::ObraCno => "Obra nova (CNO)",
            OrigemComercial::Outro => "Outro",
        }
    }
}

/// Uma oportunidade no funil de vendas.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
pub struct Oportunidade {
    /// Identificador no banco.
    pub id: i64,
    /// Código legível (o que aparece nas telas e documentos).
    pub codigo: String,
    /// Empresa (id).
    pub empresa_id: i64,
    /// Nome da empresa (para mostrar).
    pub empresa_nome: Option<String>,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Nome do serviço (para mostrar).
    pub servico_nome: Option<String>,
    /// Título da oportunidade.
    pub titulo: String,
    /// Como o cliente chegou (indicação, site, campanha, prospecção…)
    #[ts(as = "Option<OrigemComercial>")]
    pub origem_comercial: Option<String>,
    /// Detalhe da origem (quem indicou, qual campanha)
    pub origem_detalhe: Option<String>,
    /// Campanha (id).
    pub campanha_id: Option<i64>,
    /// Hipótese (id).
    pub hipotese_id: Option<i64>,
    /// Parceiro que indicou (id).
    pub parceiro_id: Option<i64>,
    /// Nome do parceiro que indicou.
    pub parceiro_nome: Option<String>,
    /// Valor estimado do negócio.
    #[ts(type = "string")]
    pub valor_estimado: Decimal,
    /// Estágio no funil.
    #[ts(as = "Estagio")]
    pub estagio: String,
    /// Probabilidade de fechar (%)
    #[ts(type = "string")]
    pub probabilidade: Decimal,
    /// Por que foi perdida.
    pub motivo_perda: Option<String>,
    /// Data da próxima atividade combinada.
    pub proxima_atividade_em: Option<NaiveDate>,
    /// O próximo passo: a descrição da atividade aberta mais próxima (2.43, F4-R07: vai no cartão do
    /// funil). Só leitura; vazio quando não há atividade aberta ou quando a consulta não traz a coluna.
    #[sqlx(default)]
    #[serde(default)]
    pub proximo_passo: Option<String>,
    /// Quando foi ganha ou perdida.
    pub fechada_em: Option<NaiveDateTime>,
    /// Quando foi criado.
    pub criado_em: NaiveDateTime,
}

/// O que a tela manda para criar ou editar uma oportunidade.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct DadosOportunidade {
    /// Empresa (id).
    #[ts(optional = nullable, as = "Option<i64>")]
    pub empresa_id: i64,
    /// Título da oportunidade.
    #[ts(optional = nullable, as = "Option<String>")]
    pub titulo: String,
    /// Serviço do catálogo (id).
    pub servico_id: Option<i64>,
    /// Valor estimado do negócio.
    #[ts(as = "Option<eng_plataforma::comando::Numero>")]
    pub valor_estimado: Option<Decimal>,
    /// Só na criação; depois use `op_mover`.
    pub estagio: Option<Estagio>,
    /// Data da próxima atividade combinada.
    pub proxima_atividade_em: Option<NaiveDate>,
    /// Obrigatória na criação.
    pub origem_comercial: Option<OrigemComercial>,
    /// Quem indicou, qual parceiro, etc.
    pub origem_detalhe: Option<String>,
    /// Campanha (id).
    pub campanha_id: Option<i64>,
    /// Hipótese (id).
    pub hipotese_id: Option<i64>,
    /// Parceiro que indicou (vazio na edição mantém o atual).
    pub parceiro_id: Option<i64>,
}

impl DadosOportunidade {
    /// O valor estimado (padrão zero; nunca negativo).
    pub fn valor(&self) -> Resultado<Decimal> {
        let valor = self.valor_estimado.unwrap_or_default();
        if valor < Decimal::ZERO {
            return Err(Erro::validacao(
                "valor_estimado",
                "Valor não pode ser negativo",
            ));
        }
        Ok(valor)
    }

    /// O estágio de partida (padrão: prospecção), sempre aberto.
    pub fn estagio_inicial(&self) -> Resultado<Estagio> {
        let estagio = self.estagio.unwrap_or(Estagio::Prospeccao);
        if !estagio.aberto() {
            return Err(Erro::validacao(
                "estagio",
                "Oportunidade nova deve começar num estágio aberto",
            ));
        }
        Ok(estagio)
    }

    /// A origem, obrigatória na criação.
    pub fn origem_obrigatoria(&self) -> Resultado<OrigemComercial> {
        self.origem_comercial.ok_or_else(|| {
            Erro::validacao(
                "origem_comercial",
                "Informe de onde veio a oportunidade (campanha, indicação, cliente procurou…)",
            )
        })
    }
}

/// Filtro da lista de oportunidades.
#[derive(Debug, Clone, Deserialize, Default, TS)]
#[ts(optional_fields = nullable)]
#[serde(default)]
pub struct FiltroOportunidade {
    /// Empresa (id).
    pub empresa_id: Option<i64>,
    /// Só as indicadas por este parceiro.
    pub parceiro_id: Option<i64>,
    /// Só as oportunidades neste estágio.
    pub estagio: Option<Estagio>,
    /// Só as em aberto (nem ganhas nem perdidas)
    #[ts(optional = nullable, as = "Option<bool>")]
    pub abertas: bool,
    /// Busca no título, código ou cliente.
    pub texto: Option<String>,
    /// Máximo de linhas.
    pub limite: Option<i64>,
}

/// Uma coluna do funil: o estágio, quantas oportunidades, o total e o total ponderado.
#[derive(Debug, Serialize, TS)]
pub struct ColunaFunil {
    /// O estágio.
    pub estagio: Estagio,
    /// Quantas oportunidades.
    pub quantidade: usize,
    /// Soma dos valores estimados.
    #[ts(type = "string")]
    pub total: Decimal,
    /// Soma dos valores pela probabilidade.
    #[ts(type = "string")]
    pub ponderado: Decimal,
    /// As oportunidades do estágio.
    pub itens: Vec<Oportunidade>,
}

/// Monta as colunas do funil (uma por estágio, na ordem) com as oportunidades dadas.
pub fn montar_funil(itens: Vec<Oportunidade>) -> Resultado<Vec<ColunaFunil>> {
    let mut colunas: Vec<ColunaFunil> = Estagio::TODOS
        .iter()
        .map(|e| ColunaFunil {
            estagio: *e,
            quantidade: 0,
            total: Decimal::ZERO,
            ponderado: Decimal::ZERO,
            itens: vec![],
        })
        .collect();
    for o in itens {
        let e = Estagio::de_texto(&o.estagio)?;
        let c = &mut colunas[e.ordem() as usize];
        c.quantidade += 1;
        c.total += o.valor_estimado;
        c.ponderado += eng_plataforma::dinheiro::arredondar(
            o.valor_estimado * o.probabilidade / Decimal::from(100),
        );
        c.itens.push(o);
    }
    Ok(colunas)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn probabilidade_pela_nota_da_qualificacao() {
        let p = |e: Estagio, n| e.probabilidade_com_nota(n);
        assert_eq!(p(Estagio::Prospeccao, None), Decimal::from(10));
        assert_eq!(p(Estagio::Prospeccao, Some(75)), Decimal::new(2375, 2));
        assert_eq!(p(Estagio::Negociacao, Some(0)), Decimal::from(50));
        assert_eq!(p(Estagio::Negociacao, Some(100)), Decimal::from(90));
        assert_eq!(p(Estagio::Ganha, Some(0)), Decimal::from(100));
        assert_eq!(p(Estagio::Perdida, Some(100)), Decimal::ZERO);
    }
}
