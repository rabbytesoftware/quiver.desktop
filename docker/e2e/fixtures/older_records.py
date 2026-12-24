import json
import pathlib
import sqlite3
import sys

AGGREGATE = {"Ref", "State", "Execution", "LastReturn", "PendingDepSync"}
RUN = {"id", "method", "steps", "variables", "pid", "workDir", "surface"}


def only(fields, value):
    if not isinstance(value, dict):
        return value
    return {key: part for key, part in value.items() if key in fields}


def with_number(run, own, number):
    if isinstance(run, dict) and run.get("pid") == own:
        return run | {"pid": number}
    return run


def older_snapshot(record, own, number):
    state = only(AGGREGATE, record["state"])
    state["Execution"] = with_number(only(RUN, state["Execution"]), own, number)
    return record | {"state": state}


def is_known(path):
    field, *inside = path.strip("/").split("/")
    is_in_the_run = field == "Execution" and bool(inside)
    return field in AGGREGATE and (not is_in_the_run or inside[0] in RUN)


def older_patch(patch, own, number):
    if patch["path"] == "/Execution":
        return patch | {"value": only(RUN, patch.get("value"))}
    if patch["path"] == "/Execution/pid" and patch.get("value") == own:
        return patch | {"value": number}
    return patch


def older_event(record, own, number):
    known = [patch for patch in record["patches"] or [] if is_known(patch["path"])]
    return record | {"patches": [older_patch(patch, own, number) for patch in known]}


def rewrite(database, table, older, own, number):
    store = sqlite3.connect(database)
    changed = 0
    for row, data in store.execute(f"SELECT rowid, data FROM {table}").fetchall():
        record = json.loads(data)
        kept = older(record, own, number)
        changed += kept != record
        store.execute(f"UPDATE {table} SET data = ? WHERE rowid = ?", (json.dumps(kept).encode(), row))
    store.commit()
    store.close()
    if changed == 0:
        sys.exit(f"{database} holds nothing a released Core would not write")


folder, own, number = pathlib.Path(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
rewrite(folder / "runtime.db", "events", older_event, own, number)
rewrite(folder / "runtime_snapshots.db", "snapshots", older_snapshot, own, number)
