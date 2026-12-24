# E2E Tool

What E2E Needs Tool is installed with.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Tool"
  description: "One downloaded file that another arrow needs."

targets:
  "*":
    lifecycle:
      install:
        - type: fetch
          url: https://github.com/rabbytesoftware/e2e-tool/releases/download/v1/payload.bin
          to: ${INSTALL_PATH}/payload.bin
          title: "Download the tool"
          timeout: "3m"
      uninstall: []
```
