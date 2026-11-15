# ADR 0019 — Eng BI: o RustBI na suíte, com os dados do Eng (2.10)

**Estado:** aceita (22/10/2026), implementada na 2.10.0 (não validada no Windows real).

**Contexto.** O Denys enviou o código do RustBI (BI desktop em Rust no estilo do Power BI: motor colunar com DAX,
modelo estrela, relatórios com colunas, barras, linhas, pizza, tabela, cartão e segmentação, filtro cruzado, arquivo
`.rbix`) e explicou (22/10/2026): "a ideia é que o usuário crie o BI conforme precisar, mas que os dados do Eng possam
ser usados no BI". Ou seja: o BI não é um painel pronto; é a ferramenta do engenheiro, e o Eng é uma fonte de dados
dela. É adição: nenhuma tela do Eng saiu (Painel, Revisão da semana e Resultado do projeto continuam).

**Decisões.**

1. **Programa da suíte "Eng BI"** (`EngBI.exe`, id `bi`): no lançador, no menu Iniciar e no instalador (ADR 0011). O
   código veio como estava (`crates/bi-engine` = motor, `apps/bi` = interface, egui 0.29); a cópia antiga em `src/` do
   pacote enviado não era compilada e ficou de fora.
2. **O Eng é uma fonte de dados**, como o "Obter dados" do Power BI: a janela **Dados do Eng** lista as tabelas
   (Empresas, Oportunidades, Propostas — só a revisão vigente —, Projetos com faturado/recebido/horas, Títulos, Horas,
   OS) e o engenheiro marca as que quer. O núcleo entrega tudo pronto para análise (`bi.rs`, comando `bi_dados`, só
   leitura, sem arquivados, rótulos em português); o Eng BI busca pelo Eng Servidor (`eng-protocolo::Cliente`) — nunca
   direto no banco.
3. **As tabelas chegam modeladas** (`apps/bi/src/eng.rs`): Calendário dos anos que aparecem nos dados, fatos ligados a
   Empresas e ao Calendário, Horas e OS ligadas a Projetos. Medidas prontas (pipeline, taxa de conversão, valor
   fechado, receitas, resultado, contratado, aditivos, margem, valor da hora…) vêm só se ele marcar a opção, e só das
   tabelas trazidas — aparecem no painel Campos para usar ou não.
4. **O relatório começa em branco** e é do engenheiro: fica em `%APPDATA%\eng\bi\Eng.rbix` e abre do jeito que ele
   deixou. **Atualizar** busca de novo só as tabelas do Eng que estão no relatório: medidas, colunas calculadas,
   páginas e tabelas de CSV ficam. **Páginas de exemplo** (Comercial, Financeiro, Projetos) é um botão opcional para
   quem quer um ponto de partida; nunca substitui páginas que ele montou.
5. Botão **Eng BI** nas telas Vendas, Financeiro e Projetos abre o programa.
6. Dinheiro chega ao BI como número (o motor calcula em `f64`); o valor oficial continua sendo o `Decimal` do banco.

**Consequências.** Dois egui na mesma suíte (0.37 no Eng Project, 0.29 no Eng BI) até alguém atualizar o RustBI; os
binários são independentes. Dados grandes (dezenas de milhares de linhas) vão inteiros a cada atualização — se pesar,
o próximo passo é filtrar por período no `bi_dados`.
