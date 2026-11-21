//! Saídas em texto do projeto: o memorial de cálculo e as tabelas.
//!
//! O memorial é **um HTML só**, com o estilo embutido e pronto para imprimir em A4: a tela mostra
//! a prévia e o botão "Imprimir / salvar PDF" usa a impressão do próprio Windows. Assim não há
//! programa de PDF a instalar, e o mesmo HTML serve de base para o `.tex` do Eng LaTeX e o
//! `.docx` das próximas fases.
//!
//! Seções do memorial ([`memorial`]): identificação, normas, condições de projeto, resumo por
//! ambiente, equipamentos e instalação, redes de dutos com a lista de material, um capítulo por ambiente (áreas, ar externo, componentes no pico, as 24 horas) e os
//! alertas que ficaram em aberto.

mod formato;
mod secoes;
mod secoes_especiais;
mod secoes_redes;

pub use formato::{br, esc};

use hvac_calc::ResultadoProjeto;
use hvac_model::Projeto;

/// Estilo do memorial (A4, sem cores fortes, tabelas legíveis impressas em preto e branco).
const ESTILO: &str = "
@page { size: A4; margin: 18mm 16mm; }
body { font-family: 'IBM Plex Sans', Arial, sans-serif; font-size: 10.5pt; color: #111; margin: 0; }
h1 { font-size: 17pt; margin: 0 0 4mm; }
h2 { font-size: 13pt; margin: 8mm 0 3mm; border-bottom: 1px solid #999; padding-bottom: 1mm; }
h3 { font-size: 11pt; margin: 5mm 0 2mm; }
table { border-collapse: collapse; width: 100%; margin: 2mm 0 4mm; font-size: 9pt; }
th, td { border: 1px solid #bbb; padding: 1.2mm 1.6mm; text-align: left; vertical-align: top; }
th { background: #eee; }
td.n, th.n { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
.capitulo { page-break-before: always; }
.nota { color: #444; font-size: 9pt; }
.erro { color: #a00; }
.ident td:first-child { width: 32%; color: #444; }
";

/// O memorial de cálculo completo, em HTML.
pub fn memorial(p: &Projeto, r: &ResultadoProjeto) -> String {
    let mut h = String::with_capacity(64 * 1024);
    let titulo = if p.obra.obra.is_empty() {
        "Projeto sem nome"
    } else {
        &p.obra.obra
    };
    h.push_str(
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><title>Memorial — ",
    );
    h.push_str(&esc(titulo));
    h.push_str("</title><style>");
    h.push_str(ESTILO);
    h.push_str("</style></head><body>");
    secoes::identificacao(&mut h, p);
    secoes::normas(&mut h, p);
    secoes::condicoes(&mut h, p);
    secoes::resumo(&mut h, r);
    secoes_redes::equipamentos(&mut h, p, r);
    secoes_redes::redes(&mut h, p, r);
    secoes_especiais::escadas(&mut h, p, r);
    secoes_especiais::coifas(&mut h, p, r);
    secoes_redes::simulacao(&mut h, p);
    for (a, ra) in p.ambientes.iter().zip(&r.ambientes) {
        secoes::ambiente(&mut h, a, ra);
    }
    secoes::alertas(&mut h, r);
    h.push_str("</body></html>");
    h
}

/// A tabela-resumo por ambiente em CSV (separador `;` e vírgula decimal, como o Excel brasileiro
/// abre direto).
pub fn resumo_csv(p: &Projeto, r: &ResultadoProjeto) -> String {
    let mut s = String::from(
        "Ambiente;Tipo de uso;Área (m²);Pessoas;Carga (kcal/h);Carga (TR);m²/TR;Hora do pico;Insuflamento (m³/h);Ar externo (m³/h);Exaustão (m³/h)\n",
    );
    for (a, ra) in p.ambientes.iter().zip(&r.ambientes) {
        let campo = |t: &str| t.replace(';', ",");
        let (kcal, tr, hora, insu) = match &ra.carga {
            Some(c) => (
                br(c.pico.total_kcal_h, 0),
                br(c.pico.tr, 2),
                c.pico.hora.to_string(),
                br(c.pico.insuflamento_max_m3h, 0),
            ),
            None => (String::new(), String::new(), String::new(), String::new()),
        };
        s.push_str(&format!(
            "{};{};{};{};{kcal};{tr};{};{hora};{insu};{};{}\n",
            campo(&a.nome),
            campo(&a.tipo_uso),
            br(ra.levantamento.area_piso_m2, 2),
            br(a.pessoas.quantidade, 0),
            ra.m2_por_tr.map(|v| br(v, 1)).unwrap_or_default(),
            br(ra.ar.adotado_m3h, 0),
            br(ra.ar.exaustao_m3h, 0),
        ));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use hvac_model::{Ambiente, Ponto};

    fn exemplo() -> (Projeto, ResultadoProjeto) {
        let mut p = Projeto {
            categorias: hvac_norms::categorias_padrao(),
            ..Projeto::default()
        };
        p.obra.obra = "Obra <teste> & cia".into();
        let pt = |x, y| Ponto { x, y };
        let mut a = Ambiente {
            id: p.novo_id(),
            nome: "Sala; 1".into(),
            contorno: vec![pt(0.0, 0.0), pt(4.0, 0.0), pt(4.0, 4.0), pt(0.0, 4.0)],
            ..Ambiente::default()
        };
        a.pessoas.quantidade = 3.0;
        a.ajustar_paredes();
        p.ambientes.push(a);
        let r = hvac_calc::calcular(&p, &hvac_model::Cadastro::default());
        (p, r)
    }

    #[test]
    fn memorial_tem_as_secoes_e_escapa_o_texto() {
        let (p, r) = exemplo();
        let h = memorial(&p, &r);
        assert!(h.contains("Obra &lt;teste&gt; &amp; cia"));
        for s in [
            "Normas",
            "Condições de projeto",
            "Resumo",
            "Sala; 1",
            "VENTILAÇÃO",
        ] {
            assert!(h.contains(s), "falta {s}");
        }
        assert!(!h.contains("<teste>"));
    }

    #[test]
    fn memorial_com_rede_tem_trechos_e_material() {
        let (mut p, _) = exemplo();
        let id = p.novo_id();
        let t = p.novo_id();
        p.redes.push(hvac_model::Rede {
            id,
            nome: "Renovação 1".into(),
            tipo: hvac_model::TipoRede::ArExterno,
            trechos: vec![hvac_model::Trecho {
                id: t,
                nome: "T1".into(),
                vazao_m3h: Some(500.0),
                altura_cm: 20.0,
                comprimento_m: 6.0,
                ..Default::default()
            }],
            ..Default::default()
        });
        let r = hvac_calc::calcular(&p, &hvac_model::Cadastro::default());
        let h = memorial(&p, &r);
        for s in ["Redes de dutos", "Renovação 1", "T1", "Chapa galvanizada"] {
            assert!(h.contains(s), "falta {s}");
        }
    }

    #[test]
    fn memorial_com_simulacao() {
        let (mut p, r) = exemplo();
        assert!(!memorial(&p, &r).contains("EnergyPlus"));
        let id = p.ambientes[0].id;
        p.simulacao.data_ultima = "21/11/2026 10:00".into();
        p.simulacao.ultima.push(hvac_model::PicoSimulado {
            ambiente: id,
            pico_kcal_h: 900.0,
            hora: 15,
            programa_kcal_h: 1000.0,
            anual_kwh: None,
        });
        let h = memorial(&p, &r);
        for s in [
            "Conferência por simulação",
            "21/11/2026",
            "-10,0%",
            "Sala; 1",
        ] {
            assert!(h.contains(s), "falta {s}");
        }
    }

    #[test]
    fn memorial_com_escada_e_coifa() {
        let (mut p, _) = exemplo();
        p.escadas.push(hvac_model::Escada {
            id: 50,
            ..Default::default()
        });
        p.coifas.push(hvac_model::Coifa {
            id: 51,
            ambiente: Some(p.ambientes[0].id),
            ..Default::default()
        });
        let r = hvac_calc::calcular(&p, &hvac_model::Cadastro::default());
        let h = memorial(&p, &r);
        for s in [
            "6. Pressurização",
            "NBR 14880",
            "7. Exaustão de cozinhas",
            "parede, médio",
            "Q = 0,827 × 0,050",
        ] {
            assert!(h.contains(s), "falta {s}");
        }
    }

    #[test]
    fn csv_uma_linha_por_ambiente() {
        let (p, r) = exemplo();
        let c = resumo_csv(&p, &r);
        assert_eq!(c.lines().count(), 2);
        // o ponto e vírgula do nome não quebra as colunas
        assert_eq!(c.lines().nth(1).unwrap().split(';').count(), 11);
        assert!(c.contains("16,00"));
    }
}
