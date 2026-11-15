# ADR 0015 — Horas por projeto e fase (2.6) e o Eng Campo no Android (2.7)

**Estado:** aceita (17/10/2026). Horas implementadas na 2.6.0 e Eng Campo na 2.7.0 (não validados no Windows real
nem num celular de verdade).

**Contexto.** Comparando o Eng com os programas do mercado (Produttivo, Projetar.me, Archioffice e outros), o Denys
escolheu trazer três coisas que faltavam — aplicativo de campo com foto e assinatura, controle de horas por fase para
saber se o projeto deu lucro, e trabalho em equipe/acesso de fora — e deixar de fora a empresa por trás (suporte) e a
emissão de nota fiscal. Conversa de 17/10/2026.

**Decisões do Denys.**

1. **Acesso:** só na rede do escritório por enquanto. Nada de nuvem nem de porta aberta para a internet; o servidor
   continua no computador do escritório.
2. **App de campo:** aplicativo **Android nativo** (Eng Campo), que trabalha sem internet e sincroniza no Wi-Fi do
   escritório.
3. **Equipe:** só o Denys por enquanto. Sem usuários, perfis nem permissões; as horas são dele.

**Decisões de projeto (horas, 2.6).**

- **Apontamento** (`projetos.apontamento`): horas num projeto e, se quiser, numa fase e numa OS, lançadas à mão
  ("1:30", "2h", "45min", "1,5") ou pelo **cronômetro**. O cronômetro grava o início no banco (sobrevive a fechar o
  Eng); ao parar, os minutos são arredondados para cima (mínimo 1, máximo 24 h). Um cronômetro correndo por vez
  (índice único parcial), visível na barra de cima de todos os programas.
- **Custo da hora** no cadastro do escritório (Configurações): pró-labore + despesas fixas ÷ horas trabalhadas no mês.
  Um número só, porque é uma pessoa só.
- **Resultado do projeto:** margem = contratado − horas × custo da hora − despesas (contas a pagar ligadas ao
  projeto, exceto canceladas). Também mostra **quanto a hora rendeu** = (contratado − despesas) ÷ horas, para
  comparar com o custo da hora. Usa o contratado (não o recebido) porque é a pergunta "esse preço valeu a pena?".
- **Horas previstas** no projeto e em cada fase; a tela mostra previsto × gasto e destaca o que passou de 100%.
- Lançamentos são retirados (arquivados), nunca apagados; não se edita um apontamento com o cronômetro correndo.

**Eng Campo (2.7) — o que foi combinado.** OS do dia no celular, checklist do serviço, fotos, assinatura do cliente
na tela, funciona sem internet e sincroniza com o servidor na rede do escritório; pareamento pelo QR code mostrado no
Eng; relatório de vistoria em PDF gerado no escritório com as fotos e a assinatura.

**Decisões de projeto (Eng Campo, 2.7).**

- **App nativo em Kotlin + Jetpack Compose** (`android/`), Android 8 ou mais novo, sem Google Play: o APK vai dentro
  do instalador do Eng (`campo\EngCampo.apk`) e o Eng Servidor o entrega ao celular (`/campo/eng-campo.apk`). A
  versão do app é a da suíte. Assinado com `android/eng-campo.jks` (a chave fica no repositório, que é privado: sem
  ela o Android recusa atualizar o app).
- **Rede:** porta 47322, HTTP simples na rede local (sem TLS: a rede é a do escritório e o celular só fala com o IP
  do QR). Aberta em todas as interfaces só depois do primeiro QR gerado; nela só as rotas `/campo/*`. A API local
  segue presa a 127.0.0.1.
- **Pareamento:** QR com `http://<ip>:47322/campo/parear?c=<código>&h=<outros ips>` — a câmera comum abre a página de
  download; o app lê o mesmo QR. Código de 8 caracteres, uso único, 10 minutos. Cada aparelho recebe um token de 32
  caracteres; o banco guarda só o sha256. "Desligar" o aparelho corta o acesso.
- **Sem internet:** o celular guarda as OS da última sincronização e uma fila de operações (checklist, status,
  anotação, foto, assinatura), aplicadas por cima da lista na tela. Envia uma por vez, na ordem. Fotos, anotações e
  assinaturas têm `uid` gerado no celular: reenviar não duplica. Recusa do Eng (4xx) vira aviso no app e a fila
  segue; falta de rede para e tenta depois.
- **Fotos** reduzidas no celular para 1600 px (JPEG 82) e endireitadas pelo EXIF; assinatura em PNG recortado. Tudo
  vai para o cofre de arquivos. Uma assinatura valendo por OS (a nova arquiva a anterior).
- **"Cheguei" atrasado não reabre OS** já concluída no escritório.
- **Relatório de vistoria** em HTML (A4) gerado pelo núcleo e impresso pelo Eng, como a GRD: PDF pelo "Microsoft
  Print to PDF".
- Ficou para depois: localização (GPS) nas fotos, criar OS pelo celular, mais de um técnico.

**Consequências.** Quando houver equipe, o apontamento ganha a pessoa e o custo da hora passa a ser por pessoa; o
acesso de fora exigirá autenticação de verdade no servidor (hoje ele confia na rede local).
