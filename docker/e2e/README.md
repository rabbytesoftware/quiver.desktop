# The E2E box

A disposable Linux desktop in a container (Xvfb + openbox, Mesa lavapipe, VNC/noVNC view) that builds the native
app with its debug-only e2e bridge, builds real quiver.core versions, stands up a local GitHub stand-in and runs
`cargo test -p quiver-e2e --test scenarios` against them.

```
QUIVER_CORE_DEV_PATH=../quiver.core QUIVER_CHAT_DEV_PATH=../quiver.chat make test-e2e-box
```

Usage, environment variables, the bridge protocol and the MCP server are documented in `docs/e2e.md`.

Layout: `Dockerfile`/`docker-compose.yml`/`start.sh` (the machine), `scenarios/build.sh` (artifacts),
`scenarios/run-native.sh` (the scenarios), `scenarios/lib.sh` (what they share: the places, publishing to the
stand-in, ending processes), `fixtures/` (the
GitHub stand-in `upstream.py`, its launcher, trust store, seed commit, fixture arrows).

## Arrow apps

One scenario drives quiver.chat. Its checkout is taken from `QUIVER_CHAT_DEV_PATH` (`../quiver.chat` beside this
repository if unset) and needs its interface built once with `make frontend`: the box has no node. Without the
checkout compose stops and names the missing folder; without the interface that scenario fails, and the others run.
