; ============================================================================
; WinTV — Hooks del instalador NSIS para Windows
; Archivo: packaging/windows/installer-hooks.nsh
; ============================================================================
; Objetivo:
;   Garantizar que WinTV funcione en cualquier PC Windows doméstico sin pedir
;   conocimientos técnicos al usuario final.
;
; Nota sobre permisos:
;   Si el instalador corre con elevación de administrador, netsh registra la
;   regla TCP 8765 en redes privadas automáticamente. Si corre sin elevación,
;   nsExec falla de manera inocua sin abortar la instalación (Windows Firewall
;   solicitará confirmación estándar en el primer arranque del servidor LAN).
; ============================================================================

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Configurando regla de red LAN en Firewall de Windows (TCP 8765)..."
  ; Limpiamos cualquier regla previa del mismo nombre para evitar duplicados tras actualizar.
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="WinTV Control Remoto LAN"'
  nsExec::ExecToLog 'netsh advfirewall firewall add rule name="WinTV Control Remoto LAN" dir=in action=allow program="$INSTDIR\wintv.exe" protocol=TCP localport=8765 profile=private enable=yes'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  DetailPrint "Limpiando reglas de Firewall de WinTV..."
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="WinTV Control Remoto LAN"'
!macroend
