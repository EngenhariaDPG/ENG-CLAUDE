//! O relatório de inspeção em PDF, um por equipamento (F8-R06, F11-R03): o que ele mostra ([`DadosRelatorio`]) e a
//! geração. Sem banco: quem chama (o ERP ou o celular) junta os dados, as fotos, as imagens e as assinaturas. O
//! desenho segue os blocos do modelo de checklist ([`super::layout::Layout`], em [`super::blocos`]); sem modelo, o
//! relatório de sempre ([`super::layout::Layout::padrao`]).
//!
//! Fase 18: cada pergunta e cada pendência têm o responsável (o dono do equipamento ou a obra). O resumo separa as
//! duas listas (F18-R03), e [`DadosRelatorio::so_da_obra`] faz o relatório da obra só com a parte dela (F18-R04).

use super::layout::Layout;
use super::Cor;
use crate::checklist::Responsavel;
use crate::inspecao::Resposta;
use crate::laudo::Conclusao;
use chrono::NaiveDate;
use eng_plataforma::erro::Resultado;

/// As cores das respostas (iguais em todo relatório, qualquer que seja a cor do modelo).
pub(super) const VERDE: Cor = Cor::hex(0x2f9e6e);
/// Não conforme.
pub(super) const VERMELHO: Cor = Cor::hex(0xd64545);
/// Não se aplica, informado, sem resposta.
pub(super) const CINZA: Cor = Cor::hex(0x6b7280);

/// Um item do checklist no relatório.
#[derive(Debug, Clone, Default)]
pub struct ItemDoRelatorio {
    /// O que foi verificado.
    pub texto: String,
    /// A resposta (vazia = sem resposta).
    pub resposta: Option<Resposta>,
    /// A seção do modelo (F11-R01).
    pub secao: Option<String>,
    /// A referência da norma.
    pub referencia: Option<String>,
    /// O valor escrito, já pronto para ler ("232 V (de 200 a 240 V)", "Sim", "Centrífugo").
    pub valor: Option<String>,
    /// A observação.
    pub observacao: Option<String>,
    /// As fotos (JPEG ou PNG).
    pub fotos: Vec<Vec<u8>>,
    /// De quem é a pendência desta pergunta, se ela não for conforme (F18-R01).
    pub responsavel: Responsavel,
}

/// Uma pendência no relatório.
#[derive(Debug, Clone, Default)]
pub struct PendenciaDoRelatorio {
    /// O que está errado.
    pub texto: String,
    /// Quando abriu.
    pub aberta_em: Option<NaiveDate>,
    /// A observação desta inspeção.
    pub observacao: Option<String>,
    /// As fotos desta inspeção.
    pub fotos: Vec<Vec<u8>>,
    /// Quem resolve (F18-R01).
    pub responsavel: Responsavel,
}

/// Tudo o que o relatório mostra.
#[derive(Debug, Clone, Default)]
pub struct DadosRelatorio {
    /// O título (dos ajustes).
    pub titulo: String,
    /// O texto do rodapé (dos ajustes).
    pub rodape: Option<String>,
    /// O logotipo (JPEG ou PNG).
    pub logo: Option<Vec<u8>>,
    /// Quem faz a inspeção (a empresa do RT).
    pub empresa: String,
    /// As linhas da ficha, na ordem: ("Locadora", "…"), ("Obra", "…")…
    pub ficha: Vec<(String, String)>,
    /// Os itens do checklist.
    pub itens: Vec<ItemDoRelatorio>,
    /// As pendências que abriram nesta inspeção.
    pub novas: Vec<PendenciaDoRelatorio>,
    /// As corrigidas nesta inspeção.
    pub corrigidas: Vec<PendenciaDoRelatorio>,
    /// As que continuam.
    pub continuam: Vec<PendenciaDoRelatorio>,
    /// Observações gerais.
    pub observacoes: Option<String>,
    /// Os dados pela chave (o bloco de dados e as variáveis `{chave}` dos textos; F11-R03).
    pub valores: Vec<Valor>,
    /// As imagens pela origem: "logo_cliente", "biblioteca:ID" (o "logo_empresa" é o `logo`; F11-R04).
    pub imagens: Vec<(String, Vec<u8>)>,
    /// As assinaturas (F11-R05).
    pub assinaturas: Vec<AssinaturaDoRelatorio>,
    /// A conclusão do laudo (fase 12; vazio no relatório da inspeção).
    pub conclusao: Option<ConclusaoDoRelatorio>,
    /// O nome do dono do equipamento (o cliente, "JF Locações"), para os títulos das pendências (F18-R03).
    pub dono: Option<String>,
}

impl DadosRelatorio {
    /// O nome de quem resolve, como sai no PDF: o nome do dono do equipamento ou "Obra".
    pub fn nome_do_responsavel(&self, r: Responsavel) -> String {
        match r {
            Responsavel::Dono => self
                .dono
                .clone()
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| "Dono do equipamento".into()),
            Responsavel::Obra => "Obra".into(),
        }
    }

    /// O relatório da obra com só a parte dela (F18-R04): as perguntas e as pendências que a obra resolve. O resto
    /// (a ficha, as observações, as assinaturas) fica igual; o título diz que é a parte da obra.
    pub fn so_da_obra(&self) -> DadosRelatorio {
        let da_obra = |l: &[PendenciaDoRelatorio]| -> Vec<PendenciaDoRelatorio> {
            l.iter()
                .filter(|p| p.responsavel == Responsavel::Obra)
                .cloned()
                .collect()
        };
        DadosRelatorio {
            titulo: format!("{} — parte da obra", self.titulo),
            itens: self
                .itens
                .iter()
                .filter(|i| i.responsavel == Responsavel::Obra)
                .cloned()
                .collect(),
            novas: da_obra(&self.novas),
            corrigidas: da_obra(&self.corrigidas),
            continuam: da_obra(&self.continuam),
            ..self.clone()
        }
    }
}

/// A conclusão do laudo no PDF.
#[derive(Debug, Clone)]
pub struct ConclusaoDoRelatorio {
    /// A situação.
    pub situacao: Conclusao,
    /// O parecer.
    pub parecer: String,
    /// As recomendações, na ordem.
    pub recomendacoes: Vec<String>,
}

/// Um dado da inspeção pela chave (`equipamento`, `obra`, `campo:altura`…).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Valor {
    /// A chave.
    pub chave: String,
    /// O rótulo ("Equipamento", "Altura da torre (m)").
    pub rotulo: String,
    /// O valor.
    pub valor: String,
}

/// Uma assinatura no relatório.
#[derive(Debug, Clone, Default)]
pub struct AssinaturaDoRelatorio {
    /// O papel ("Responsável na obra").
    pub papel: String,
    /// Quem assinou.
    pub nome: String,
    /// O cargo ou o registro.
    pub cargo: Option<String>,
    /// O desenho (PNG).
    pub imagem: Vec<u8>,
}

/// O rótulo e a cor de uma resposta.
pub(super) fn selo(r: Option<Resposta>) -> (&'static str, Cor) {
    match r {
        Some(Resposta::Conforme) => ("Conforme", VERDE),
        Some(Resposta::NaoConforme) => ("Não conforme", VERMELHO),
        Some(Resposta::NaoSeAplica) => ("Não se aplica", CINZA),
        Some(Resposta::Informado) => ("Informado", Cor::hex(0x475569)),
        None => ("Sem resposta", CINZA),
    }
}

/// Gera o PDF com o relatório de sempre.
pub fn gerar(d: &DadosRelatorio) -> Resultado<Vec<u8>> {
    super::blocos::desenhar(d, &Layout::padrao())
}

/// Gera o PDF com os blocos do modelo (F11-R03).
pub fn gerar_com(d: &DadosRelatorio, layout: &Layout) -> Resultado<Vec<u8>> {
    super::blocos::desenhar(d, layout)
}
