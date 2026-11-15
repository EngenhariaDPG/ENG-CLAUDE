# ADR 0011 — Instalador sempre como atualização, componentes baixados e lançador da suíte

**Contexto.** O Eng vai virar uma suíte. O Denys definiu três regras para a distribuição (14/10/2026):

1. **Nunca existe "software novo": todo instalador é uma atualização do que já está instalado**, mesmo que mude o
   nome, o ícone ou tudo o mais.
2. **Um `.exe` instala tudo** o que os programas usam. Os componentes de terceiros são baixados **na hora da
   instalação, sempre na versão mais recente**.
3. **O modelo de IA não é instalado pelo instalador**: é escolhido e baixado dentro do Eng, em Configurações → IA local.

E pediu a primeira camada da suíte: um **lançador** com um aplicativo só, o **Eng Legacy** (o Eng 1.7 de hoje).

**Decisão.**
- **Identidade fixa da instalação** (nunca muda, em nenhuma versão): chave `HKCU\Software\Eng`, chave de
  desinstalação `Eng`, pasta `%LOCALAPPDATA%\Programs\Eng`, dados em `%LOCALAPPDATA%\Eng`, configuração em
  `%APPDATA%\eng`, identificador Tauri do aplicativo (`br.com.dpgengenharia.eng`, onde ficam os dados do WebView2).
  O instalador NSIS detecta a instalação existente e entra em modo atualização (já fazia isso desde a 1.x).
- **Atalho "Eng" sempre em `$INSTDIR\Eng.exe`.** Na 1.6 era o aplicativo; desde a 1.7 é o **lançador**
  (`apps/lancador`, Tauri), e o aplicativo virou `EngLegacy.exe` ("Eng Legacy"). Os atalhos antigos continuam
  funcionando. O lançador só lista e abre programas da mesma pasta; não tem regra de negócio nem acessa o banco.
- **Componentes** (`crates/core/src/componentes.rs`, comando `eng componentes instalar`, chamado pelo instalador):
  - PostgreSQL: versão menor mais nova do *major* em uso (lista oficial `versions.json` + binários da
    EnterpriseDB). Numa instalação nova, o major mais novo suportado até o máximo testado (`PG_MAJOR_MAXIMO`, hoje
    18). **O major nunca muda sozinho** com dados existentes (exigiria `pg_upgrade`).
  - llama.cpp: release mais nova do GitHub — CPU e Vulkan sempre; CUDA (com o par `cudart`) quando há placa NVIDIA.
  - Visual C++ Redistributable e WebView2: links oficiais da Microsoft, que sempre apontam para a última versão;
    só instala se faltar.
  - Cada componente baixa ao lado e troca no fim (uma falha não estraga o que já funcionava) e guarda a versão em
    `ENG_VERSAO.txt`; se a versão instalada já é a mais nova, não baixa de novo.
  - Sem internet: o instalador avisa e conclui; o Eng Legacy baixa o PostgreSQL ao abrir, e o motor de IA é
    baixado em Configurações → IA local. Fontes fora do ar: versões conhecidas como reserva.
- **Módulos futuros** entram no mesmo instalador e no mesmo lançador (um ícone por programa).

**Consequências.**
- A instalação precisa de internet (o pacote fica pequeno: ~40 MB).
- "Sempre a mais recente" tem risco: uma release nova do llama.cpp pode mudar opções do `llama-server`. Se
  acontecer, fixar a versão em `ConfigIa.versao_llama` e usar a reserva.
- Baixar CUDA só com placa NVIDIA economiza ~600 MB nos outros computadores.
- **Validado no Linux**: testes das regras de escolha de versão, filtro do pacote do PostgreSQL e lançador;
  compilação cruzada para Windows e execução no Wine. **Não validado**: os downloads reais (os sites estão bloqueados
  no ambiente de desenvolvimento) e a instalação num Windows de verdade.
