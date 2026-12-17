"""Build ui/src/i18n/locales/th.json from the Thai chunks and validate it against en.json.

Chunks: tools/translate/th/u_AAAA_BBBB.txt hold the translation of lines AAAA..BBBB of en.json
(same layout, without the "_one" plural lines: Thai only needs "_other").
Lines of en.json not covered by a chunk are copied in English (i18next falls back to English anyway),
so the file always has the same keys as en.json. Run again when more chunks are added.

Usage: python -I -X utf8 tools/translate/th/build_ui.py
"""
import glob
import json
import os
import re
import sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
en_path = os.path.join(root, "ui", "src", "i18n", "locales", "en.json")
out_path = os.path.join(root, "ui", "src", "i18n", "locales", "th.json")

en_text = open(en_path, encoding="utf-8", newline="").read()
en_lines = en_text.replace("\r\n", "\n").split("\n")
if en_lines and en_lines[-1] == "":
    en_lines.pop()
ONE = re.compile(r'^\s*"[^"]+_one"\s*:')

chunks = []
for f in sorted(glob.glob(os.path.join(here, "u_*.txt"))):
    m = re.match(r"u_(\d+)_(\d+)\.txt$", os.path.basename(f))
    a, b = int(m.group(1)), int(m.group(2))
    body = open(f, encoding="utf-8", newline="").read().replace("\r\n", "\n")
    lines = body.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    chunks.append((a, b, lines))
chunks.sort()
for (a1, b1, _), (a2, b2, _) in zip(chunks, chunks[1:]):
    assert b1 < a2, f"overlapping chunks {a1}-{b1} and {a2}-{b2}"

out = []
i = 1
covered = 0
ci = 0
while i <= len(en_lines):
    if ci < len(chunks) and chunks[ci][0] == i:
        a, b, lines = chunks[ci]
        out.extend(lines)
        covered += b - a + 1
        i = b + 1
        ci += 1
    else:
        line = en_lines[i - 1]
        nxt = en_lines[i] if i < len(en_lines) else ""
        m1 = re.match(r'^\s*"([^"]+)_one"\s*:', line)
        if not (m1 and re.match(r'^\s*"' + re.escape(m1.group(1)) + r'_other"\s*:', nxt)):
            out.append(line)
        i += 1

text = "\r\n".join(out) + "\r\n"
open(out_path, "w", encoding="utf-8", newline="").write(text)


def flat(d, p=""):
    r = {}
    for k, v in d.items():
        if isinstance(v, dict):
            r.update(flat(v, p + k + "."))
        else:
            r[p + k] = v
    return r


en = flat(json.loads(en_text))
th = flat(json.loads(text))
want = [k for k in en if not (k.endswith("_one") and k[:-4] + "_other" in en)]
missing = [k for k in want if k not in th]
extra = [k for k in th if k not in want]
tags = re.compile(r"\{\{[^}]+\}\}|</?\d+/?>")
bad_tags = [k for k in want if k in th and sorted(tags.findall(en[k])) != sorted(tags.findall(th[k]))]
bad_nl = [k for k in want if k in th and en[k].count("\n") != th[k].count("\n")]
empty = [k for k in th if not str(th[k]).strip()]
same = [k for k in want if k in th and th[k] == en[k]]
print(f"en keys {len(en)} (minus _one: {len(want)}); th keys {len(th)}")
print(f"lines translated: {covered} of {len(en_lines)}")
print(f"missing {len(missing)} {missing[:5]}; extra {len(extra)} {extra[:5]}")
print(f"placeholder/tag mismatches {len(bad_tags)} {bad_tags[:5]}; newline mismatches {len(bad_nl)} {bad_nl[:5]}; empty {len(empty)}")
print(f"values still identical to English (incl. names, numbers, untranslated rest): {len(same)}")
sys.exit(1 if (missing or extra or bad_tags or empty) else 0)
