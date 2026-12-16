; Loner-Strike's additions to Tauri's Windows installer and uninstaller (tauri.conf.json:
; bundle > windows > nsis > installerHooks). The folder clean-up below doesn't run when an app
; update replaces the old version ($UpdateMode = 1): only a real uninstall from Programs and Features.
;
; Only Loner-Strike's own, named folders, never the install folder as a whole: a person
; can install into a folder of their own (D:\Games), and %LOCALAPPDATA%\Loner-Strike also
; holds the dedicated servers (Servers\), which an uninstall keeps.

; The helpers that run beside the app (voice commands, bot voices, playit's agent) keep running when it
; quits for an update, and a running program can't be replaced: they're stopped first, on
; updates and uninstalls alike. (They start again with the server, or when turned on.)
!macro LS_STOP_HELPERS
  nsExec::Exec 'taskkill /F /T /IM ls-voice.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM ls-intent.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM ls-tts.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM playitd.exe'
  Pop $0
  Sleep 500
!macroend

; An install over an older one (an upgrade, an app update, a reinstall) copies this version's files over the old
; ones but doesn't remove what this version no longer ships: 1.1.0's plugins/configs/gamemodes/help.txt and
; linux/* stayed, after an uninstall too, and setup laid the stale help.txt into the game again. So the app's own
; resource folders (tauri.conf.json bundle > resources) go first, and only in a folder that holds an install of
; Loner-Strike (its program and its catalog): never the install folder as a whole (it can be a folder of the
; person's, D:\Games), never the app's data (%LOCALAPPDATA%\gg.lonerstrike.app, %APPDATA%), never a game.
!macro LS_CLEAR_OLD_RESOURCES
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
  ${AndIf} ${FileExists} "$INSTDIR\catalog\components.json"
    DetailPrint "Removing the previous version's mod files..."
    RMDir /r "$INSTDIR\plugins"
    RMDir /r "$INSTDIR\mods"
    RMDir /r "$INSTDIR\catalog"
    RMDir /r "$INSTDIR\windows\hamsandwich"
    RMDir "$INSTDIR\windows"
    RMDir /r "$INSTDIR\linux\ls-control"
    RMDir /r "$INSTDIR\linux\ls-voice"
    RMDir /r "$INSTDIR\linux\ls-intent"
    RMDir /r "$INSTDIR\linux\ls-tts"
    RMDir "$INSTDIR\linux"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro LS_STOP_HELPERS
  !insertmacro LS_CLEAR_OLD_RESOURCES
!macroend

; Installed apps shows "Publisher" from the uninstall entry. Tauri writes bundle > publisher there, but the
; same name is also the registry folder it keeps the install folder in (HKCU\Software\<publisher>\Loner-Strike),
; which every installer since 0.1 found as "lonerstrike" (the identifier's middle part): changing it in
; tauri.conf.json would make an upgrade from 1.1.0 lose track of the old install (its uninstall-first step
; reads that key). So the key stays, and the entry gets the maker's name here, after Tauri wrote it.
; (B-W10 on the c13 Windows bench: Publisher showed "lonerstrike".)
!define LS_PUBLISHER "Nanoshrine Interactive LLC"
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "${UNINSTKEY}" "Publisher" "${LS_PUBLISHER}"
!macroend

; "Delete the application data" ticked: the data folders go in one go, before Tauri's own RMDir /r goes
; through them file by file. The bot voice pack alone is about 12,000 files, and NSIS listing each
; "Delete file" line took about 3.5 minutes on the c13 Windows bench (B-W9); the system's rd takes
; seconds. Only the folders Tauri deletes there anyway (and Loner-Strike's own settings folder, which
; POSTUNINSTALL deletes too), and only with the app closed: when it's still open, Tauri asks to close it
; first, and its own RMDir /r does the deleting after that.
; /DELETEAPPDATA ticks the box from the command line (a silent or scripted uninstall: uninstall.exe /S
; /DELETEAPPDATA), the same as ticking it on the first page.
!macro LS_DELETE_DATA_FAST
  ${GetOptions} $CMDLINE "/DELETEAPPDATA" $0
  ${IfNot} ${Errors}
    StrCpy $DeleteAppDataCheckboxState 1
  ${EndIf}
  !if "${BUNDLEID}" != ""
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    nsis_tauri_utils::FindProcessCurrentUser "${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 <> 0
      SetShellVarContext current
      DetailPrint "Deleting Loner-Strike's data (voice pack, AI models, settings)..."
      ${If} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\*.*"
        nsExec::Exec '"$SYSDIR\cmd.exe" /d /c rd /s /q "$LOCALAPPDATA\${BUNDLEID}"'
        Pop $0
      ${EndIf}
      ${If} ${FileExists} "$APPDATA\${BUNDLEID}\*.*"
        nsExec::Exec '"$SYSDIR\cmd.exe" /d /c rd /s /q "$APPDATA\${BUNDLEID}"'
        Pop $0
      ${EndIf}
      ${If} ${FileExists} "$APPDATA\${PRODUCTNAME}\*.*"
        nsExec::Exec '"$SYSDIR\cmd.exe" /d /c rd /s /q "$APPDATA\${PRODUCTNAME}"'
        Pop $0
      ${EndIf}
    ${EndIf}
  ${EndIf}
  !endif
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro LS_STOP_HELPERS
  !insertmacro LS_DELETE_DATA_FAST
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    SetShellVarContext current
    ; setup's cache from 0.1.3 and earlier (always here, wherever the app was installed)
    RMDir /r "$LOCALAPPDATA\${PRODUCTNAME}\work"
    RMDir /r "$LOCALAPPDATA\${PRODUCTNAME}\downloads"
    ; the folder itself only once it's empty (not while it holds servers)
    RMDir "$LOCALAPPDATA\${PRODUCTNAME}"
  ${EndIf}

  ; "Delete the application data": Tauri removes the folders named after the app's id
  ; (gg.lonerstrike.app). Loner-Strike keeps its settings and records under its own name
  ; (%APPDATA%\Loner-Strike), so that goes too. Unticked, it stays for a reinstall.
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RMDir /r "$APPDATA\${PRODUCTNAME}"
  ${EndIf}
!macroend
