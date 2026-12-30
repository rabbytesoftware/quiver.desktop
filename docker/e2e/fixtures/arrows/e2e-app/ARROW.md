# E2E App

An app that is found by a desktop entry and by a command. It says which release it is, then stays open.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E App"
  description: "Says which release it is and stays open."

targets:
  "linux/*":
    expose:
      desktop:
        - name: e2e-app
          path: "${INSTALL_PATH}/e2e-app"
      cli:
        - name: e2e-app
          path: "${INSTALL_PATH}/e2e-app"
    lifecycle:
      install:
        - type: run
          command: |-
            printf '#!/bin/sh\necho ${REF}\nexec sleep 3000\n' > e2e-app && chmod +x e2e-app
          title: "Install"
          timeout: "30s"
      uninstall:
        - type: run
          command: "rm ${INSTALL_PATH}/e2e-app"
          title: "Uninstall"
          timeout: "30s"
      execute:
        - type: run
          command: "${INSTALL_PATH}/e2e-app"
          title: "Run"
          timeout: "3100s"
      stop:
        - type: signal
          signal: graceful
          title: "Stop"
          timeout: "5s"
```
