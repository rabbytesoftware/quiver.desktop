# E2E Needs App

An arrow whose next release needs another version of the same app.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Needs App"
  description: "Needs E2E App of the channel stable."

targets:
  "linux/*":
    tools:
      - github.com/rabbytesoftware/e2e-app@stable
    lifecycle:
      install:
        - type: run
          command: "echo installed"
          title: "Install"
          timeout: "30s"
      update:
        - type: run
          command: "echo updated"
          title: "Update"
          timeout: "30s"
      uninstall:
        - type: run
          command: "echo removed"
          title: "Uninstall"
          timeout: "30s"
```
