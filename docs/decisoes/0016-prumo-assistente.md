# ADR 0016 — Prumo, o assistente dentro do Eng (2.8)

**Estado:** aceita (17/10/2026), implementada na 2.8.0 (não validada no Windows real).

**Contexto.** O Denys pediu um assistente de IA dentro do programa, com um ícone e um nome que remeta à
engenharia, que tire dúvidas sobre o Eng e opere o programa: criar, editar e apagar campanhas, cadastrar e editar
clientes, cadastrar ramos de atuação etc. Conversa de 17/10/2026.

**Decisões.**

1. **Nome e ícone: Prumo** (o fio de prumo, que dá a vertical da obra). Botão fixo no canto inferior direito de todos
   os programas da suíte, e Ctrl+J abre e fecha. *(2.10.1: o botão flutuante cobria conteúdo em algumas telas; agora
   fica na barra superior dos programas e só o painel mantém o botão flutuante.)*
2. **IA local**, a mesma do Eng (Configurações → IA local, llama.cpp; ou um servidor compatível já existente). Nada
   vai para a nuvem. Sem a IA instalada, o Prumo explica como instalar e mostra o trecho do manual que combina com a
   pergunta.
3. **Ferramentas, não acesso livre.** O Prumo só faz o que está na lista de ferramentas (`assistente.rs`), cada uma
   traduzida para um comando de `App::chamar` — as mesmas regras, validações e auditoria das telas. Não há SQL nem
   comando arbitrário.
4. **Duas etapas presas a gramática.** Primeiro a IA escolhe a ação (responder ou uma ferramenta) e escreve a
   mensagem; depois, se for ferramenta, preenche só os campos dela, cada um com o seu tipo (id, número, data, uma das
   opções). Modelos pequenos (1B–8B) erram menos assim do que com "tool calling" livre.
5. **Confirmação.** Consultas rodam direto. O que grava mostra um cartão com o resumo e os botões Confirmar /
   Cancelar; o que arquiva ("apagar"), o mesmo cartão em vermelho. A tela executa um passo por vez e devolve o
   resultado resumido para a conversa; no máximo 6 passos por pedido.
6. **Edições parciais:** o Prumo informa só os campos que mudam; o núcleo lê o registro, sobrepõe e grava pelo
   comando normal de edição.
7. **Dúvidas** são respondidas com os trechos do `docs/MANUAL.md` (embutido no programa) que mais combinam com a
   pergunta.
8. A conversa fica na janela (`sessionStorage`) e some ao fechar o programa; nada da conversa é gravado no banco.

**Consequências.** Toda ferramenta nova precisa de descrição, campos e tradução (o teste
`toda_ferramenta_vira_comando` cobre). A qualidade depende do modelo escolhido: o leve (1B) serve para dúvidas e
consultas simples; para cadastrar e editar, o de 3B ou 8B.
