# E2E Parent

A later version that takes themes, but installs them another way.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Parent"
  description: "Keeps the extensions it is given, and runs until it is stopped."

extensions:
  theme:
    label: Theme
    plural: Themes
    install:
      run: "${PARENT_PATH}/extend wear *"
    uninstall:
      run: "${PARENT_PATH}/extend remove *"
  map:
    label: Map
    plural: Maps
    install:
      run: "${PARENT_PATH}/extend add *"
    uninstall:
      run: "${PARENT_PATH}/extend remove *"

targets:
  "*":
    lifecycle:
      install:
        - type: run
          command: |-
            printf '#!/bin/sh\ncd "$(dirname "$0")" && mkdir -p kept\ncase $1 in add) touch "kept/$2" ;; remove) rm "kept/$2" ;; esac\n' > extend && chmod +x extend
          title: "Install"
          timeout: "30s"
      update:
        - type: run
          command: "echo updated"
          title: "Update"
          timeout: "30s"
      uninstall:
        - type: run
          command: "rm -r extend"
          title: "Uninstall"
          timeout: "30s"
      execute:
        - type: run
          command: "sleep 3000"
          title: "Run"
          timeout: "3100s"
      stop:
        - type: signal
          signal: graceful
          title: "Stop"
          timeout: "5s"
          exit_on_failure: false
```
