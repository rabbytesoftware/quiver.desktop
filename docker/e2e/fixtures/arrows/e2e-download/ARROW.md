# E2E Download __N__

An arrow whose install is one download. upstream-up.sh renders one copy per
`__N__` (1 to 3), so a scenario has several of them for the queue.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Download __N__"
  description: "Downloads one file and does nothing else."

targets:
  "*":
    lifecycle:
      install:
        - type: fetch
          url: https://github.com/rabbytesoftware/e2e-download-__N__/releases/download/v1/payload.bin
          to: ${INSTALL_PATH}/payload.bin
          title: "Download the payload"
          timeout: "3m"
      uninstall: []
```
