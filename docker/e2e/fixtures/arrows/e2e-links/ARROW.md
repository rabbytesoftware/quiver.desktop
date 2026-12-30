# E2E Links

An interface that is two links, one above the other: the upper half opens a web
page, the lower half has a scheme nobody knows. A click on either also fetches a
path of its own.

```arrow
schema: "arrow@v0"

metadata:
  name: "E2E Links"
  description: "A page of two big links."

targets:
  "*":
    lifecycle:
      install:
        - type: run
          command: 'mkdir -p www && echo "<!doctype html><html><head><title>E2E Links</title><style>body{margin:0}a{display:block;height:50vh}</style></head><body><a onclick=fetch(/clicked-web/.source) href=https://quiver.example/opened>web</a><a onclick=fetch(/clicked-unknown/.source) href=unknown-scheme:nothing>unknown</a><script>requestAnimationFrame(()=>requestAnimationFrame(()=>fetch(/drawn/.source)))</script></body></html>" > www/index.html'
          title: "Write the page"
          timeout: "30s"
      uninstall:
        - type: run
          command: "echo removed"
          title: "Uninstall"
          timeout: "30s"
      execute:
        - type: run
          command: "sleep 3000"
          title: "Keep the interface open"
          timeout: "3100s"
          ui:
            title: "E2E Links"
            static: www
      stop:
        - type: signal
          signal: graceful
          title: "Stop"
          timeout: "5s"
          exit_on_failure: false
```
