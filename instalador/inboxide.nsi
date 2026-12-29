; Instalador do Inboxide, por utilizador: não pede permissões de administrador.
; makensis -INPUTCHARSET UTF8 -DVERSAO=0.1.0 -DORIGEM=<pasta com os ficheiros> -DSAIDA=<ficheiro .exe> instalador\inboxide.nsi

Unicode true
!include "MUI2.nsh"
!include "x64.nsh"

!ifndef VERSAO | ORIGEM | SAIDA
  !error "Faltam -DVERSAO, -DORIGEM ou -DSAIDA"
!endif

!define NOME "Inboxide"
!define DESINSTALAR "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NOME}"
!define WEBVIEW2 "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "${NOME}"
OutFile "${SAIDA}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${NOME}"
InstallDirRegKey HKCU "${DESINSTALAR}" "InstallLocation"
SetCompressor /SOLID lzma

VIProductVersion "${VERSAO}.0"
VIAddVersionKey "ProductName" "${NOME}"
VIAddVersionKey "FileDescription" "${NOME}"
VIAddVersionKey "FileVersion" "${VERSAO}"
VIAddVersionKey "ProductVersion" "${VERSAO}"
VIAddVersionKey "LegalCopyright" "MIT"

!define MUI_ICON "..\icones\icone.ico"
!define MUI_UNICON "..\icones\icone.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\inboxide.exe"

!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; O NSIS escolhe o idioma do Windows. O primeiro serve para os restantes.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Portuguese"

LangString SO_64 ${LANG_ENGLISH} "Inboxide needs 64-bit Windows."
LangString SO_64 ${LANG_PORTUGUESE} "O Inboxide precisa do Windows de 64 bits."
LangString FALTA_WEBVIEW2 ${LANG_ENGLISH} "Inboxide needs the Microsoft WebView2 Runtime, which is not installed. Open the download page?"
LangString FALTA_WEBVIEW2 ${LANG_PORTUGUESE} "O Inboxide precisa do Microsoft WebView2 Runtime, que não está instalado. Abrir a página de transferência?"
LangString AINDA_ABERTO ${LANG_ENGLISH} "Inboxide is still open. Right-click its icon next to the clock, choose Exit, and try again."
LangString AINDA_ABERTO ${LANG_PORTUGUESE} "O Inboxide ainda está aberto. Clique com o botão direito no ícone, junto ao relógio, escolha Sair e tente de novo."

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "$(SO_64)" /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

Section
  SetOutPath "$INSTDIR"
  ; Com a aplicação aberta, o NSIS pede para a fechar e tentar de novo.
  File "${ORIGEM}\inboxide.exe"
  File "${ORIGEM}\LICENSE.txt"
  File "${ORIGEM}\THIRD-PARTY-LICENSES.html"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${NOME}.lnk" "$INSTDIR\inboxide.exe"

  WriteRegStr HKCU "${DESINSTALAR}" "DisplayName" "${NOME}"
  WriteRegStr HKCU "${DESINSTALAR}" "DisplayVersion" "${VERSAO}"
  WriteRegStr HKCU "${DESINSTALAR}" "DisplayIcon" "$INSTDIR\inboxide.exe"
  WriteRegStr HKCU "${DESINSTALAR}" "Publisher" "${NOME}"
  WriteRegStr HKCU "${DESINSTALAR}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${DESINSTALAR}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${DESINSTALAR}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${DESINSTALAR}" "NoModify" 1
  WriteRegDWORD HKCU "${DESINSTALAR}" "NoRepair" 1

  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${WEBVIEW2}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\${WEBVIEW2}" "pv"
  ${EndIf}
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    MessageBox MB_YESNO|MB_ICONEXCLAMATION "$(FALTA_WEBVIEW2)" /SD IDNO IDNO fim
    ExecShell "open" "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
  ${EndIf}
  fim:
SectionEnd

; As definições, em %APPDATA%\inboxide, ficam para uma instalação futura.
Section "Uninstall"
  ; A aplicação pode estar na bandeja, sem janela, e o Windows não apaga um .exe em uso.
  apagar:
  ClearErrors
  Delete "$INSTDIR\inboxide.exe"
  ${If} ${Errors}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(AINDA_ABERTO)" /SD IDCANCEL IDRETRY apagar
    Abort
  ${EndIf}
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD-PARTY-LICENSES.html"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NOME}.lnk"
  DeleteRegKey HKCU "${DESINSTALAR}"
  ; Registo e ícone das notificações, criados pela aplicação.
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\${NOME}"
  Delete "$LOCALAPPDATA\inboxide\icone.png"
SectionEnd
