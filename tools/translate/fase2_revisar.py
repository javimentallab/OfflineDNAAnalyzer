"""List the phase 2 rows (CPIC + DPWG) a reviewer must read for one language.

Usage, from the repository root: python -I -X utf8 tools/translate/fase2_revisar.py <lang>

Writes tools/translate/<lang>/revisar-fase2.tsv with: table, row number, English, translation, for the rows
whose English carries words where a translation can change the medical sense: the strength of a
recommendation (should / must / contraindicated / not recommended / do not) and multipliers or fractions
(fold, half, double, twice, reduce/increase/decrease ... by/to, % of the).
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
out = []
for table in ("cpic", "dpwg"):
    for n, line in enumerate((DATA / table / f"{lang}.tsv").read_text("utf-8").splitlines(), 1):
        en, _, tr = line.partition("\t")
        if WORDS.search(en):
            out.append(f"{table}\t{n}\t{en}\t{tr}")
path = ROOT / "tools/translate" / lang / "revisar-fase2.tsv"
path.write_text("\n".join(out) + "\n", "utf-8", newline="\n")
print(f"{path.relative_to(ROOT)}: {len(out)} rows to review")
