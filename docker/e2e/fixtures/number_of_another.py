import pathlib
import re
import sqlite3
import sys

BIRTH = re.compile(rb'"[0-9a-f-]{36}/[0-9]+"')
TABLES = {"runtime.db": "events", "runtime_snapshots.db": "snapshots"}


def rewrite(database, table, number, other):
    store = sqlite3.connect(database)
    rows = store.execute(f"SELECT rowid, data FROM {table}").fetchall()
    changed = 0
    for row, data in rows:
        kept, found = number.subn(rb"\g<1>" + other, BIRTH.sub(b'""', bytes(data)))
        store.execute(f"UPDATE {table} SET data = ? WHERE rowid = ?", (kept, row))
        changed += found
    store.commit()
    store.close()
    if changed == 0:
        sys.exit(f"{database} names no such process")


folder, own, other = sys.argv[1], sys.argv[2].encode(), sys.argv[3].encode()
number = re.compile(rb'("(?:pid|group)":)' + own + rb"(?=[,}])", re.IGNORECASE)
for name, table in TABLES.items():
    rewrite(pathlib.Path(folder) / name, table, number, other)
