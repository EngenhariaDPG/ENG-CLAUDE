# ADR 0012 — Eng Servidor, banco por módulo e programas da suíte (2.0)

**Contexto.** O Denys aprovou as fases 2, 3 e 4 juntas (15/10/2026), com a Prospecção dentro do CRM e todos os
programas entregues de uma vez. O plano original da Fase 3 era dividir o núcleo em uma biblioteca Rust por módulo.
O mapa de dependências mostrou ciclos entre os módulos (Base ↔ CRM; CRM → Projetos → Financeiro → CRM;
Agenda ↔ Contratos): regras que atravessam módulos numa transação só (o aceite da proposta cria projeto e títulos).
Quebrar isso seria reescrever regras maduras e testadas.

**Decisão.**

1. **Eng Servidor** (`crates/servidor`, `apps/servidor` → `EngServidor.exe`): o núcleo roda **uma vez só**.
   - Processo do usuário em segundo plano, sem janela; liga com o Windows (chave `Run` do usuário) e, se não estiver
     no ar, qualquer programa o liga. Não é um serviço do Windows: dispensaria permissão de administrador e os dados
     ficam no perfil do usuário.
   - Dono do PostgreSQL embutido e das tarefas de fundo (backup, agenda automática, fila de campanhas, e-mail, vigia).
   - API local `POST /api/<comando>`, só em 127.0.0.1, com token (`x-eng-token`) guardado em
     `%APPDATA%\eng\servidor.toml`. `GET /saude`, `POST /parar` (`EngServidor --parar`).
   - Contrato em `crates/protocolo` (Camada D): erro, endereço, cliente, lista de programas.
2. **Programas como janelas do servidor** (`crates/shell` + `apps/<programa>` + `app/src-tauri` para o Legacy):
   Eng Base, CRM, Projetos, Financeiro, Prazos, Painel e Eng Legacy. Cada um tem `.exe`, ícone, identificador e
   instância próprios, e o mesmo frontend (`app/dist`); `app/src/lib/programas.ts` diz quais telas são de quem.
   Tela de outro programa → abre aquele programa nela (`--rota=`; aberto, recebe o evento `eng:rota`).
   O Eng Legacy continua com tudo, como reserva, até o Denys confirmar que os programas novos cobrem o uso.
3. **Fase 3 = separação no banco, não em bibliotecas**: cada módulo tem a sua área (*schema*) — `base`, `crm`,
   `projetos`, `financeiro`, `prazos`, `plataforma` — e é o único dono das tabelas dela (`crates/core/src/modulos.rs`,
   migração `0003`). As consultas continuam sem schema (`search_path` em toda conexão). Testes: toda tabela na área
   do dono e todo comando da API com módulo dono. O núcleo continua um crate só, atrás do servidor; como nenhum
   programa carrega o núcleo, isso não acopla os programas.

**Consequências.**
- Abrir vários programas não duplica e-mail, backup nem fila; fechar uma janela não desliga o banco.
- Os programas ficam leves (~6 MB, sem banco nem regras); o servidor tem o núcleo inteiro.
- `eng serve` (navegador) e a CLI ainda criam o núcleo no próprio processo: não usar `eng serve` junto com o
  Eng Servidor (os dois fariam as tarefas de fundo).
- Tabela nova: sempre com o schema do dono (`crm.nova_tabela`) e registrada em `modulos.rs`.
- Separar o núcleo em bibliotecas fica para quando houver necessidade concreta (ex.: o Eng Campo offline).
