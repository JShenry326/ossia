; Overlay installs leave obsolete versioned files outside the new inventory.
!macro NSIS_HOOK_PREINSTALL
  IfFileExists "$INSTDIR\engine\resources.json" 0 ossia_engine_done
  IfFileExists "$INSTDIR\engine\bin\lilypond.exe" 0 ossia_engine_done
  ; Stage all bundled trees before deleting any of them. Move the engine
  ; last so its inventory stays available for a retry if a file is locked.
  Push $R0
  ClearErrors
  GetTempFileName $R0 "$INSTDIR"
  IfErrors ossia_engine_failed
  Delete "$R0"
  IfErrors ossia_engine_failed
  CreateDirectory "$R0"
  IfErrors ossia_engine_failed
  IfFileExists "$INSTDIR\docs\lilypond\*.*" 0 ossia_move_licenses
  Rename "$INSTDIR\docs\lilypond" "$R0\docs"
  IfErrors ossia_restore_resources
  ossia_move_licenses:
  IfFileExists "$INSTDIR\licenses\engine\*.*" 0 ossia_move_engine
  Rename "$INSTDIR\licenses\engine" "$R0\licenses"
  IfErrors ossia_restore_resources
  ossia_move_engine:
  Rename "$INSTDIR\engine" "$R0\engine"
  IfErrors ossia_restore_resources
  RMDir /r "$R0"
  ClearErrors
  Pop $R0
  Goto ossia_engine_done
  ossia_restore_resources:
  IfFileExists "$R0\licenses\*.*" 0 +2
  Rename "$R0\licenses" "$INSTDIR\licenses\engine"
  IfFileExists "$R0\docs\*.*" 0 +2
  Rename "$R0\docs" "$INSTDIR\docs\lilypond"
  RMDir "$R0"
  ossia_engine_failed:
  Pop $R0
  Abort "Cannot replace the Ossia engine. Close Ossia and retry the installation."
  ossia_engine_done:
!macroend
