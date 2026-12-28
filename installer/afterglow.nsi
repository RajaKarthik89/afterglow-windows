!define APP_NAME "Afterglow"
!define APP_VERSION "1.0.0"
!define APP_EXE "Afterglow.exe"
!define INSTALL_DIR "$PROGRAMFILES64\Afterglow"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "target\release\Afterglow-Setup.exe"
InstallDir "${INSTALL_DIR}"
RequestExecutionLevel admin
SetCompressor /SOLID lzma

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Afterglow Desktop App" SecMain
    SetOutPath "$INSTDIR"
    File "target\release\Afterglow.exe"
    File "assets\Afterglow.ico"
    File /r "shaders"
    File "README.md"

    CreateDirectory "$SMPROGRAMS\Afterglow"
    CreateShortcut "$SMPROGRAMS\Afterglow\Afterglow.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\Afterglow.ico"
    CreateShortcut "$DESKTOP\Afterglow.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\Afterglow.ico"
    WriteUninstaller "$INSTDIR\Uninstall.exe"

    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Afterglow" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Afterglow" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Afterglow" "UninstallString" "$INSTDIR\Uninstall.exe"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Afterglow" "DisplayIcon" "$INSTDIR\Afterglow.ico"
SectionEnd

Section "Uninstall"
    Delete "$INSTDIR\${APP_EXE}"
    Delete "$INSTDIR\Afterglow.ico"
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir /r "$INSTDIR\shaders"
    RMDir "$INSTDIR"
    Delete "$SMPROGRAMS\Afterglow\Afterglow.lnk"
    RMDir "$SMPROGRAMS\Afterglow"
    Delete "$DESKTOP\Afterglow.lnk"
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Afterglow"
SectionEnd
