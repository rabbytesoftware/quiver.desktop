import re
import subprocess

COMMIT = re.compile(r"[0-9a-f]{40}")
LISTED = "--format=%(objectname) %(refname:lstrip=2)"


def refs_at(repository, commit):
    if not COMMIT.fullmatch(commit) or not repository.is_dir():
        return []
    listed = subprocess.run(
        ["git", f"--git-dir={repository}", "for-each-ref", LISTED],
        capture_output=True,
        text=True,
        check=True,
    )
    refs = [line.split(" ", 1) for line in listed.stdout.splitlines()]
    return [name for at, name in refs if at == commit]
