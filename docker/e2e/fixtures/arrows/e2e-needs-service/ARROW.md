# E2E Needs Service

A web server that needs another one beside it.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Needs Service"
  description: "Answers on CLIENT_PORT."

netbridge:
  - name: CLIENT_PORT
    protocol: tcp
    default: 40322

targets:
  "*":
    services:
      - github.com/rabbytesoftware/e2e-service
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
      execute:
        - type: run
          command: "python3 -u -m http.server ${CLIENT_PORT}"
          title: "Serve"
          timeout: "3100s"
      stop:
        - type: signal
          signal: graceful
          title: "Stop"
          timeout: "5s"
          exit_on_failure: false
```
