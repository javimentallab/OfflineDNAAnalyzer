"""List the phase 2 rows (CPIC + DPWG) that the first safety review did not cover, split in two halves.

Usage, from the repository root: python -I -X utf8 tools/translate/fase2_resto.py <lang>

Writes tools/translate/<lang>/resto-fase2-1.tsv and resto-fase2-2.tsv with: table, row number, English,
translation, for the rows fase2_revisar.py left out (same pattern), skipping rows whose translation is the
English itself (codes, dashes). Each half has about the same amount of text.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
lang = sys.argv[1]
DATA = ROOT / "crates/dna-health/data"
WORDS = re.compile(
    r"\b(should|must|contraindicated|not recommended|do not|fold|half|double|twice)\b"
    r"|\b(reduc|increas|decreas)\w*\s+(\w+\s+){0,3}(by|to)\b"
    r"|% of the",
    re.I,
)
rows = []
for table in ("cpic", "dpwg"):
    for n, line in enumerate((DATA / table / f"{lang}.tsv").read_text("utf-8").splitlines(), 1):
        en, _, tr = line.partition("\t")
        if not WORDS.search(en) and tr != en:
            rows.append(f"{table}\t{n}\t{en}\t{tr}")
total = sum(len(r) for r in rows)
acc, cut = 0, len(rows)
for i, r in enumerate(rows):
    acc += len(r)
    if acc >= total / 2:
        cut = i + 1
        break
for part, chunk in ((1, rows[:cut]), (2, rows[cut:])):
    path = ROOT / "tools/translate" / lang / f"resto-fase2-{part}.tsv"
    path.write_text("\n".join(chunk) + "\n", "utf-8", newline="\n")
    print(f"{path.relative_to(ROOT)}: {len(chunk)} rows, {sum(len(r) for r in chunk) // 1024} KB")
