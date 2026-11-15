# ADR 0005 — Campanhas com base da Receita local, IA local e pesquisa web

**Contexto.** Prospectar exige achar empresas de um setor numa região, entender cada uma e escrever uma primeira
abordagem decente — trabalho repetitivo. Tudo precisa rodar no computador do usuário, sem serviço pago na nuvem.

**Decisões.**
- **Base da Receita local, por UF.** As APIs de CNPJ consultam um CNPJ por vez; para buscar *por setor e cidade*
  é preciso a base inteira. Baixamos os dados abertos (WebDAV da Receita, ~6 GB zipados) e guardamos só os
  estabelecimentos **ativos** das UFs escolhidas (+ empresas e sócios desses CNPJs). Os zips são apagados ao final.
  Endereço e código de compartilhamento ficam configuráveis porque a Receita muda a pasta de tempos em tempos.
- **Cópia dos dados no lead.** O lead guarda a fotografia dos dados da Receita: remover uma UF da base não quebra
  campanhas antigas.
- **llama.cpp + Llama em GGUF Q4_K_M.** Binários oficiais do llama.cpp (cpu/vulkan/cuda) e modelos do Hugging Face,
  escolhidos pelo hardware (regra simples, explicada na tela). O servidor liga sob demanda e desliga ocioso.
- **JSON por gramática.** Em vez do `response_format` do endpoint de chat (falha com alguns templates), aplicamos o
  template com `/apply-template` e geramos em `/completion` com uma gramática GBNF montada pelo Eng. Até o modelo
  de 1B devolve JSON válido. Mensagens usam uma gramática sem colchetes, para nunca sair "[Nome do cliente]".
- **Nota = 75% IA + 25% Receita.** A IA julga a aderência; os dados da Receita estabilizam a nota de modelos pequenos.
- **Pesquisa educada.** robots.txt, intervalo por site, cache de 30 dias, sem login em redes sociais, pausa de 20 min
  se o buscador pedir verificação. Edge sem janela via protocolo DevTools (cliente próprio, sem dependência pesada);
  sem navegador, cai para download simples do HTML.
- **Nada é enviado automaticamente.** O Eng prepara; o usuário revisa, abre no WhatsApp/e-mail e registra.
  E-mails terminam com opção de não receber mais; "não contatar" bloqueia o CNPJ em todas as campanhas (LGPD).

**Consequências.** A primeira importação de um estado grande leva de minutos a mais de uma hora e ocupa alguns GB
(prévia e limite em Configurações). Em CPU, cada lead leva de 30 s a alguns minutos, dependendo do modelo: a fila
roda em segundo plano e mostra a estimativa de término.
