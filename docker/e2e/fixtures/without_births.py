import pathlib
import re
import sqlite3
import sys

BIRTH = re.compile(rb'"[0-9a-f-]{36}/[0-9]+"')
TABLES = {"runtime.db": "events", "runtime_snapshots.db": "snapshots"}


def forget_births(database, table):
    store = sqlite3.connect(database)
    rows = store.execute(f"SELECT rowid, data FROM {table}").fetchall()
    kept = [(BIRTH.sub(b'""', bytes(data)), row) for row, data in rows]
    store.executemany(f"UPDATE {table} SET data = ? WHERE rowid = ?", kept)
    store.commit()
    store.close()


for name, table in TABLES.items():
    forget_births(pathlib.Path(sys.argv[1]) / name, table)
