# ADR 0050 — O Eng HVAC: terceiro produto na mesma base

**Estado:** proposta (20/11/2026), espera o aceite do Denys. Pedido dele: um software de dimensionamento de
ar-condicionado que cubra o projeto inteiro (normas, carga térmica, vazões, seleção, redes, memorial, especificação,
folhas, BIM e simulação), com a documentação "num repositório, como uma pasta à parte", para dar continuidade; "se
não conseguir criar um repositório, pode usar o mesmo do Eng". Esta sessão não pôde criar um repositório novo no
GitHub, então a proposta é a mesma solução do Eng ERP (ADR 0040). "O código sempre deve ser comentado e facilitado
pra manutenção."

**Decisão proposta.**

1. **Mesmo repositório, outro produto.** O Eng HVAC fica em `hvac/` (crates `hvac-*`, programa em
   `hvac/apps/desktop`, bibliotecas iniciais em `hvac/dados`, testes de referência em `hvac/testes`, instalador em
   `hvac/instalador`) e as telas em `app/src/hvac` (construídas à parte, como o ERP). Reaproveita sem copiar a base
   comum: `eng-plataforma`, `eng-protocolo` (identidade) e o kit de telas (`$lib/ui`, `$lib/kit`).
2. **Mesma tecnologia dos outros produtos**: Tauri 2, motor em Rust no mesmo processo, telas em Svelte 5 com
   TypeScript e Tailwind. Para desenho: PixiJS (2D, WebGL) e three.js (3D, fase 5). Nenhum cálculo de engenharia
   no front-end.
3. **Identidade própria** (`eng_protocolo::identidade`), como o ERP: `%LOCALAPPDATA%\Programs\Eng HVAC`
   (`EngHVAC.exe`), `%LOCALAPPDATA%\Eng HVAC`, `%APPDATA%\eng-hvac`, `HKCU\Software\Eng HVAC`, desinstalação
   "Eng HVAC". A regra "todo instalador é uma atualização" (ADR 0011) vale dentro do produto.
4. **Sem PostgreSQL.** Cada obra é um arquivo `.enghvac` (SQLite pelo `sqlx`), portátil e guardado junto da ART. As
   bibliotecas (clima, materiais, normas, padrão de folha) e o cadastro de equipamentos ficam em SQLite na pasta do
   usuário. O projeto guarda cópia do que usou, para nunca mudar sozinho.
5. **Conversa com o Eng CRM só pelo Eng Servidor** (`eng-protocolo`), para ler clientes e obras. Nunca escreve no
   banco do CRM.
6. **Normas como dados.** Cada exigência é uma regra (norma, edição, item, tipo de ambiente, parâmetro, valor,
   unidade, UF ou município). O texto das normas não entra no repositório; só parâmetros e referências.
7. **Fora da regra da 3.0.** Como o ERP, o Eng HVAC é um produto novo e não muda nada no Eng CRM. Pede o mesmo tipo
   de exceção que a ADR 0040.

**Consequências.**

- Os documentos de partida estão em `hvac/docs` (especificação e documentação técnica), com as versões vivas
  ligadas no `hvac/LEIA-ME.md`.
- A fase 0 (fundação) só começa depois do aceite. Ela acrescenta os crates `hvac-*` ao workspace da raiz e uma
  identidade nova em `eng-protocolo`.
- Ainda não decidido: a cor própria do produto nas telas e se a leitura do Eng CRM entra já na fase 1.
