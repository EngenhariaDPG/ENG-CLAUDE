//! As seções do memorial, uma função por seção. Cada uma escreve direto no `String` do memorial.

use crate::formato::{br, esc};
use hvac_calc::{Gravidade, ResultadoAmbiente, ResultadoProjeto};
use hvac_loads::ResultadoCarga;
use hvac_model::{Ambiente, Projeto, HORAS};
use hvac_units::kcal_h_para_btu_h;

/// Uma linha de tabela com as células já formatadas; `n` marca as colunas numéricas.
pub(crate) fn linha(h: &mut String, celulas: &[(&str, bool)]) {
    h.push_str("<tr>");
    for (c, n) in celulas {
        h.push_str(if *n { "<td class=\"n\">" } else { "<td>" });
        h.push_str(c);
        h.push_str("</td>");
    }
    h.push_str("</tr>");
}

/// Cabeçalho de tabela.
pub(crate) fn cabecalho(h: &mut String, colunas: &[(&str, bool)]) {
    h.push_str("<table><thead><tr>");
    for (c, n) in colunas {
        h.push_str(if *n { "<th class=\"n\">" } else { "<th>" });
        h.push_str(c);
        h.push_str("</th>");
    }
    h.push_str("</tr></thead><tbody>");
}

/// 1. Identificação da obra e do responsável.
pub fn identificacao(h: &mut String, p: &Projeto) {
    let o = &p.obra;
    h.push_str("<h1>Memorial de cálculo — climatização</h1><table class=\"ident\"><tbody>");
    let local = [o.cidade.as_str(), o.uf.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" / ");
    let data = chrono::Local::now().format("%d/%m/%Y").to_string();
    for (k, v) in [
        ("Obra", o.obra.as_str()),
        ("Cliente", &o.cliente),
        ("Endereço", &o.endereco),
        ("Cidade / UF", &local),
        ("Responsável técnico", &o.responsavel),
        ("CREA", &o.crea),
        ("ART", &o.art),
        ("Revisão", &o.revisao),
        ("Data", &data),
    ] {
        linha(h, &[(k, false), (&esc(v), false)]);
    }
    h.push_str("</tbody></table>");
}

/// 2. Normas citadas e regras por tipo de uso usadas no projeto.
pub fn normas(h: &mut String, p: &Projeto) {
    h.push_str("<h2>1. Normas</h2>");
    cabecalho(
        h,
        &[
            ("Norma", false),
            ("Título", false),
            ("Uso neste projeto", false),
        ],
    );
    for n in &hvac_norms::biblioteca().normas {
        linha(
            h,
            &[
                (&esc(&n.codigo), false),
                (&esc(&n.titulo), false),
                (&esc(&n.uso), false),
            ],
        );
    }
    h.push_str("</tbody></table><h3>Regras por tipo de uso</h3>");
    cabecalho(
        h,
        &[
            ("Tipo de uso", false),
            ("Ar externo", false),
            ("Pressão", false),
            ("Filtragem", false),
            ("Fonte", false),
            ("Conferida", false),
        ],
    );
    let mut usados: Vec<&str> = p.ambientes.iter().map(|a| a.tipo_uso.as_str()).collect();
    usados.sort();
    usados.dedup();
    for c in usados.iter().filter_map(|id| p.categoria(id)) {
        let mut ar = Vec::new();
        if let (Some(fp), Some(fa)) = (c.fp_l_s_pessoa.first(), c.fa_l_s_m2.first()) {
            let i = (p.nivel_ar_externo.clamp(1, 3) - 1) as usize;
            ar.push(format!(
                "Fp {} L/s·pessoa, Fa {} L/s·m² (nível {})",
                br(*c.fp_l_s_pessoa.get(i).unwrap_or(fp), 1),
                br(*c.fa_l_s_m2.get(i).unwrap_or(fa), 2),
                p.nivel_ar_externo
            ));
        }
        if let Some(m) = c.ar_minimo_m3h_pessoa {
            ar.push(format!("mín. {} m³/h·pessoa", br(m, 0)));
        }
        if let Some(m) = c.ar_externo_m3h_m2 {
            ar.push(format!("mín. {} m³/h·m²", br(m, 0)));
        }
        let pressao = format!("{:?}", c.pressao).to_lowercase();
        linha(
            h,
            &[
                (&esc(&c.nome), false),
                (&esc(&ar.join("; ")), false),
                (&pressao, false),
                (&esc(&c.filtragem), false),
                (&esc(&c.fonte), false),
                (
                    if c.conferido {
                        "sim"
                    } else {
                        "<span class=\"erro\">não</span>"
                    },
                    false,
                ),
            ],
        );
    }
    h.push_str("</tbody></table>");
}

/// O local da obra e de onde vieram as condições externas (a NBR 16401-1, 5.1.3, pede a fonte e
/// o critério no projeto).
fn fonte_do_clima(p: &Projeto) -> String {
    let (l, c) = (&p.local, &p.clima);
    let local = if l.municipio.is_empty() {
        String::new()
    } else {
        format!(
            "Obra em {}/{} (latitude {}°, longitude {}°, altitude {} m, pressão atmosférica {} kPa). ",
            esc(&l.municipio), esc(&l.uf), br(l.latitude, 2), br(l.longitude, 2), br(l.altitude_m, 0), br(c.pressao_pa / 1000.0, 2)
        )
    };
    let fonte = if c.cidade.is_empty() {
        "Condições externas informadas pelo projetista.".to_string()
    } else {
        format!(
            "Condições externas de verão da ABNT NBR 16401-1:2024, Anexo A, cidade de referência {} (a de clima mais \
             parecido com o local, pela distância e pela altitude, conforme 5.1.1.3), frequência anual de {} % \
             (bulbo seco máximo e bulbo úmido coincidente; umidade relativa calculada na pressão do local).",
            esc(&c.cidade), br(c.frequencia_pct, 1)
        )
    };
    format!("<p>{local}{fonte}</p>")
}

/// 3. Condições de projeto, materiais e método.
pub fn condicoes(h: &mut String, p: &Projeto) {
    let c = &p.clima;
    let m = &p.materiais;
    h.push_str("<h2>2. Condições de projeto</h2>");
    h.push_str(&fonte_do_clima(p));
    match p.metodo {
        hvac_model::MetodoCarga::Carrier => h.push_str(&format!(
            "<p>Método de carga térmica: Carrier, tabelas de insolação e de diferença de temperatura equivalente para \
             latitude {}. Carga calculada hora a hora (6 h a 5 h) e somada para o pico simultâneo. 1 TR = 3.024 kcal/h.</p>",
            esc(&c.latitude)
        )),
        hvac_model::MetodoCarga::Rts => {
            let r = &p.rts;
            h.push_str(&format!(
                "<p>Método de carga térmica: RTS (Radiant Time Series, ASHRAE). Dia de projeto: 21 do mês {}, latitude {}°, \
                 céu claro ASHRAE (claridade {}), amplitude diária {} °C a partir da máxima externa. Construção {:?}; \
                 séries RTS e CTS {}. Absortância das paredes {} e das coberturas {}. 1 TR = 3.024 kcal/h.</p>",
                r.mes, br(r.latitude_graus, 2), br(r.claridade, 2), br(r.amplitude_c, 1), r.peso,
                if r.conferido { "conferidas pelo responsável técnico" } else { "geradas pelo programa (aproximação, a conferir)" },
                br(r.absortancia_parede, 2), br(r.absortancia_cobertura, 2)
            ));
        }
    }
    cabecalho(
        h,
        &[("Condição", false), ("TBS (°C)", true), ("UR (%)", true)],
    );
    for (k, t, u) in [
        ("Externa", c.tbs_ext, c.ur_ext),
        ("Interna", c.tbs_int, c.ur_int),
        ("Insuflamento", c.tbs_insuflamento, c.ur_insuflamento),
    ] {
        linha(h, &[(k, false), (&br(t, 1), true), (&br(u, 0), true)]);
    }
    h.push_str("</tbody></table>");
    cabecalho(h, &[("Construção", false), ("U (kcal/h·m²·°C)", true)]);
    for (k, u) in [
        ("Parede externa", m.u_parede_externa),
        ("Parede interna", m.u_parede_interna),
        ("Vidro", m.u_vidro),
        ("Piso", m.u_piso),
        ("Teto (laje)", m.u_teto),
        ("Telhado", m.u_telhado),
        ("Porta", m.u_porta),
    ] {
        linha(h, &[(k, false), (&br(u, 2), true)]);
    }
    h.push_str("</tbody></table>");
    let v = &p.vidro;
    h.push_str(&format!(
        "<p>Fatores da insolação nos vidros: proteção {}, marco {}, altitude {}. Norte da planta a {}° do eixo vertical.</p>",
        br(v.persiana, 2), br(v.marco, 2), br(v.altitude, 3), br(p.norte_graus, 1)
    ));
}

/// 4. Resumo por ambiente e totais.
pub fn resumo(h: &mut String, r: &ResultadoProjeto) {
    h.push_str("<h2>3. Resumo</h2>");
    cabecalho(
        h,
        &[
            ("Ambiente", false),
            ("Área (m²)", true),
            ("Carga (kcal/h)", true),
            ("TR", true),
            ("BTU/h", true),
            ("m²/TR", true),
            ("Pico (h)", true),
            ("Insufl. (m³/h)", true),
            ("Ar ext. (m³/h)", true),
            ("Exaustão (m³/h)", true),
        ],
    );
    for ra in &r.ambientes {
        let area = br(ra.levantamento.area_piso_m2, 2);
        let (ar, ex) = (br(ra.ar.adotado_m3h, 0), br(ra.ar.exaustao_m3h, 0));
        match &ra.carga {
            Some(c) => linha(
                h,
                &[
                    (&esc(&ra.nome), false),
                    (&area, true),
                    (&br(c.pico.total_kcal_h, 0), true),
                    (&br(c.pico.tr, 2), true),
                    (&br(kcal_h_para_btu_h(c.pico.total_kcal_h), 0), true),
                    (&ra.m2_por_tr.map(|v| br(v, 1)).unwrap_or_default(), true),
                    (&c.pico.hora.to_string(), true),
                    (&br(c.pico.insuflamento_max_m3h, 0), true),
                    (&ar, true),
                    (&ex, true),
                ],
            ),
            None => linha(
                h,
                &[
                    (&esc(&ra.nome), false),
                    (&area, true),
                    ("não climatizado", false),
                    ("", true),
                    ("", true),
                    ("", true),
                    ("", true),
                    ("", true),
                    (&ar, true),
                    (&ex, true),
                ],
            ),
        }
    }
    h.push_str("</tbody></table>");
    let s = &r.simultaneo;
    h.push_str(&format!(
        "<p><b>Soma dos picos:</b> {} TR. <b>Pico simultâneo:</b> {} TR ({} kcal/h) às {} h. \
         Área climatizada {} m². Ar externo total {} m³/h; exaustão total {} m³/h.</p>",
        br(r.soma_picos_tr, 2),
        br(s.tr, 2),
        br(s.kcal_h, 0),
        s.hora,
        br(r.area_climatizada_m2, 2),
        br(r.ar_externo_m3h, 0),
        br(r.exaustao_m3h, 0)
    ));
}

/// As áreas do ambiente (fachadas com área, paredes internas, portas).
fn areas(h: &mut String, ra: &ResultadoAmbiente) {
    let l = &ra.levantamento;
    h.push_str(&format!(
        "<p>Área de piso {} m²; volume {} m³; paredes internas {} m² (U {}); vidro interno {} m²; portas {} m².</p>",
        br(l.area_piso_m2, 2), br(l.volume_m3, 1), br(l.interna_alvenaria_m2, 2), br(l.u_interna, 2), br(l.interna_vidro_m2, 2), br(l.portas_m2, 2)
    ));
    let com_area: Vec<_> = l
        .fachadas
        .iter()
        .filter(|f| f.alvenaria_m2 + f.vidro_m2 > 0.0)
        .collect();
    if com_area.is_empty() {
        h.push_str("<p class=\"nota\">Sem fachadas externas.</p>");
        return;
    }
    cabecalho(
        h,
        &[
            ("Fachada", false),
            ("Alvenaria (m²)", true),
            ("U", true),
            ("Vidro (m²)", true),
        ],
    );
    for f in com_area {
        linha(
            h,
            &[
                (f.rumo.nome(), false),
                (&br(f.alvenaria_m2, 2), true),
                (&br(f.u_alvenaria, 2), true),
                (&br(f.vidro_m2, 2), true),
            ],
        );
    }
    h.push_str("</tbody></table>");
}

/// Componentes no pico e as 24 horas do total.
fn carga(h: &mut String, c: &ResultadoCarga) {
    let i = c.pico.indice;
    h.push_str(&format!(
        "<h3>Carga térmica (pico às {} h)</h3>",
        c.pico.hora
    ));
    cabecalho(
        h,
        &[
            ("Componente", false),
            ("No pico (kcal/h)", true),
            ("Máximo do dia (kcal/h)", true),
        ],
    );
    for comp in c.componentes.iter().filter(|c| c.maximo() > 0.0) {
        linha(
            h,
            &[
                (&esc(&comp.nome), false),
                (&br(comp.kcal_h[i], 0), true),
                (&br(comp.maximo(), 0), true),
            ],
        );
    }
    let p = &c.pico;
    linha(
        h,
        &[
            ("<b>Total</b>", false),
            (&format!("<b>{}</b>", br(p.total_kcal_h, 0)), true),
            ("", true),
        ],
    );
    h.push_str("</tbody></table>");
    h.push_str(&format!(
        "<p>Sensível máximo {} kcal/h; latente máximo {} kcal/h; fator de calor sensível {}; insuflamento {} m³/h; ar externo {} m³/h.</p>",
        br(p.sensivel_max_kcal_h, 0), br(p.latente_max_kcal_h, 0), br(p.fcs, 3), br(p.insuflamento_max_m3h, 0), br(p.ar_externo_max_m3h, 0)
    ));
    h.push_str("<table><thead><tr><th>Hora</th>");
    for hr in HORAS {
        h.push_str(&format!("<th class=\"n\">{hr}</th>"));
    }
    h.push_str("</tr></thead><tbody><tr><td>kcal/h</td>");
    for v in &c.total {
        h.push_str(&format!("<td class=\"n\">{}</td>", br(*v, 0)));
    }
    h.push_str("</tr></tbody></table>");
}

/// 5. Um capítulo por ambiente.
pub fn ambiente(h: &mut String, a: &Ambiente, ra: &ResultadoAmbiente) {
    h.push_str(&format!("<h2 class=\"capitulo\">{}</h2>", esc(&a.nome)));
    let cl = &a.classificacao;
    let sim = |b: bool| if b { "sim" } else { "não" };
    h.push_str(&format!(
        "<p>Tipo de uso: {}. Climatização: {}; renovação: {}; exaustão: {}. {}</p>",
        esc(&a.tipo_uso),
        sim(cl.climatizacao),
        sim(cl.renovacao),
        sim(cl.exaustao),
        esc(&cl.observacao)
    ));
    areas(h, ra);
    if !ra.ar.parcelas.is_empty() {
        h.push_str("<h3>Ar externo</h3>");
        cabecalho(h, &[("Regra", false), ("m³/h", true)]);
        for pa in &ra.ar.parcelas {
            linha(h, &[(&esc(&pa.descricao), false), (&br(pa.m3h, 1), true)]);
        }
        linha(
            h,
            &[
                ("<b>Adotado</b>", false),
                (&format!("<b>{}</b>", br(ra.ar.adotado_m3h, 1)), true),
            ],
        );
        h.push_str("</tbody></table>");
    }
    if let Some(c) = &ra.carga {
        carga(h, c);
    }
}

/// 6. Alertas em aberto.
pub fn alertas(h: &mut String, r: &ResultadoProjeto) {
    h.push_str("<h2 class=\"capitulo\">Alertas em aberto</h2>");
    if r.alertas.is_empty() {
        h.push_str("<p>Nenhum.</p>");
        return;
    }
    h.push_str("<ul>");
    for a in &r.alertas {
        let classe = if a.gravidade == Gravidade::Erro {
            " class=\"erro\""
        } else {
            ""
        };
        h.push_str(&format!("<li{classe}>{}</li>", esc(&a.mensagem)));
    }
    h.push_str("</ul>");
}
