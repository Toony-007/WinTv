; ============================================================================
; WinTV — Sección visible de verificación/instalación de Microsoft Edge WebView2
; ============================================================================
; Basado en el módulo oficial de Tauri (`webview2.nsh`), pero expuesto como
; sección de solo lectura (`SectionIn RO`) para que el usuario vea claramente
; en la página de Componentes que WebView2 se verifica e instala solo si falta.
; ============================================================================

!define WEBVIEW2APPGUID "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

; Versión detectada del runtime instalado (vacío si aún no existe en el PC)
Var Webview2Version

; Variables requeridas por las cadenas de error de Tauri NSIS
Var Webview2DownloadResult
Var Webview2InstallExitCode

!if "${INSTALLWEBVIEW2MODE}" != ""
  Var Webview2InstallerPath
!endif

!if "${MINIMUMWEBVIEW2VERSION}" != ""
  Var Webview2VersionCompare
  Var EdgeUpdatePath
!endif

Section "$(WINTV_SEC_WEBVIEW2)" SecWebView2
  ; Obligatorio: WinTV necesita WebView2 para renderizar su interfaz gráfica
  SectionIn RO

  StrCpy $Webview2DownloadResult ""
  StrCpy $Webview2InstallExitCode ""
  StrCpy $Webview2Version ""

  ; Buscar WebView2 en HKLM (64-bit / 32-bit) y finalmente en HKCU
  ${If} ${RunningX64}
    ReadRegStr $Webview2Version HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${Else}
    ReadRegStr $Webview2Version HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${EndIf}
  ${If} $Webview2Version == ""
    ReadRegStr $Webview2Version HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${EndIf}

  ${If} $Webview2Version == ""
    ; WebView2 no encontrado: instalar si no estamos en una actualización silenciosa
    ${If} $UpdateMode <> 1
      !if "${INSTALLWEBVIEW2MODE}" == "downloadBootstrapper"
        Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        DetailPrint "$(webview2Downloading)"
        NSISdl::download "https://go.microsoft.com/fwlink/p/?LinkId=2124703" "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        Pop $Webview2DownloadResult
        StrCpy $0 "$Webview2DownloadResult"
        ${If} $Webview2DownloadResult == "success"
          DetailPrint "$(webview2DownloadSuccess)"
        ${Else}
          DetailPrint "$(webview2DownloadError)"
          Abort "$(webview2AbortError)"
        ${EndIf}
        StrCpy $Webview2InstallerPath "$TEMP\MicrosoftEdgeWebview2Setup.exe"
      !else if "${INSTALLWEBVIEW2MODE}" == "embedBootstrapper"
        Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        File "/oname=$TEMP\MicrosoftEdgeWebview2Setup.exe" "${WEBVIEW2BOOTSTRAPPERPATH}"
        StrCpy $Webview2InstallerPath "$TEMP\MicrosoftEdgeWebview2Setup.exe"
      !else if "${INSTALLWEBVIEW2MODE}" == "offlineInstaller"
        Delete "$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe"
        File "/oname=$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe" "${WEBVIEW2INSTALLERPATH}"
        StrCpy $Webview2InstallerPath "$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe"
      !endif

      !if "${INSTALLWEBVIEW2MODE}" != ""
        DetailPrint "$(installingWebview2)"
        ExecWait "$Webview2InstallerPath ${WEBVIEW2INSTALLERARGS} /install" $Webview2InstallExitCode
        StrCpy $1 "$Webview2InstallExitCode"
        ${If} $Webview2InstallExitCode = 0
          DetailPrint "$(webview2InstallSuccess)"
        ${Else}
          DetailPrint "$(webview2InstallError)"
          Abort "$(webview2AbortError)"
        ${EndIf}
      !endif
    ${EndIf}
  ${Else}
    DetailPrint "$(WINTV_DETAIL_WEBVIEW_OK)"

    !if "${MINIMUMWEBVIEW2VERSION}" != ""
      ${VersionCompare} "${MINIMUMWEBVIEW2VERSION}" "$Webview2Version" $Webview2VersionCompare
      ${If} $Webview2VersionCompare = 1
        update_webview:
          DetailPrint "$(installingWebview2)"
          ${If} ${RunningX64}
            ReadRegStr $EdgeUpdatePath HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate" "path"
          ${Else}
            ReadRegStr $EdgeUpdatePath HKLM "SOFTWARE\Microsoft\EdgeUpdate" "path"
          ${EndIf}
          ${If} $EdgeUpdatePath == ""
            ReadRegStr $EdgeUpdatePath HKCU "SOFTWARE\Microsoft\EdgeUpdate" "path"
          ${EndIf}
          ${If} $EdgeUpdatePath != ""
            ExecWait `"$EdgeUpdatePath" /install appguid=${WEBVIEW2APPGUID}&needsadmin=true` $Webview2InstallExitCode
            StrCpy $1 "$Webview2InstallExitCode"
            ${If} $Webview2InstallExitCode = 0
              DetailPrint "$(webview2InstallSuccess)"
            ${Else}
              MessageBox MB_ICONEXCLAMATION|MB_ABORTRETRYIGNORE "$(webview2InstallError)" IDIGNORE ignore IDRETRY update_webview
              Quit
              ignore:
            ${EndIf}
          ${EndIf}
      ${EndIf}
    !endif
  ${EndIf}
SectionEnd
