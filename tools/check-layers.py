#!/usr/bin/env python3
"""Fails when a crate depends across the layers or a workspace .rs file lacks an SPDX LicenseRef-MITNC-1.0 header."""
import json
import pathlib
import re
import subprocess
import sys

APPS = {"bof3player-app"}
UI = {"gpui", "ratatui", "cpal"}
SPDX = "SPDX-License-Identifier: LicenseRef-MITNC-1.0"
BOF3_PREFIX = re.compile(r"\b(?:bof3|BOF3)_[A-Za-z0-9_]*")

metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"]))
members = {package["name"] for package in metadata["packages"]}
failures = []
for package in metadata["packages"]:
    name = package["name"]
    needs = {dep["name"] for dep in package["dependencies"] if dep["kind"] != "dev"}
    for dep in sorted(needs & APPS):
        failures.append(f"{name} depends on the app {dep}")
    if name == "bof3player":
        for dep in sorted(needs & UI):
            failures.append(f"{name} depends on the UI crate {dep}")
    if name.startswith("psx-"):
        for dep in sorted(needs & members):
            if not dep.startswith("psx-"):
                failures.append(f"{name} depends on {dep}, which is above the psx layer")
        for dep in sorted(needs & UI):
            failures.append(f"{name} depends on the UI crate {dep}")
        src_dir = pathlib.Path(package["manifest_path"]).parent / "src"
        for rs in sorted(src_dir.rglob("*.rs")):
            text = rs.read_text(encoding="utf-8", errors="replace")
            for match in sorted(set(BOF3_PREFIX.findall(text))):
                failures.append(f"{rs} uses game prefix {match} in generic crate {name}")
    crate_dir = pathlib.Path(package["manifest_path"]).parent
    for rs in sorted(crate_dir.rglob("*.rs")):
        if "target" in rs.parts:
            continue
        head = rs.read_text(encoding="utf-8", errors="replace").splitlines()[:5]
        if not any(SPDX in line for line in head):
            failures.append(f"{rs} is missing {SPDX}")
print("\n".join(failures) or "layers and spdx ok")
sys.exit(1 if failures else 0)
