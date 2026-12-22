; Loner-Strike's additions to Tauri's Windows installer and uninstaller (tauri.conf.json:
; bundle > windows > nsis > installerHooks).
;
; Nothing here removes a folder by a generic name (plugins, mods, catalog) or the install folder as a
; whole: a person can install into a folder of their own (D:\Games) that has its own folders with those
; names, and %LOCALAPPDATA%\Loner-Strike also holds the dedicated servers (Servers\), which an uninstall keeps.

; The helpers that run beside the app keep running when it quits for an update, and a running program
; can't be replaced or removed: they're stopped first, on updates and uninstalls alike. (They start
; again with the server, or when turned on.) One line for each program in the Windows build's
; externalBin (release.yml: the base list plus the windows-latest extra_bins), each one's processor
; and graphics card build; scripts/check-installer-helpers.sh fails the release when one is missing.
; Then the bundled 7-Zip (7zip\, tauri.windows.conf.json), which an unpack the app started can leave
; running: by its exact path in this folder, so a 7-Zip of the person's own is never touched.
!macro LS_STOP_HELPERS
  nsExec::Exec 'taskkill /F /T /IM ls-voice.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM ls-voice-vk.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM ls-intent.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM ls-intent-vk.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM ls-tts.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM ls-tts-vk.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM playitd.exe'
  Pop $0
  ${If} ${FileExists} "$INSTDIR\7zip\7z.exe"
    !insertmacro RestartManager_ShutdownFile "$INSTDIR\7zip\7z.exe" $0
  ${EndIf}
  Sleep 500
!macroend

; An install over an older one (an upgrade, an app update, a reinstall) copies this version's files over
; the old ones but doesn't remove what this version no longer ships (1.1.0's
; plugins/configs/gamemodes/help.txt and linux/* stayed, after an uninstall too). Tauri's template ran the
; old version's uninstaller only on an upgrade with "Uninstall before installing" picked, in front of the
; player (its own window, r62 Windows bench finding 6); Loner-Strike's copy (installer.nsi) skips that page
; for an upgrade, so an upgrade is always in place, and never for an app update (/UPDATE). So it runs here,
; quietly (/S), the same way Tauri's own upgrade runs it
; (in place, as an update: shortcuts, the autostart entry and the app's data stay), whenever it hasn't
; run yet: the old uninstaller deletes exactly the files that version installed, one by one, from its
; own list, and only folders that are left empty. A file of the person's own is never on that list.
; It runs only for the install registered in this very folder (the uninstall entry names this folder's
; uninstall.exe), so another program's uninstall.exe is never started. This version's files are then
; copied in, and the uninstall entry is written again.
!macro LS_REMOVE_OLD_VERSION
  ReadRegStr $R0 SHCTX "${UNINSTKEY}" "UninstallString"
  ${If} $R0 == "$\"$INSTDIR\uninstall.exe$\""
  ${AndIf} ${FileExists} "$INSTDIR\uninstall.exe"
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    DetailPrint "Removing the previous version's files..."
    ClearErrors
    ExecWait '"$INSTDIR\uninstall.exe" /S /UPDATE _?=$INSTDIR' $R0
    ${If} ${Errors}
      DetailPrint "The previous version's uninstaller didn't start; installing over it."
    ${ElseIf} $R0 <> 0
      DetailPrint "The previous version's uninstaller stopped (code $R0); installing over it."
    ${EndIf}
  ${EndIf}
!macroend

; In this order, so a Cancel at "Loner-Strike is running" leaves the old install whole: Tauri's own
; check comes only after this hook, so it runs here first (the same macro; it asks to close the app,
; or closes it in a silent or passive install, and stops the install on Cancel). Then the helpers,
; then the old version's files.
!macro NSIS_HOOK_PREINSTALL
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  !insertmacro LS_STOP_HELPERS
  !insertmacro LS_REMOVE_OLD_VERSION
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
; POSTUNINSTALL deletes too), and only with the app closed (PREUNINSTALL's check closes it first; if it
; still runs, Tauri's own RMDir /r does the deleting after its check).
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

; Uninstalling (never an update, /UPDATE): the app, still here and closed, puts the game back the way
; Steam had it when "Put my game back the way Steam had it" is ticked (installer.nsi; ticked by default,
; /KEEPGAME unticks it): Library > Mods > Remove for every game folder it set up, from its records of what
; it installed, so the game's liblist.gam and dlls are Steam's again and the player's own files stay. Without
; this an uninstall left the game on Metamod with the brain and 213 plugins, and nothing to undo them (r62
; Windows bench, finding 5). uninstall.rs; what it did is in %TEMP%\loner-strike-uninstall.log.
; Its exit codes: 3, the game is running (nothing changed): asked to close it, and tried again; 1, a game
; couldn't be put back completely: said, and the uninstall goes on only when the player says so.
; Then, ticked or not, its firewall rules (--firewall): its own group's (the Allow rules for the servers the
; player hosts) and the ones Windows made for its programs (Allow or Block, from Windows' own prompt). That
; takes Windows' administrator prompt (for Windows PowerShell) only when there are any, none when the
; uninstaller already runs as an administrator, so it's said first. Exit codes: 4, the prompt was answered
; No or not answered (Windows closes it itself after two minutes; r65 Windows bench: the rules stayed with
; no word on screen); 5, it didn't work. Either way the rules still there are named, and the player can
; Retry or leave them, told where to remove them.
!macro LS_UNINSTALL_CLEANUP
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    ${If} $RestoreGameCheckboxState = 1
      DetailPrint "Putting your game back the way Steam had it..."
      ls_cleanup_again:
      ClearErrors
      ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --uninstall-cleanup' $R8
      ${If} ${Errors}
        DetailPrint "Loner-Strike didn't start to put the game back."
      ${ElseIf} $R8 = 3
        MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Counter-Strike is running. Close it, then click Retry to put your game back the way Steam had it.$\r$\n$\r$\nCancel uninstalls Loner-Strike and leaves the game as it is." /SD IDCANCEL IDRETRY ls_cleanup_again
      ${ElseIf} $R8 <> 0
        MessageBox MB_YESNO|MB_ICONEXCLAMATION "Loner-Strike couldn't put all of your game back the way Steam had it (what happened is in $TEMP\loner-strike-uninstall.log).$\r$\n$\r$\nUninstall anyway? Library > Mods > Remove in Loner-Strike can try again if you keep it." /SD IDYES IDYES ls_cleanup_done
        Abort "Loner-Strike wasn't uninstalled."
      ${EndIf}
      ls_cleanup_done:
    ${EndIf}

    DetailPrint "Removing Loner-Strike's firewall rules. If Windows asks whether Windows PowerShell may make changes, that's this: click Yes."
    ls_firewall_again:
    ClearErrors
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --uninstall-cleanup --firewall' $R8
    ${IfNot} ${Errors}
    ${AndIf} $R8 >= 4
      StrCpy $R6 ""
      ClearErrors
      FileOpen $R7 "$TEMP\loner-strike-uninstall-firewall.txt" r
      ${IfNot} ${Errors}
        FileRead $R7 $R6
        FileClose $R7
      ${EndIf}
      ${If} $R8 = 4
        StrCpy $R9 "Windows' administrator prompt was answered No or not in time."
      ${Else}
        StrCpy $R9 "Windows didn't remove them (what happened is in $TEMP\loner-strike-uninstall.log)."
      ${EndIf}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Loner-Strike's firewall rules are still in Windows' firewall: $R9$\r$\n$\r$\nRetry asks again (click Yes for Windows PowerShell).$\r$\n$\r$\nCancel leaves them. To remove them later: Windows Security > Firewall & network protection > Advanced settings > Inbound Rules, delete: $R6" /SD IDCANCEL IDRETRY ls_firewall_again
      DetailPrint "Firewall rules left in place: $R6"
    ${EndIf}
    Delete "$TEMP\loner-strike-uninstall-firewall.txt"
  ${EndIf}
!macroend

; The same order as the install: the app's check first, so a Cancel there changes nothing.
!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  !insertmacro LS_STOP_HELPERS
  !insertmacro LS_UNINSTALL_CLEANUP
  !insertmacro LS_DELETE_DATA_FAST
!macroend

; At the uninstall's end: the game's own files only Steam can put back (ones Loner-Strike 1.1.0's nav pack
; wrote over without keeping a copy: Condition Zero's _cz navs), as the cleanup found them (uninstall.rs
; VERIFY_FILE: "Steam's Verify integrity of game files will put back 7 of Counter-Strike: Condition Zero's
; own files."). Nothing when there are none; never in a silent uninstall.
!macro LS_VERIFY_NOTE
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$TEMP\loner-strike-uninstall-verify.txt"
    ClearErrors
    FileOpen $R7 "$TEMP\loner-strike-uninstall-verify.txt" r
    ${IfNot} ${Errors}
      FileRead $R7 $R6
      FileClose $R7
      ${If} $R6 != ""
        MessageBox MB_OK|MB_ICONINFORMATION "Your game is back the way Steam had it, except for files Loner-Strike 1.1.0 changed without keeping a copy.$\r$\n$\r$\n$R6$\r$\n$\r$\nIn Steam: right-click the game in your Library > Properties > Installed Files > Verify integrity of game files." /SD IDOK
      ${EndIf}
    ${EndIf}
    Delete "$TEMP\loner-strike-uninstall-verify.txt"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro LS_VERIFY_NOTE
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
