; Instalador do Eng (NSIS). Gera Eng-<versao>-setup.exe.
; Uso: makensis -DVERSAO=2.22.0 -DORIGEM=<pasta com Eng.exe, EngServidor.exe, WebView2Loader.dll, cli\eng.exe> eng.nsi
;
; REGRA (ADR 0011): todo instalador é uma ATUALIZAÇÃO da instalação existente, mesmo que o nome ou o
; ícone dos programas mudem. A identidade da instalação nunca muda: chave HKCU\Software\Eng, chave de
; desinstalação "Eng", pasta $LOCALAPPDATA\Programs\Eng, dados em %LOCALAPPDATA%\Eng e configuração em
; %APPDATA%\eng. O atalho "Eng" sempre aponta para $INSTDIR\Eng.exe (desde a 2.22, ADR 0025, o próprio
; Eng Comercial: o Eng ficou só com o Comercial; os outros programas saem pela macro ApagarProgramasAntigos).
;
; Componentes de terceiros (PostgreSQL, llama.cpp, Visual C++, WebView2) são baixados na instalação,
; sempre na versão mais nova (`eng componentes instalar`). O modelo de IA NÃO: é escolhido dentro do
; Eng, em Configurações → IA local.
;
; Parâmetros: /S (silencioso) · /AUTO (chamado pelo próprio Eng: só a barra de progresso e reabre no fim)

Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "FileFunc.nsh"
!include "WordFunc.nsh"
!include "Sections.nsh"

!ifndef VERSAO
  !define VERSAO "0.1.0"
!endif
!ifndef ORIGEM
  !define ORIGEM "..\dist-windows\Eng"
!endif
!define VCREDIST_URL "https://aka.ms/vs/17/release/vc_redist.x64.exe"
!define WEBVIEW2_URL "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
!define CHAVE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Eng"

; 2.38: o Comercial passa a se chamar Eng CRM na tela, no atalho e na lista de programas; a identidade
; (pasta, registro, chave de desinstalação, Eng.exe) continua a mesma: é atualização da mesma instalação
Name "Eng CRM ${VERSAO}"
OutFile "Eng-${VERSAO}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Eng"
InstallDirRegKey HKCU "Software\Eng" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "Eng CRM"

Var Modo            ; instalar | atualizar | reinstalar | voltar
Var VersaoAnterior
Var Auto            ; 1 = chamado pelo Eng (atualização automática)

!define MUI_ICON "..\assets\icones\eng-lancador\eng-lancador.ico"
!define MUI_UNICON "..\assets\icones\eng-lancador\eng-lancador.ico"
!define MUI_ABORTWARNING
; 2.5: visual "mesa de desenho" (tools/gerar_imagens_instalador.py)
!define MUI_WELCOMEFINISHPAGE_BITMAP "imagens\boas-vindas.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "imagens\boas-vindas.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "imagens\cabecalho.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "imagens\cabecalho.bmp"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Eng.exe"
; F7-R04 (fase 7): "Abrir o Eng CRM" vem marcado (é o padrão do MUI; não definir MUI_FINISHPAGE_RUN_NOTCHECKED)
!define MUI_FINISHPAGE_RUN_TEXT "Abrir o Eng CRM"

; F7-R03 (fase 7): a boas-vindas tem no máximo três linhas; o resto fica no LEIA-ME e nas Configurações
!define MUI_WELCOMEPAGE_TEXT "Instala o Eng CRM e o banco de dados dele.$\r$\nPrecisa de internet: baixa o banco e a IA.$\r$\nSeus dados ficam guardados ao desinstalar."
!define MUI_PAGE_CUSTOMFUNCTION_PRE PreBoasVindas
!define MUI_PAGE_CUSTOMFUNCTION_SHOW MostrarBoasVindas
!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_CUSTOMFUNCTION_PRE PularNaAtualizacao
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_PAGE_CUSTOMFUNCTION_PRE PreFim
!insertmacro MUI_PAGE_FINISH
; F7-R04 (fase 7): a desinstalação começa dizendo o que acontece com os dados e onde eles ficam
!define MUI_WELCOMEPAGE_TITLE "Desinstalar o Eng CRM"
!define MUI_WELCOMEPAGE_TEXT "O programa sai deste computador. Os dados ficam:$\r$\n$\r$\n• banco, anexos e IA: %LOCALAPPDATA%\Eng$\r$\n• backups e exportações: Documentos\Eng$\r$\n• configuração: %APPDATA%\eng$\r$\n$\r$\nAo instalar de novo, tudo volta como estava. Para apagar os dados, apague essas pastas depois."
!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

VIProductVersion "${VERSAO}.0"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "ProductName" "Eng CRM"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileDescription" "Instalador do Eng CRM"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileVersion" "${VERSAO}"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "LegalCopyright" "Eng. Denys Pinto Gonçalves"

; F7-R03 (fase 7): cada etapa aparece acima da barra como "Baixando o banco de dados e a IA, 4 de 5";
; os detalhes de cada etapa (arquivo por arquivo) vão só para a lista de detalhes
!define ETAPAS 5
!macro Etapa NUMERO TEXTO
  SetDetailsPrint both
  DetailPrint "${TEXTO}, ${NUMERO} de ${ETAPAS}"
  SetDetailsPrint listonly
!macroend
; um detalhe da etapa: só na lista de detalhes, para a etapa continuar acima da barra (as chamadas a
; plugins, como o nsExec, voltam o modo de antes; por isso o modo é posto de novo a cada detalhe)
!macro Detalhe TEXTO
  SetDetailsPrint listonly
  DetailPrint "${TEXTO}"
!macroend

; ------------------------------------------------------------------ páginas

Function PreBoasVindas
  ${If} $Auto == "1"
    Abort
  ${EndIf}
FunctionEnd

Function MostrarBoasVindas
  ${If} $Modo == "atualizar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Atualizar o Eng CRM"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:Atualiza o Eng CRM $VersaoAnterior para a ${VERSAO}.$\r$\nSeus dados e a IA local continuam como estão.$\r$\nSe o Eng CRM estiver aberto, ele é fechado antes."
  ${ElseIf} $Modo == "reinstalar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Reinstalar o Eng CRM ${VERSAO}"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:Troca os arquivos do programa por cópias novas.$\r$\nSeus dados e a IA local não são tocados.$\r$\nClique em Avançar para reinstalar."
  ${ElseIf} $Modo == "voltar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Voltar o Eng CRM para a ${VERSAO}"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:Instalada: $VersaoAnterior. Esta: ${VERSAO}.$\r$\nFaça um backup antes, em Configurações, Backup.$\r$\nClique em Avançar para continuar."
  ${EndIf}
FunctionEnd

Function PularNaAtualizacao
  ${If} $Modo != "instalar"
    Abort
  ${EndIf}
FunctionEnd

Function PreFim
  ${If} $Auto == "1"
    Abort ; .onInstSuccess reabre o Eng
  ${EndIf}
FunctionEnd

Function .onInstSuccess
  ${If} $Auto == "1"
    Exec '"$INSTDIR\Eng.exe"'
  ${EndIf}
FunctionEnd

;  ------------------------------------------------------------------ programas antigos

; programas da 2.0 que a 2.1 juntou em Eng Comercial, Técnico e Gestão (ADR 0013), o Eng Legacy
; (removido na 2.3) e, na 2.22 (ADR 0025), tudo o que não é o Comercial — que passou a ser o Eng.exe
!macro ApagarProgramasAntigos
  Delete "$INSTDIR\EngLegacy.exe"
  Delete "$SMPROGRAMS\Eng\Eng Legacy.lnk"
  Delete "$INSTDIR\EngBase.exe"
  Delete "$INSTDIR\EngCRM.exe"
  Delete "$INSTDIR\EngProjetos.exe"
  Delete "$INSTDIR\EngFinanceiro.exe"
  Delete "$INSTDIR\EngPrazos.exe"
  Delete "$INSTDIR\EngPainel.exe"
  Delete "$SMPROGRAMS\Eng\Eng Base.lnk"
  Delete "$SMPROGRAMS\Eng\Eng Projetos.lnk"
  Delete "$SMPROGRAMS\Eng\Eng Financeiro.lnk"
  Delete "$SMPROGRAMS\Eng\Eng Prazos.lnk"
  Delete "$SMPROGRAMS\Eng\Eng Painel.lnk"
  Delete "$INSTDIR\EngComercial.exe"
  Delete "$INSTDIR\EngTecnico.exe"
  Delete "$INSTDIR\EngGestao.exe"
  Delete "$INSTDIR\EngProject.exe"
  Delete "$INSTDIR\EngBI.exe"
  Delete "$INSTDIR\EngFluxos.exe"
  Delete "$SMPROGRAMS\Eng\Eng Comercial.lnk"
  Delete "$SMPROGRAMS\Eng\Eng Técnico.lnk"
  Delete "$SMPROGRAMS\Eng\Eng Gestão.lnk"
  Delete "$SMPROGRAMS\Eng\Eng Project.lnk"
  Delete "$SMPROGRAMS\Eng\Eng BI.lnk"
  Delete "$SMPROGRAMS\Eng\Eng Fluxos.lnk"
  Delete "$INSTDIR\campo\EngCampo.apk"
  RMDir "$INSTDIR\campo"
!macroend

; ------------------------------------------------------------------ Eng aberto

; $0 = 1 se o processo $R9 (ex.: Eng.exe) estiver rodando
Function ProcessoRodando
  nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq $R9" /NH'
  Pop $1
  Pop $2
  StrCpy $0 0
  StrLen $3 $R9
  StrCpy $4 0
  laco:
    StrCpy $5 $2 $3 $4
    StrCmp $5 "" fim
    StrCmp $5 $R9 achou
    IntOp $4 $4 + 1
    Goto laco
  achou:
    StrCpy $0 1
  fim:
FunctionEnd

; desliga o Eng Servidor (banco com calma) e fecha o Eng e os programas que já existiram (uma
; instalação antiga pode estar com eles abertos)
Function FecharEng
  ${If} ${FileExists} "$INSTDIR\EngServidor.exe"
    !insertmacro Detalhe "Desligando o servidor do Eng CRM…"
    nsExec::Exec '"$INSTDIR\EngServidor.exe" --parar'
  ${EndIf}
  ; os da 2.1 a 2.21 (saem na 2.22, ADR 0025)
  StrCpy $R9 "EngComercial.exe"
  Call FecharProcesso
  StrCpy $R9 "EngTecnico.exe"
  Call FecharProcesso
  StrCpy $R9 "EngGestao.exe"
  Call FecharProcesso
  StrCpy $R9 "EngProject.exe"
  Call FecharProcesso
  StrCpy $R9 "EngBI.exe"
  Call FecharProcesso
  StrCpy $R9 "EngFluxos.exe"
  Call FecharProcesso
  ; programas da 2.0 (substituídos pelos três acima na 2.1)
  StrCpy $R9 "EngBase.exe"
  Call FecharProcesso
  StrCpy $R9 "EngCRM.exe"
  Call FecharProcesso
  StrCpy $R9 "EngProjetos.exe"
  Call FecharProcesso
  StrCpy $R9 "EngFinanceiro.exe"
  Call FecharProcesso
  StrCpy $R9 "EngPrazos.exe"
  Call FecharProcesso
  StrCpy $R9 "EngPainel.exe"
  Call FecharProcesso
  StrCpy $R9 "EngLegacy.exe"
  Call FecharProcesso
  StrCpy $R9 "Eng.exe"
  Call FecharProcesso
  StrCpy $R9 "EngServidor.exe"
  Call FecharProcesso
FunctionEnd

Function FecharProcesso
  Call ProcessoRodando
  ${If} $0 == 1
    ${IfNot} ${Silent}
    ${AndIf} $Auto != "1"
      MessageBox MB_ICONINFORMATION|MB_OKCANCEL "O Eng CRM está aberto e vai ser fechado para a atualização.$\r$\nSalve o que estiver fazendo e clique em OK." IDOK +2
      Abort "Atualização cancelada: o Eng CRM continua aberto."
    ${EndIf}
    !insertmacro Detalhe "Fechando $R9…"
    ; pede para fechar (o Eng desliga o banco com calma)…
    nsExec::Exec 'taskkill /IM $R9'
    StrCpy $6 0
    espera:
      Sleep 1000
      Call ProcessoRodando
      ${If} $0 == 1
      ${AndIf} $6 < 20
        IntOp $6 $6 + 1
        Goto espera
      ${EndIf}
    ; …e só força se não fechou em 20 s
    ${If} $0 == 1
      nsExec::Exec 'taskkill /F /IM $R9'
      Sleep 1500
    ${EndIf}
  ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ VC++

; O PostgreSQL embutido precisa do Visual C++ Redistributable 2015-2022 (x64), versão 14.30 ou mais nova
Function GarantirVCRedist
  SetRegView 64
  ReadRegDWORD $0 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Installed"
  ReadRegDWORD $1 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Minor"
  SetRegView 32
  ${If} $0 == 1
  ${AndIf} $1 >= 30
    Return
  ${EndIf}
  ${If} ${Silent}
  ${OrIf} $Auto == "1"
    Return ; na atualização automática não interrompe; o Eng avisa se o banco não ligar
  ${EndIf}
  MessageBox MB_ICONQUESTION|MB_YESNO "O banco de dados do Eng CRM precisa do Microsoft Visual C++ Redistributable (x64), que não está instalado ou está desatualizado.$\r$\n$\r$\nBaixar e instalar agora? (precisa de internet e vai pedir permissão de administrador)" IDNO pular
  !insertmacro Detalhe "Baixando Visual C++ Redistributable…"
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -Uri ${VCREDIST_URL} -OutFile $\"$TEMP\vc_redist.x64.exe$\""'
  Pop $2
  IfFileExists "$TEMP\vc_redist.x64.exe" 0 falhou
  !insertmacro Detalhe "Instalando Visual C++ Redistributable…"
  ExecShellWait "runas" "$TEMP\vc_redist.x64.exe" "/install /passive /norestart"
  Delete "$TEMP\vc_redist.x64.exe"
  Return
  falhou:
    MessageBox MB_ICONEXCLAMATION|MB_OK "Não consegui baixar o Visual C++ Redistributable.$\r$\nInstale depois em: ${VCREDIST_URL}"
    Return
  pular:
    MessageBox MB_ICONINFORMATION|MB_OK "Sem o Visual C++ Redistributable o banco de dados não liga.$\r$\nInstale depois em: ${VCREDIST_URL}"
FunctionEnd

; ------------------------------------------------------------------ WebView2

; A janela dos programas usa o Microsoft Edge WebView2 (já vem no Windows 10/11 atualizado).
; Se faltar, baixa o instalador oficial (sempre a versão mais nova) e instala sem perguntar.
Function GarantirWebView2
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $0 != ""
  ${AndIf} $0 != "0.0.0.0"
    Return
  ${EndIf}
  !insertmacro Detalhe "Baixando o Microsoft Edge WebView2…"
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -Uri ${WEBVIEW2_URL} -OutFile $\"$TEMP\MicrosoftEdgeWebview2Setup.exe$\""'
  Pop $1
  IfFileExists "$TEMP\MicrosoftEdgeWebview2Setup.exe" 0 falhou
  !insertmacro Detalhe "Instalando o Microsoft Edge WebView2…"
  ExecWait '"$TEMP\MicrosoftEdgeWebview2Setup.exe" /silent /install' $1
  Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
  Return
  falhou:
    ${IfNot} ${Silent}
      MessageBox MB_ICONEXCLAMATION|MB_OK "Não consegui baixar o Microsoft Edge WebView2.$\r$\nSe a janela do Eng CRM não abrir, instale em: https://developer.microsoft.com/microsoft-edge/webview2/"
    ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ seções


Section "Eng CRM (programa, servidor e banco de dados)" SecPrincipal
  SectionIn RO
  ${If} $Modo != "instalar"
    !insertmacro Detalhe "Atualizando o Eng CRM $VersaoAnterior para ${VERSAO} em $INSTDIR"
  ${EndIf}
  !insertmacro Etapa 1 "Fechando o Eng CRM"
  Call FecharEng
  ; desliga o banco embutido que estiver rodando antes de trocar os arquivos
  ${If} ${FileExists} "$INSTDIR\cli\eng.exe"
    !insertmacro Detalhe "Desligando o banco de dados…"
    nsExec::Exec '"$INSTDIR\cli\eng.exe" db parar'
    Sleep 1500
  ${EndIf}
  !insertmacro Etapa 2 "Copiando os arquivos"
  SetOutPath "$INSTDIR"
  File "${ORIGEM}\Eng.exe"
  File "${ORIGEM}\EngServidor.exe"
  ; 2.1 (ADR 0013): os seis programas da 2.0 viraram três; 2.3: sai o Eng Legacy; 2.22 (ADR 0025): o Eng
  ; fica só com o Comercial (o Eng.exe) e saem Técnico, Gestão, Project, BI, Fluxos e o Eng Campo. Os
  ; antigos e os atalhos deles são apagados; os dados no banco não são tocados
  !insertmacro ApagarProgramasAntigos
  File "${ORIGEM}\WebView2Loader.dll"
  File "${ORIGEM}\LEIA-ME.txt"
  SetOutPath "$INSTDIR\cli"
  File "${ORIGEM}\cli\eng.exe"
  ; 2.13.1: o Eng não importa mais dados da 1.6 (MySQL). Os programas do MySQL que uma 1.6 tenha
  ; deixado na pasta do Eng saem; dados em %LOCALAPPDATA%\Eng não são tocados.
  RMDir /r "$INSTDIR\mysql"
  SetOutPath "$INSTDIR"
  !insertmacro Etapa 3 "Conferindo o Windows"
  Call GarantirVCRedist
  Call GarantirWebView2

  ; PostgreSQL e motor de IA: versões mais novas, baixadas agora
  !insertmacro Etapa 4 "Baixando o banco de dados e a IA"
  !insertmacro Detalhe "PostgreSQL e llama.cpp, as versões mais novas: pode levar alguns minutos…"
  nsExec::ExecToLog '"$INSTDIR\cli\eng.exe" componentes instalar'
  Pop $0
  ${If} $0 != "0"
    !insertmacro Detalhe "Algum componente não foi baixado (código $0)."
    ${IfNot} ${Silent}
    ${AndIf} $Auto != "1"
      MessageBox MB_ICONEXCLAMATION|MB_OK "Não consegui baixar todos os componentes (veja os detalhes da instalação).$\r$\n$\r$\nO Eng CRM tenta baixar o banco de dados de novo quando abrir, e o motor de IA pode ser instalado em Configurações, IA local."
    ${EndIf}
  ${EndIf}

  ; 2.5.1: os atalhos são apagados e refeitos com o ícone apontado no .exe, e o cache de ícones do
  ; Windows é renovado no fim (sem isso o Explorer continua mostrando os ícones antigos)
  !insertmacro Etapa 5 "Criando os atalhos"
  CreateDirectory "$SMPROGRAMS\Eng"
  Delete "$SMPROGRAMS\Eng\Eng.lnk"
  Delete "$SMPROGRAMS\Eng\Desinstalar Eng.lnk"
  Delete "$SMPROGRAMS\Eng\Eng CRM.lnk"
  Delete "$SMPROGRAMS\Eng\Desinstalar Eng CRM.lnk"
  CreateShortcut "$SMPROGRAMS\Eng\Eng CRM.lnk" "$INSTDIR\Eng.exe" "" "$INSTDIR\Eng.exe" 0
  ; o Eng Servidor (banco e tarefas de fundo) liga junto com o Windows
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Eng Servidor" "$\"$INSTDIR\EngServidor.exe$\""
  CreateShortcut "$SMPROGRAMS\Eng\Desinstalar Eng CRM.lnk" "$INSTDIR\Desinstalar.exe" "" "$INSTDIR\Desinstalar.exe" 0
  ; atalho na área de trabalho: criado na primeira instalação; na atualização, refeito só se ainda existir
  ; (se você apagou, continua apagado)
  ${If} $Modo == "instalar"
  ${OrIf} ${FileExists} "$DESKTOP\Eng.lnk"
  ${OrIf} ${FileExists} "$DESKTOP\Eng CRM.lnk"
    Delete "$DESKTOP\Eng.lnk"
    Delete "$DESKTOP\Eng CRM.lnk"
    CreateShortcut "$DESKTOP\Eng CRM.lnk" "$INSTDIR\Eng.exe" "" "$INSTDIR\Eng.exe" 0
  ${EndIf}

  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  WriteRegStr HKCU "Software\Eng" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Eng" "Versao" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE}" "DisplayName" "Eng CRM"
  WriteRegStr HKCU "${CHAVE}" "DisplayVersion" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE}" "Publisher" "Eng. Denys Pinto Gonçalves"
  WriteRegStr HKCU "${CHAVE}" "DisplayIcon" "$INSTDIR\Eng.exe"
  WriteRegStr HKCU "${CHAVE}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${CHAVE}" "UninstallString" "$\"$INSTDIR\Desinstalar.exe$\""
  WriteRegDWORD HKCU "${CHAVE}" "NoModify" 1
  WriteRegDWORD HKCU "${CHAVE}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${CHAVE}" "EstimatedSize" "$0"
  ; renova o cache de ícones do Windows (atalhos e programas com o ícone novo sem reiniciar)
  !insertmacro Detalhe "Atualizando os ícones do Windows…"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
  ${If} ${RunningX64}
    ${DisableX64FSRedirection}
  ${EndIf}
  ${If} ${FileExists} "$SYSDIR\ie4uinit.exe"
    nsExec::Exec '"$SYSDIR\ie4uinit.exe" -show'
    Pop $0
  ${EndIf}
  ${If} ${RunningX64}
    ${EnableX64FSRedirection}
  ${EndIf}
  SetDetailsPrint both
  DetailPrint "Pronto: o Eng CRM ${VERSAO} está instalado."
SectionEnd



; ------------------------------------------------------------------ detecção

Function .onInit
  StrCpy $Modo "instalar"
  StrCpy $Auto "0"
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/AUTO" $1
  ${IfNot} ${Errors}
    StrCpy $Auto "1"
  ${EndIf}

  ; já instalado? (pasta registrada com o Eng.exe dentro)
  ReadRegStr $1 HKCU "Software\Eng" "InstallDir"
  ReadRegStr $VersaoAnterior HKCU "${CHAVE}" "DisplayVersion"
  ${If} $1 != ""
  ${AndIf} ${FileExists} "$1\Eng.exe"
    StrCpy $INSTDIR $1
    ${If} $VersaoAnterior == ""
      StrCpy $VersaoAnterior "anterior"
      StrCpy $Modo "atualizar"
    ${Else}
      ${VersionCompare} "$VersaoAnterior" "${VERSAO}" $2
      ${If} $2 == 0
        StrCpy $Modo "reinstalar"
      ${ElseIf} $2 == 1
        StrCpy $Modo "voltar"
      ${Else}
        StrCpy $Modo "atualizar"
      ${EndIf}
    ${EndIf}
  ${EndIf}

  ${If} $Modo == "reinstalar"
    ${IfNot} ${Silent}
    ${AndIf} $Auto != "1"
      MessageBox MB_ICONQUESTION|MB_YESNO "O Eng CRM ${VERSAO} já está instalado neste computador.$\r$\n$\r$\nReinstalar mesmo assim? (serve para reparar a instalação; seus dados não são tocados)" IDYES +2
      Quit
    ${EndIf}
  ${ElseIf} $Modo == "voltar"
    ${If} ${Silent}
    ${OrIf} $Auto == "1"
      Quit ; nunca volta versão sem alguém confirmar
    ${EndIf}
    MessageBox MB_ICONEXCLAMATION|MB_YESNO "Está instalada uma versão MAIS NOVA do Eng CRM ($VersaoAnterior) do que esta (${VERSAO}).$\r$\n$\r$\nVoltar para a ${VERSAO} pode não funcionar com o banco de dados atual. Continuar mesmo assim?" IDYES +2
    Quit
  ${EndIf}

FunctionEnd

; ------------------------------------------------------------------ desinstalar

Section "Uninstall"
  ; os dados ficam em %LOCALAPPDATA%\Eng e a configuração em %APPDATA%\eng — nada disso é apagado
  nsExec::Exec '"$INSTDIR\EngServidor.exe" --parar'
  nsExec::Exec 'taskkill /IM EngComercial.exe'
  nsExec::Exec 'taskkill /IM EngTecnico.exe'
  nsExec::Exec 'taskkill /IM EngGestao.exe'
  nsExec::Exec 'taskkill /IM EngProject.exe'
  nsExec::Exec 'taskkill /IM EngBI.exe'
  nsExec::Exec 'taskkill /IM EngFluxos.exe'
  nsExec::Exec 'taskkill /IM EngLegacy.exe'
  nsExec::Exec 'taskkill /IM Eng.exe'
  nsExec::Exec 'taskkill /F /IM EngServidor.exe'
  Sleep 3000
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Eng Servidor"
  nsExec::Exec '"$INSTDIR\cli\eng.exe" db parar'
  Sleep 1500
  RMDir /r "$INSTDIR\pgsql"
  RMDir /r "$INSTDIR\mysql"
  Delete "$INSTDIR\Eng.exe"
  Delete "$INSTDIR\EngServidor.exe"
  !insertmacro ApagarProgramasAntigos
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LEIA-ME.txt"
  Delete "$INSTDIR\cli\eng.exe"
  RMDir "$INSTDIR\cli"
  ; a IA baixada aqui pode estar sendo usada pelo Eng ERP (ADR 0040): com o ERP instalado, a pergunta avisa
  IfFileExists "$LOCALAPPDATA\Eng\ia\*.*" 0 ia_fim
    ReadRegStr $0 HKCU "Software\Eng ERP" "Versao"
    StrCmp $0 "" 0 ia_com_erp
    MessageBox MB_ICONQUESTION|MB_YESNO "Apagar também a IA local baixada (modelo e llama.cpp, de 1 a 5 GB)?$\r$\nSeus dados e campanhas continuam guardados." IDNO ia_fim
    Goto ia_apagar
  ia_com_erp:
    MessageBox MB_ICONQUESTION|MB_YESNO|MB_DEFBUTTON2 "Apagar também a IA local baixada (modelo e llama.cpp, de 1 a 5 GB)?$\r$\n$\r$\nO Eng ERP está instalado e pode estar usando este mesmo modelo: se apagar, ele precisará baixar de novo. Na dúvida, responda Não.$\r$\nSeus dados e campanhas continuam guardados." IDNO ia_fim
  ia_apagar:
    RMDir /r "$LOCALAPPDATA\Eng\ia"
  ia_fim:
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Eng\Eng.lnk"
  Delete "$SMPROGRAMS\Eng\Desinstalar Eng.lnk"
  Delete "$SMPROGRAMS\Eng\Eng CRM.lnk"
  Delete "$SMPROGRAMS\Eng\Desinstalar Eng CRM.lnk"
  RMDir "$SMPROGRAMS\Eng"
  Delete "$DESKTOP\Eng.lnk"
  Delete "$DESKTOP\Eng CRM.lnk"
  DeleteRegKey HKCU "${CHAVE}"
  DeleteRegKey HKCU "Software\Eng"
SectionEnd
