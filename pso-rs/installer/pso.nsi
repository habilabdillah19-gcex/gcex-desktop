; Installer NSIS per-pengguna (tanpa hak administrator) untuk Pit Shell Optimization NATIVE.
; Dipanggil dari CI: makensis /DVERSI=<v> /DSUMBER=<folder portabel> /DKELUAR=<exe> /DIKON=<build\pso-icon.ico> installer\pso.nsi
Unicode true
!include "MUI2.nsh"
!define NAMA "Pit Shell Optimization Native"
Name "${NAMA} ${VERSI}"
OutFile "${KELUAR}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${NAMA}"
InstallDirRegKey HKCU "Software\${NAMA}" "Dir"
SetCompressor /SOLID lzma
!define MUI_ABORTWARNING
!define MUI_ICON "${IKON}"
!define MUI_UNICON "${IKON}"
!insertmacro MUI_PAGE_LICENSE "${SUMBER}\Legal\SYARAT_PENGGUNAAN.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\pso.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Indonesian"

Section "Install"
  SetOutPath "$INSTDIR"
  File "${SUMBER}\pso.exe"
  File "${SUMBER}\LISENSI_PIHAK_KETIGA.txt"
  File /oname=BACA_SAYA.txt "${SUMBER}\BACA_SAYA.txt"
  File "${SUMBER}\PANDUAN_PENGGUNAAN.md"
  SetOutPath "$INSTDIR\Legal"
  File /r "${SUMBER}\Legal\*.*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\${NAMA}"
  CreateShortcut "$SMPROGRAMS\${NAMA}\${NAMA}.lnk" "$INSTDIR\pso.exe"
  CreateShortcut "$SMPROGRAMS\${NAMA}\Panduan pengguna.lnk" "$INSTDIR\PANDUAN_PENGGUNAAN.md"
  CreateShortcut "$SMPROGRAMS\${NAMA}\Hapus ${NAMA}.lnk" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\${NAMA}" "Dir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAMA}" "DisplayName" "${NAMA}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAMA}" "DisplayVersion" "${VERSI}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAMA}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAMA}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAMA}" "DisplayIcon" "$INSTDIR\pso.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAMA}" "Publisher" "Habil Abdillah"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAMA}" "NoModify" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\pso.exe"
  Delete "$INSTDIR\pso_galat.txt"
  Delete "$INSTDIR\LISENSI_PIHAK_KETIGA.txt"
  Delete "$INSTDIR\BACA_SAYA.txt"
  Delete "$INSTDIR\PANDUAN_PENGGUNAAN.md"
  RMDir /r "$INSTDIR\Legal"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  RMDir /r "$SMPROGRAMS\${NAMA}"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAMA}"
  DeleteRegKey HKCU "Software\${NAMA}"
SectionEnd
