; ============================================================================
; WinTV — Página de mantenimiento / reinstalación / desinstalación previa
; ============================================================================
; Basada en `pages/reinstall.nsh` de Tauri v2, con dos correcciones clave:
;   1. Cuando el usuario elige "Desinstalar WinTV" en la pantalla de misma
;      versión, finaliza (`Quit`) al terminar la desinstalación en lugar de
;      continuar hacia una reinstalación involuntaria.
;   2. Tras ejecutar el desinstalador en modo `_?=` (que no puede borrarse a sí
;      mismo en caliente), elimina `uninstall.exe`, subcarpeta heredada `scrcpy`
;      y remueve por completo la carpeta `$PreviousInstallDir` verificando que su
;      nombre final coincida con `${PRODUCTNAME}` (corrige tauri-apps/tauri#16183).
; ============================================================================

Var ReinstallPageCheck
Var ReinstallMessage
Var ReinstallFirstOptionText
Var ReinstallSecondOptionText
Var ChooseHowToInstallText

Var ReinstallDialog
Var ReinstallLabel
Var ReinstallFirstOption
Var ReinstallSecondOption
Var ReinstallSelection
Var ReinstallChoseUninstallOnly

Var WixSearchIndex
Var WixSearchKey
Var WixDisplayName
Var WixPublisher
Var WixUninstallString
Var WixMsiexecOffset
Var WixSearchResult

Var ExistingUninstallKeyValue
Var ExistingUninstallString
Var ExistingVersionKind

Var UninstallCommand
Var UninstallExitCode
Var PreviousLeafName

Function FindWixInstall
  StrCpy $WixSearchResult ""
  StrCpy $WixSearchIndex 0
  wix_loop:
    EnumRegKey $WixSearchKey HKLM "${WINDOWSUNINSTKEY}" $WixSearchIndex
    StrCmp $WixSearchKey "" wix_loop_done
    IntOp $WixSearchIndex $WixSearchIndex + 1
    ReadRegStr $WixDisplayName HKLM "${WINDOWSUNINSTKEY}\$WixSearchKey" "DisplayName"
    ReadRegStr $WixPublisher HKLM "${WINDOWSUNINSTKEY}\$WixSearchKey" "Publisher"
    StrCmp "$WixDisplayName$WixPublisher" "${PRODUCTNAME}${MANUFACTURER}" 0 wix_loop
    ReadRegStr $WixUninstallString HKLM "${WINDOWSUNINSTKEY}\$WixSearchKey" "UninstallString"
    ${StrCase} $WixUninstallString $WixUninstallString "L"
    ${StrLoc} $WixMsiexecOffset $WixUninstallString "msiexec" ">"
    StrCmp $WixMsiexecOffset 0 0 wix_loop_done
    StrCpy $WixSearchResult "${WINDOWSUNINSTKEY}\$WixSearchKey"
  wix_loop_done:
FunctionEnd

Function PageReinstall
  StrCpy $ReinstallChoseUninstallOnly 0

  Call FindWixInstall
  ${If} $WixSearchResult != ""
    StrCpy $WixUninstallKey "$WixSearchResult"
    Goto compare_version
  ${EndIf}

  ReadRegStr $ExistingUninstallKeyValue SHCTX "${UNINSTKEY}" ""
  ReadRegStr $ExistingUninstallString SHCTX "${UNINSTKEY}" "UninstallString"
  ${IfThen} "$ExistingUninstallKeyValue$ExistingUninstallString" == "" ${|} Abort ${|}

  compare_version:
  StrCpy $ExistingVersionKind "$(older)"
  ${If} $WixUninstallKey != ""
    ReadRegStr $ExistingVersion HKLM "$WixUninstallKey" "DisplayVersion"
  ${Else}
    ReadRegStr $ExistingVersion SHCTX "${UNINSTKEY}" "DisplayVersion"
  ${EndIf}
  ${IfThen} $ExistingVersion == "" ${|} StrCpy $ExistingVersionKind "$(unknown)" ${|}
  StrCpy $R4 "$ExistingVersionKind"

  nsis_tauri_utils::SemverCompare "${VERSION}" $ExistingVersion
  Pop $VersionCompareResult

  StrCpy $ChooseHowToInstallText "$(chooseHowToInstall)"
  ${IfThen} $ChooseHowToInstallText == "" ${|} StrCpy $ChooseHowToInstallText "$(choowHowToInstall)" ${|}

  ${If} $VersionCompareResult = 0
    StrCpy $ReinstallMessage "$(alreadyInstalledLong)"
    StrCpy $ReinstallFirstOptionText "$(addOrReinstall)"
    StrCpy $ReinstallSecondOptionText "$(uninstallApp)"
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$(chooseMaintenanceOption)"
  ${ElseIf} $VersionCompareResult = 1
    StrCpy $ReinstallMessage "$(olderOrUnknownVersionInstalled)"
    StrCpy $ReinstallFirstOptionText "$(uninstallBeforeInstalling)"
    StrCpy $ReinstallSecondOptionText "$(dontUninstall)"
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$ChooseHowToInstallText"
  ${ElseIf} $VersionCompareResult = -1
    StrCpy $ReinstallMessage "$(newerVersionInstalled)"
    StrCpy $ReinstallFirstOptionText "$(uninstallBeforeInstalling)"
    !if "${ALLOWDOWNGRADES}" == "true"
      StrCpy $ReinstallSecondOptionText "$(dontUninstall)"
    !else
      StrCpy $ReinstallSecondOptionText "$(dontUninstallDowngrade)"
    !endif
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$ChooseHowToInstallText"
  ${Else}
    Abort
  ${EndIf}

  ${If} $PassiveMode = 1
    Call PageLeaveReinstall
  ${Else}
    nsDialogs::Create 1018
    Pop $ReinstallDialog
    ${IfThen} $(^RTL) = 1 ${|} nsDialogs::SetRTL $(^RTL) ${|}

    ${NSD_CreateLabel} 0 0 100% 28u $ReinstallMessage
    Pop $ReinstallLabel

    ${NSD_CreateRadioButton} 24u 50u -24u 12u $ReinstallFirstOptionText
    Pop $ReinstallFirstOption
    ${NSD_OnClick} $ReinstallFirstOption PageReinstallUpdateSelection

    ${NSD_CreateRadioButton} 24u 70u -24u 12u $ReinstallSecondOptionText
    Pop $ReinstallSecondOption
    !if "${ALLOWDOWNGRADES}" == "false"
      ${IfThen} $VersionCompareResult = -1 ${|} EnableWindow $ReinstallSecondOption 0 ${|}
    !endif
    ${NSD_OnClick} $ReinstallSecondOption PageReinstallUpdateSelection

    ${If} $ReinstallPageCheck <> 2
      SendMessage $ReinstallFirstOption ${BM_SETCHECK} ${BST_CHECKED} 0
    ${Else}
      SendMessage $ReinstallSecondOption ${BM_SETCHECK} ${BST_CHECKED} 0
    ${EndIf}

    ${NSD_SetFocus} $ReinstallFirstOption
    nsDialogs::Show
  ${EndIf}
FunctionEnd

Function PageReinstallUpdateSelection
  ${NSD_GetState} $ReinstallFirstOption $ReinstallSelection
  ${If} $ReinstallSelection == ${BST_CHECKED}
    StrCpy $ReinstallPageCheck 1
  ${Else}
    StrCpy $ReinstallPageCheck 2
  ${EndIf}
FunctionEnd

Function PageLeaveReinstall
  ${NSD_GetState} $ReinstallFirstOption $ReinstallSelection
  StrCpy $ReinstallChoseUninstallOnly 0

  ${If} $WixUninstallKey != ""
    Goto reinst_uninstall
  ${EndIf}

  ${If} $UpdateMode = 1
    Goto reinst_done
  ${EndIf}

  ${If} $VersionCompareResult = 0
    ${If} $ReinstallSelection = 1
      Goto reinst_done
    ${Else}
      ; El usuario pidió explícitamente desinstalar la versión actual
      StrCpy $ReinstallChoseUninstallOnly 1
      Goto reinst_uninstall
    ${EndIf}
  ${ElseIf} $VersionCompareResult = 1
    ${If} $ReinstallSelection = 1
      Goto reinst_uninstall
    ${Else}
      Goto reinst_done
    ${EndIf}
  ${ElseIf} $VersionCompareResult = -1
    ${If} $ReinstallSelection = 1
      Goto reinst_uninstall
    ${Else}
      Goto reinst_done
    ${EndIf}
  ${EndIf}

  reinst_uninstall:
    HideWindow
    ClearErrors

    ${If} $WixUninstallKey != ""
      ReadRegStr $UninstallCommand HKLM "$WixUninstallKey" "UninstallString"
      ExecWait '$UninstallCommand' $UninstallExitCode
    ${Else}
      Call GetPreviousInstallLocation
      ReadRegStr $UninstallCommand SHCTX "${UNINSTKEY}" "UninstallString"
      ${IfThen} $UpdateMode = 1 ${|} StrCpy $UninstallCommand "$UninstallCommand /UPDATE" ${|}
      ${IfThen} $PassiveMode = 1 ${|} StrCpy $UninstallCommand "$UninstallCommand /P" ${|}
      ${If} $ReinstallChoseUninstallOnly <> 1
        ; Durante actualización/reinstalación limpia conservamos los datos y runtime del usuario
        StrCpy $UninstallCommand "$UninstallCommand /KEEPAPPDATA"
      ${EndIf}
      StrCpy $UninstallCommand "$UninstallCommand _?=$PreviousInstallDir"
      ExecWait '$UninstallCommand' $UninstallExitCode
    ${EndIf}

    BringToFront

    ${IfThen} ${Errors} ${|} StrCpy $UninstallExitCode 2 ${|}

    ${If} $UninstallExitCode <> 0
    ${OrIf} ${FileExists} "$PreviousInstallDir\${MAINBINARYNAME}.exe"
      ${If} $WixUninstallKey != ""
      ${AndIf} $UninstallExitCode = 1602
        Abort
      ${EndIf}
      ${If} $UninstallExitCode = 1
        Abort
      ${EndIf}
      MessageBox MB_ICONEXCLAMATION "$(unableToUninstall)"
      Abort
    ${EndIf}

    ; Como `_?=` impide que uninstall.exe se borre a sí mismo, limpiamos el directorio aquí
    ${If} $WixUninstallKey == ""
    ${AndIf} $PreviousInstallDir != ""
      Delete "$PreviousInstallDir\uninstall.exe"
      ${If} $ReinstallChoseUninstallOnly = 1
        ${GetFileName} "$PreviousInstallDir" $PreviousLeafName
        ${If} $PreviousLeafName == "${PRODUCTNAME}"
          RMDir /r "$PreviousInstallDir"
        ${Else}
          RMDir "$PreviousInstallDir"
        ${EndIf}
      ${Else}
        RMDir "$PreviousInstallDir"
      ${EndIf}
    ${EndIf}

    ; Si eligió desinstalar la versión actual desde mantenimiento, cerramos sin reinstalar
    ${If} $ReinstallChoseUninstallOnly = 1
      Quit
    ${EndIf}
  reinst_done:
FunctionEnd
