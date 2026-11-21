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

; a pasta do Eng ERP instalado (o "Abrir o Eng ERP" do fim usa)
Var ERP

!define MUI_ICON "..\apps\desktop\icons\icon.ico"
!define MUI_UNICON "..\apps\desktop\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEFINISHPAGE_BITMAP "imagens-financeiro\boas-vindas.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "imagens-financeiro\boas-vindas.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "imagens-financeiro\cabecalho.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "imagens-financeiro\cabecalho.bmp"

; F7-R03 (fase 7): a boas-vindas tem no máximo três linhas
!define MUI_WELCOMEPAGE_TEXT "Instala o Eng ERP Financeiro dentro do Eng ERP.$\r$\nContas a receber e a pagar, caixa e relatórios.$\r$\nAs telas ficam no menu Financeiro do Eng ERP."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
; F7-R04 (fase 7): no fim, "Abrir o Eng ERP" vem marcado (o ERP já aberto só vem para a frente; nele, o menu
; Financeiro tem "Procurar de novo")
!define MUI_FINISHPAGE_RUN "$ERP\EngERP.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir o Eng ERP"
!insertmacro MUI_PAGE_FINISH
; F7-R04 (fase 7): a desinstalação diz o que acontece com os dados e onde eles ficam
!define MUI_WELCOMEPAGE_TITLE "Desinstalar o Eng ERP Financeiro"
!define MUI_WELCOMEPAGE_TEXT "O Financeiro sai do Eng ERP. Os dados ficam:$\r$\n$\r$\n• contas, baixas e caixa: no banco do Eng ERP, em %LOCALAPPDATA%\Eng ERP$\r$\n$\r$\nAo instalar o Financeiro de novo, tudo volta como estava. O Eng ERP continua instalado."
!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

VIProductVersion "${VERSAO}.0"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "ProductName" "Eng ERP Financeiro"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileDescription" "Instalador do complemento Financeiro do Eng ERP"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileVersion" "${VERSAO}"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "LegalCopyright" "Eng. Denys Pinto Gonçalves"

; F7-R03 (fase 7): cada etapa aparece acima da barra como "Copiando os arquivos, 2 de 2"
!define ETAPAS 2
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

; O complemento vai dentro do Eng ERP instalado; sem ele, não instala.
Function .onInit
  ReadRegStr $0 HKCU "${REGISTRO_ERP}" "InstallDir"
  StrCpy $ERP $0
  ${If} $0 == ""
    MessageBox MB_ICONSTOP "Instale o Eng ERP antes: o Financeiro é um complemento dele." /SD IDOK
    Abort
  ${EndIf}
  StrCpy $INSTDIR "$0\complementos\financeiro"
FunctionEnd


Section "Eng ERP Financeiro" SecPrincipal
  SectionIn RO
  !insertmacro Etapa 1 "Fechando o Financeiro"
  ; o ERP aberto usa o programa do complemento: fecha só ele (o ERP mostra "Procurar de novo")
  nsExec::Exec 'taskkill /F /IM eng-erp-financeiro.exe'
  Sleep 800
  ; o pacote vai inteiro como foi assinado: o que sobrou de uma versão anterior sai
  RMDir /r "$INSTDIR\telas"
  !insertmacro Etapa 2 "Copiando os arquivos"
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
  SetDetailsPrint both
  DetailPrint "Pronto: o Eng ERP Financeiro ${VERSAO} está instalado."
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
