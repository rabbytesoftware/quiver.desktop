# E2E Replaced

A desktop app in a folder of its own, which its update replaces as a whole while the app may be open.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Replaced"
  description: "An app whose update brings a new folder."

targets:
  "linux/*":
    expose:
      desktop:
        - name: e2e-replaced
          path: "${INSTALL_PATH}/app/e2e-replaced"
    lifecycle:
      install:
        - type: run
          command: "mkdir packed && cp /usr/bin/sleep packed/e2e-replaced && echo ${REF} > packed/release && tar -czf packed.tgz -C packed . && rm -r packed"
          title: "Pack"
          timeout: "30s"
        - type: portable
          from: "${INSTALL_PATH}/packed.tgz"
          to: "${INSTALL_PATH}/app"
          title: "Install"
          timeout: "30s"
      update:
        - type: run
          command: 'touch "${INSTALL_PATH}/update.reached"; true < "${INSTALL_PATH}/update.gate" || true'
          title: "Wait to be let through"
          timeout: "3m"
        - type: run
          command: "mkdir packed && cp /usr/bin/sleep packed/e2e-replaced && echo ${REF} > packed/release && tar -czf packed.tgz -C packed . && rm -r packed"
          title: "Pack"
          timeout: "30s"
        - type: portable
          from: "${INSTALL_PATH}/packed.tgz"
          to: "${INSTALL_PATH}/app"
          title: "Install"
          timeout: "30s"
      uninstall:
        - type: run
          command: "rm -r ${INSTALL_PATH}/app"
          title: "Uninstall"
          timeout: "30s"
      execute:
        - type: run
          command: "${INSTALL_PATH}/app/e2e-replaced 3000"
          title: "Run"
          timeout: "3100s"
      stop:
        - type: signal
          signal: graceful
          title: "Stop"
          timeout: "5s"
```
