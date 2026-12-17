"""List the phase 2 rows (CPIC + DPWG) whose English says "avoid", for one language.

Usage, from the repository root: python -I -X utf8 tools/translate/fase2_avoid.py <lang>

Writes tools/translate/<lang>/avoid-fase2.tsv with: table, row number, English, translation.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
lang = sys.argv[1]
DATA = ROOT / "crates/dna-health/data"
AVOID = re.compile(r"\bavoid", re.I)
out = []
for table in ("cpic", "dpwg"):
    for n, line in enumerate((DATA / table / f"{lang}.tsv").read_text("utf-8").splitlines(), 1):
        en, _, tr = line.partition("\t")
        if AVOID.search(en):
            out.append(f"{table}\t{n}\t{en}\t{tr}")
path = ROOT / "tools/translate" / lang / "avoid-fase2.tsv"
path.write_text("\n".join(out) + "\n", "utf-8", newline="\n")
print(f"{path.relative_to(ROOT)}: {len(out)} rows")
