; ============================================================================
; WinTV v2.2.0 — Plantilla maestra NSIS (Modern UI 2) para Windows
; Archivo: packaging/windows/installer.nsi
; ============================================================================
; Características principales:
;   - Bienvenida clara + Términos de uso, Transparencia y Licencia MIT obligatoria
;   - Selector de modo por usuario o para todo el equipo (MultiUser AllUsers/User)
;   - Página de Componentes informativa (WinTV, WebView2, Firewall LAN, Escritorio,
;     inicio automático y asistente Android TV + Google Play Store en 1 clic)
;   - Migración limpia automática desde versiones previas de usuario (%LOCALAPPDATA%\WinTV)
;   - Desinstalador completo sin residuos: cierra procesos, limpia Firewall,
;     accesos directos, registro, carpeta del programa, caché WebView2 y datos
;     de usuario (con opción adicional para borrar WinTV-Runtime).
; ============================================================================

Target {{installer_target}}
Unicode {{unicode}}
ManifestDPIAware true
ManifestDPIAwareness PerMonitorV2

!if "{{compression}}" == "none"
  SetCompress off
!else
  SetCompressor /SOLID "{{compression}}"
!endif

{{#if signed_plugins_path}}
!addplugindir "{{signed_plugins_path}}"
{{else}}
{{#each additional_plugins_paths}}
!addplugindir "{{this}}"
{{/each}}
{{/if}}

!include MUI2.nsh
!include FileFunc.nsh
!include x64.nsh
!include WordFunc.nsh
!include nsDialogs.nsh
!include "FileAssociation.nsh"
!include "Win\COM.nsh"
!include "Win\Propkey.nsh"
!include "Win\RestartManager.nsh"
!include "StrFunc.nsh"
${StrCase}
${StrLoc}

{{#if tauri_dir}}
!define TAURIDIR "{{tauri_dir}}"
{{/if}}

{{#if installer_hooks}}
!include "{{installer_hooks}}"
{{/if}}

!define MANUFACTURER "{{manufacturer}}"
!define PRODUCTNAME "{{product_name}}"
!define VERSION "{{version}}"
!define VERSIONWITHBUILD "{{version_with_build}}"
!define HOMEPAGE "{{homepage}}"
!define INSTALLMODE "{{install_mode}}"
!define LICENSE "{{license}}"
!define INSTALLERICON "{{installer_icon}}"
!define SIDEBARIMAGE "{{sidebar_image}}"
!define HEADERIMAGE "{{header_image}}"
!define UNINSTALLERICON "{{uninstaller_icon}}"
!define UNINSTALLERHEADERIMAGE "{{uninstaller_header_image}}"
!define MAINBINARYNAME "{{main_binary_name}}"
!define MAINBINARYSRCPATH "{{main_binary_path}}"
!define BUNDLEID "{{bundle_id}}"
!define COPYRIGHT "{{copyright}}"
!define OUTFILE "{{out_file}}"
!define ARCH "{{arch}}"
!define ALLOWDOWNGRADES "{{allow_downgrades}}"
!define DISPLAYLANGUAGESELECTOR "{{display_language_selector}}"
!define INSTALLWEBVIEW2MODE "{{install_webview2_mode}}"
!define WEBVIEW2INSTALLERARGS "{{webview2_installer_args}}"
!define WEBVIEW2BOOTSTRAPPERPATH "{{webview2_bootstrapper_path}}"
!define WEBVIEW2INSTALLERPATH "{{webview2_installer_path}}"
!define MINIMUMWEBVIEW2VERSION "{{minimum_webview2_version}}"
!define WINDOWSUNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall"
!define UNINSTKEY "${WINDOWSUNINSTKEY}\${PRODUCTNAME}"
!define MANUKEY "Software\${MANUFACTURER}"
!define MANUPRODUCTKEY "${MANUKEY}\${PRODUCTNAME}"
!define LEGACYMANUKEY "Software\wintv"
!define LEGACYMANUPRODUCTKEY "${LEGACYMANUKEY}\${PRODUCTNAME}"
!define UNINSTALLERSIGNCOMMAND "{{uninstaller_sign_cmd}}"
!define ESTIMATEDSIZE "{{estimated_size}}"
!define STARTMENUFOLDER "{{start_menu_folder}}"

!addplugindir "${ADDITIONALPLUGINSPATH}"

; ----------------------------------------------------------------------------
; Variables globales de estado del instalador y desinstalador
; ----------------------------------------------------------------------------
Var InstallerArgs
Var PassiveMode
Var UpdateMode
Var NoShortcutMode
Var TempCmdFlag

Var AppStartMenuFolder
Var WixUninstallKey
Var PreviousInstallDir
Var OldMainBinaryName
Var CmdLineInstallDir
Var ExistingVersion
Var VersionCompareResult

; Control del lanzamiento opcional del asistente Android TV al finalizar
Var RunAndroidSetup
Var AndroidSetupTriggered

; Migración y limpieza profunda de instalaciones previas / residuales
Var LegacyPerUserUninst
Var LegacyPerUserDir
Var UnInstDirLeaf

!include "console.nsh"
!include "context.nsh"
!include "dpi.nsh"
!include "process.nsh"
!include "shell.nsh"
!include "shortcuts.nsh"

Name "${PRODUCTNAME}"
BrandingText "${COPYRIGHT}"
OutFile "${OUTFILE}"

!define PLACEHOLDER_INSTALL_DIR "placeholder\${PRODUCTNAME}"
InstallDir "${PLACEHOLDER_INSTALL_DIR}"

VIProductVersion "${VERSIONWITHBUILD}"
VIAddVersionKey "ProductName" "${PRODUCTNAME}"
VIAddVersionKey "FileDescription" "WinTV - Centro Smart TV, Gaming PC y Android TV para Windows"
VIAddVersionKey "LegalCopyright" "${COPYRIGHT}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

!if "${UNINSTALLERSIGNCOMMAND}" != ""
  !uninstfinalize '${UNINSTALLERSIGNCOMMAND}'
!endif

!if "${INSTALLMODE}" == "perMachine"
  RequestExecutionLevel admin
!endif

!if "${INSTALLMODE}" == "currentUser"
  RequestExecutionLevel user
!endif

!if "${INSTALLMODE}" == "both"
  !define MULTIUSER_MUI
  !define MULTIUSER_INSTALLMODE_INSTDIR "${PRODUCTNAME}"
  !define MULTIUSER_INSTALLMODE_COMMANDLINE
  !if "${ARCH}" == "x64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !else if "${ARCH}" == "arm64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !endif
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_KEY "${UNINSTKEY}"
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_VALUENAME "CurrentUser"
  !define MULTIUSER_INSTALLMODEPAGE_SHOWUSERNAME
  !define MULTIUSER_INSTALLMODE_FUNCTION SetMultiUserInstallLocation
  !define MULTIUSER_EXECUTIONLEVEL Highest
  !include MultiUser.nsh
!endif

; ----------------------------------------------------------------------------
; Configuración visual Modern UI 2 (debe ir antes de declarar las páginas)
; ----------------------------------------------------------------------------
ShowInstDetails show
ShowUninstDetails show

!define MUI_ABORTWARNING
!define MUI_UNABORTWARNING
!define MUI_COMPONENTSPAGE_SMALLDESC

!if "${INSTALLERICON}" != ""
  !ifndef MUI_ICON
    !define MUI_ICON "${INSTALLERICON}"
  !endif
!endif

!if "${SIDEBARIMAGE}" != ""
  !define MUI_WELCOMEFINISHPAGE_BITMAP "${SIDEBARIMAGE}"
!endif

!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${TAURIDIR}\packaging\windows\assets\sidebar-uninstall.bmp"

!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
  !define MUI_HEADERIMAGE_RIGHT
!else if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
  !define MUI_HEADERIMAGE_RIGHT
!endif

!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_BITMAP "${HEADERIMAGE}"
!endif

!if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_UNBITMAP "${UNINSTALLERHEADERIMAGE}"
!endif

!if "${UNINSTALLERICON}" != ""
  !ifndef MUI_UNICON
    !define MUI_UNICON "${UNINSTALLERICON}"
  !endif
!endif

!define MUI_LANGDLL_REGISTRY_ROOT "HKCU"
!define MUI_LANGDLL_REGISTRY_KEY "${MANUPRODUCTKEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "Installer Language"

; ----------------------------------------------------------------------------
; Secuencia de páginas del Instalador
; ----------------------------------------------------------------------------
; 1. Bienvenida informativa
!define MUI_WELCOMEPAGE_TITLE_3LINES
!define MUI_WELCOMEPAGE_TITLE "$(WINTV_WELCOME_TITLE)"
!define MUI_WELCOMEPAGE_TEXT "$(WINTV_WELCOME_TEXT)"
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_WELCOME

; 2. Términos de uso, transparencia y Licencia MIT con casilla de aceptación
!if "${LICENSE}" != ""
  !define MUI_LICENSEPAGE_CHECKBOX
  !define MUI_LICENSEPAGE_CHECKBOX_TEXT "$(WINTV_LICENSE_CHECKBOX)"
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MUI_PAGE_LICENSE "${LICENSE}"
!endif

; 3. Ámbito de instalación (Todos los usuarios o Solo usuario actual)
!if "${INSTALLMODE}" == "both"
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MULTIUSER_PAGE_INSTALLMODE
!endif

; 4. Página de mantenimiento / actualización cuando se detecta una instalación previa
!include "${TAURIDIR}\packaging\windows\pages\reinstall.nsh"
Page custom PageReinstall PageLeaveReinstall

; 5. Selección de componentes (obligatorios y opcionales)
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_COMPONENTS

; 6. Carpeta de destino
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_DIRECTORY

; 7. Carpeta del Menú Inicio
!if "${STARTMENUFOLDER}" != ""
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !define MUI_STARTMENUPAGE_DEFAULTFOLDER "${STARTMENUFOLDER}"
!else
  !define MUI_PAGE_CUSTOMFUNCTION_PRE Skip
!endif
!insertmacro MUI_PAGE_STARTMENU Application $AppStartMenuFolder

; 8. Progreso detallado de instalación
!insertmacro MUI_PAGE_INSTFILES

; 9. Página final con lanzamiento directo y enlace a GitHub
!define MUI_FINISHPAGE_NOAUTOCLOSE
!define MUI_FINISHPAGE_TITLE_3LINES
!define MUI_FINISHPAGE_TITLE "$(WINTV_FINISH_TITLE)"
!define MUI_FINISHPAGE_TEXT "$(WINTV_FINISH_TEXT)"
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "$(WINTV_FINISH_RUN)"
!define MUI_FINISHPAGE_RUN_FUNCTION RunMainBinary
!if "${HOMEPAGE}" != ""
  !define MUI_FINISHPAGE_LINK "$(WINTV_FINISH_LINK)"
  !define MUI_FINISHPAGE_LINK_LOCATION "${HOMEPAGE}"
  !define MUI_FINISHPAGE_LINK_COLOR "0284C7"
!endif
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!ifmacrodef NSIS_HOOK_PREFINISHPAGE
  !insertmacro NSIS_HOOK_PREFINISHPAGE
!endif
!insertmacro MUI_PAGE_FINISH

Function RunMainBinary
  ${If} $RunAndroidSetup = 1
    StrCpy $AndroidSetupTriggered 1
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "--setup-android"
  ${Else}
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
  ${EndIf}
FunctionEnd

; ----------------------------------------------------------------------------
; Secuencia de páginas del Desinstalador
; ----------------------------------------------------------------------------
; 1. Bienvenida del desinstalador
!define MUI_WELCOMEPAGE_TITLE_3LINES
!define MUI_WELCOMEPAGE_TITLE "$(WINTV_UNWELCOME_TITLE)"
!define MUI_WELCOMEPAGE_TEXT "$(WINTV_UNWELCOME_TEXT)"
!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassiveOrUpdate
!insertmacro MUI_UNPAGE_WELCOME

; 2. Opciones de limpieza completa (configuración, caché WebView2, WinTV-Runtime)
!include "${TAURIDIR}\packaging\windows\pages\uninstall-cleanup.nsh"
UninstPage custom un.PageCleanupOptions un.PageCleanupOptionsLeave

; 3. Progreso detallado de desinstalación
!insertmacro MUI_UNPAGE_INSTFILES

; 4. Confirmación final sin cierre automático
!define MUI_UNFINISHPAGE_NOAUTOCLOSE
!define MUI_FINISHPAGE_TITLE_3LINES
!define MUI_FINISHPAGE_TITLE "$(WINTV_UNFINISH_TITLE)"
!define MUI_FINISHPAGE_TEXT "$(WINTV_UNFINISH_TEXT)"
!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassiveOrUpdate
!insertmacro MUI_UNPAGE_FINISH

; ----------------------------------------------------------------------------
; Idiomas y diccionarios personalizados
; ----------------------------------------------------------------------------
{{#each languages}}
!insertmacro MUI_LANGUAGE "{{this}}"
LangString choowHowToInstall 0 ""
{{/each}}
!insertmacro MUI_RESERVEFILE_LANGDLL
{{#each language_files}}
  !include "{{this}}"
{{/each}}

; ----------------------------------------------------------------------------
; Inicialización del Instalador
; ----------------------------------------------------------------------------
Function .onInit
  StrCpy $RunAndroidSetup 0
  StrCpy $AndroidSetupTriggered 0

  ${GetParameters} $InstallerArgs
  ${GetOptions} $InstallerArgs "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $InstallerArgs "/NS" $NoShortcutMode
  ${IfNot} ${Errors}
    StrCpy $NoShortcutMode 1
  ${EndIf}

  ${GetOptions} $InstallerArgs "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}

  !if "${DISPLAYLANGUAGESELECTOR}" == "true"
    !insertmacro MUI_LANGDLL_DISPLAY
  !endif

  !insertmacro SetContext

  ${If} $INSTDIR != "${PLACEHOLDER_INSTALL_DIR}"
    StrCpy $CmdLineInstallDir $INSTDIR
  ${Else}
    !if "${INSTALLMODE}" == "perMachine"
      ${If} ${RunningX64}
        !if "${ARCH}" == "x64"
          StrCpy $INSTDIR "$PROGRAMFILES64\${PRODUCTNAME}"
        !else if "${ARCH}" == "arm64"
          StrCpy $INSTDIR "$PROGRAMFILES64\${PRODUCTNAME}"
        !else
          StrCpy $INSTDIR "$PROGRAMFILES32\${PRODUCTNAME}"
        !endif
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES\${PRODUCTNAME}"
      ${EndIf}
    !else if "${INSTALLMODE}" == "currentUser"
      StrCpy $INSTDIR "$LOCALAPPDATA\${PRODUCTNAME}"
    !endif

    Call RestorePreviousInstallLocation
  ${EndIf}

  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_INIT
  !endif

  !if "${ALLOWDOWNGRADES}" == "false"
  ${If} ${Silent}
  ${OrIf} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    Call FindWixInstall
    ${If} $WixSearchResult != ""
      ReadRegStr $ExistingVersion HKLM "$WixSearchResult" "DisplayVersion"
    ${Else}
      ReadRegStr $ExistingVersion SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${EndIf}
    nsis_tauri_utils::SemverCompare "${VERSION}" $ExistingVersion
    Pop $VersionCompareResult
    ${If} $VersionCompareResult = -1
      ${If} ${Silent}
        !insertmacro WriteErrorToConsole "$(silentDowngrades)"
      ${Else}
        MessageBox MB_ICONSTOP "$(silentDowngrades)"
      ${EndIf}
      Abort
    ${EndIf}
  ${EndIf}
  !endif
FunctionEnd

; ----------------------------------------------------------------------------
; Secciones / Componentes del Instalador (aparecen en MUI_PAGE_COMPONENTS)
; ----------------------------------------------------------------------------
Var InstalledSize
Var InstalledFileCount
Var InstalledDirCount

Section "$(WINTV_SEC_CORE)" SecCore
  SectionIn RO
  SetOutPath $INSTDIR

  !ifmacrodef NSIS_HOOK_PREINSTALL
    !insertmacro NSIS_HOOK_PREINSTALL
  !endif

  ; Detener instancias previas para evitar archivos bloqueados y limpiar huérfanos scrcpy
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  nsExec::ExecToLog 'taskkill /F /IM scrcpy.exe /T'

  ; Si instalamos para Todos los usuarios y existía una instalación previa de usuario
  ; (v1.x/v2.0/v2.1 en %LOCALAPPDATA%\WinTV), migrar limpiamente evitando duplicados en Apps.
  !if "${INSTALLMODE}" == "both"
    ${If} $MultiUser.InstallMode == "AllUsers"
      ReadRegStr $LegacyPerUserUninst HKCU "${UNINSTKEY}" "UninstallString"
      ${If} $LegacyPerUserUninst != ""
        StrCpy $LegacyPerUserDir $LegacyPerUserUninst -1 1
        ${GetParent} $LegacyPerUserDir $LegacyPerUserDir
        ${If} $LegacyPerUserDir != ""
        ${AndIf} $LegacyPerUserDir != $INSTDIR
          DetailPrint "$(WINTV_DETAIL_MIGRATE)"
          nsExec::ExecToLog 'taskkill /F /IM ${MAINBINARYNAME}.exe /T'
          Sleep 350
          Delete "$LegacyPerUserDir\${MAINBINARYNAME}.exe"
          Delete "$LegacyPerUserDir\uninstall.exe"
          RMDir /r "$LegacyPerUserDir\scrcpy"
          RMDir "$LegacyPerUserDir"
          DeleteRegKey HKCU "${UNINSTKEY}"
          SetShellVarContext current
          Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
          SetShellVarContext all
        ${EndIf}
      ${EndIf}
    ${EndIf}
  !endif

  ; Copiar binario principal
  File "${MAINBINARYSRCPATH}"

  ; Copiar recursos empaquetados (si existieran)
  {{#each resources_dirs}}
    CreateDirectory "$INSTDIR\\{{this}}"
  {{/each}}
  {{#each resources}}
    File /a "/oname={{this.[1]}}" "{{no-escape @key}}"
  {{/each}}

  ; Copiar binarios externos (si existieran)
  {{#each binaries}}
    File /a "/oname={{this}}" "{{no-escape @key}}"
  {{/each}}

  ; Asociaciones de archivo (si existieran)
  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
      {{#with (association-description association.description ext) as |description| ~}}
         !insertmacro APP_ASSOCIATE "{{ext}}" "{{or association.name ext}}" "{{description}}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0" "Open with ${PRODUCTNAME}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
      {{/with}}
    {{/each}}
  {{/each}}

  ; Deep links (si existieran)
  {{#each deep_link_protocols as |protocol| ~}}
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "URL Protocol" ""
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "" "URL:${BUNDLEID} protocol"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
  {{/each}}

  ; Generar desinstalador
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Registrar carpeta de instalación en el registro
  WriteRegStr SHCTX "${MANUPRODUCTKEY}" "" $INSTDIR

  !if "${INSTALLMODE}" == "both"
    WriteRegStr SHCTX "${UNINSTKEY}" $MultiUser.InstallMode 1
  !endif

  ReadRegStr $OldMainBinaryName SHCTX "${UNINSTKEY}" "MainBinaryName"
  ${If} $OldMainBinaryName != ""
  ${AndIf} $OldMainBinaryName != "${MAINBINARYNAME}.exe"
    Delete "$INSTDIR\$OldMainBinaryName"
  ${EndIf}

  WriteRegStr SHCTX "${UNINSTKEY}" "MainBinaryName" "${MAINBINARYNAME}.exe"
  WriteRegStr SHCTX "Software\Microsoft\Windows\CurrentVersion\App Paths\${MAINBINARYNAME}.exe" "" "$INSTDIR\${MAINBINARYNAME}.exe"
  WriteRegStr SHCTX "Software\Microsoft\Windows\CurrentVersion\App Paths\${MAINBINARYNAME}.exe" "Path" "$INSTDIR"

  ; Metadatos para "Aplicaciones instaladas" de Windows
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayName" "${PRODUCTNAME}"
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayIcon" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr SHCTX "${UNINSTKEY}" "Publisher" "${MANUFACTURER}"
  WriteRegStr SHCTX "${UNINSTKEY}" "InstallLocation" "$\"$INSTDIR$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "QuietUninstallString" "$\"$INSTDIR\uninstall.exe$\" /S /DELETEAPPDATA"
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoModify" "1"
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoRepair" "1"

  ${GetSize} "$INSTDIR" "/M=uninstall.exe /S=0K /G=0" $InstalledSize $InstalledFileCount $InstalledDirCount
  IntOp $InstalledSize $InstalledSize + ${ESTIMATEDSIZE}
  IntFmt $InstalledSize "0x%08X" $InstalledSize
  WriteRegDWORD SHCTX "${UNINSTKEY}" "EstimatedSize" "$InstalledSize"

  !if "${HOMEPAGE}" != ""
    WriteRegStr SHCTX "${UNINSTKEY}" "URLInfoAbout" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "URLUpdateInfo" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "HelpLink" "${HOMEPAGE}"
  !endif

  ; Accesos directos en Menú Inicio (WinTV + Desinstalar WinTV)
  !insertmacro MUI_STARTMENU_WRITE_BEGIN Application
    Call CreateOrUpdateStartMenuShortcut
    ${If} $UpdateMode <> 1
    ${AndIf} $NoShortcutMode <> 1
      !if "${STARTMENUFOLDER}" != ""
        CreateDirectory "$SMPROGRAMS\$AppStartMenuFolder"
        CreateShortcut "$SMPROGRAMS\$AppStartMenuFolder\$(WINTV_UNINSTALL_SHORTCUT).lnk" "$INSTDIR\uninstall.exe"
      !endif
    ${EndIf}
  !insertmacro MUI_STARTMENU_WRITE_END

  !ifmacrodef NSIS_HOOK_POSTINSTALL
    !insertmacro NSIS_HOOK_POSTINSTALL
  !endif

  ${If} $PassiveMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

; Verificación automática / instalación de Microsoft Edge WebView2 si falta
!include "${TAURIDIR}\packaging\windows\webview2-wintv.nsh"

Section "$(WINTV_SEC_FIREWALL)" SecFirewall
  DetailPrint "$(WINTV_DETAIL_FIREWALL_ADD)"
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="WinTV Control Remoto LAN"'
  nsExec::ExecToLog 'netsh advfirewall firewall add rule name="WinTV Control Remoto LAN" dir=in action=allow program="$INSTDIR\${MAINBINARYNAME}.exe" protocol=TCP localport=8765 profile=private enable=yes'
SectionEnd

Section "$(WINTV_SEC_DESKTOP)" SecDesktopShortcut
  ${If} $UpdateMode <> 1
  ${AndIf} $NoShortcutMode <> 1
    Call CreateOrUpdateDesktopShortcut
  ${EndIf}
SectionEnd

Section /o "$(WINTV_SEC_AUTOSTART)" SecAutostart
  DetailPrint "$(WINTV_DETAIL_AUTOSTART)"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
SectionEnd

Section /o "$(WINTV_SEC_ANDROID)" SecAndroidSetup
  StrCpy $RunAndroidSetup 1
SectionEnd

; Descripciones en la parte inferior de la página de Componentes
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} "$(WINTV_DESC_CORE)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecWebView2} "$(WINTV_DESC_WEBVIEW2)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecFirewall} "$(WINTV_DESC_FIREWALL)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktopShortcut} "$(WINTV_DESC_DESKTOP)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecAutostart} "$(WINTV_DESC_AUTOSTART)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecAndroidSetup} "$(WINTV_DESC_ANDROID)"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Var LaunchArgs

Function .onInstSuccess
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    ${GetParameters} $InstallerArgs
    ${GetOptions} $InstallerArgs "/R" $LaunchArgs
    ${IfNot} ${Errors}
      ${GetOptions} $InstallerArgs "/ARGS" $LaunchArgs
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "$LaunchArgs"
    ${EndIf}
  ${ElseIf} $RunAndroidSetup = 1
  ${AndIf} $AndroidSetupTriggered <> 1
    ; El usuario marcó instalar Android TV pero desmarcó "Abrir WinTV ahora"
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "--setup-android-only"
  ${EndIf}
FunctionEnd

; ----------------------------------------------------------------------------
; Inicialización del Desinstalador
; ----------------------------------------------------------------------------
Function un.onInit
  !insertmacro SetContext

  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_UNINIT
  !endif

  !insertmacro MUI_UNGETLANGUAGE

  ; Por defecto limpiamos datos y caché WebView2 para desinstalación sin residuos;
  ; el usuario puede desmarcarlo en la página Opciones de limpieza completa.
  StrCpy $DeleteAppDataCheckboxState 1
  StrCpy $DeleteRuntimeCheckboxState 0

  ${un.GetParameters} $InstallerArgs
  ${GetOptions} $InstallerArgs "/P" $TempCmdFlag
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $InstallerArgs "/UPDATE" $TempCmdFlag
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}

  ${GetOptions} $InstallerArgs "/DELETEAPPDATA" $TempCmdFlag
  ${IfNot} ${Errors}
    StrCpy $DeleteAppDataCheckboxState 1
  ${EndIf}

  ${GetOptions} $InstallerArgs "/KEEPAPPDATA" $TempCmdFlag
  ${IfNot} ${Errors}
    StrCpy $DeleteAppDataCheckboxState 0
  ${EndIf}

  ${GetOptions} $InstallerArgs "/DELETERUNTIME" $TempCmdFlag
  ${IfNot} ${Errors}
    StrCpy $DeleteRuntimeCheckboxState 1
  ${EndIf}

  ; En actualizaciones conservamos configuración y runtime siempre
  ${If} $UpdateMode = 1
    StrCpy $DeleteAppDataCheckboxState 0
    StrCpy $DeleteRuntimeCheckboxState 0
  ${EndIf}
FunctionEnd

{{#if deep_link_protocols}}
Var DeepLinkCommand
{{/if}}

; ----------------------------------------------------------------------------
; Sección Uninstall — Limpieza completa sin dejar carpetas ni archivos residuales
; ----------------------------------------------------------------------------
Section Uninstall

  !ifmacrodef NSIS_HOOK_PREUNINSTALL
    !insertmacro NSIS_HOOK_PREUNINSTALL
  !endif

  DetailPrint "$(WINTV_DETAIL_KILL_PROCS)"
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  nsExec::ExecToLog 'taskkill /F /IM ${MAINBINARYNAME}.exe /T'
  nsExec::ExecToLog 'taskkill /F /IM scrcpy.exe /T'
  ; Pausa breve para liberar bloqueos de archivos EBWebView/WebView2 en Windows
  Sleep 500

  ; Liberar el directorio de trabajo actual del proceso antes de borrar $INSTDIR
  SetOutPath "$TEMP"

  DetailPrint "$(WINTV_DETAIL_FIREWALL_DEL)"
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="WinTV Control Remoto LAN"'

  DetailPrint "$(WINTV_DETAIL_CLEAN_APP)"
  Delete "$INSTDIR\${MAINBINARYNAME}.exe"

  {{#each resources}}
    Delete "$INSTDIR\\{{this.[1]}}"
  {{/each}}
  {{#each binaries}}
    Delete "$INSTDIR\\{{this}}"
  {{/each}}

  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
      !insertmacro APP_UNASSOCIATE "{{ext}}" "{{or association.name ext}}"
    {{/each}}
  {{/each}}

  {{#each deep_link_protocols as |protocol| ~}}
    ReadRegStr $DeepLinkCommand SHCTX "Software\Classes\\{{protocol}}\shell\open\command" ""
    ${If} $DeepLinkCommand == "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
      DeleteRegKey SHCTX "Software\Classes\\{{protocol}}"
    ${EndIf}
  {{/each}}

  RMDir /r "$INSTDIR\scrcpy"
  Delete "$INSTDIR\uninstall.exe"

  {{#each resources_ancestors}}
  RMDir /REBOOTOK "$INSTDIR\\{{this}}"
  {{/each}}

  ; Eliminar definitivamente $INSTDIR validando que su nombre final sea ${PRODUCTNAME}
  ${un.GetFileName} "$INSTDIR" $UnInstDirLeaf
  ${If} $UnInstDirLeaf == "${PRODUCTNAME}"
    RMDir /r "$INSTDIR"
    ${If} ${FileExists} "$INSTDIR\*.*"
      RMDir /r /REBOOTOK "$INSTDIR"
    ${EndIf}
  ${Else}
    RMDir "$INSTDIR"
  ${EndIf}

  ${If} $UpdateMode <> 1
    !insertmacro DeleteAppUserModelId

    !insertmacro MUI_STARTMENU_GETFOLDER Application $AppStartMenuFolder
    ${If} $AppStartMenuFolder != ""
      !insertmacro UnpinShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\$AppStartMenuFolder\Desinstalar WinTV.lnk"
      Delete "$SMPROGRAMS\$AppStartMenuFolder\Uninstall WinTV.lnk"
      RMDir "$SMPROGRAMS\$AppStartMenuFolder"
    ${EndIf}

    !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME}\${PRODUCTNAME}.lnk"
    Delete "$SMPROGRAMS\${PRODUCTNAME}\${PRODUCTNAME}.lnk"
    Delete "$SMPROGRAMS\${PRODUCTNAME}\Desinstalar WinTV.lnk"
    Delete "$SMPROGRAMS\${PRODUCTNAME}\Uninstall WinTV.lnk"
    RMDir "$SMPROGRAMS\${PRODUCTNAME}"

    !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"

    !insertmacro UnpinShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
    Delete "$DESKTOP\${PRODUCTNAME}.lnk"

    ; Limpieza adicional en perfil de usuario actual si corrimos en modo AllUsers
    !if "${INSTALLMODE}" == "both"
      ${If} $MultiUser.InstallMode == "AllUsers"
        SetShellVarContext current
        !insertmacro UnpinShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
        Delete "$DESKTOP\${PRODUCTNAME}.lnk"
        !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
        Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
        Delete "$SMPROGRAMS\${PRODUCTNAME}\${PRODUCTNAME}.lnk"
        Delete "$SMPROGRAMS\${PRODUCTNAME}\Desinstalar WinTV.lnk"
        Delete "$SMPROGRAMS\${PRODUCTNAME}\Uninstall WinTV.lnk"
        RMDir "$SMPROGRAMS\${PRODUCTNAME}"
        SetShellVarContext all
      ${EndIf}
    !endif
  ${EndIf}

  ; Limpiar claves de Desinstalación, App Paths e Inicio automático
  DeleteRegKey SHCTX "Software\Microsoft\Windows\CurrentVersion\App Paths\${MAINBINARYNAME}.exe"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\App Paths\${MAINBINARYNAME}.exe"

  !if "${INSTALLMODE}" == "both"
    DeleteRegKey SHCTX "${UNINSTKEY}"
    DeleteRegKey HKCU "${UNINSTKEY}"
  !else if "${INSTALLMODE}" == "perMachine"
    DeleteRegKey HKLM "${UNINSTKEY}"
  !else
    DeleteRegKey HKCU "${UNINSTKEY}"
  !endif

  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
  ${EndIf}

  ; Limpieza profunda de datos de usuario, caché WebView2 (EBWebView) y registro
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DetailPrint "$(WINTV_DETAIL_CLEAN_DATA)"

    DeleteRegKey SHCTX "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty SHCTX "${MANUKEY}"
    DeleteRegKey HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"
    DeleteRegKey SHCTX "${LEGACYMANUPRODUCTKEY}"
    DeleteRegKey /ifempty SHCTX "${LEGACYMANUKEY}"
    DeleteRegKey HKCU "${LEGACYMANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${LEGACYMANUKEY}"

    ; CRÍTICO: asegurar contexto de usuario actual aunque el desinstalador corra como Admin
    SetShellVarContext current
    RMDir /r "$APPDATA\${PRODUCTNAME}"
    RMDir /r "$APPDATA\${BUNDLEID}"
    RMDir /r "$LOCALAPPDATA\${BUNDLEID}"
    Delete "$TEMP\wintv_android_setup.ps1"

    ; Limpiar posible carpeta heredada vacía o residual en %LOCALAPPDATA%\WinTV
    ${If} "$LOCALAPPDATA\${PRODUCTNAME}" != "$INSTDIR"
      Delete "$LOCALAPPDATA\${PRODUCTNAME}\${MAINBINARYNAME}.exe"
      Delete "$LOCALAPPDATA\${PRODUCTNAME}\uninstall.exe"
      RMDir /r "$LOCALAPPDATA\${PRODUCTNAME}\scrcpy"
      RMDir /r "$LOCALAPPDATA\${PRODUCTNAME}"
    ${EndIf}
  ${EndIf}

  ; Limpieza opcional del runtime portátil de Android TV (%LOCALAPPDATA%\WinTV-Runtime)
  ${If} $DeleteRuntimeCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DetailPrint "$(WINTV_DETAIL_CLEAN_RUNTIME)"
    SetShellVarContext current
    RMDir /r "$LOCALAPPDATA\WinTV-Runtime"
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTUNINSTALL
    !insertmacro NSIS_HOOK_POSTUNINSTALL
  !endif

  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

; ----------------------------------------------------------------------------
; Funciones auxiliares de ruta e interfaz pasiva
; ----------------------------------------------------------------------------
!if "${INSTALLMODE}" == "both"
Function SetMultiUserInstallLocation
  !if "${ARCH}" == "x86"
    ${If} $MultiUser.InstallMode == "AllUsers"
      StrCpy $INSTDIR "$PROGRAMFILES32\${PRODUCTNAME}"
    ${EndIf}
  !endif

  Call RestorePreviousInstallLocation
FunctionEnd
!endif

Function RestorePreviousInstallLocation
  ${If} $CmdLineInstallDir != ""
    StrCpy $INSTDIR $CmdLineInstallDir
    Return
  ${EndIf}

  Call GetPreviousInstallLocation
  StrCmp $PreviousInstallDir "" +2 0
    StrCpy $INSTDIR $PreviousInstallDir
FunctionEnd

Function GetPreviousInstallLocation
  ReadRegStr $PreviousInstallDir SHCTX "${UNINSTKEY}" "UninstallString"
  StrCpy $PreviousInstallDir $PreviousInstallDir -1 1
  ${GetParent} $PreviousInstallDir $PreviousInstallDir
FunctionEnd

Function Skip
  Abort
FunctionEnd

Function SkipIfPassive
  ${IfThen} $PassiveMode = 1 ${|} Abort ${|}
FunctionEnd

Function un.SkipIfPassiveOrUpdate
  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    Abort
  ${EndIf}
FunctionEnd
