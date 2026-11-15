; Instalador do complemento Financeiro do Eng ERP (ADR 0041, NSIS). Gera EngERPFinanceiro-<versao>-setup.exe.
; Uso: makensis -DVERSAO=1.0.0 -DORIGEM=<pasta com eng-erp-financeiro.exe, telas\, manifesto.json e .sig> financeiro.nsi
;
; O complemento é um produto à parte do ERP, com identidade própria que nunca muda: chave
; HKCU\Software\Eng ERP\Complementos\Financeiro e desinstalação "Eng ERP Financeiro". Instala DENTRO do Eng ERP
; ($LOCALAPPDATA\Programs\Eng ERP\complementos\financeiro): sem o ERP, não instala. Todo instalador dele é uma
; ATUALIZAÇÃO do complemento instalado (mudou a lei: atualiza só isto). A pasta vai inteira como foi assinada; o
; ERP confere a assinatura antes de ligar. Os dados ficam no banco do ERP (schema financeiro) e não são apagados
; ao desinstalar.
;
; Parâmetro: /S (silencioso)

Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!ifndef VERSAO
  !define VERSAO "1.0.0"
!endif
!ifndef ORIGEM
  !define ORIGEM "..\..\dist-windows-erp\Financeiro"
!endif
!define REGISTRO_ERP "Software\Eng ERP"
!define REGISTRO "Software\Eng ERP\Complementos\Financeiro"
!define CHAVE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Eng ERP Financeiro"

Name "Eng ERP Financeiro ${VERSAO}"
OutFile "EngERPFinanceiro-${VERSAO}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Eng ERP\complementos\financeiro"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "Eng ERP Financeiro"

!define MUI_ICON "..\apps\desktop\icons\icon.ico"
!define MUI_UNICON "..\apps\desktop\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEFINISHPAGE_BITMAP "imagens\boas-vindas.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "imagens\boas-vindas.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "imagens\cabecalho.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "imagens\cabecalho.bmp"

!define MUI_WELCOMEPAGE_TEXT "Este assistente instala o complemento Financeiro do Eng ERP: contas a receber e a pagar, baixas, contas bancárias e caixa, despesas fixas e fluxo de caixa.$\r$\n$\r$\nAs telas aparecem dentro do Eng ERP, no menu Financeiro. O que cobrar (as parcelas dos contratos e as OS a faturar) chega sozinho do ERP.$\r$\n$\r$\nDepois de instalar, abra o Eng ERP de novo (ou, no menu Financeiro, clique em $\"Procurar de novo$\")."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

VIProductVersion "${VERSAO}.0"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "ProductName" "Eng ERP Financeiro"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileDescription" "Instalador do complemento Financeiro do Eng ERP"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileVersion" "${VERSAO}"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "LegalCopyright" "Eng. Denys Pinto Gonçalves"

; O complemento vai dentro do Eng ERP instalado; sem ele, não instala.
Function .onInit
  ReadRegStr $0 HKCU "${REGISTRO_ERP}" "InstallDir"
  ${If} $0 == ""
    MessageBox MB_ICONSTOP "Instale o Eng ERP antes: o Financeiro é um complemento dele." /SD IDOK
    Abort
  ${EndIf}
  StrCpy $INSTDIR "$0\complementos\financeiro"
FunctionEnd

Section "Financeiro" SecPrincipal
  SectionIn RO
  ; o ERP aberto usa o programa do complemento: fecha só ele (o ERP mostra "Procurar de novo")
  nsExec::Exec 'taskkill /F /IM eng-erp-financeiro.exe'
  Sleep 800
  ; o pacote vai inteiro como foi assinado: o que sobrou de uma versão anterior sai
  RMDir /r "$INSTDIR\telas"
  SetOutPath "$INSTDIR"
  File "${ORIGEM}\eng-erp-financeiro.exe"
  File "${ORIGEM}\manifesto.json"
  File "${ORIGEM}\manifesto.sig"
  SetOutPath "$INSTDIR\telas"
  File "${ORIGEM}\telas\*.*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Desinstalar Financeiro.exe"

  WriteRegStr HKCU "${REGISTRO}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${REGISTRO}" "Versao" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE}" "DisplayName" "Eng ERP Financeiro"
  WriteRegStr HKCU "${CHAVE}" "DisplayVersion" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE}" "Publisher" "Eng. Denys Pinto Gonçalves"
  WriteRegStr HKCU "${CHAVE}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${CHAVE}" "UninstallString" "$\"$INSTDIR\Desinstalar Financeiro.exe$\""
  WriteRegDWORD HKCU "${CHAVE}" "NoModify" 1
  WriteRegDWORD HKCU "${CHAVE}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${CHAVE}" "EstimatedSize" "$0"
SectionEnd

; Desinstalar tira o programa e as telas; os dados (schema financeiro no banco do ERP) ficam.
Section "Uninstall"
  nsExec::Exec 'taskkill /F /IM eng-erp-financeiro.exe'
  Sleep 800
  Delete "$INSTDIR\eng-erp-financeiro.exe"
  Delete "$INSTDIR\manifesto.json"
  Delete "$INSTDIR\manifesto.sig"
  RMDir /r "$INSTDIR\telas"
  Delete "$INSTDIR\Desinstalar Financeiro.exe"
  RMDir "$INSTDIR"
  RMDir "$INSTDIR\.."
  DeleteRegKey HKCU "${CHAVE}"
  DeleteRegKey HKCU "${REGISTRO}"
  DeleteRegKey /ifempty HKCU "Software\Eng ERP\Complementos"
SectionEnd
