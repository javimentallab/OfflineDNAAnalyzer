"""Phase 2 (CPIC + DPWG) of one language into the program's tables.

Usage, from the repository root: python -I -X utf8 tools/translate/merge_fase2.py <lang>

Joins tools/translate/<lang>/cpic_part1.tsv + cpic_part2.tsv into crates/dna-health/data/cpic/<lang>.tsv and
copies tools/translate/<lang>/dpwg.tsv into crates/dna-health/data/dpwg/<lang>.tsv, after checking that the
keys are those of the Spanish tables, in the same order, with no empty value and no tab or line break inside one.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
lang = sys.argv[1]
DATA = ROOT / "crates/dna-health/data"


def rows(path: Path):
    out = []
    for line in path.read_text("utf-8-sig").splitlines():
        if not line or line.startswith("#"):
            continue
        key, sep, val = line.partition("\t")
        if not sep or "\t" in val or not val.strip():
            sys.exit(f"{path.name}: bad or empty line: {line[:80]}")
        out.append((key, val.strip()))
    return out


def check(got, ref_path: Path, name: str):
    ref = [k for k, _ in rows(ref_path)]
    keys = [k for k, _ in got]
    if keys != ref:
        for i, (a, b) in enumerate(zip(keys, ref)):
            if a != b:
                sys.exit(f"{name}: key {i + 1} differs: {a[:60]!r} vs {b[:60]!r}")
        sys.exit(f"{name}: {len(keys)} rows, the Spanish table has {len(ref)}")


def write(path: Path, got):
    path.write_text("".join(f"{k}\t{v}\n" for k, v in got), "utf-8", newline="\n")
    print(f"{path.relative_to(ROOT)}: {len(got)} rows")


src = ROOT / "tools/translate" / lang
cpic = rows(src / "cpic_part1.tsv") + rows(src / "cpic_part2.tsv")
check(cpic, DATA / "cpic/es.tsv", "cpic")
dpwg = rows(src / "dpwg.tsv")
check(dpwg, DATA / "dpwg/es.tsv", "dpwg")
write(DATA / "cpic" / f"{lang}.tsv", cpic)
write(DATA / "dpwg" / f"{lang}.tsv", dpwg)
