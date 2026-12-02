"""Apply the corrections of a review to the translated batches of one language.

Usage: python -I -X utf8 tools/translate/medlineplus/apply_review.py es
Reads <lang>/review/fix_NN.tsv (`key<TAB>points<TAB>corrected translation`, only the lines that
change) and writes the corrections into <lang>/out_NN.tsv; then run merge.py. Says how many lines
each point changed, and stops on a key it does not know or a line not well formed.
"""
import glob
import os
import sys
from collections import Counter

lang = sys.argv[1]
here = os.path.dirname(os.path.abspath(__file__))
fixes = {}
points = Counter()
for f in sorted(glob.glob(os.path.join(here, lang, "review", "fix_*.tsv"))):
    for line in open(f, encoding="utf-8"):
        line = line.rstrip("\n").rstrip("\r")
        if not line.strip():
            continue
        parts = line.split("\t")
        assert len(parts) == 3 and parts[2].strip(), f"{os.path.basename(f)}: {line[:80]}"
        key, which, text = parts
        assert key not in fixes, f"{key} twice"
        fixes[key] = text.strip()
        for p in which.split(","):
            points[p.strip()] += 1
done = set()
for f in sorted(glob.glob(os.path.join(here, lang, "out_*.tsv"))):
    lines = open(f, encoding="utf-8").read().split("\n")
    for i, l in enumerate(lines):
        key = l.split("\t", 1)[0]
        if key in fixes:
            lines[i] = f"{key}\t{fixes[key]}"
            done.add(key)
    open(f, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
unknown = sorted(set(fixes) - done)
assert not unknown, f"unknown keys: {unknown[:10]}"
print(f"{len(fixes)} lines changed; by point: {dict(sorted(points.items()))}")
