# ADR 0040 — O Eng ERP: outro produto na mesma base (ERP 0.1)

**Estado:** aceita (13/11/2026). Pedido do Denys, depois de definir o ERP em conversa (documento "Eng ERP — definição
da 1ª versão"): "defina exatamente como vc vai fazer tudo isso, e inicie a criar o software". Decisões dele na
definição: empresa de uma pessoa só; só local, um computador; orçamento e proposta no ERP e, por enquanto, também no
Comercial ("deixe nos dois"); NFS-e e boleto manuais na v1; **o financeiro como complemento à parte, instalado como
add-on, sem interface própria, funcionando dentro do ERP** ("pra facilitar a alteração devido a mudanças em regimes
tributários e mudança de leis"); aproveitar os dados antigos do Eng Gestão; mesmo estilo do Comercial com outra
paleta e outros ícones; **aproveitar o modelo de IA já baixado pelo Comercial** ("não ter que baixar ele 2 vezes");
o AFFiNE não é integrado — o que se integra depois é o nosso software sobre o motor dele (o Eng Projetos), e o ERP
já tem de estar pronto para isso; "o código sempre deve ser comentado e facilitado pra manutenção".

**Decisão.**

1. **Mesmo repositório, outro produto.** O ERP fica em `erp/` (crates `eng-erp-*`, migrações próprias em
   `erp/migrations`, instalador em `erp/instalador`) e as telas em `app/src/erp` (construídas à parte em
   `app/dist-erp`, `pnpm build:erp`). Reaproveita sem copiar a base comum: `eng-plataforma` (erros, comandos tipados,
   estados, auditoria), `eng-sistema` (banco, PostgreSQL embutido, IA local, backup, cofre) e o kit de telas
   (`$lib/ui`, `$lib/kit`, `$lib/canal`). Nada do CRM ou da prospecção entra no ERP.
2. **Identidade própria** (`eng_protocolo::identidade`): o que muda de um produto para o outro fica numa
   `Identidade` escolhida uma vez no `main` (`identidade::definir`); quem não escolhe é o Comercial, com os valores de
   sempre (a ADR 0011 continua valendo para ele). ERP: `%LOCALAPPDATA%\Programs\Eng ERP` (`EngERP.exe`),
   `%LOCALAPPDATA%\Eng ERP`, `%APPDATA%\eng-erp\eng-erp.toml`, `HKCU\Software\Eng ERP`, desinstalação "Eng ERP",
   PostgreSQL embutido na porta 5434 (o do Comercial é a 5433) com o banco `eng_erp`. A regra "todo instalador é uma
   atualização" vale dentro de cada produto.
3. **Sem servidor à parte no ERP.** O `EngERP.exe` roda a janela e o núcleo no mesmo processo (comando Tauri
   `chamar` → `eng_erp_nucleo::App::chamar`): liga o banco ao abrir e desliga ao fechar. O `eng-erp serve` (crate
   `eng-erp-servidor`) é o ERP no navegador, para desenvolver e para os testes de ponta a ponta; o `cli\eng-erp.exe`
   também baixa o PostgreSQL (`componentes instalar`) e desliga o banco (`db parar`) para o instalador.
4. **Banco por produto, código comum.** `eng_sistema::db::conectar_com(cfg, &Esquema)` recebe as migrações e as
   áreas de cada produto; a migração 0001 do ERP repete a área `plataforma` (auditoria, parâmetros, sequências) com
   os mesmos nomes do Comercial, para o código comum funcionar igual. Cada módulo do ERP tem a sua área e é dono das
   suas tabelas (`eng_erp_nucleo::modulos`, conferido por teste contra as migrações).
5. **IA aproveitada entre os produtos.** `ConfigIa::aproveitar_outros` (ligado por padrão): antes de baixar, o
   produto procura o mesmo modelo e o mesmo motor na pasta de IA do outro (`%LOCALAPPDATA%\<irmão>\ia`) e usa o
   arquivo de lá, sem copiar. `ia::modelos_dos_outros` lista o que o outro baixou e `ia_usar_de_outro` passa a
   usar um deles. A tela da IA ficou num painel comum (`eng_sistema::ia::PainelIa`), usado pelos dois produtos — o
   Comercial ganhou o mesmo botão para usar o modelo do ERP.
6. **Financeiro como complemento** (a partir da 0.6): programa sem janela (`eng-erp-financeiro.exe`, em
   `complementos\financeiro`), assinado, com versão e instalador próprios; o ERP confere o manifesto e a assinatura,
   liga o complemento e conversa pelos mesmos comandos tipados; as telas vêm no pacote e abrem na janela do ERP.
   Nome escolhido para não bater com o `EngFinanceiro.exe` que o instalador do Comercial ainda fecha e apaga.
7. **Pronto para o Eng Projetos:** códigos estáveis, a auditoria como fila de avisos (como no Comercial, ADR 0039) e,
   na 0.7, a porta de integração aceitando mais de um programa, cada um com a sua chave. O futuro programa não pode
   se chamar `EngProjetos.exe` (o instalador do Comercial fecha esse nome).
8. **Código comentado** (pedido permanente): todo arquivo com `//!` dizendo o que faz e onde se encaixa, todo item
   público com `///`, cada módulo com um `LEIA-ME.md` (tabelas, comandos, regras, avisos), regra com teste.

**Consequências.** O Comercial não muda de comportamento (os testes dele passam iguais); mudaram por baixo o caminho
das pastas e portas (agora pela identidade), a conexão (`conectar_com`), a IA (painel comum e o aproveitamento do
outro produto) e o front (o canal `canal.ts` separado dos tipos, roteador genérico, abertura e menu configuráveis).
Pendente para uma versão do Comercial: a desinstalação dele pergunta se apaga a pasta da IA sem saber que o ERP pode
estar usando o modelo (o ERP volta a mostrar "não instalada" e oferece baixar, sem perder nada além do arquivo).
