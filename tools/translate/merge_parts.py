"""Join tools/translate/<lang>/conditions_part1..3.tsv into crates/dna-health/data/conditions/<lang>.tsv.

Usage, from the repository root: python -I -X utf8 tools/translate/merge_parts.py <lang>

Checks that the keys are those of conditions/es.tsv, in the same order, with no empty value, no tab or
line break inside a value; writes `;` for `%3B` inside the values (some parts kept the encoded form).
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
lang = sys.argv[1]
es = [l.split("\t", 1)[0] for l in (ROOT / "crates/dna-health/data/conditions/es.tsv").read_text("utf-8").splitlines()
      if l and not l.startswith("#")]
rows = []
for n in (1, 2, 3):
    f = ROOT / "tools/translate" / lang / f"conditions_part{n}.tsv"
    for line in f.read_text("utf-8-sig").splitlines():
        if not line or line.startswith("#"):
            continue
        key, sep, val = line.partition("\t")
        if not sep or "\t" in val:
            sys.exit(f"{f.name}: bad line: {line[:80]}")
        val = val.replace("%3B", ";").strip()
        if not val:
            sys.exit(f"{f.name}: empty value for {key}")
        rows.append((key, val))
keys = [k for k, _ in rows]
if keys != es:
    for i, (a, b) in enumerate(zip(keys, es)):
        if a != b:
            sys.exit(f"key {i + 1} differs: {a!r} vs {b!r}")
    sys.exit(f"row count differs: {len(keys)} vs {len(es)}")
out = ROOT / "crates/dna-health/data/conditions" / f"{lang}.tsv"
out.write_text("".join(f"{k}\t{v}\n" for k, v in rows), "utf-8", newline="\n")
print(f"{out.name}: {len(rows)} rows")
