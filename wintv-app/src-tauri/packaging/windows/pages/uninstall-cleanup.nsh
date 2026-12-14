; ============================================================================
; WinTV — Página personalizada del desinstalador: Opciones de limpieza completa
; ============================================================================
; Muestra al usuario opciones claras para eliminar definitivamente:
;   1. Configuración, caché WebView2 (EBWebView) y claves de registro (marcado
;      por defecto para una desinstalación sin residuos).
;   2. Runtime portátil de Android TV (%LOCALAPPDATA%\WinTV-Runtime).
; ============================================================================

Var DeleteAppDataCheckboxState
Var DeleteRuntimeCheckboxState

Var un.CleanupDialog
Var un.CleanupIntroLabel
Var un.CleanupPathLabel
Var un.DeleteAppDataCheckbox
Var un.DeleteAppDataHintLabel
Var un.DeleteRuntimeCheckbox
Var un.DeleteRuntimeHintLabel
Var un.CleanupHintFont

Function un.PageCleanupOptions
  ; Saltar automáticamente en modo silencioso, pasivo o actualización in-place
  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    Abort
  ${EndIf}

  !insertmacro MUI_HEADER_TEXT "$(WINTV_UNCLEANUP_TITLE)" "$(WINTV_UNCLEANUP_SUBTITLE)"

  nsDialogs::Create 1018
  Pop $un.CleanupDialog
  ${If} $un.CleanupDialog == error
    Abort
  ${EndIf}
  ${IfThen} $(^RTL) = 1 ${|} nsDialogs::SetRTL $(^RTL) ${|}

  CreateFont $un.CleanupHintFont "$(^Font)" "8" "400"

  ${NSD_CreateLabel} 0 0 100% 20u "$(WINTV_UNCLEANUP_INTRO)"
  Pop $un.CleanupIntroLabel

  ${NSD_CreateLabel} 0 23u 100% 14u "$(WINTV_UNCLEANUP_PATH_LABEL)"
  Pop $un.CleanupPathLabel
  SetCtlColors $un.CleanupPathLabel "475569" "transparent"

  ; Casilla 1: configuración + caché WebView2 + registro
  ${NSD_CreateCheckBox} 0 44u 100% 14u "$(WINTV_UNCLEANUP_APPDATA)"
  Pop $un.DeleteAppDataCheckbox
  ${If} $DeleteAppDataCheckboxState = 1
    ${NSD_Check} $un.DeleteAppDataCheckbox
  ${EndIf}

  ${NSD_CreateLabel} 14u 59u -14u 22u "$(WINTV_UNCLEANUP_APPDATA_HINT)"
  Pop $un.DeleteAppDataHintLabel
  SendMessage $un.DeleteAppDataHintLabel ${WM_SETFONT} $un.CleanupHintFont 0
  SetCtlColors $un.DeleteAppDataHintLabel "64748B" "transparent"

  ; Casilla 2: runtime portátil WinTV-Runtime (scrcpy + Java portátil)
  ${NSD_CreateCheckBox} 0 88u 100% 14u "$(WINTV_UNCLEANUP_RUNTIME)"
  Pop $un.DeleteRuntimeCheckbox
  ${If} $DeleteRuntimeCheckboxState = 1
    ${NSD_Check} $un.DeleteRuntimeCheckbox
  ${EndIf}

  ${NSD_CreateLabel} 14u 103u -14u 22u "$(WINTV_UNCLEANUP_RUNTIME_HINT)"
  Pop $un.DeleteRuntimeHintLabel
  SendMessage $un.DeleteRuntimeHintLabel ${WM_SETFONT} $un.CleanupHintFont 0
  SetCtlColors $un.DeleteRuntimeHintLabel "64748B" "transparent"

  nsDialogs::Show
FunctionEnd

Function un.PageCleanupOptionsLeave
  ${NSD_GetState} $un.DeleteAppDataCheckbox $DeleteAppDataCheckboxState
  ${NSD_GetState} $un.DeleteRuntimeCheckbox $DeleteRuntimeCheckboxState
FunctionEnd
