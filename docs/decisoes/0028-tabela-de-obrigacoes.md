# ADR 0028 — Tabela de obrigações: o que a atividade obriga a empresa a ter (2.25)

**Estado:** aceita (06/11/2026). Continua a exceção da ADR 0026 para a pesquisa de empresas.

**Contexto.** O Denys pediu "vai pra próxima etapa" depois da 2.24. A ordem combinada no documento *Fontes de dados
livres para a pesquisa de empresas do Eng* põe, depois das bases em lote, a **tabela de obrigações**: a regra fixa que
transforma "o que a empresa faz" em "o que ela é obrigada a ter", sem depender da IA, editada pelo escritório. Até a
2.24 o Raio-X só achava *sinais* (palavras no site, nas fontes); a obrigação legal pela atividade não aparecia.

**Decisão.**

1. **Grau de risco oficial da NR-4 no código.** O Anexo I da NR-4 (grau de risco 1 a 4 de cada uma das 673 classes da
   CNAE 2.0) foi extraído do texto oficial publicado pelo MTE (`nr-04-atualizada-2023.pdf`, redação da Portaria MTP
   nº 2.318/2022) e fica em `eng_crm::catalogo::nr4`, com o Anexo II resumido (a partir de quantos empregados o SESMT
   tem técnico e engenheiro de segurança). Não é editável: é norma. Grau 3 ou 4 indica a necessidade "segurança do
   trabalho". Quando o MTE publicar o Anexo I novo (está em consulta pública), a tabela é refeita.
2. **Regras editáveis em `crm.exigencia_cnae`** (migração 0016): começo do CNAE (2 a 7 dígitos), necessidade (tema do
   vocabulário), exigência (o que a empresa tem de ter ou fazer) e norma. A tabela chama-se `exigencia_cnae` porque
   `obrigacao` é a tabela das obrigações financeiras do Gestão, descontinuado (ADR 0025). Começa com 42 regras
   (construção → NR-18 e NR-35; postos e distribuidoras → NR-20; laticínios, usinas, hospitais, lavanderias,
   papel e química → NR-13; abate → NR-36; saúde → NR-32; hotéis, escolas, supermercados, academias e saúde → PMOC;
   metalurgia, plásticos, móveis, autopeças → NR-12; locação de máquinas e transporte de carga → frota e içamento;
   energia e instalações elétricas → NR-10). Nada é apagado (arquivar) e toda gravação é auditada.
3. **Aplicação.** O Raio-X aplica as regras ao CNAE principal (evidência forte) e aos secundários (média); o mesmo tema
   entra uma vez e a regra de prefixo mais longo ganha. Cada regra que casa vira evidência (fonte `obrigacoes`) com o
   tema da regra, e o tema leva aos serviços do catálogo como as outras evidências. A IA lê essas evidências como as
   outras e não decide obrigação.
4. **Tela "Tabela de obrigações"** (Cadastros): lista, filtro, criar, editar, arquivar, e, por regra, os serviços do
   catálogo que atendem aquela necessidade — com aviso das necessidades que nenhum serviço atende (serviço que falta
   oferecer ou marcar).
5. **Relação com as hipóteses de mercado.** As hipóteses (Vendas) continuam sendo a aposta comercial por setor; a
   tabela de obrigações é a exigência legal por atividade. As duas indicam serviço no Raio-X, cada uma com o seu
   motivo.

**Consequências.** Toda empresa com CNAE ganha pelo menos o grau de risco e, quase sempre, uma obrigação concreta, mesmo
sem site nem fontes públicas. O número de empregados não vem da Receita: o SESMT aparece como faixa ("a partir de 101
empregados"), não como obrigação certa.
