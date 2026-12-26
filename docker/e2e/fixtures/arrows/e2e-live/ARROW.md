# E2E Live

A long-running arrow whose update begins with a download.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Live"
  description: "Keeps running while its update downloads."

targets:
  "*":
    lifecycle:
      install:
        - type: run
          command: "echo installed"
          title: "Install"
          timeout: "30s"
      update:
        - type: fetch
          url: https://github.com/rabbytesoftware/e2e-live/releases/download/${REF}/payload.bin
          to: ${INSTALL_PATH}/payload.bin
          title: "Download the payload"
          timeout: "3m"
      uninstall:
        - type: run
          command: "echo removed"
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
