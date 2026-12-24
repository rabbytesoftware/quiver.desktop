# E2E Desktop

A desktop app whose update waits until it is let through, so a scenario can open the app while the steps run.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Desktop"
  description: "A desktop app that can be opened outside Quiver."

targets:
  "linux/*":
    expose:
      desktop:
        - name: e2e-desktop
          path: "${INSTALL_PATH}/e2e-desktop"
    lifecycle:
      install:
        - type: run
          command: "cp /usr/bin/sleep ${INSTALL_PATH}/e2e-desktop"
          title: "Install"
          timeout: "30s"
      update:
        - type: run
          command: 'touch "${INSTALL_PATH}/update.reached"; true < "${INSTALL_PATH}/update.gate" || true'
          title: "Wait to be let through"
          timeout: "3m"
      uninstall:
        - type: run
          command: "rm ${INSTALL_PATH}/e2e-desktop"
          title: "Uninstall"
          timeout: "30s"
      execute:
        - type: run
          command: "${INSTALL_PATH}/e2e-desktop 3000"
          title: "Run"
          timeout: "3100s"
      stop:
        - type: signal
          signal: graceful
          title: "Stop"
          timeout: "5s"
```
