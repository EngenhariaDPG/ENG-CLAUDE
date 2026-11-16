; Instalador do Eng ERP (NSIS). Gera EngERP-<versao>-setup.exe.
; Uso: makensis -DVERSAO=0.1.0 -DORIGEM=<pasta com EngERP.exe, WebView2Loader.dll, LEIA-ME.txt, cli\eng-erp.exe> erp.nsi
;
; O Eng ERP é OUTRO produto, ao lado do Eng Comercial (ADR 0040), com identidade própria que nunca muda:
; chave HKCU\Software\Eng ERP, chave de desinstalação "Eng ERP", pasta $LOCALAPPDATA\Programs\Eng ERP,
; dados em %LOCALAPPDATA%\Eng ERP e configuração em %APPDATA%\eng-erp. A regra da ADR 0011 vale dentro
; do produto: todo instalador do ERP é uma ATUALIZAÇÃO do ERP instalado. Este instalador não toca em
; nada do Eng Comercial.
;
; O PostgreSQL é baixado na instalação, na versão mais nova (`eng-erp componentes instalar`). O modelo
; de IA nunca vai no instalador: no ERP, em Configurações → IA local, dá para usar o que o Eng Comercial
; já baixou.
;
; O complemento Financeiro (a partir da 0.6) tem instalador próprio e vai em $INSTDIR\complementos.
;
; Parâmetro: /S (silencioso)

Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "FileFunc.nsh"
!include "WordFunc.nsh"

!ifndef VERSAO
  !define VERSAO "1.2.1"
!endif
!ifndef ORIGEM
  !define ORIGEM "..\..\dist-windows\EngERP"
!endif
!define VCREDIST_URL "https://aka.ms/vs/17/release/vc_redist.x64.exe"
!define WEBVIEW2_URL "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
!define REGISTRO "Software\Eng ERP"
!define CHAVE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Eng ERP"

Name "Eng ERP ${VERSAO}"
OutFile "EngERP-${VERSAO}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Eng ERP"
InstallDirRegKey HKCU "${REGISTRO}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "Eng ERP"

Var Modo            ; instalar | atualizar | reinstalar | voltar
Var VersaoAnterior

!define MUI_ICON "..\apps\desktop\icons\icon.ico"
!define MUI_UNICON "..\apps\desktop\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEFINISHPAGE_BITMAP "imagens\boas-vindas.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "imagens\boas-vindas.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "imagens\cabecalho.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "imagens\cabecalho.bmp"
!define MUI_FINISHPAGE_RUN "$INSTDIR\EngERP.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir o Eng ERP agora"
; a nota de como ligar ao Eng CRM aparece na instalação e em toda atualização (pedido do Denys, 0.8.1)
!define MUI_FINISHPAGE_TEXT "O Eng ERP ${VERSAO} está instalado.$\r$\n$\r$\nPara trazer os clientes, os serviços e as vendas do Eng CRM:$\r$\n1. No Eng CRM: Configurações → Integração com o Eng ERP → abrir a porta.$\r$\n2. No Eng ERP: Orçamentos e contratos → Do Eng CRM → cole o endereço e a chave que o Eng CRM mostra e clique em Ligar.$\r$\n$\r$\nSe já está ligado, não precisa fazer de novo. O passo a passo também está no LEIA-ME, na pasta do programa."

!define MUI_WELCOMEPAGE_TEXT "Este assistente instala o Eng ERP: orçamentos, contratos, ordens de serviço e financeiro da sua empresa de engenharia.$\r$\n$\r$\nDurante a instalação é baixada a versão mais nova do banco de dados (PostgreSQL) e os componentes do Windows que faltarem. É preciso estar conectado à internet.$\r$\n$\r$\nSe o Eng CRM (antigo Eng Comercial) estiver instalado, ele não é tocado: os dois programas têm pastas e bancos separados e podem usar o mesmo modelo de IA.$\r$\n$\r$\nSeus dados ficam em %LOCALAPPDATA%\Eng ERP e não são apagados se você desinstalar."
!define MUI_PAGE_CUSTOMFUNCTION_SHOW MostrarBoasVindas
!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_CUSTOMFUNCTION_PRE PularNaAtualizacao
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

VIProductVersion "${VERSAO}.0"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "ProductName" "Eng ERP"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileDescription" "Instalador do Eng ERP"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileVersion" "${VERSAO}"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "LegalCopyright" "Eng. Denys Pinto Gonçalves"

; ------------------------------------------------------------------ páginas

Function MostrarBoasVindas
  ${If} $Modo == "atualizar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Atualizar o Eng ERP"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:O Eng ERP $VersaoAnterior está instalado em:$\r$\n$INSTDIR$\r$\n$\r$\nEste assistente vai atualizá-lo para a versão ${VERSAO}. Seus dados e configurações continuam como estão. Se o Eng ERP estiver aberto, ele será fechado antes.$\r$\n$\r$\nClique em Avançar para atualizar."
  ${ElseIf} $Modo == "reinstalar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Reinstalar o Eng ERP ${VERSAO}"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:Os arquivos do programa em $INSTDIR serão trocados por cópias novas da mesma versão. Seus dados não são tocados.$\r$\n$\r$\nClique em Avançar para reinstalar."
  ${ElseIf} $Modo == "voltar"
    SendMessage $mui.WelcomePage.Title ${WM_SETTEXT} 0 "STR:Voltar o Eng ERP para a ${VERSAO}"
    SendMessage $mui.WelcomePage.Text ${WM_SETTEXT} 0 "STR:Instalada: $VersaoAnterior. Esta: ${VERSAO}.$\r$\n$\r$\nFaça um backup antes (Configurações → Backup). Clique em Avançar para continuar."
  ${EndIf}
FunctionEnd

Function PularNaAtualizacao
  ${If} $Modo != "instalar"
    Abort
  ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ ERP aberto

; $0 = 1 se o processo $R9 estiver rodando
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

; fecha o Eng ERP (ele desliga o banco com calma ao fechar) e, por garantia, desliga o banco
Function FecharErp
  StrCpy $R9 "EngERP.exe"
  Call ProcessoRodando
  ${If} $0 == 1
    ${IfNot} ${Silent}
      MessageBox MB_ICONINFORMATION|MB_OKCANCEL "O Eng ERP está aberto e vai ser fechado para a atualização.$\r$\nSalve o que estiver fazendo e clique em OK." IDOK +2
      Abort "Atualização cancelada: o Eng ERP continua aberto."
    ${EndIf}
    DetailPrint "Fechando o Eng ERP…"
    nsExec::Exec 'taskkill /IM EngERP.exe'
    StrCpy $6 0
    espera:
      Sleep 1000
      Call ProcessoRodando
      ${If} $0 == 1
      ${AndIf} $6 < 20
        IntOp $6 $6 + 1
        Goto espera
      ${EndIf}
    ${If} $0 == 1
      nsExec::Exec 'taskkill /F /IM EngERP.exe'
      Sleep 1500
    ${EndIf}
  ${EndIf}
  ${If} ${FileExists} "$INSTDIR\cli\eng-erp.exe"
    nsExec::Exec '"$INSTDIR\cli\eng-erp.exe" db parar'
    Sleep 1000
  ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ VC++ e WebView2 (iguais aos do Comercial)

; O PostgreSQL embutido precisa do Visual C++ Redistributable 2015-2022 (x64), 14.30 ou mais novo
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
    Return
  ${EndIf}
  MessageBox MB_ICONQUESTION|MB_YESNO "O banco de dados do Eng ERP precisa do Microsoft Visual C++ Redistributable (x64), que não está instalado ou está desatualizado.$\r$\n$\r$\nBaixar e instalar agora? (precisa de internet e vai pedir permissão de administrador)" IDNO pular
  DetailPrint "Baixando Visual C++ Redistributable…"
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -Uri ${VCREDIST_URL} -OutFile $\"$TEMP\vc_redist.x64.exe$\""'
  Pop $2
  IfFileExists "$TEMP\vc_redist.x64.exe" 0 falhou
  ExecShellWait "runas" "$TEMP\vc_redist.x64.exe" "/install /passive /norestart"
  Delete "$TEMP\vc_redist.x64.exe"
  Return
  falhou:
    MessageBox MB_ICONEXCLAMATION|MB_OK "Não consegui baixar o Visual C++ Redistributable.$\r$\nInstale depois em: ${VCREDIST_URL}"
    Return
  pular:
    MessageBox MB_ICONINFORMATION|MB_OK "Sem o Visual C++ Redistributable o banco de dados não liga.$\r$\nInstale depois em: ${VCREDIST_URL}"
FunctionEnd

; A janela usa o Microsoft Edge WebView2 (já vem no Windows 10/11 atualizado)
Function GarantirWebView2
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $0 != ""
  ${AndIf} $0 != "0.0.0.0"
    Return
  ${EndIf}
  DetailPrint "Baixando o Microsoft Edge WebView2…"
  nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -Uri ${WEBVIEW2_URL} -OutFile $\"$TEMP\MicrosoftEdgeWebview2Setup.exe$\""'
  Pop $1
  IfFileExists "$TEMP\MicrosoftEdgeWebview2Setup.exe" 0 falhou
  ExecWait '"$TEMP\MicrosoftEdgeWebview2Setup.exe" /silent /install' $1
  Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
  Return
  falhou:
    ${IfNot} ${Silent}
      MessageBox MB_ICONEXCLAMATION|MB_OK "Não consegui baixar o Microsoft Edge WebView2.$\r$\nSe a janela do Eng ERP não abrir, instale em: https://developer.microsoft.com/microsoft-edge/webview2/"
    ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ seção

Section "Eng ERP (programa e banco de dados)" SecPrincipal
  SectionIn RO
  ${If} $Modo != "instalar"
    DetailPrint "Atualizando o Eng ERP $VersaoAnterior para ${VERSAO} em $INSTDIR"
  ${EndIf}
  Call FecharErp
  SetOutPath "$INSTDIR"
  File "${ORIGEM}\EngERP.exe"
  File "${ORIGEM}\WebView2Loader.dll"
  File "${ORIGEM}\LEIA-ME.txt"
  SetOutPath "$INSTDIR\cli"
  File "${ORIGEM}\cli\eng-erp.exe"
  SetOutPath "$INSTDIR"
  Call GarantirVCRedist
  Call GarantirWebView2

  DetailPrint "Baixando o banco de dados (PostgreSQL) — pode levar alguns minutos…"
  nsExec::ExecToLog '"$INSTDIR\cli\eng-erp.exe" componentes instalar'
  Pop $0
  ${If} $0 != "0"
    DetailPrint "O PostgreSQL não foi baixado (código $0): o Eng ERP tenta de novo quando abrir."
  ${EndIf}

  CreateDirectory "$SMPROGRAMS\Eng ERP"
  Delete "$SMPROGRAMS\Eng ERP\Eng ERP.lnk"
  Delete "$SMPROGRAMS\Eng ERP\Desinstalar Eng ERP.lnk"
  CreateShortcut "$SMPROGRAMS\Eng ERP\Eng ERP.lnk" "$INSTDIR\EngERP.exe" "" "$INSTDIR\EngERP.exe" 0
  CreateShortcut "$SMPROGRAMS\Eng ERP\Desinstalar Eng ERP.lnk" "$INSTDIR\Desinstalar.exe" "" "$INSTDIR\Desinstalar.exe" 0
  ; atalho na área de trabalho: na primeira instalação; na atualização, só se ainda existir
  ${If} $Modo == "instalar"
  ${OrIf} ${FileExists} "$DESKTOP\Eng ERP.lnk"
    Delete "$DESKTOP\Eng ERP.lnk"
    CreateShortcut "$DESKTOP\Eng ERP.lnk" "$INSTDIR\EngERP.exe" "" "$INSTDIR\EngERP.exe" 0
  ${EndIf}

  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  WriteRegStr HKCU "${REGISTRO}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${REGISTRO}" "Versao" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE}" "DisplayName" "Eng ERP"
  WriteRegStr HKCU "${CHAVE}" "DisplayVersion" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE}" "Publisher" "Eng. Denys Pinto Gonçalves"
  WriteRegStr HKCU "${CHAVE}" "DisplayIcon" "$INSTDIR\EngERP.exe"
  WriteRegStr HKCU "${CHAVE}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${CHAVE}" "UninstallString" "$\"$INSTDIR\Desinstalar.exe$\""
  WriteRegDWORD HKCU "${CHAVE}" "NoModify" 1
  WriteRegDWORD HKCU "${CHAVE}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${CHAVE}" "EstimatedSize" "$0"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
SectionEnd

; ------------------------------------------------------------------ detecção

Function .onInit
  StrCpy $Modo "instalar"
  ReadRegStr $1 HKCU "${REGISTRO}" "InstallDir"
  ReadRegStr $VersaoAnterior HKCU "${CHAVE}" "DisplayVersion"
  ${If} $1 != ""
  ${AndIf} ${FileExists} "$1\EngERP.exe"
    StrCpy $INSTDIR $1
    ${VersionCompare} "$VersaoAnterior" "${VERSAO}" $2
    ${If} $VersaoAnterior == ""
      StrCpy $VersaoAnterior "anterior"
      StrCpy $Modo "atualizar"
    ${ElseIf} $2 == 0
      StrCpy $Modo "reinstalar"
    ${ElseIf} $2 == 1
      StrCpy $Modo "voltar"
    ${Else}
      StrCpy $Modo "atualizar"
    ${EndIf}
  ${EndIf}
  ${If} $Modo == "reinstalar"
  ${AndIfNot} ${Silent}
    MessageBox MB_ICONQUESTION|MB_YESNO "O Eng ERP ${VERSAO} já está instalado neste computador.$\r$\n$\r$\nReinstalar mesmo assim? (serve para reparar a instalação; seus dados não são tocados)" IDYES +2
    Quit
  ${ElseIf} $Modo == "voltar"
    ${If} ${Silent}
      Quit ; nunca volta versão sem alguém confirmar
    ${EndIf}
    MessageBox MB_ICONEXCLAMATION|MB_YESNO "Está instalada uma versão MAIS NOVA do Eng ERP ($VersaoAnterior) do que esta (${VERSAO}).$\r$\n$\r$\nVoltar pode não funcionar com o banco de dados atual. Continuar mesmo assim?" IDYES +2
    Quit
  ${EndIf}
FunctionEnd

; ------------------------------------------------------------------ desinstalar

Section "Uninstall"
  ; os dados ficam em %LOCALAPPDATA%\Eng ERP e a configuração em %APPDATA%\eng-erp: nada disso é apagado
  nsExec::Exec 'taskkill /IM EngERP.exe'
  Sleep 3000
  nsExec::Exec 'taskkill /F /IM EngERP.exe'
  nsExec::Exec '"$INSTDIR\cli\eng-erp.exe" db parar'
  Sleep 1500
  RMDir /r "$INSTDIR\pgsql"
  Delete "$INSTDIR\EngERP.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LEIA-ME.txt"
  Delete "$INSTDIR\cli\eng-erp.exe"
  RMDir "$INSTDIR\cli"
  ; a IA baixada pelo ERP pode estar sendo usada pelo Eng Comercial (ADR 0040): por isso pergunta
  IfFileExists "$LOCALAPPDATA\Eng ERP\ia\*.*" 0 +3
    MessageBox MB_ICONQUESTION|MB_YESNO "Apagar também a IA local baixada pelo Eng ERP (modelo e motor)?$\r$\nSe o Eng CRM estiver usando o mesmo modelo, responda Não." IDNO +2
    RMDir /r "$LOCALAPPDATA\Eng ERP\ia"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Eng ERP\Eng ERP.lnk"
  Delete "$SMPROGRAMS\Eng ERP\Desinstalar Eng ERP.lnk"
  RMDir "$SMPROGRAMS\Eng ERP"
  Delete "$DESKTOP\Eng ERP.lnk"
  DeleteRegKey HKCU "${CHAVE}"
  DeleteRegKey HKCU "${REGISTRO}"
SectionEnd
