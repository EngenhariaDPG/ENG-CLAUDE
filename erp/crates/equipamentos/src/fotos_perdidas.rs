//! As fotos que ficaram no computador antigo (fase 32, F32-R04). O Denys formatou o computador: o celular manda de
//! novo as vistorias, mas as fotos delas foram para o cofre do ERP antigo e o celular apagou as cópias. A vistoria
//! entra assim mesmo, sem essas fotos, e as observações dizem quantas faltaram.
//!
//! O desenho da assinatura que falta fica na vistoria (o modelo pode exigir a assinatura; o PDF já pula o desenho que
//! não está no cofre) e entra na conta das observações.

use crate::inspecao::{Foto, NovaInspecao};
use eng_sistema::arquivos;

/// A foto está no cofre deste computador.
fn no_cofre(f: &Foto) -> bool {
    arquivos::caminho(&f.sha256, &f.extensao).is_file()
}

/// [F32-R04] A vistoria sem as fotos que não estão no cofre (`no_cofre` diz quais estão), com a nota nas observações.
/// Sem foto faltando, volta igual.
pub fn sem_as_perdidas(n: NovaInspecao) -> NovaInspecao {
    sem_as_perdidas_por(n, no_cofre)
}

/// O mesmo que [`sem_as_perdidas`], com quem diz se a foto está no cofre (o teste passa o seu).
pub fn sem_as_perdidas_por(mut n: NovaInspecao, esta: impl Fn(&Foto) -> bool) -> NovaInspecao {
    let mut faltam = 0;
    let mut filtrar = |fotos: &mut Vec<Foto>| {
        let antes = fotos.len();
        fotos.retain(&esta);
        faltam += antes - fotos.len();
    };
    for i in &mut n.itens {
        filtrar(&mut i.fotos);
    }
    for p in &mut n.pendencias {
        filtrar(&mut p.fotos);
    }
    for p in &mut n.fora_do_checklist {
        filtrar(&mut p.fotos);
    }
    let desenhos = n.assinaturas.iter().filter(|a| !esta(&a.imagem)).count();
    if faltam + desenhos == 0 {
        return n;
    }
    // "2 foto(s)", "1 desenho(s) de assinatura" ou os dois
    let mut partes = Vec::new();
    if faltam > 0 {
        partes.push(format!("{faltam} foto(s)"));
    }
    if desenhos > 0 {
        partes.push(format!("{desenhos} desenho(s) de assinatura"));
    }
    let nota = format!(
        "{} desta vistoria ficaram no computador antigo e não vieram",
        partes.join(" e ")
    );
    n.observacoes = Some(
        match n.observacoes.take().filter(|o| !o.trim().is_empty()) {
            Some(o) => format!("{o}\n\n({nota}.)"),
            None => format!("({nota}.)"),
        },
    );
    n
}

#[cfg(test)]
mod testes {
    use super::*;

    fn foto(c: char) -> Foto {
        Foto {
            sha256: c.to_string().repeat(64),
            extensao: "jpg".into(),
        }
    }

    /// [F32-R04] as fotos fora do cofre saem; a observação diz quantas e mantém o texto do RT.
    #[test]
    fn f32_r04_sem_as_fotos_perdidas() {
        let mut n: NovaInspecao = serde_json::from_value(serde_json::json!({
            "uuid": "u-1", "equipamento_id": 1, "data": "2026-12-01",
            "itens": [{ "id": "c1", "texto": "Cremalheira", "resposta": "conforme" }],
            "observacoes": "Tudo certo"
        }))
        .unwrap();
        n.itens[0].fotos = vec![foto('a'), foto('b'), foto('c')];
        let esta = |f: &Foto| f.sha256.starts_with('a');
        let r = sem_as_perdidas_por(n.clone(), esta);
        assert_eq!(r.itens[0].fotos, vec![foto('a')]);
        assert_eq!(
            r.observacoes.as_deref(),
            Some("Tudo certo\n\n(2 foto(s) desta vistoria ficaram no computador antigo e não vieram.)")
        );
        // tudo no cofre: igual
        assert_eq!(sem_as_perdidas_por(n.clone(), |_| true), n);
    }
}
