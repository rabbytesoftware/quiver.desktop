# Arrow apps

## What an arrow app is

An arrow can ship a web interface. The daemon serves it under `/v0/ui/<namespace>/`. Quiver Desktop shows that interface inside the app, in an iframe, so you can use an arrow (a chat, a dashboard) without leaving the shell. The arrow's page is ordinary web content: HTML, scripts, styles, `fetch` calls to its own origin and, through a shim, WebSockets to its own server.

## In the shell

The arrow page (`/arrow/<namespace>`) decides what to show from the run's surface. An arrow started from the sidebar or a card opens in a window of its own (see below), and its page stays the details page. For any other run the page still shows the app: while the active run has a `ui` surface, even before it answers, it is the app view: a header (the arrow's icon, name, version, Running or Starting..., a Reload button, Details and Stop) over the app. Until the surface is ready the content area shows a spinner and the Starting... label. Otherwise the page is the arrow details page. There is no Open button and no separate app route: stopping the arrow removes the surface and the page returns to its details by itself.

The frames live in one host mounted above the router, so leaving the page (sidebar, library, anywhere) and coming back shows the same iframe, document and sockets as the user left them. The app view only marks its arrow as the visible one.

Details in the header opens the full arrow details page inside a large dialog. The dialog sits over the app and never unmounts it. Actions inside it (stop, switch selector) work as on the page, and when the arrow stops the view returns to the details page and the dialog goes with it.

## In a window of its own

`OwnWindows::open` opens an arrow in its own window, 900 by 580: a header 46 px high and the page under it. Opening it again
brings the window forward. The close button and Cmd or Ctrl+W do the same thing: the page goes, the window closes and
the arrow stops. A page that calls `window.close()` closes its window the same way. Quitting Quiver, or closing its
main window, closes these windows without a Stop.

The header has the arrow's icon, name, state and version, Details and Stop. Details brings Quiver's main window forward
on the arrow's page and leaves this window open. Stop does what the close button does.

A start or a restart from the sidebar or a card opens the window when the interface answers. The old arrow page starts
arrows by itself and shows them in the main window as described above, until it is replaced. "The window of a started
arrow" in `docs/architecture.md` has the rules.

- **When a page can't be made** (no WebView2 on the machine, for example) the window closes without a Stop, and the
  `on_failure` given to `OwnWindows::open` runs: a toast says that the window couldn't be opened.
- **Keys.** The page gets the keyboard when its window opens and each time the window becomes active. On macOS the
  page sees every key first, and only what it doesn't use, with Cmd or Control, reaches Quiver. On Windows a page
  gives nothing back, so a native handler on the webview takes Ctrl+Q, Ctrl+W and Ctrl+R and nothing else. The code
  for Linux takes the same three from the web view's key event. It hasn't been run, so what a page on Linux receives,
  dead keys included, isn't known.
- **Links.** Addresses of the arrow itself stay in the page, also when the page asks for a new window. `http`,
  `https`, `mailto` and `tel` links to anywhere else open in the system's browser, at most one a second for each page:
  a second one within that second is dropped. `about:` loads inside the page and never in a new window. Every other scheme is
  refused, `blob:` and `data:` too. `quiver-platform::links` has the rule and `embedded/page/gate.rs` applies it.
- **Dialogs.** `alert`, `confirm` and `prompt` show the system's own dialog. On macOS it is a sheet on the arrow's
  window (`quiver-platform`, `macos/page_ui/`) with the arrow's name as its headline and the page's text under it, cut
  at 12 lines or 600 characters. A dialog that goes away with its window, or because Quiver quits, counts as
  cancelled. After 3 in a row a page gets no more of them: they are answered no at once until it has asked for
  nothing for a second. In a row means within a second of the last answer. On Windows and Linux the web engine
  shows its own dialogs and has its own rule for a page that asks for ever, which hasn't been tried.
- **Before the page draws.** The window's own colour shows. On macOS the web view stays hidden until its page has
  finished or failed, and never longer than 3 seconds. On Windows and Linux the web view has that colour until it has
  finished, however long that takes. After that a page without a background is white, as in a browser.
- **When nothing answers.** On macOS the window's colour for 3 seconds, then the web view as it is, blank. On Windows
  and Linux the window's colour. After 300 seconds the handler answers 504 and the page shows "the arrow did not
  answer in time". A request that is dropped without an answer gets a 500 at once.
- **On Windows nothing may be painted over the page.** GPUI's picture lies above the web view, which shows only where
  GPUI paints nothing.

## Request path

The iframe loads `arrow-app://<host>/`, where the host is `<hex>.localhost`. On Windows, wry rewrites that origin to `http://arrow-app.<hex>.localhost/`, and the app accepts both forms. The `.localhost` suffix is what keeps the Windows origin a secure context: a plain `http://arrow-app.<hex>` origin is not one, and pages there lose `crypto.randomUUID`, `crypto.subtle` and the clipboard API.

1. The shell asks Rust to register the arrow's namespace (`arrow_app_host`). The host is the first 32 lowercase hex characters of the SHA-256 of the namespace followed by `.localhost`, so it is DNS-safe and stable between launches. The bare hex label on its own does not resolve.
2. The page requests `arrow-app://<host>/some/path?q=1`. The `arrow-app` URI scheme handler looks the host up. Hosts nobody registered answer 404.
3. The handler rewrites the request to `/v0/ui/<percent-encoded namespace>/some/path?q=1` and sends it through the active connection (local, SSH or whatever transport is selected). The namespace is encoded as a single path segment.
4. The response comes back through the same transport and is hardened before it reaches the page.

No port is opened on this machine, and the bearer token is added on the Rust side, so it never reaches the page. Requests with `..` or encoded dot or backslash segments in the path are refused with 400. The headers `Origin`, `Referer`, `Cookie`, `Authorization`, `Host` and `Accept-Encoding` are dropped on the way to the daemon, and the encoding is forced to `identity`.

### Redirects

A web engine does nothing useful with a redirect from a custom scheme, so the handler follows it, at most 10 in a row.

- What a page loads (a script, an image, a `fetch`) gets the final answer.
- A page load gets a small page that goes to the final address with `location.replace`, so the address, and what the
  page loads relative to it, are right. The final answer is kept for that one load, for 10 seconds at most, and the
  arrow isn't asked again. So a form sent on with a 307 or 308 shows the answer to the form. Any other page load of
  that arrow drops the kept answer, and so does opening or closing its window. A reload asks the arrow with a `GET`,
  after a form that led back to its own address too.
- A page load is a request with `Sec-Fetch-Mode: navigate`. WebKit doesn't send that header to a custom scheme. There
  the sign is `Upgrade-Insecure-Requests: 1`, which WebKit sends with every page load, form and reload and with no
  `fetch`, XHR or image. That was measured on macOS 27.0.1 and on WebKitGTK 2.52.6.
- `http://localhost/...` is the arrow: quiver.core calls it by that name. So is a path under `/v0/ui/<namespace>/`.
  `//host/x` is another site, on every system.
- A redirect to another site follows the rule for links, so it opens in the browser. The page it came from shows that
  site's address as a link. For anything but a page load the answer is a 502.
- A 301, 302 or 303 is asked for again with `GET`. A 307 or 308 keeps the method and the body.
- One redirect never reaches the page. When a remote Core is connected over http and the page's own address is redirected
  to itself over https, Quiver asks for Core there, because a proxy in front of the Core may have moved it. If Core
  answers, a request that changes nothing (`GET`, `HEAD`) is sent again over https and the page gets that answer. Any
  other request fails with a 502, because it may have done its work already. If no Core answers, that page fails with a
  502, and so does each further load of it. A redirect to any other https address, on the same host too, is another site
  as above.

A remote connection's transport hands an arrow's redirect on instead of following it (`transport/http/redirects.rs`).
quiver.core's own redirects are followed only on the same scheme, host and port, so the token and the request stay
with that Core. When a Core is reached under a path, that path is taken off the addresses it redirects to.

Successful HTML responses get `<script src="/__arrow/shim.js"></script>` inserted right after `<head>` (else after `<html>`, else after the doctype, else at the start). The shim itself is served by the handler from a copy built into the binary. Any other path under `/__arrow/` is a 404.

## Security model

An arrow's page is untrusted. It shares a webview process with the app's own pages, so the boundaries are explicit.

- **No Tauri IPC in the page.** The arrow page can not call Tauri commands. Everything it needs goes through the shell, which relays for it. There is no `window.arrow` object either.
- **Handler-set CSP and header hardening.** Every `arrow-app` response, including errors, carries the handler's Content-Security-Policy: `default-src 'self'`, inline scripts and styles allowed (Next static exports need them), `connect-src 'self'`, `frame-src 'none'`, `form-action 'self'` and `base-uri 'self'`. The arrow's own CSP, `Content-Security-Policy-Report-Only`, `X-Frame-Options`, CORS headers and `Set-Cookie` are removed. `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer` are added. `connect-src 'self'` is what stops the page from calling `quiver://localhost`.
- **`quiver://` origin allowlist.** The `quiver://` proxy answers CORS for the app's own pages and adds the bearer token. It refuses, with a 403, every request whose `Origin` is not one of the app's own (`tauri://localhost`, `http://tauri.localhost`, `https://tauri.localhost`, `http://localhost:1420`). Arrow origins are not on the list. Requests with no `Origin` are refused too, before the preflight is answered and before a connection is resolved. The shell's page is on a different origin from `quiver://`, so every `fetch` it makes there is a CORS request that always carries its `Origin`, and the shell loads nothing else from `quiver://` (no images, scripts, links or sockets; WebSockets go through Tauri commands). What arrives without an `Origin` is a frame navigating itself to `quiver://`, an `<img>`, `<script>` or `<link>` pointed there, or a same-origin GET from a `quiver://` document rendered in a frame, and none of those is the shell. When the engine sends Fetch Metadata, a request with `Sec-Fetch-Mode: navigate` or a `Sec-Fetch-Dest` of `document`, `iframe`, `frame`, `embed` or `object` is also refused whatever its `Origin`; not every engine sends these headers, so this is defence in depth only. The arrow CSP stops the page from fetching `quiver://`, but the CSP does not cover a frame navigating itself, and the `Origin` rule is the primary control for that path. Every `quiver://` response (successes, errors, the preflight and the 403 refusals) also carries `Content-Security-Policy: frame-ancestors 'none'` and `X-Frame-Options: DENY`, but WebKitGTK (Linux) does not enforce either header on custom scheme responses, as the Linux E2E run showed: there a frame that navigated itself to `quiver://localhost/v0/arrow` rendered the daemon's JSON, which is what the `Origin` rule now refuses. `quiver://` also refuses any path under `/v0/ui/` with a 403 before a connection is resolved (the shell never loads arrow interfaces through it). That check runs on the percent-decoded path with case folded and empty segments ignored, and any path containing a backslash or a `.` or `..` segment (encoded or not) is refused outright, because the HTTP transport would normalise those into a `/v0/ui/` path.
- **Scoped WebSocket commands.** Arrow sockets use `arrow_ws_open`, `arrow_ws_send` and `arrow_ws_close`, not the generic `ws_open`. The target path is built in Rust as `/v0/ui/<that arrow's namespace>/...` from the registered host, never from the page. Paths that do not start with a single `/`, or contain `..`, backslashes, encoded dots or backslashes, control characters, spaces or `#`, are rejected. Connection keys are prefixed with the host, so two arrows using the same id never collide.
- **Per-arrow origins.** Each arrow has its own host, so each has its own origin and its own storage (`localStorage`, IndexedDB). One arrow can not read another's data.
- **Shim hello and per-document ids.** The shim sends a `hello` when a document loads, which makes the shell close any sockets the previous document in that frame left behind. Socket ids carry a random per-document nonce so a new document's ids can not collide with a stale one.
- **Message authority.** The shell trusts a message only if `event.source` is the iframe registered for a host and `event.origin` is exactly that host's own origin (`arrow-app://<host>`, or `http://arrow-app.<host>` on Windows), and the message only touches that host's sockets. Ids are length limited, WebSocket paths longer than 2048 characters are refused with a close 1006, and each arrow may hold at most 8 sockets.
- **Outbound trust.** A frame can navigate itself to a foreign document while keeping the same window, so the shell sends frames to a host only while it trusts that host. An origin-checked `hello` grants trust. When the iframe fires `load` and no origin-checked `hello` arrived for that document within a short grace period (200 ms), the shell closes the host's sockets and stops sending to it until the next `hello`. Replies still use `'*'` as the target origin, because custom-scheme origins are not verified as `postMessage` targets.
- **Only WebSocket text frames cross the bridge.** The shell understands three message types from a page (`ws-open`, `ws-send`, `ws-close`) and nothing else. Every message must carry the shim tag and pass the source and origin checks above; anything else is dropped.

## Known limits

- **No cookies.** Cookies do not work on custom schemes, and `Set-Cookie` is stripped anyway. Arrows must not rely on them.
- **Text WebSocket frames only.** Binary frames are not supported. The shim logs an error and drops a non-string `send`.
- **No response streaming.** A response is buffered whole before the page sees it, so server-sent events and long streaming bodies do not work. A request that takes more than 300 seconds ends in a 504.
- **Windows (WebView2) was run once, on Windows 11 ARM64 with WebView2 154, in a debug and a release build.** The iframe origin is `http://arrow-app.<32 hex>.localhost` and a secure context (`crypto.randomUUID` and `crypto.subtle` exist), the shim sends its hello and WebSocket text frames round trip through the shell, kept-alive frames survive switching arrows, Reload, Details and Stop behave as on the other platforms, and the daemon's named pipe carries the whole path. x64 Windows and other WebView2 versions have not been run.
- **No `blob:` media.** The handler CSP has no `media-src`, so audio and video fall back to `default-src 'self'` and `blob:` media URLs are blocked.
- **WebAssembly is allowed.** The handler CSP carries `'wasm-unsafe-eval'` in `script-src`, so an arrow can compile its own WebAssembly modules (plain `eval` stays blocked).
- **Child frame behaviour differs by engine.** On WKWebView (macOS) iframes get no Tauri IPC or init scripts, and each custom-scheme origin has its own `localStorage`. On WebView2 (Windows) Tauri's init script does run in the iframe: `window.__TAURI_INTERNALS__`, `window.ipc` and `window.chrome.webview` exist there, and the init script logs a `TypeError` about `plugins` to the frame's console. Calling a command from the frame does not execute it, in debug and release builds: an `arrow_ws_open` invoked from the arrow's frame never opened its socket, while the same call from the shell did. That refusal comes from Tauri, not from this app, so the shell still relays everything for the page and never relies on the frame lacking the object. WebKitGTK (Linux) has not been checked.
- **At most 4 apps are kept alive.** The shell keeps recently used arrow apps mounted and hidden so state survives switching. Opening a fifth drops the least recently used one that is not visible. This is about pages in the main window and goes with them: an arrow in its own window has no such limit.
- **At most 8 sockets per arrow.** Further `new WebSocket` calls close at once with code 1006.
- **An arrow's page can't leave the arrow.** A link or a redirect of the page itself to another site opens in the system's browser instead. A message from a document that isn't the arrow's is dropped.
- **Redirects are proven in tests only.** No web engine has loaded the small page yet. A page that sends itself to
  `http://localhost:<port>` leaves through the browser, because the arrow's address in Quiver is `arrow-app://`.
- **A page saves only its own files.** That is a download from the arrow's own address or from a `blob:` the page made,
  one a second for each page. The file goes into Downloads under a free name (`a.txt`, then `a (1).txt`), never over
  another file, and Quiver never opens it. Signs that a system would read as a path, a device or a hidden file are
  taken out of the name. macOS is told that the download finished, so the Dock's stack shows it. Everything else is
  refused, with a line in the log. `PageDownloads` in `embedded/page/page_downloads.rs` decides.
- **On macOS and Linux only a `blob:` can be saved.** Neither WKWebView nor WebKitGTK downloads from a custom scheme: the
  download fails before Quiver is asked. An answer sent as an attachment isn't saved there either. A page that wants to
  offer a file on every system fetches it and saves the `blob:`. WebView2 downloads from the arrow's own address too.

## Trying one locally

The end to end walkthrough, with the chat arrow served by a local daemon and opened in the app, lives in the quiver.chat plan, in its integration task: `docs/superpowers/plans/2026-10-04-arrow-apps-chat.md`. That path is only a pointer, and it is not part of this repository's tracked docs.
