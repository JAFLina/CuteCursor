Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
Name "CuteCursor"
OutFile "..\..\CuteCursor-Setup-x64.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\CuteCursor"
SetCompressor /SOLID lzma
!define MUI_ICON "..\assets\CuteCursor.ico"
!define MUI_UNICON "..\assets\CuteCursor.ico"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\CuteCursor.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Spanish"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\CuteCursor"
Function .onInit
  IfFileExists "$WINDIR\SysWOW64\kernel32.dll" +2
  Abort
FunctionEnd
Section
 SetShellVarContext current
 SetOutPath "$INSTDIR"
 File "..\..\CuteCursor.exe"
 WriteUninstaller "$INSTDIR\Uninstall-CuteCursor.exe"
 CreateShortcut "$DESKTOP\CuteCursor.lnk" "$INSTDIR\CuteCursor.exe"
 CreateShortcut "$SMPROGRAMS\CuteCursor.lnk" "$INSTDIR\CuteCursor.exe"
 WriteRegStr HKCU "${KEY}" "DisplayName" "CuteCursor"
 WriteRegStr HKCU "${KEY}" "DisplayVersion" "2.1.0"
 WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\CuteCursor.exe"
 WriteRegStr HKCU "${KEY}" "UninstallString" '$\"$INSTDIR\Uninstall-CuteCursor.exe$\"'
SectionEnd
Section "Uninstall"
 SetShellVarContext current
 Delete "$INSTDIR\CuteCursor.exe"
 IfFileExists "$INSTDIR\CuteCursor.exe" 0 +2
 Abort
 Delete "$DESKTOP\CuteCursor.lnk"
 Delete "$SMPROGRAMS\CuteCursor.lnk"
 ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "CuteCursor"
 Delete "$INSTDIR\CuteCursor.previous.exe"
 StrCmp $0 '$\"$INSTDIR\CuteCursor.exe$\" --tray' +2
 StrCmp $0 '$\"$INSTDIR\CuteCursor.exe$\"' 0 +2
 DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "CuteCursor"
 DeleteRegKey HKCU "${KEY}"
 Delete "$INSTDIR\Uninstall-CuteCursor.exe"
 RMDir "$INSTDIR"
SectionEnd



