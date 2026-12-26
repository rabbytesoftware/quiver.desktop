import re
import subprocess

COMMIT = re.compile(r"[0-9a-f]{40}")


def refs_at(repository, commit):
    if not COMMIT.fullmatch(commit) or not repository.is_dir():
        return []
    listed = subprocess.run(
        ["git", f"--git-dir={repository}", "for-each-ref",
         f"--points-at={commit}", "--format=%(refname:lstrip=2)"],
        capture_output=True,
        text=True,
        check=False,
    )
    return listed.stdout.split()
