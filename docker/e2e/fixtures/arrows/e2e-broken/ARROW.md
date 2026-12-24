# E2E Broken

An arrow whose install prints three hundred lines and fails.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Broken"
  description: "Fails to install and says why."

targets:
  "*":
    lifecycle:
      install:
        - type: run
          command: "seq -f 'line %g of the installer' 300 && echo 'no compiler was found' >&2 && exit 7"
          title: "Build"
          timeout: "30s"
      uninstall:
        - type: run
          command: "echo removed"
          title: "Uninstall"
          timeout: "30s"
```
