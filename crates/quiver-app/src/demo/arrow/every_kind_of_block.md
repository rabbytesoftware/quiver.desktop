# Terraria Server

A dedicated server with world autosave and a **TShock** plugin loader. It keeps *every* world in its own folder and reads its settings from `serverconfig.txt`.

## Getting started

Add the arrow to your library, then press Start. See the [guide of the server](https://quiver.dev/docs) for what each setting means, and how to move a world from another computer without losing the map that its players have already seen.

1. Pick a world size
2. Set a password
3. Tell your friends the port

### Settings

- `MOTD` is shown to everyone who joins
- `MAX_PLAYERS` is 16 unless you say otherwise
  - more than 32 needs a second core

```sh
quiver arrow run terraria-server
curl -s localhost:7878/status
```

> Back up a world before you update the server.

#### Ports

| Name | Port | Protocol |
| --- | --- | --- |
| game | 7777 | UDP |
| rest-api | 7878 | TCP |

---

Made by people who like to dig.
