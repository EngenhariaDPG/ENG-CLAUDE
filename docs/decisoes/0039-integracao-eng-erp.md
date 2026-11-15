# ADR 0039 — Integração do Eng Comercial com o Eng ERP (2.37)

**Estado:** aceita (13/11/2026). Pedido do Denys: "vamos criar também separadamente um ERP (voltado a empresas de
engenharia) […] quero que os dois apps que são separados conversem entre si". Respostas dele: o **Eng ERP** é
produto para vender, com instalador próprio, terá tudo do antigo Eng Gestão; a 1ª versão terá contratos, orçamentos,
ordens de serviço, contas a pagar e a receber — "mas não é pra fazer isso ainda; o que eu quero é que o comercial
esteja pronto pra trocar informações com esse outro".

**Decisão.**

1. **Programas e bancos separados**, conversando por HTTP com uma chave (`Authorization: Bearer`): o ERP pode ser
   vendido e instalado sem o Comercial (e no mesmo computador, na rede ou fora dela). Não é a ADR 0011 (uma
   identidade, um instalador) que muda: ela continua valendo para o Eng Comercial; o ERP terá a sua.
2. **Porta de integração** separada do servidor local (`eng-servidor::integracao`): abre só quando ligada nas
   Configurações (`ConfigIntegracao`: porta 8794, só neste computador ou na rede, chave de 32 letras gerada ao
   ligar), confere a configuração a cada 3 s (ligar, desligar e trocar porta ou chave valem sem reiniciar).
3. **Comercial → ERP sem fila nova**: os avisos saem da **auditoria** (todo gravar do Eng é auditado na mesma
   transação — `empresa`, `contato`, `servico_catalogo` e a mudança de estágio da `oportunidade` para ganha ou
   perdida). O `seq` é o id da auditoria; os dados vão no estado atual (o ERP grava por cima); folga de 3 s para
   transações abertas. Nenhum caminho de gravação mudou. Carga inicial por fotos (clientes em páginas, catálogo,
   vendas desde uma data). O ERP confirma até onde leu.
4. **ERP → Comercial** em `crm.erp_aviso` (migração 0026), um por id do ERP (repetido é ignorado): OS concluída
   entrega os itens da carteira; contrato ativo leva o vencimento dos recorrentes ao fim do contrato; fatura
   atrasada vira cobrança na agenda e a paga fecha; tudo vira nota na história do cliente. Erro (cliente não
   encontrado) fica guardado para "Refazer".
5. **Contrato v1 documentado** (`docs/integracao/eng-erp-v1.md`, tipos em `eng_crm::integracao::contrato`); o que
   quebra vira `/v2`.
6. Tela **Configurações → Integração com o Eng ERP** e item "Eng ERP" no quadro "O que está ligado".

**Consequências.** O Comercial está pronto antes do ERP existir; o ERP será escrito contra o contrato v1 (o teste
`integracao_com_o_erp` é o ERP simulado). Na rede, o Windows pode pedir para liberar o Eng no firewall. A chave
anda em texto puro na rede local (HTTP): para usar fora do escritório, um túnel ou HTTPS fica para quando o ERP
existir.
