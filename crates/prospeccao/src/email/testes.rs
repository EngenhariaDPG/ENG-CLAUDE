//! Testes do e-mail (texto, classificação e ritmo; sem rede).

use super::*;

#[test]
fn regras_de_classificacao() {
    assert_eq!(
        classificar_regras("Re: Laudo", "SAIR").0,
        Classificacao::Sair
    );
    assert!(classificar_regras("Re: Laudo", "sair\n\nEm seg, 12 de out, Denys escreveu:").1);
    assert_eq!(
        classificar_regras("Resposta automática: Re: Laudo", "Obrigado").0,
        Classificacao::AutoResposta
    );
    assert_eq!(
        classificar_regras("Re: Laudo", "Não temos interesse, obrigado.").0,
        Classificacao::SemInteresse
    );
    assert_eq!(
        classificar_regras("Re: Laudo", "Pode me enviar uma proposta?").0,
        Classificacao::Interessado
    );
    assert_eq!(
        classificar_regras("Re: Laudo", "Agora não, me procure no próximo mês").0,
        Classificacao::Retornar
    );
    assert_eq!(
        classificar_regras("Re: Laudo", "Quem é você?").0,
        Classificacao::Outro
    );
}

#[test]
fn rodape_e_citacao() {
    assert!(com_rodape("Olá").ends_with("responder SAIR que não envio mais mensagens."));
    assert_eq!(
        com_rodape("Olá\n\nSe não fizer sentido, é só responder e não envio mais."),
        "Olá\n\nSe não fizer sentido, é só responder e não envio mais."
    );
    assert_eq!(
        sem_citacao("Pode mandar!\n\nEm ter., 13 de out. de 2026 às 10:00, Denys <d@gmail.com> escreveu:\n> Olá"),
        "Pode mandar!"
    );
    assert_eq!(
        normalizar_endereco(" <Maria@Empresa.com.br> ").as_deref(),
        Some("maria@empresa.com.br")
    );
    assert!(normalizar_endereco("maria").is_none());
}

#[test]
fn le_cabecalhos_de_resposta() {
    let bruto = b"From: Maria Souza <maria@alfa.com.br>\r\nMessage-ID: <abc@mail.alfa.com.br>\r\nIn-Reply-To: <eng.1.x@gmail.com>\r\nReferences: <eng.1.x@gmail.com>\r\nSubject: Re: Laudos\r\nDate: Tue, 13 Oct 2026 10:00:00 -0300\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nPode enviar a proposta.\r\n";
    let m = ler_mensagem(bruto, Some(7)).unwrap();
    assert_eq!(m.de, "maria@alfa.com.br");
    assert_eq!(m.nome_de.as_deref(), Some("Maria Souza"));
    assert_eq!(m.in_reply_to.as_deref(), Some("<eng.1.x@gmail.com>"));
    assert_eq!(m.referencias, vec!["<eng.1.x@gmail.com>"]);
    assert!(m.texto.contains("Pode enviar"));
}
