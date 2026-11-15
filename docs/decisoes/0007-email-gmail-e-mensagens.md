# ADR 0007 — E-mail pelo Gmail, mensagens prontas e mapa de mercado com IA (Eng 1.4)

**Contexto.** Com a parte manual da 1.3 pronta, o maior custo de tempo que sobra é copiar mensagens, registrar o
resultado de cada contato e escrever o texto de cada follow-up. O usuário usa Gmail pessoal; WhatsApp continua fora.

**Decisões.**
- **SMTP/IMAP com senha de app**, não a API do Gmail. A API exige projeto no Google Cloud, tela de consentimento e
  verificação de escopos restritos — burocracia demais para um programa local usado por poucos engenheiros. A senha de
  app fica no `eng.toml` (como a do banco) e some do pacote de diagnóstico. Crates: `lettre` (SMTP, rustls+ring),
  `async-imap` (tokio) com `tokio-rustls`, `mail-parser`. Tudo Rust puro: compila para Windows sem OpenSSL.
- **Fila no banco, ritmo no Eng.** `email_envio` guarda tudo que sai; um laço (`volta_correio`) manda um por vez:
  dia útil, janela de horário, intervalo mínimo, limite de primeiros contatos que sobe por semana (20 → 40) e teto de
  400/dia. Respostas, follow-ups e mensagens de tarefas não contam no limite de frios. Login recusado pausa 30 min em
  vez de queimar tentativas.
- **Ler só o que é nosso.** Busca UIDs novos desde o último lido (`parametro`), baixa só os cabeçalhos, e o corpo só
  das mensagens que respondem a um `message_id` enviado pelo Eng (In-Reply-To/References) ou vêm de um endereço para o
  qual o Eng enviou. Nada mais da caixa é guardado.
- **Classificação: regras primeiro, IA opcional, engenheiro confirma.** SAIR e resposta automática são aplicadas na
  hora (são inequívocas). O resto fica "pendente" com tarefa para responder; a IA (se instalada) sugere a classe.
  Qualquer resposta cancela a fila daquela pessoa e marca o lead como respondido (placar do piloto).
- **Mensagens das tarefas por modelo.** Cada tipo de tarefa de contato tem um modelo padrão no código, que o
  engenheiro pode sobrescrever (`modelo_tarefa`). O rascunho resolve destino (lead → contato principal → empresa),
  dados da origem (proposta, título, OS, e-mail recebido) e mantém a conversa (`em_resposta_a`). A IA só reescreve.
- **Mapa de mercado: IA propõe, a base decide os números.** A IA devolve motivos (com tipo e referência) e segmentos
  como palavras de atividade; o Eng acha os CNAEs na base da Receita, mede o tamanho e calcula a prioridade com as
  mesmas regras da 1.3. Tudo com `origem = 'ia'`; motivos repetidos (mesma norma e tipo) não duplicam.

**Consequências.** Migration 0008. Os testes de integração sobem um SMTP e um IMAP falsos em Rust; o e2e usa os
mesmos servidores em Python. Para volume maior, o caminho é um Gmail separado para prospecção ou domínio próprio.
