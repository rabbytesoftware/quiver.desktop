# E2E Service

What E2E Needs Service runs beside.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Service"
  description: "Answers on SERVICE_PORT."

netbridge:
  - name: SERVICE_PORT
    protocol: tcp
    default: 40321

targets:
  "*":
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
          command: "python3 -u -m http.server ${SERVICE_PORT}"
          title: "Serve"
          timeout: "3100s"
      stop:
        - type: signal
          signal: graceful
          title: "Stop"
          timeout: "5s"
          exit_on_failure: false
```
