# E2E Methods

A running arrow with a method that waits until somebody writes to its pipe.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Methods"
  description: "Runs a method beside itself."

targets:
  "*":
    lifecycle:
      install:
        - type: run
          command: "mkfifo answer"
          title: "Make the pipe"
          timeout: "30s"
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
    methods:
      backup:
        available_in: [ready, running]
        steps:
          - type: run
            command: "cat answer"
            title: "Wait for the answer"
            timeout: "3m"
      report:
        available_in: [ready, running]
        steps:
          - type: run
            command: "echo reported"
            title: "Report"
            timeout: "30s"
```
