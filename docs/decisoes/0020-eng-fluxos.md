# ADR 0020 — Eng Fluxos: automações com os dados do Eng (2.11)

**Estado:** aceita (22/10/2026), implementada na 2.11.0 (não validada no Windows real).

**Contexto.** O Denys: "da mesma forma que você adicionou um módulo de BI que usa dados, quero um módulo Power Automate
que use os dados nativos do software". Até a 2.10 o Eng já tinha muitos automatismos fixos (aceite → projeto, contrato
→ fatura e visita, OS → tarefa da ART, cobranças, renovações), mas nenhum que o engenheiro pudesse montar.

**Decisões.**

1. **Programa da suíte "Eng Fluxos"** (`EngFluxos.exe`, id `fluxos`, telas `/fluxos`), como os outros programas Tauri.
   Quem roda os fluxos é o **Eng Servidor** (tarefa de fundo a cada 20 s); o programa só edita e mostra.
2. **Quando… / Se… / Então…** (`fluxos.rs`, tabelas `automacao.fluxo` e `automacao.fluxo_execucao`, migração 0010):
   - **Quando**: um *evento* — uma linha nova no registro de auditoria (`plataforma.auditoria`), que toda gravação do
     Eng já escreve; a tela oferece os eventos com nome (proposta aceita, OS concluída, conta paga…) e um modo
     avançado com qualquer registro e ação —, um *horário* (diário, semanal, mensal) ou *manual*. Agendado e manual
     podem percorrer uma **lista nativa** (contas vencidas, propostas sem resposta, OS de amanhã, obrigações, contratos
     e inspeções que vencem…) e rodar para cada item.
   - **Se**: condições sobre os campos do registro (igual, contém, maior… sem diferenciar acento e maiúsculas;
     números no padrão BR).
   - **Então**: criar tarefa (em dias úteis), registrar no histórico da empresa, mandar e-mail (fila do Eng), criar
     oportunidade e, no avançado, qualquer comando do Eng com argumentos em JSON. Textos aceitam `{{campo}}`,
     `{{campo|moeda}}` e `{{campo|data}}`.
3. **As ações são comandos do Eng** (`App::chamar`): as mesmas validações, regras e auditoria das telas. Comandos que
   mexem no próprio Eng (sistema, configurações, IA, fluxos…) não podem ser usados.
4. **Sem laço**: o que um fluxo grava sai na auditoria com `origem = 'fluxo:<código>'` (variável da tarefa, sem mudar
   as assinaturas do núcleo) e não dispara fluxos. O cursor dos eventos começa no fim: o histórico antigo não dispara.
5. **Uma vez por registro** (padrão em listas): `repetir = false` não roda de novo para o mesmo registro.
6. **Testar sem executar**: mostra, para um registro de exemplo ou os primeiros da lista, as condições conferidas e o
   que cada ação faria. Fluxo novo nasce desligado. Cada execução fica no histórico com os passos e o erro.
7. Agendado com o Eng desligado na hora roda uma vez quando o Eng voltar (não acumula).

**Consequências.** Qualquer automação nova que use dados existentes não precisa mais de versão nova do Eng. Os
automatismos fixos continuam (são regras do negócio). O despacho de comandos é um futuro grande em debug: as threads do
Eng Servidor ganharam pilha de 8 MB e o teste de integração roda numa thread própria.
