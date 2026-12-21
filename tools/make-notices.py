"""Write THIRD-PARTY-NOTICES.txt: the licence texts of everything seshat.exe contains.

    python tools/make-notices.py

Run again whenever Cargo.lock changes.
"""

import html
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = "x86_64-pc-windows-msvc"
LICENSE_FILE = re.compile(r"^(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE|UNLICENSE)([-._].*)?$", re.I)


def run(*args):
    return subprocess.run(args, cwd=ROOT, capture_output=True, encoding="utf-8", check=True).stdout


def read(path):
    return path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()


tree = run("cargo", "tree", "--locked", "-e", "normal", "--target", TARGET, "--prefix", "none", "--format", "{p}")
linked = {tuple(line.split()[:2]) for line in tree.splitlines() if line}
metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET))
packages = [p for p in metadata["packages"] if (p["name"], "v" + p["version"]) in linked and p["source"]]
folder = {p["name"]: Path(p["manifest_path"]).parent for p in packages}


def standard_text(package):
    """For a package without licence files: the standard text of a licence it declares."""
    declared = package["license"]
    if "MIT" in declared:
        holders = ", ".join(re.sub(r"\s*<.*?>", "", a) for a in package["authors"]) or f"the {package['name']} authors"
        return re.sub(r"Copyright \(c\).*", lambda _: f"Copyright (c) {holders}", read(ROOT / "LICENSE-MIT"))
    if "Apache-2.0" in declared:
        return read(ROOT / "LICENSE-APACHE")
    if declared == "BSL-1.0":
        return read(folder["error-code"] / "LICENSE")
    raise SystemExit(f"{package['name']}: no licence file and no standard text for {declared}")


users = {}  # licence text -> the packages under it
for package in packages:
    files = sorted(f for f in folder[package["name"]].iterdir() if f.is_file() and LICENSE_FILE.match(f.name))
    for text in [read(f) for f in files] or [standard_text(package)]:
        users.setdefault(text, []).append(f"{package['name']} {package['version']} ({package['license']})")
# The standard library and what is built into it: rustc's own list, as plain text.
page = read(Path(run("rustc", "--print", "sysroot").strip()) / "share" / "doc" / "rust" / "COPYRIGHT-library.html")
page = re.sub(r"<(style|head)\b.*?</\1>", "", page, flags=re.S)
page = html.unescape(re.sub(r"<[^>]+>", "", page))
users[re.sub(r"[ \t]*\n(\s*\n)+", "\n\n", page).strip()] = ["The Rust standard library (MIT OR Apache-2.0)"]

rule = "=" * 80
parts = ["Seshat contains the following third-party software."]
parts += [rule + "\n" + "\n".join(dict.fromkeys(names)) + "\n" + rule + "\n\n" + text for text, names in users.items()]
(ROOT / "THIRD-PARTY-NOTICES.txt").write_text("\n\n".join(parts) + "\n", encoding="utf-8", newline="\n")
print(f"{len(packages)} packages, {len(users)} texts")
