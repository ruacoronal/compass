; Compass kurulumu. Yonetici izni gerekmez, yalnizca bu kullaniciya kurar.
; makensis -DSURUM=0.3.0 -DKAYNAK=<dist/windows> -DCIKTI=<Compass-Kurulum.exe> deploy/compass.nsi
Unicode true
!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh
Name "Compass"
OutFile "${CIKTI}"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "Compass ${SURUM}"
!ifdef TEST
  !define KOK "Software\CompassTest"
  !define SINIF "Software\CompassTest\Classes"
  !define MENU "$INSTDIR\menu"
  !define MASA "$INSTDIR\masa"
!else
  !define KOK "Software"
  !define SINIF "Software\Classes"
  !define MENU "$SMPROGRAMS"
  !define MASA "$DESKTOP"
!endif
!define KALDIR "${KOK}\Microsoft\Windows\CurrentVersion\Uninstall\Compass"
InstallDir "$LOCALAPPDATA\Programs\Compass"
InstallDirRegKey HKCU "${KALDIR}" "InstallLocation"
VIProductVersion "${SURUM}.0"
VIAddVersionKey "ProductName" "Compass"
VIAddVersionKey "FileDescription" "Compass kurulumu"
VIAddVersionKey "FileVersion" "${SURUM}"
VIAddVersionKey "LegalCopyright" "Compass"
!define MUI_ICON "..\assets\compass.ico"
!define MUI_UNICON "..\assets\compass.ico"
!define MUI_COMPONENTSPAGE_SMALLDESC
!define MUI_FINISHPAGE_RUN "$INSTDIR\compass.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Turkish"

!macro ACIKMI
  ${Do}
    ${IfNot} ${FileExists} "$INSTDIR\compass.exe"
      ${ExitDo}
    ${EndIf}
    ClearErrors
    FileOpen $0 "$INSTDIR\compass.exe" a
    ${IfNot} ${Errors}
      FileClose $0
      ${ExitDo}
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Compass açık. Pencereyi kapatıp yeniden deneyin." /SD IDCANCEL IDRETRY +3
      SetErrorLevel 5
      Quit
  ${Loop}
!macroend
!macro VARSAYILAN d
  !ifdef TEST
    System::Call 'kernel32::SetEnvironmentVariable(t "COMPASS_REG", t "${SINIF}")'
  !endif
  ExecWait '"$INSTDIR\compass.exe" --varsayilan ${d}'
!macroend

Section "Compass (gerekli)" sAna
  SectionIn RO
  !insertmacro ACIKMI
  SetOutPath "$INSTDIR"
  File "${KAYNAK}\compass.exe"
  File "${KAYNAK}\compass-server.exe"
  File "${KAYNAK}\WebView2Loader.dll"
  WriteUninstaller "$INSTDIR\kaldir.exe"
  CreateDirectory "${MENU}"
  CreateShortcut "${MENU}\Compass.lnk" "$INSTDIR\compass.exe"
  WriteRegStr HKCU "${KALDIR}" "DisplayName" "Compass"
  WriteRegStr HKCU "${KALDIR}" "DisplayVersion" "${SURUM}"
  WriteRegStr HKCU "${KALDIR}" "DisplayIcon" "$INSTDIR\compass.exe"
  WriteRegStr HKCU "${KALDIR}" "Publisher" "Compass"
  WriteRegStr HKCU "${KALDIR}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KALDIR}" "UninstallString" '"$INSTDIR\kaldir.exe"'
  WriteRegStr HKCU "${KALDIR}" "QuietUninstallString" '"$INSTDIR\kaldir.exe" /S'
  WriteRegDWORD HKCU "${KALDIR}" "NoModify" 1
  WriteRegDWORD HKCU "${KALDIR}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${KALDIR}" "EstimatedSize" "$0"
SectionEnd
Section "Masaüstü kısayolu" sMasa
  CreateDirectory "${MASA}"
  CreateShortcut "${MASA}\Compass.lnk" "$INSTDIR\compass.exe"
SectionEnd
Section /o "Varsayılan dosya gezgini yap" sVars
  !insertmacro VARSAYILAN ac
SectionEnd
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${sAna} "Program, sunucu ve Başlat menüsü kısayolu."
  !insertmacro MUI_DESCRIPTION_TEXT ${sMasa} "Masaüstüne Compass kısayolu ekler."
  !insertmacro MUI_DESCRIPTION_TEXT ${sVars} "Klasörler, sürücüler ve Win+E Compass ile açılır. Ayarlar'dan ya da programı kaldırarak geri alabilirsiniz."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Function .onInit
  ; Guncellemede onceki secim korunur. Sessiz kurulumda /VARSAYILAN ile secilir.
  ReadRegStr $0 HKCU "${SINIF}\Directory\shell" ""
  ${GetParameters} $1
  ClearErrors
  ${GetOptions} $1 "/VARSAYILAN" $2
  ${IfNot} ${Errors}
  ${OrIf} $0 == "compass"
    !insertmacro SelectSection ${sVars}
  ${EndIf}
FunctionEnd
Function .onInstSuccess
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ReadRegStr $1 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} "$0$1" == ""
    MessageBox MB_YESNO|MB_ICONINFORMATION "Compass için Microsoft Edge WebView2 gerekiyor ve bu bilgisayarda bulunamadı. Microsoft'un indirme sayfası açılsın mı?" /SD IDNO IDNO +2
      ExecShell "open" "https://developer.microsoft.com/microsoft-edge/webview2/"
  ${EndIf}
FunctionEnd

Section "Uninstall"
  !insertmacro ACIKMI
  !insertmacro VARSAYILAN kapat
  Delete "${MENU}\Compass.lnk"
  Delete "${MASA}\Compass.lnk"
  Delete "$INSTDIR\compass.exe"
  Delete "$INSTDIR\compass-server.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\kaldir.exe"
  !ifdef TEST
    RMDir "${MENU}"
    RMDir "${MASA}"
  !endif
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${KALDIR}"
SectionEnd
