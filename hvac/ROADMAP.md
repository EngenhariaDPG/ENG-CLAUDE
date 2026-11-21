# Eng HVAC — Roteiro

Fases da [especificação](docs/especificacao.md) e do [plano de implementação](docs/documentacao-tecnica.md). Cada
fase termina com um programa que roda e um portão de validação. Situações: planejado, em andamento, feito sem
validar, feito.

| Fase | O que entrega | Portão | Situação |
| --- | --- | --- | --- |
| D | Especificação e documentação técnica no repositório | Aceite da ADR 0050 pelo Denys | feito (só documentos) |
| 0. Fundação | Workspace `hvac-*`, unidades, modelo, arquivo `.enghvac`, API de comandos, `hvac-cli`, janela vazia que abre e salva projeto, desfazer e refazer | Projeto abre, salva, desfaz e refaz; CI rodando | planejado |
| 1. Núcleo | Todas as normas de climatização, exaustão, renovação e pressurização; contorno manual na planta DXF; carga térmica RTS e Carrier; vazões; memorial de carga em PDF | Reproduz o Laboratório Veterinário em até 1% e bate com o HAP em até 10% | planejado |
| 2. Seleção | Cadastro de equipamentos e terminais pelo usuário (formulário e planilha); seleção com folga e tags | Usado num projeto real com ART | planejado |
| 3. Redes em 2D | Traçado manual ou semiautomático editável; dutos, frigorígena, dreno, venezianas, filtros, ventiladores; lista de materiais | Rede conferida à mão em um projeto | planejado |
| 4. Folha | Padrão de folha editável (carimbo, layers, quadros, detalhes); folhas DXF; especificação; memorial completo | Folhas aprovadas num projeto entregue | planejado |
| 5. BIM e simulação | IFC de entrada e saída MEP em 3D; simulação anual com o EnergyPlus | Simulação comparando alternativas num projeto real | planejado |

## Registro

| Data | O que mudou |
| --- | --- |
| 20/11/2026 | Especificação e documentação técnica trazidas para `hvac/docs`; ADR 0050 proposta |
