# Fase 32 — os dados do celular para um computador novo

**Situação da fase:** feita (22/12/2026)
**Início:** 48b0f50
**Versões:** Eng Campo 1.11.0 e Eng ERP 1.26.1

**Objetivo:** levar para um computador novo tudo o que está no celular. O Denys formatou o computador e perdeu o banco
do ERP. Os clientes, as obras e os equipamentos continuam no Eng Campo.

**O que a investigação mostrou no celular:**
- O celular marca cada mudança como enviada e não manda de novo. Para o ERP novo, nada chega.
- A sincronia troca a cópia do celular pela do ERP. O ERP vazio deixa no celular só as mudanças.

**O que a investigação mostrou nas fotos e na chave:**
- As fotos das vistorias enviadas ficaram no cofre do computador antigo. O celular apagou as cópias dele.
- A chave do APK voltou (o Denys mandou em 22/12): o 1.11 instala por cima, sem apagar os dados.

### F32-R01 — Enviar tudo para um computador novo

**Situação:** aceito

**Requisito:** em Ajustes, o botão "Enviar tudo para um computador novo" manda de novo ao ERP tudo o que o celular
guarda.

**Como fazer:**
1. Peça a confirmação e diga para parear com o ERP novo antes.
2. Marque como não enviadas todas as mudanças que esperam no celular.
3. O arquivo anexado no celular volta a subir para o cofre do ERP novo.
4. Sincronize. No ERP, o Denys aceita em Equipamentos → Vindos do celular → Aceitar tudo.

**Como conferir:** os testes `f32_r01_*`.

### F32-R02 — A cópia de segurança

**Situação:** aceito

**Requisito:** em Ajustes, o botão "Cópia de segurança" grava tudo o que o celular guarda num arquivo só.

**Como fazer:**
1. Junte as lojas do celular num arquivo JSON: a cópia, a fila, as mudanças, as fotos e os arquivos.
2. Deixe a chave do pareamento fora do arquivo.
3. Abra o compartilhar do Android com o arquivo (Drive, e-mail, WhatsApp).

**Como conferir:** os testes `f32_r02_*`.

### F32-R03 — A cópia anterior fica guardada

**Situação:** aceito

**Requisito:** antes de trocar a cópia do celular pela do ERP, o celular guarda a cópia anterior.

**Como fazer:**
1. Na sincronia, grave a cópia anterior como "dados-anterior" antes de gravar a nova.
2. A cópia de segurança leva a cópia anterior junto.

**Como conferir:** os testes `f32_r03_*`.

### F32-R04 — O ERP aceita a vistoria sem as fotos que ficaram no computador antigo

**Situação:** aceito

**Requisito:** a vistoria que cita uma foto fora do cofre entra sem essa foto e diz quantas faltaram.

**Como fazer:**
1. Ao gravar a vistoria, tire as fotos e as assinaturas que não estão no cofre.
2. Escreva nas observações quantas fotos ficaram no computador antigo.

**Como conferir:** os testes `f32_r04_*`.
