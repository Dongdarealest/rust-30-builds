#!/usr/bin/env python3
"""Verify every open lesson has the required structure and test depth."""
import glob, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REQUIRED = ["Goal", "Mục tiêu", "Grading criteria", "Tiêu chí chấm",
            "Stuck here", "Kẹt ở đây", "Hint tier 1", "Tầng 1",
            "Hint tier 2", "Tầng 2", "Read more"]
errors = []
days = sorted(glob.glob(os.path.join(ROOT, "day[0-9][0-9]")))
open_days = [d for d in days if os.path.exists(os.path.join(d, "Cargo.toml"))]
for day in open_days:
    name = os.path.basename(day)
    readme = open(os.path.join(day, "README.md"), encoding="utf-8").read()
    for marker in REQUIRED:
        if marker not in readme:
            errors.append(f"{name}/README.md missing section: {marker}")
    lib = open(os.path.join(day, "src/lib.rs"), encoding="utf-8").read()
    exercises = len(re.findall(r'^\s+todo!\("', lib, re.M))
    if exercises != 0 and not 3 <= exercises <= 5:
        errors.append(f"{name}: {exercises} exercises, need 3 to 5")
    tests = open(os.path.join(day, "tests/exercises.rs"), encoding="utf-8").read()
    per_test = re.split(r"#\[ignore = ", tests)[1:]
    if exercises == 0:
        per_test = re.split(r"fn exercise_", tests)[1:]
        exercises = len(per_test)
    if len(per_test) != exercises:
        errors.append(f"{name}: {len(per_test)} exercise tests for {exercises} exercises")
    for i, chunk in enumerate(per_test, 1):
        asserts = chunk.count("assert")
        if asserts < 3:
            errors.append(f"{name} exercise {i}: {asserts} assertions, need at least 3")
for required in ["README.md", "LICENSE", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md",
                 "SECURITY.md", "ERRATA.md", "CHANGELOG.md", "GLOSSARY.md",
                 "day00/README.md", "docs/decode-the-rust-error.md"]:
    if not os.path.exists(os.path.join(ROOT, required)):
        errors.append(f"missing {required}")
if errors:
    print("STRUCTURE CHECK FAILED")
    for e in errors:
        print(" -", e)
    sys.exit(1)
print(f"structure ok: {len(open_days)} open days, all sections and test depth present")
