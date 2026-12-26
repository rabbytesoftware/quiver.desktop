# How Quiver is installed

There are three ways, and all of them put Quiver in the same place, so Core's `preinstalled` check knows each of them:

| System | Where | What is taken from the release |
| --- | --- | --- |
| Linux | `${XDG_DATA_HOME:-$HOME/.local/share}/Quiver/Quiver.AppImage` | `*.AppImage` |
| macOS | `/Applications/Quiver.app`, or `~/Applications/Quiver.app` when that isn't writable | `*.dmg` |
| Windows | `%LOCALAPPDATA%\Quiver` | `*-setup.exe` |

- **The scripts** `install.sh` and `install.ps1`, for a first install from a terminal.
- **Core**, with the `install` and `update` lifecycles of `ARROW.md`.
- **The app itself**, which finds the release for its own Update button with `quiver-release` and hands it to Core.

## Which file

A file is chosen by its suffix and never by its whole name: the version in the names is `0.1.0` in every release and
doesn't follow the git tag. When several files fit, the one that names the computer's architecture wins. When none does,
the first is taken, because a universal bundle names no architecture. The `.deb` is never taken, since it needs root and
a system of the Debian family.

The app reads the release's page and never `api.github.com`. That one answers 60 requests an hour for each address, which
a shared network uses up without this person having asked once. `/releases/latest` redirects to the newest tag, and
`/releases/expanded_assets/<tag>` lists the files with their digests.

## Is it the right file

The digest that GitHub shows beside a file comes first, then a `checksums.txt` of the release. Only bare sha256 is of
use, because that is what Core compares; anything else counts as no digest. Without either, the scripts warn and go on,
since a refused first install would leave the person with nothing. The app refuses the update, and the working Quiver
stays.

## The scripts

- `install.sh` runs in every common shell (`local` is its one step outside POSIX) and needs `curl` or `wget`, but no `jq`.
  It finds the digests by pairing the two keys of each file in the order they stand, because the objects are nested.
- `install.ps1` runs in Windows PowerShell 5.1 too, so it has no `$IsWindows`, no ternary and no `??`. Piped into `iex` it
  can't take arguments, so `QUIVER_TAG` names a release.
- With `QUIVER_INSTALL_SOURCE_ONLY=1` both only define their functions, so a test can call them without the network.
- On macOS `ditto` copies the app: it keeps the extended attributes and with them the signature.

## The Windows installer

It is for one person and needs no rights. A fresh Windows has no Visual C++ runtime, and Quiver ends at the start
without it, so `windows-installer-hooks.nsh` carries the redistributable and installs it when it is missing or older than
14.38. That step alone asks for an administrator. The installer is a 32-bit program and the runtime writes to the 64-bit
registry, so the hook switches the view. Whether it worked is read from the registry again, because the call returns no
exit code and "already newer" and "restart needed" are no failures.
