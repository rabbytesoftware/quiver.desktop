# E2E Plain Theme

A plain theme for E2E Parent.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Plain Theme"
  description: "A plain theme for E2E Parent."

extends:
  arrow: github.com/rabbytesoftware/e2e-parent
  type: theme

targets:
  "*":
    lifecycle:
      install:
        - type: run
          command: "${PARENT_PATH}/extend add plain-theme"
          title: "Add it to E2E Parent"
          timeout: "30s"
      uninstall:
        - type: run
          command: "${PARENT_PATH}/extend remove plain-theme"
          title: "Take it out of E2E Parent"
          timeout: "30s"
```
