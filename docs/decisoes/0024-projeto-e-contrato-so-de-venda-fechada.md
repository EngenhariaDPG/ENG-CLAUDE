# ADR 0024 — Projeto e contrato só nascem de venda fechada (2.21)

**Estado:** aceita (31/10/2026).

**Contexto.** Até a 2.20 dava para criar um projeto à mão (tela Projetos → "Novo projeto") e um contrato mensal sem
proposta (tela Contratos, ficha da empresa). O Denys (31/10/2026): "tem uma coisa que está muito solta: eu só
poderia criar um projeto em cima de um contrato e só poderia fazer um contrato em cima de uma venda fechada no
comercial". Perguntado, decidiu:

1. **Venda fechada = proposta aceita.** Oportunidade marcada como ganha sem proposta não gera nada.
2. **O aceite já é o contrato** do serviço pontual: ele guarda como o cliente aceitou, o nº do contrato ou pedido, o
   valor fechado, as parcelas e depois os aditivos (aba "Contrato e aditivos" do projeto). Não há um cadastro de
   contrato a mais para serviço pontual.
3. **O contrato mensal** (módulo Contratos: PMOC, RT mensal…) só nasce de uma proposta aceita que tenha o serviço
   recorrente; o "Novo contrato" começa escolhendo essa venda (as que ainda não viraram contrato).
4. **O projeto** só nasce do aceite ou do contrato mensal (que usa o projeto da proposta, ou cria um ligado a ela).
   "Novo projeto" à mão sai.
5. O que já existe sem venda fica como está (nada é apagado); a regra vale para o que for criado.

**Decisão.** A regra mora nos módulos donos, não nas telas:

- `eng_projetos::projeto::criar_tx` recusa projeto sem proposta, com proposta não aceita ou de outro cliente
  (leitura de apoio `Projetos::proposta_situacao`). O `projeto::criar` avulso e o comando `projeto_criar` saíram.
- `eng_contratos::contratos::criar` exige a proposta (aceita, do mesmo cliente, sem outro contrato) e que o serviço do
  contrato seja um item dela. Editar um contrato antigo sem proposta continua possível.
- Comando novo `contrato_vendas`: as vendas fechadas sem contrato (`ApoioContratos::vendas_sem_contrato`), que o
  formulário do contrato lista e usa para preencher cliente, serviço, objeto e valor.

**Consequências.** Toda a cadeia fica rastreável: projeto → proposta → oportunidade (e contrato mensal → proposta).
Os testes criam projetos e contratos pelo caminho real (oportunidade → proposta → aceite). Quem quiser registrar um
trabalho que não passou pelo Comercial precisa lançar a oportunidade e a proposta (pode ser a proposta já aceita no
mesmo dia).
