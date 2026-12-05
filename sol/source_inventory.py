"""Verify the read-only source boundary without publishing source data."""

import hashlib
import re
import subprocess
from pathlib import Path


WORKTREE = Path(__file__).resolve().parents[1]
# The read-only inputs sit at the top of the primary project folder. When this
# program runs inside the linked restart worktree the primary folder is two
# levels up; in the primary checkout itself the two coincide.
SOURCE = WORKTREE if (WORKTREE / "context_M31.md").is_file() else WORKTREE.parents[1]
ENTRY = re.compile(r"([0-9a-f]{64})\s+(\d+)\s+([^/]+)")
LORD = "General relativity from gauge invariance.pdf"
LORD_SHA = "c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args], text=True)


def main():
    manifest = WORKTREE / "provenance/input_files.sha256"
    entries = {}
    for line in manifest.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        entry = ENTRY.fullmatch(line)
        if not entry:
            raise ValueError(f"Malformed input manifest entry: {line!r}")
        checksum, size, name = entry.groups()
        if name in entries:
            raise ValueError(f"Duplicate input manifest entry: {name}")
        entries[name] = (checksum, int(size))

    if entries[LORD][0] != LORD_SHA:
        raise ValueError("Lord's primary source does not have the requested fingerprint")
    prompts = {path.name for path in SOURCE.glob("prompt*.txt")}
    names = sorted(entries.keys() | prompts)
    for repo in (SOURCE, WORKTREE):
        tracked = git(repo, "ls-files", "--", *names, "download/")
        if tracked:
            raise ValueError(f"A restricted input is tracked in {repo.name}")

    print("input\tmanifest\tcheck")
    bad = []
    for name in names:
        path = SOURCE / name
        if not path.is_file() or path.is_symlink():
            raise ValueError(f"Missing or redirected source: {name}")
        if not git(SOURCE, "check-ignore", "--", name).strip():
            raise ValueError(f"Source is not ignored: {name}")
        if name not in entries:
            print(f"{name}\tno archive hash\tpresent, ignored")
            continue
        expected, size = entries[name]
        unchanged = path.stat().st_size == size and digest(path) == expected
        state = "verified" if unchanged else "changed since archive hash"
        print(f"{name}\tsha256 and length\t{state}")
        if not unchanged and not name.startswith("prompt"):
            bad.append(name)
    if bad:
        raise ValueError(f"Read-only source(s) differ from the handoff: {', '.join(bad)}")


if __name__ == "__main__":
    main()
