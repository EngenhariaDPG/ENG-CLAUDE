# ADR 0004 — MySQL embutido no instalador

**Contexto.** Instalar e configurar o MySQL à parte (e saber a senha do root) era a maior barreira para usar o Eng.

**Decisão.** O instalador traz um MySQL Community portátil mínimo (mysqld, mysqldump, mysql, DLLs, mensagens e dados
ICU: ~82 MB dos 1,4 GB do ZIP oficial). O Eng inicializa o banco em `%LOCALAPPDATA%\Eng`, gera a senha do root,
liga o servidor ao abrir e desliga ao fechar. Porta 3307 em 127.0.0.1 para não conflitar com outro MySQL.

**Consequências.**
- Instalador cresce de ~4 MB para ~30 MB (compressão lzma).
- O MySQL exige o Visual C++ Redistributable 2015-2022; o instalador confere e oferece instalar.
- Licença: MySQL Community é GPLv2. Para uso próprio, sem problema. Antes de vender o Eng a terceiros, revisar a
  licença (opções: licença comercial da Oracle, trocar por MariaDB, ou exigir que o cliente instale o MySQL).
- Continua possível usar um MySQL externo (Configurações → conexão), que desativa o embutido.
