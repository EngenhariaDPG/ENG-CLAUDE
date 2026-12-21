//! Junta vários PDFs num só, na ordem dada (fase 31, F31-R02): o relatório do período com o resumo e, depois dele,
//! o relatório completo de cada vistoria.
//!
//! Os PDFs que este gerador grava põem as letras, as fotos (`Resources`) e o tamanho da página (`MediaBox`) no nó
//! `Pages`, e as páginas herdam dali. Ao mudar a página de árvore, o que ela herdava passa para ela; sem isso, a
//! página nova perderia as letras e as fotos.

use eng_plataforma::erro::{Erro, Resultado};
use lopdf::{dictionary, Document, Object, ObjectId};

/// Junta os PDFs na ordem dada e devolve os bytes do PDF único. Um PDF só volta como está.
pub fn juntar(pdfs: &[Vec<u8>]) -> Resultado<Vec<u8>> {
    let erro = |e: lopdf::Error| Erro::Regra(format!("Não consegui juntar os PDFs: {e}"));
    if pdfs.len() == 1 {
        return Ok(pdfs[0].clone());
    }
    let mut saida = Document::with_version("1.5");
    // o nó Pages novo nasce antes, para as páginas apontarem para ele
    let pai = saida.new_object_id();
    let mut filhas: Vec<Object> = Vec::new();
    for bytes in pdfs {
        let mut d = Document::load_mem(bytes).map_err(erro)?;
        // os números dos objetos não podem repetir entre os PDFs
        d.renumber_objects_with(saida.max_id + 1);
        saida.max_id = d.max_id;
        for (_, id) in d.get_pages() {
            herdar(&mut d, id)?;
            d.get_dictionary_mut(id).map_err(erro)?.set("Parent", pai);
            filhas.push(id.into());
        }
        // tudo passa, menos o catálogo e os nós Pages do PDF de origem (a árvore nova substitui)
        for (id, obj) in d.objects {
            if !de_estrutura(&obj) {
                saida.objects.insert(id, obj);
            }
        }
    }
    let quantas = filhas.len() as i64;
    saida.objects.insert(
        pai,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => filhas, "Count" => quantas }),
    );
    let catalogo = saida.add_object(dictionary! { "Type" => "Catalog", "Pages" => pai });
    saida.trailer.set("Root", catalogo);
    saida.compress();
    let mut bytes = Vec::new();
    saida
        .save_to(&mut bytes)
        .map_err(|e| Erro::Regra(format!("Não consegui gravar o PDF: {e}")))?;
    Ok(bytes)
}

/// Põe na página o `Resources`, o `MediaBox` e o `Rotate` que ela herdava dos nós acima (o mais perto vale).
fn herdar(d: &mut Document, pagina: ObjectId) -> Resultado<()> {
    let erro = |e: lopdf::Error| Erro::Regra(format!("Não consegui juntar os PDFs: {e}"));
    let mut faltam: Vec<(&[u8], Object)> = Vec::new();
    for chave in [&b"Resources"[..], b"MediaBox", b"Rotate"] {
        if d.get_dictionary(pagina).map_err(erro)?.has(chave) {
            continue;
        }
        // sobe pelos pais até achar a chave (uma árvore bem formada não tem laço; o limite só protege)
        let mut atual = pagina;
        for _ in 0..32 {
            let Ok(pai) = d
                .get_dictionary(atual)
                .and_then(|p| p.get(b"Parent"))
                .and_then(Object::as_reference)
            else {
                break;
            };
            if let Ok(v) = d.get_dictionary(pai).and_then(|p| p.get(chave)) {
                faltam.push((chave, v.clone()));
                break;
            }
            atual = pai;
        }
    }
    let p = d.get_dictionary_mut(pagina).map_err(erro)?;
    for (chave, valor) in faltam {
        p.set(chave, valor);
    }
    Ok(())
}

/// O objeto é o catálogo ou um nó `Pages` (a estrutura que o PDF junto refaz).
fn de_estrutura(obj: &Object) -> bool {
    obj.as_dict()
        .and_then(|d| d.get(b"Type"))
        .and_then(Object::as_name)
        .is_ok_and(|t| t == b"Catalog" || t == b"Pages")
}
