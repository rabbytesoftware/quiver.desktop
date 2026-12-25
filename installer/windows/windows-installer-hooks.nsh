!define VCRUNTIME_REGKEY "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64"
!define VCRUNTIME_MIN_MINOR 38
!define VCRUNTIME_DOWNLOAD_URL "https://aka.ms/vs/17/release/vc_redist.x64.exe"

Function QuiverVcRuntimeInstalled
  SetRegView 64
  StrCpy $0 0
  ReadRegDWORD $1 HKLM "${VCRUNTIME_REGKEY}" "Installed"
  ReadRegDWORD $2 HKLM "${VCRUNTIME_REGKEY}" "Major"
  ReadRegDWORD $3 HKLM "${VCRUNTIME_REGKEY}" "Minor"
  ${If} $1 = 1
  ${AndIf} $2 = 14
  ${AndIf} $3 >= ${VCRUNTIME_MIN_MINOR}
    StrCpy $0 1
  ${EndIf}
  ${If} $1 = 1
  ${AndIf} $2 > 14
    StrCpy $0 1
  ${EndIf}
  SetRegView lastused
FunctionEnd

Function QuiverEnsureVcRuntime
  Call QuiverVcRuntimeInstalled
  ${If} $0 = 1
    Return
  ${EndIf}

  DetailPrint "Installing the Microsoft Visual C++ runtime"
  Delete "$TEMP\quiver_vc_redist.x64.exe"

  !if /FileExists "$%QUIVER_VCREDIST_PATH%"
    File "/oname=$TEMP\quiver_vc_redist.x64.exe" "$%QUIVER_VCREDIST_PATH%"
  !else
    !error "Set QUIVER_VCREDIST_PATH to a vc_redist.x64.exe (${VCRUNTIME_DOWNLOAD_URL})"
  !endif

  ExecShellWait "runas" "$TEMP\quiver_vc_redist.x64.exe" "/install /quiet /norestart" SW_HIDE
  Delete "$TEMP\quiver_vc_redist.x64.exe"

  Call QuiverVcRuntimeInstalled
  ${If} $0 = 1
    DetailPrint "Microsoft Visual C++ runtime installed"
    Return
  ${EndIf}

  DetailPrint "The Microsoft Visual C++ runtime could not be installed"
  MessageBox MB_OK|MB_ICONEXCLAMATION "Quiver needs the Microsoft Visual C++ Redistributable (x64), and it could not be installed. Quiver will not start until it is.$\r$\n$\r$\nInstall it from ${VCRUNTIME_DOWNLOAD_URL} (or run: winget install Microsoft.VCRedist.2015+.x64), then start Quiver." /SD IDOK
FunctionEnd

!macro NSIS_HOOK_PREINSTALL
  Call QuiverEnsureVcRuntime
!macroend
