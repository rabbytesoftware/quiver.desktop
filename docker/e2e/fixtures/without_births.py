import pathlib
import re
import sqlite3
import sys

BIRTH = re.compile(rb'"[0-9a-f-]{36}/[0-9]+"')
TABLES = {"runtime.db": "events", "runtime_snapshots.db": "snapshots"}


def with_another_number(data, own, other):
    return re.sub(rb"(?<=:)%s(?=[,}])" % own, other, BIRTH.sub(b'""', data))


def forget_births(database, table, own, other):
    store = sqlite3.connect(database)
    rows = store.execute(f"SELECT rowid, data FROM {table}").fetchall()
    kept = [(with_another_number(bytes(data), own, other), row) for row, data in rows]
    store.executemany(f"UPDATE {table} SET data = ? WHERE rowid = ?", kept)
    store.commit()
    store.close()


folder, own, other = sys.argv[1], sys.argv[2].encode(), sys.argv[3].encode()
for name, table in TABLES.items():
    forget_births(pathlib.Path(folder) / name, table, own, other)
