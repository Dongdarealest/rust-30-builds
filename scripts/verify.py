#!/usr/bin/env python3
"""One-command verify: exactly what CI runs, locally.

Usage: python3 scripts/verify.py
"""
import subprocess, sys

STEPS = [
    ("format", ["cargo", "fmt", "--all", "--check"]),
    ("clippy", ["cargo", "clippy", "--workspace", "--all-targets",
                "--all-features", "--", "-D", "warnings"]),
    ("tests", ["cargo", "test", "--workspace", "--locked"]),
    ("structure", [sys.executable, "scripts/check_structure.py"]),
]
for name, cmd in STEPS:
    print(f"== {name}: {' '.join(cmd)}")
    result = subprocess.run(cmd)
    if result.returncode != 0:
        print(f"VERIFY FAILED at {name}")
        sys.exit(result.returncode)
print("VERIFY OK: format, clippy, tests, structure all green")
