# ADR 0037 — O que está ligado, Google sem API e probabilidade pela qualificação (2.35)

**Estado:** aceita (07/11/2026). Pedido do Denys depois da análise geral do Eng.

**Contexto.** Várias funções dependem de algo de fora (modelo da IA, senha de app do Gmail, Google, Maps, bases
públicas, PNCP, backup) e nada dizia o que estava funcionando nem o que se perdia sem cada uma. A pesquisa dos leads
rodava num navegador sem janela, buscava no DuckDuckGo e só usava o Google Maps com a chave da API; o Denys pediu
explicitamente a busca no Google e o Maps lidos da página, abrindo os primeiros sites que o Google devolve. A
probabilidade da oportunidade vinha só do estágio (uma ficha com 75/100 aparecia com 10%), as tarefas da semana
acumulavam e os títulos das tarefas automáticas eram longos.

**Decisão.**

1. **Quadro "O que está ligado"** (topo das Configurações, comando `sistema_ligado`, `core/api/ligado.rs`): cada
   função com a situação (ligado, atenção, desligado), uma frase, o que se perde sem ela e onde ligar. As regras de
   cada item são funções puras testadas; o método do `App` só junta as situações que já existiam.
2. **Busca no Google pela página** (padrão a partir da 2.35, `ConfigCampanhas.buscador`): só com o navegador (a
   página precisa de JavaScript); sem navegador vale o DuckDuckGo. Ritmo de pessoa: ao menos 20 s (mais um acaso de
   até 15 s) entre buscas no Google ou no Maps. Se o Google pedir verificação: com a janela visível
   (`mostrar_navegador`), espera até 2 min o usuário resolver; sem janela, busca no DuckDuckGo por 20 min. A fila
   mostra o buscador em uso e quando houve verificação.
3. **Primeiros resultados** (`resultados_lidos`, 0 a 5, padrão 3): além do site da empresa, abre os primeiros
   resultados (menos redes, Google e contabilidade). Uma página só dá contato na validação se tiver o CNPJ da empresa,
   e só o trecho em volta dele (diretórios listam outras empresas na mesma página).
4. **Google Maps pela página** (`ler_maps`): lista → lugar que confere com o nome (na cidade, melhor); resultado
   único → o identificador do lugar vem da mesma busca da página. O lugar entra no formato do Places API e é gravado
   no lead (`validacao::maps_da_pagina`), então a validação o usa como se viesse da chave, sem gastar consulta.
5. **Probabilidade pela nota da qualificação**: cada estágio tem uma faixa (prospecção 5–30, qualificação 10–45,
   visita 20–55, proposta 30–70, negociação 50–90) e a nota põe a oportunidade dentro dela
   (`Estagio::probabilidade_com_nota`); sem ficha, a probabilidade padrão. A nota fica em
   `oportunidade.nota_qualificacao` (migração 0024, com a carga das fichas existentes) e a previsão usa a
   probabilidade gravada.
6. **Fila**: "Retomar" e "Pausar" na própria campanha e no quadro (comando `fila_pausar`).
7. **Tarefas**: a revisão comercial e o questionário da semana nova fecham os da semana passada (regras
   `revisao_comercial` e `questionario_uso`); títulos curtos (`cnpj::nome_curto`, `varredura::curto`).

8. **Navegador que não fecha**: no Windows o navegador entra num Job Object que morre com o Eng
   (`amarrar_ao_eng`); se o perfil ainda estiver preso (saída 21 do Chrome/Edge), abre num perfil reserva ao lado. O
   navegador sobe com `--disable-field-trial-config` (no Chromium de teste, as experiências ligadas por padrão
   travavam o redirecionamento por JavaScript da página do Google).

**Consequências.** A leitura da página do Google e do Maps não é um uso previsto nos termos do Google; o Eng a faz no
volume de um escritório, devagar, e o aviso está na tela de configuração. Os seletores das páginas do Google podem
mudar sem aviso: quando a lista vier vazia, a pesquisa segue com o site e a Receita, e o quadro mostra a verificação.
Os seletores do Maps foram conferidos na página real (lista e resultado único); os da busca do Google não puderam ser
conferidos do servidor de build (o Google pede verificação para endereços de data center).
