# E2E Needs Tool

An arrow that brings another one with it.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Needs Tool"
  description: "Downloads a file and needs E2E Tool."

targets:
  "*":
    tools:
      - github.com/rabbytesoftware/e2e-tool
    lifecycle:
      install:
        - type: fetch
          url: https://github.com/rabbytesoftware/e2e-needs-tool/releases/download/v1/payload.bin
          to: ${INSTALL_PATH}/payload.bin
          title: "Download the payload"
          timeout: "3m"
      uninstall: []
```
