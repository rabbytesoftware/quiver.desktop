# E2E Server

The version of E2E Server that asks for one more port.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Server"
  description: "Answers on GAME_PORT and names QUERY_PORT."

netbridge:
  - name: GAME_PORT
    protocol: tcp
    default: 40311
  - name: QUERY_PORT
    protocol: udp
    default: 40312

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
          command: "echo queries on ${QUERY_PORT} && exec python3 -u -m http.server ${GAME_PORT}"
          title: "Serve"
          timeout: "3100s"
      stop:
        - type: signal
          signal: graceful
          title: "Stop"
          timeout: "5s"
          exit_on_failure: false
```
