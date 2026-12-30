# E2E Small Map

A small map for E2E Parent.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Small Map"
  description: "A small map for E2E Parent."

extends:
  arrow: github.com/rabbytesoftware/e2e-parent
  type: map

targets:
  "*":
    lifecycle:
      install:
        - type: run
          command: "${PARENT_PATH}/extend add small-map"
          title: "Add it to E2E Parent"
          timeout: "30s"
      uninstall:
        - type: run
          command: "${PARENT_PATH}/extend remove small-map"
          title: "Take it out of E2E Parent"
          timeout: "30s"
```
