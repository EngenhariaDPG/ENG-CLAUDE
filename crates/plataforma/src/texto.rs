//! Textos: normalização para busca, escape de HTML e dígitos.

/// Minúsculas e sem acentos: **a mesma regra da função `eng_norm` do banco**.
///
/// Buscas comparam `eng_norm(coluna) LIKE padrão`, com o padrão normalizado aqui
/// ([`padrao_like`]). Se mudar uma, mude a outra (migração nova) — o teste de integração
/// `normalizar_igual_ao_banco` confere as duas.
pub fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            'ý' | 'ÿ' => 'y',
            c => c,
        })
        .collect()
}

/// Padrão de busca para `LIKE`: normalizado, entre `%` e com os curingas do usuário escapados.
pub fn padrao_like(texto: &str) -> String {
    let t = normalizar(texto.trim())
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{t}%")
}

/// Só os dígitos do texto (`"(32) 9 9999-0000"` → `"32999990000"`).
pub fn so_digitos(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

/// Escapa texto para dentro de HTML (propostas, relatórios e termos impressos).
pub fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Como [`esc_html`], mantendo as quebras de linha do texto (`\n` → `<br>`).
pub fn esc_html_br(s: &str) -> String {
    esc_html(s).replace('\n', "<br>")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn normaliza_como_o_banco() {
        assert_eq!(normalizar("AÇÃO Única"), "acao unica");
        assert_eq!(normalizar("Ñandú ÝÿÅ"), "nandu yya");
    }

    #[test]
    fn like_escapa_curingas() {
        assert_eq!(padrao_like(" 50%_ "), "%50\\%\\_%");
        assert_eq!(padrao_like("João"), "%joao%");
    }

    #[test]
    fn html() {
        assert_eq!(esc_html("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
        assert_eq!(esc_html_br("a\nb<"), "a<br>b&lt;");
        assert_eq!(so_digitos("(32) 9 9999-0000"), "32999990000");
    }
}
