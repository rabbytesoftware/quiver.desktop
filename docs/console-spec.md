# Console and build indicator

Design: https://claude.ai/artifact/YSPPYCZcCTa89Ai5h8859L (the approved canvas; the running app is the refined version of it).

The foot of the sidebar shows which builds are running, `core` over `app`. Clicking it opens the console at the foot of the page: the connected daemon's log, and a prompt that runs the daemon's own CLI commands. This file is desktop's half of the contract; quiver.core's `docs/spec/console.md` describes the same wire format.

## 1. What desktop does and does not own

| Daemon (quiver.core)                                                   | Desktop (here)                                                                                               |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| The command grammar and which commands are reachable                   | Nothing. There is **no command list in this repo**: help and Tab completion read `GET /v0/console/commands`. |
| Redacting secrets from log records                                     | Never logging frame contents to its own log (`run_exec` logs no payloads).                                    |
| Limits on a command line, its output, its duration and its concurrency | Moving bytes, bounding its own memory, cancelling by closing the connection.                                 |
| Auth (bearer token over TCP, trusted socket locally)                   | Using the active connection's transport, which already carries it.                                           |

Default-deny is the daemon's. Desktop's only policy is to send the line exactly as typed and to show what comes back.

## 2. Capability

`GET /versions` (not under `/v0`) is read when a connection becomes ready, when the console opens and when the daemon says that it started again, and the list of commands after it. When either can't be read, a note says so, once, and both are asked for again after 1s doubling to 30s, as long as the console is open and the daemon is there. Only the newest reading is listened to. A 404 is a daemon without features. The console is offered only when `features` contains `console.v1`:

- `supported`: the stream is open while the console is open; the prompt works.
- `unsupported` (a reply without the flag): the panel has one line instead of the log, "This daemon has no console." A line that is entered is not taken: it stays in the prompt.
- `unknown` (no answer yet, or the daemon is unreachable): the prompt is offered and a command is tried; the daemon or the transport answers. Never shown as "unsupported" about a daemon that has not been heard from.

## 3. The build indicator

A button of two lines at the foot of the sidebar, in small mono type. It opens and closes the console, and its tooltip is
"Daemon console":

```
core  nightly 10-04 13:47
app   nightly 10-04 14:02
```

| Build             | What the line says                                         |
| ----------------- | ---------------------------------------------------------- |
| rolling (nightly) | `nightly MM-DD HH:mm`, the build time in the viewer's zone |
| stable            | `stable 26.5.1`, `stable 2026-10-13`                       |
| beta, hotfix      | `beta 26.5 #4`: series and the tag's trailing build count  |
| a pull request    | `pr 326 9dd0b18`: its number and the commit it stands at   |
| unstamped         | `dev`                                                      |

A version that can't be read is shown as it came. Without a time or a version the line has the channel alone. The line of
the core is missing until a daemon has told its versions.

It is shown on beta, hotfix, nightly and unstamped builds and hidden on a stable one, until someone chooses otherwise.
Choosing the default stores nothing, so a build that changes channel follows its new default (`BuildIndicatorSetting`).
The switch is in Settings, Developer, which only debug builds have, and so is an Open console button.

Where the values come from:

- **core**: `version`, `built_at` and `channel` of `/versions`. `channel` is the pipeline's raw value (`stable`, `beta`, `hotfix`, `nightly-latest`). A release's version arrives as its tag (`beta-26.5-4`) or bare (`26.5-4`).
- **app**: `quiver-release/build.rs` at compile time, and the channel in `QUIVER_DESKTOP_BUILD_CHANNEL`:
    - `built_at`: `SOURCE_DATE_EPOCH`, else the time the build script ran.
    - `label`: `QUIVER_DESKTOP_STAMP_LABEL`, the release tag in any channel, from the `build-label` input of `.github/actions/build-native`, or `pr-<number>-<commit>` from `ci.yml`. Display only; it is never announced to quiver.core as a ref.

`quiver-state/src/console/build_info/` decides the words, `views/sidebar/footer/builds.rs` puts them in the sidebar.

## 4. Wire contract

### 4.1 `GET /v0/console/logs` (WebSocket)

Opened with `level=debug` and, on reconnect, `since=<highest seq shown>`. Without `since` the daemon replays its last 500 records; with it, everything still in its ring (5000) after that seq. Frames, one JSON object each:

```json
{"type":"log","seq":412,"time":"2026-10-04T14:02:14.390123Z","level":"warn","component":"release","msg":"channel lookup slow","fields":{"ns":"github.com/char2cs/crowbar","took":"1.8s","retry":1}}
{"type":"ready","seq":412}
{"type":"ready","seq":3,"reset":true}
```

- Order: replay frames, **one** `ready`, then live frames.
- **The replay is held until its `ready`**, then folded in together. Without one, no more than the newest 5000 frames are held. The connection counts as back with its first frame. A `ready` with `reset: true` means the daemon restarted (or `since` was newer than its newest record): the daemon lines already shown belong to another process and are discarded before the replay is shown, with a "Daemon restarted" note. The user's own commands and their output stay.
- A replay begins when an attempt begins, so what a lost connection had only half sent is dropped and asked for again.
- A record at or below the cursor is dropped, so a replay racing the live feed shows each line once.
- A dropped connection is let go at once, so nothing it still sends is shown, and the next one starts from the cursor after a backoff (1s doubling to 30s). The console opens this stream itself and is the only one that opens it again. "Reconnecting…" stands right of the prompt from the loss on. A stream that was silent for 30s is asked with a ping, and one that was silent for 60s is lost, as every stream of Core. This is also how a client that fell 256 records behind recovers: the daemon closes it with no frame at all (there are no `gap` frames), and the reconnect's `since` replays what it missed.
- Switching connection stops the stream, discards the buffer and re-asks the new daemon.
- A frame that does not decode is shown as raw text; nothing throws. It has no `seq`, so what was shown since the cursor is remembered (`raw_lines.rs`) and left out when a replay brings it again.

### 4.2 `GET /v0/console/commands`

`data.commands[]`: `path`, `short` and `usage`, nothing more (no flags, no aliases). Used for `help` and Tab completion of command words (`ins` → `install `, `arrow li` → `arrow list `). Flags and arguments belong to the daemon: the console completes none of them.

### 4.3 `POST /v0/console/exec`

Request `{"line":"install github.com/char2cs/crowbar"}`, no leading `quiver`. The line is sent exactly as typed: the console does no quoting or splitting of its own. The reply is NDJSON: `run_exec` posts through `Transport::request_stream` and hands on each line, verbatim.

```json
{"type":"out","stream":"stdout","data":"resolving …\n"}
{"type":"exit","code":0,"error":""}
```

- Every accepted run ends in one `exit` frame. Codes are the CLI's: 0, 1, 2 (usage), 3 (daemon unreachable), 130 (interrupted). A non-zero code is shown as an error-styled final line with the code and the daemon's message.
- A rejection before execution is a plain error envelope; `run_exec` turns it into one `{"type":"error","status":N,"message":"…"}` frame, shown as an error-styled note, "Refused (N): …", in the daemon's own words. A failure to reach the daemon is `status: 0`. The statuses are:
    - **400**: a line that is empty, over 1024 bytes, or holds a control character or any of `"` `'` `` ` `` `\` `$` `;` `&` `|` `<` `>` `(` `)` `{` `}` `*` `?` `~` `#` (`line must be 1 to 1024 bytes of space-separated words, without control or shell characters; quoting is not supported`). The daemon splits on whitespace and supports no quoting, so an argument containing a space cannot be given.
    - **403**: `command "X" is not available in the console`, for a command the daemon cannot resolve or has not marked for the console.
    - **429**: `too many console commands are running` (four at once).
- `--server`, `--context` and `--config` are accepted and have no effect: the command runs on the daemon being talked to.
- A connection that ends before an `exit` frame becomes one `error` frame, so the console never waits on a command that is gone.
- **Confirmations never prompt.** A destructive command without `--yes`/`-y` refuses at once ("requires --yes/-y when not running interactively") on stderr. The UI just shows that output; it never waits on a prompt.
- A line over 4096 bytes is never sent. A note says so.
- Output is shown a line at a time; a line split across frames is joined; terminal escapes are stripped, whatever their kind, there and in the records of the log, and one that never ended is shown as it came; a line that rewrites itself with `\r` shows its last state; output without a line break is cut after 1 MiB; a frame over 1 MiB is replaced by a marker.
- Cancelling closes the connection, even while the command is silent, which cancels it on the daemon. What the command had written without a line end is shown before the note.
- Only a bare `help` and `clear` are handled in the client. `help <command>` goes to the daemon.

## 5. The console

### Look

- A panel over the foot of the page, 340 px high and never higher than the page, without a shadow. It has the log and the
  prompt, and no title bar, filters or scrollbar.
- It comes in from beyond the foot of the page as one sheet, at one constant speed: 340 px in 333 ms, so a lower one needs
  less time. It goes out the same way, and pressed again on the way it turns round where it is. With reduced motion it is
  there and gone at once.
- While it goes out it takes no presses and no text, and the page under it can be used. Afterwards it is not drawn.
- A line has four columns: time, level, source and message.

| Entry                 | Time       | Level                            | Source                                     | Message                                       |
| --------------------- | ---------- | -------------------------------- | ------------------------------------------ | --------------------------------------------- |
| A record of the log   | `HH:MM:SS` | `DEBUG`, `INFO`, `WARN`, `ERROR` | the record's component, empty without one  | its message, then every field as ` key=value` |
| A command             | `HH:MM:SS` | `RUN`                            | `you`                                      | the line as it was typed                      |
| Output of a command   |            |                                  |                                            | one line of it                                |
| A note of the console |            |                                  |                                            | its words                                     |

- Times are in the viewer's own time zone. A time that can't be read is shown as it came.
- The wash of a line at the top follows the rounded corner of the panel.
- Four looks: plain, warning, error and command. A record has the look of its level. What a command writes to stderr and
  a note about a failure have the error look.
- In a message, `key=` is quiet and its value stands out, and so does the name at the end of an arrow's namespace.
- A long message wraps in its own column.
- A click on a record opens its JSON under the message. Another click closes it, and only one is open at a time.
- "Reconnecting…" stands right of the prompt from the moment a stream is lost until the first frame of the next one.
  When the whole connection to the daemon is lost it stands there at once, until the daemon is back.
- The panel follows the theme, light and dark.

### Scrolling

- The log stays at its newest line while the person is there. Once they scroll away it stays where they left it, and it
  follows again when they are back at the end, or run a command. A record that is pressed stays
  where it is. It moves only as far as it needs to be seen when it opens, to its first line when it is taller than the
  log, and its first line comes to the top when it is closed from further down. At the end of the log what is
  above comes down instead, for nothing is left to fill the space. A daemon that restarted
  starts the log again at its newest line, unless something is selected.
- The buffer holds 5000 entries, oldest dropped first, and only the lines in sight are drawn. Frames are read off the
  window's thread and folded in together every 50 ms.

### Selecting and copying

- Dragging selects text over one or several lines: every column of a line and the JSON of an opened record. A second
  press in the same place selects the word, a third the line. A double click where no letter stands selects nothing.
  Dragging on after them grows word by word or line by line, and Shift with a click extends what is selected, which
  always keeps the word or line it began with.
- Only a click opens or closes a record, never a drag or a click with Shift. A second press puts the record back as it
  was before the first, and the ones after it change nothing.
- There is one selection at a time. A click in the log takes it away, and so do a press in the prompt's row, writing
  there and selecting text there with the keyboard.
- Dragging past the upper or lower edge scrolls the log. The drag ends when the window loses the focus, and what was
  selected stays.
- A selection belongs to the text. It stays while lines arrive and while the log scrolls, also over lines that aren't
  drawn, and it shrinks when its first lines leave the log. As long as there is one, neither lines that arrive nor a
  daemon that restarted move the log. What holds neither a letter nor a line end is no selection.
- Selected text has the colour of plain text on the theme's selection, whatever its colour was.
- What is copied is the text as it is seen, a line for each line, with the system's own line ends. A long message that
  wraps is one line, and a source that is cut for want of room is copied whole. A letter is never cut, whatever it is
  made of.
- Making a selection gives the prompt the keyboard, so the key for copying arrives.

### Keys

| Key             | What it does                                                                                            |
| --------------- | ------------------------------------------------------------------------------------------------------- |
| Enter           | Runs the line. A bare `help` and `clear` are answered here                                              |
| Up, Down        | Walks the last 200 commands, kept across connection switches. Down past the newest brings back the draft, and a recalled command that was changed is one |
| Tab             | Completes a command word                                                                                |
| Ctrl+C          | Cancels what runs. On Windows and Linux it copies what is selected, in the log or in the prompt, and then leaves what runs alone |
| Cmd+C on macOS  | Copies the selection, as Edit, Copy does everywhere                                                      |
| Escape          | Closes the console                                                                                      |

The press that opens the console gives the prompt the keyboard, before it has come in. The press that closes it gives the keyboard back to what had it before, unless the
person has moved it elsewhere meanwhile. When the host changes, what stands in the prompt goes: it was written for the
other daemon.

### Without a daemon

A command that can't reach the daemon ends in a note with the error look. The lines already shown stay.

## 6. Where it lives

| Part                                       | What it does                                                                           |
| ------------------------------------------ | -------------------------------------------------------------------------------------- |
| `quiver-state/src/console/controller.rs`   | Every decision, as effects for the view to carry out                                   |
| `quiver-state/src/console/{entries,frames,rows}` | What the console holds, how the wire is read, what a line says                   |
| `quiver-state/src/console/selection/`      | What is selected, and the text of it                                                   |
| `quiver-ui/src/console/`                   | The panel and a line of it                                                             |
| `quiver-app/src/views/console/`            | The view, its keys, the place in the log, the pointer, and the effects                              |
| `quiver-core-client/src/console/`          | `POST /v0/console/exec`                                                                |

The tests of the view are in `views/console/tests/`: the keyboard, the log, and the stream against a fake daemon.
`crates/quiver-e2e/tests/scenarios/core/console.rs` drives the built app against a real one.
`--demo` with `QUIVER_DEMO_CONSOLE=1` opens the console on made-up lines.
