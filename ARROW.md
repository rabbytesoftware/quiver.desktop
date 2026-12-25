<p align="center">
  <img src="https://raw.githubusercontent.com/rabbytesoftware/quiver.desktop/develop/.github/quiver.svg" alt="Quiver" width="450" />
</p>

## About Quiver

Software distribution without a middleman. Developers publish software in under five minutes by hosting a single file (a declarative manifest) on any Git-compatible repository, with no approval process, no fees.

End users install any published application in two clicks through an intuitive visual interface, without technical knowledge. The platform runs as a local service on each machine, enabling remote management of multiple hosts from a single desktop interface.

```arrow
schema: "arrow@v0"

metadata:
  name: "Quiver"
  description: "A truly decentralized, cross-platform, open-source application store."
  tags: ["quiver"]
  version: "0.1"
  license: "GPL-3.0"
  url: "https://github.com/rabbytesoftware/quiver.desktop"
  media:
    icon: "https://raw.githubusercontent.com/rabbytesoftware/quiver.desktop/develop/docs/quiver-icon.svg"
    banner: "https://raw.githubusercontent.com/rabbytesoftware/quiver.desktop/develop/docs/quiver-banner.svg"
  maintainers:
    - name: "Rabbyte Software"
      url: "https://char2cs.net"
  credits:
    - name: "Rabbyte Software"

variables:
  - name: "QUIVER_DESKTOP_DETECT_COMMAND"
    description: "Command that finds an existing Quiver on Linux, run with sh -c."
    default: 'command -v quiverdesktop >/dev/null 2>&1 || test -x "${XDG_DATA_HOME:-$HOME/.local/share}/Quiver/Quiver.AppImage"'
  - name: "QUIVER_DESKTOP_DETECT_COMMAND_DARWIN"
    description: "Command that finds an existing Quiver on macOS, run with sh -c."
    default: 'test -d /Applications/Quiver.app || test -d "$HOME/Applications/Quiver.app"'
  - name: "QUIVER_DESKTOP_DETECT_COMMAND_WINDOWS"
    description: "Command that finds an existing Quiver on Windows, run with cmd.exe /C."
    default: 'if exist "%LOCALAPPDATA%\Quiver\quiverdesktop.exe" (exit 0) else if exist "%ProgramFiles%\Quiver\quiverdesktop.exe" (exit 0) else (exit 1)'
  - name: "QUIVER_DESKTOP_APPIMAGE_PATH"
    description: "Where the AppImage is on Linux: install puts it there, update replaces it and uninstall deletes it."
    default: "${XDG_DATA_HOME:-$HOME/.local/share}/Quiver/Quiver.AppImage"
  - name: "QUIVER_RELEASE_ASSET_URL"
    description: "Address of the release file for this platform: the .AppImage on Linux, the .dmg on macOS, the *-setup.exe on Windows."
  - name: "QUIVER_RELEASE_CHECKSUM"
    description: "SHA-256 of the release file in lowercase hex, without the name of the algorithm. It can't be empty."

targets:
  "*":
    requirements:
      cpu_cores: 1
      ram_gb: 1
      disk_gb: 1
    tools:
      - "github.com/rabbytesoftware/quiver.core@stable-26.5*"
    lifecycle:
      preinstalled:
        - type: run
          title: "Detect an existing Quiver Desktop install"
          command:
            default: "${QUIVER_DESKTOP_DETECT_COMMAND}"
            "darwin/amd64": "${QUIVER_DESKTOP_DETECT_COMMAND_DARWIN}"
            "darwin/arm64": "${QUIVER_DESKTOP_DETECT_COMMAND_DARWIN}"
            "windows/*": "${QUIVER_DESKTOP_DETECT_COMMAND_WINDOWS}"
          timeout: "10s"
          exit_on_failure: false

      install:
        - type: fetch
          title: "Download the Quiver Desktop release asset"
          url: "${QUIVER_RELEASE_ASSET_URL}"
          to:
            default: "./Quiver.AppImage"
            "darwin/*": "./Quiver.dmg"
            "windows/*": "./Quiver-setup.exe"
          checksum: "${QUIVER_RELEASE_CHECKSUM}"
          timeout: "10m"
          exit_on_failure: true
        - type: run
          title: "Install Quiver Desktop"
          command:
            default: >-
              mkdir -p "$(dirname "${QUIVER_DESKTOP_APPIMAGE_PATH}")" &&
              chmod +x ./Quiver.AppImage &&
              mv -f ./Quiver.AppImage "${QUIVER_DESKTOP_APPIMAGE_PATH}"
            "darwin/*": |-
              set -e
              MOUNT="${WORKDIR}/dmg-mount"
              hdiutil detach "$MOUNT" -quiet -force >/dev/null 2>&1 || true
              rm -rf "$MOUNT"
              mkdir -p "$MOUNT"
              hdiutil attach ./Quiver.dmg -mountpoint "$MOUNT" -nobrowse -quiet
              trap 'hdiutil detach "$MOUNT" -quiet -force >/dev/null 2>&1 || true' EXIT
              DEST=/Applications
              [ -w "$DEST" ] || DEST="$HOME/Applications"
              mkdir -p "$DEST"
              rm -rf "$DEST/Quiver.app"
              ditto "$MOUNT/Quiver.app" "$DEST/Quiver.app"
            "windows/*": '.\Quiver-setup.exe /S'
          timeout:
            default: "2m"
            "windows/*": "10m"
          exit_on_failure: true

      update:
        - type: fetch
          title: "Download the new Quiver Desktop release asset"
          url: "${QUIVER_RELEASE_ASSET_URL}"
          to:
            default: "./Quiver.AppImage"
            "darwin/*": "./Quiver.dmg"
            "windows/*": "./Quiver-setup.exe"
          checksum: "${QUIVER_RELEASE_CHECKSUM}"
          timeout: "10m"
          exit_on_failure: true
        - type: run
          title: "Stop the running Quiver Desktop"
          command:
            default: "pkill -x quiverdesktop"
            "windows/*": "taskkill /IM quiverdesktop.exe /F"
          timeout: "30s"
          exit_on_failure: false
        - type: run
          title: "Install the new Quiver Desktop"
          command:
            default: >-
              mkdir -p "$(dirname "${QUIVER_DESKTOP_APPIMAGE_PATH}")" &&
              chmod +x ./Quiver.AppImage &&
              mv -f ./Quiver.AppImage "${QUIVER_DESKTOP_APPIMAGE_PATH}"
            "darwin/*": |-
              set -e
              MOUNT="${WORKDIR}/dmg-mount"
              hdiutil detach "$MOUNT" -quiet -force >/dev/null 2>&1 || true
              rm -rf "$MOUNT"
              mkdir -p "$MOUNT"
              hdiutil attach ./Quiver.dmg -mountpoint "$MOUNT" -nobrowse -quiet
              trap 'hdiutil detach "$MOUNT" -quiet -force >/dev/null 2>&1 || true' EXIT
              DEST=/Applications
              [ -w "$DEST" ] || DEST="$HOME/Applications"
              mkdir -p "$DEST"
              rm -rf "$DEST/Quiver.app"
              ditto "$MOUNT/Quiver.app" "$DEST/Quiver.app"
            "windows/*": '.\Quiver-setup.exe /S'
          timeout:
            default: "2m"
            "windows/*": "10m"
          exit_on_failure: true
        - type: run
          title: "Relaunch Quiver Desktop"
          command:
            default: 'nohup "${QUIVER_DESKTOP_APPIMAGE_PATH}" >/dev/null 2>&1 </dev/null &'
            "darwin/*": 'APP=/Applications/Quiver.app; [ -d "$APP" ] || APP="$HOME/Applications/Quiver.app"; open -a "$APP"'
            "windows/*": 'start "" "%LOCALAPPDATA%\Quiver\quiverdesktop.exe"'
          timeout: "30s"
          exit_on_failure: false

      uninstall:
        - type: run
          title: "Stop the running Quiver Desktop"
          command:
            default: "pkill -x quiverdesktop"
            "windows/*": "taskkill /IM quiverdesktop.exe /F"
          timeout: "30s"
          exit_on_failure: false
        - type: run
          title: "Remove Quiver Desktop"
          command:
            default: 'rm -f "${QUIVER_DESKTOP_APPIMAGE_PATH}"'
            "darwin/*": 'rm -rf "$HOME/Applications/Quiver.app"; [ ! -d /Applications/Quiver.app ] || rm -rf /Applications/Quiver.app'
            "windows/*": 'if exist "%LOCALAPPDATA%\Quiver\uninstall.exe" ("%LOCALAPPDATA%\Quiver\uninstall.exe" /S) else (exit 0)'
          timeout: "2m"
          exit_on_failure: true
```
