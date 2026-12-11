# Fase 17 — o Eng Campo e o ERP pelo Google Drive, fora do escritório

**Situação da fase:** em espera
**Início:** —
**Versões:** Eng ERP 1.19.0 e Eng Campo 1.8.0

**Objetivo:** o celular e o ERP trocam os dados pelo Google Drive do Denys, sem a mesma rede e sem custo.

**Pedido do Denys (11/12):** usar o Drive para o intercâmbio de dados, sem precisar estar na mesma rede. Ele não
pode pagar API nem mensalidade. A conta é um Gmail pessoal.

**Decisão do Denys (11/12):** a fase fica em espera e volta quando o projeto avançar. Até lá, o código mantém a
sincronia trocável (regra em `AGENTS.md`, "A sincronia do Eng Campo fica trocável").

**Caminhos estudados (11/12), todos sem custo para o Denys:**

| Caminho | Como funciona | Trabalho no programa | PC ligado para sincronizar |
| --- | --- | --- | --- |
| Tailscale | Rede privada grátis entre o PC e o celular; o servidor local de hoje fica igual. | pequeno: o QR leva também o endereço do Tailscale | sim |
| Google Drive | A caixa escondida do app no Drive; o ERP busca os pacotes depois. | grande: os requisitos F17-R01 a F17-R05 abaixo | não |
| AWS | Um servidor na nuvem. Recusado: grátis só por até 6 meses, depois cobra. | o maior | não |

Recomendação de 11/12: o Tailscale, pelo pouco trabalho; o Drive só se o Denys precisar sincronizar com o PC desligado.
Os requisitos abaixo são do caminho pelo Drive e continuam "proposto".

**Custo:** a API do Google Drive não cobra pelo uso. O projeto no Google Cloud não pede cartão. Os arquivos ocupam o
espaço do Gmail do Denys (15 GB grátis), e as fotos são a maior parte.

**Termos desta fase:**

| Termo | Significado | Não use |
| --- | --- | --- |
| caixa do Drive | A pasta escondida do app no Drive do Denys, que só o ERP e o Eng Campo veem. | nuvem, servidor |
| pacote | Um arquivo cifrado na caixa do Drive com dados de um lado para o outro. | lote, backup |
| caminho da sincronia | Por onde a sincronia passa: o Wi-Fi do escritório ou o Drive. | modo, canal |

### F17-R01 — A conta Google no ERP e no celular

**Situação:** proposto

**Requisito:** o Denys liga a conta Google uma vez no ERP e uma vez no celular.

**Como fazer:**
1. No ERP, dê "Ligar o Google Drive" nas configurações do celular.
2. Abra o login do Google no navegador e guarde a autorização no ERP.
3. No celular, dê "Ligar o Google Drive" em Ajustes, com o login do próprio Android.
4. Peça só o acesso à pasta escondida do app (escopo `drive.appdata`).
5. Mostre a conta ligada e dê "Desligar".

**Como conferir:** teste `[F17-R01]` com o Google simulado, e o Denys liga a conta nos dois lados.

### F17-R02 — A sincronia pelo Drive

**Situação:** proposto

**Requisito:** fora do escritório, "Sincronizar" no celular troca os dados pela caixa do Drive.

**Como fazer:**
1. Fora do Wi-Fi do escritório, use a caixa do Drive.
2. Mande na caixa as mudanças, as inspeções, os laudos e as fotos do celular.
3. Baixe da caixa a cópia mais nova do ERP e os PDFs pedidos.
4. No ERP, confira a caixa a cada 5 minutos e com o botão "Buscar no Drive agora".
5. Leve o que chegou do celular para "Vindos do celular", como hoje.
6. Depois de importar, mande na caixa a cópia nova e a resposta de cada mudança.
7. Mostre no celular o caminho da última sincronia e a hora dela.

**Como conferir:** teste `[F17-R02]` de banco com o Drive simulado, e ponta a ponta `fase17.py`.

### F17-R03 — Os dados cifrados na caixa

**Situação:** proposto

**Requisito:** cada pacote vai cifrado com a chave do pareamento.

**Como fazer:**
1. Cifre cada pacote com a chave do pareamento (AES-GCM).
2. Recuse o pacote que não abre com a chave.
3. Apague da caixa o pacote já importado e confirmado.
4. Guarde na caixa só o necessário para a sincronia.

**Como conferir:** teste `[F17-R03]`: o pacote não abre sem a chave, e o pacote alterado é recusado.

### F17-R04 — O pareamento sem a mesma rede

**Situação:** proposto

**Requisito:** o celular pareia lendo o código QR do ERP de qualquer lugar.

**Como fazer:**
1. Leve no código QR a chave do pareamento e o aviso de que o ERP usa o Drive.
2. Pareie o celular sem falar com o ERP pela rede.
3. Na primeira sincronia pelo Drive, baixe a cópia do ERP.

**Como conferir:** teste `[F17-R04]` do front e ponta a ponta `fase17.py`.

### F17-R05 — O roteiro do projeto no Google Cloud

**Situação:** proposto

**Requisito:** o manual ensina o Denys a criar uma vez o projeto gratuito no Google Cloud.

**Como fazer:**
1. Escreva no manual os passos: o projeto, a API do Drive, a tela de consentimento e os dois clientes OAuth.
2. Dê no site da DPG a página de política de privacidade que o Google pede para publicar o app.
3. Explique a publicação do app, para a autorização não vencer a cada 7 dias.
4. Leia no ERP os identificadores dos clientes OAuth; não ponha nenhum segredo no repositório.

**Como conferir:** o Denys segue o roteiro e liga a conta nos dois lados.
