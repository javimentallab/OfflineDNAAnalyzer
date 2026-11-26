"""Harvard PGP: download the chip files (and, for the pairs, the Complete Genomics var file) of
the participants chosen from `candidates.tsv` (written by pgp_list.py). Everything is CC0.

- pairs: participants with a 23andMe file and a Complete Genomics genome, survey first
  (`--pairs 15`).
- traits: participants with a chip file and the Basic Phenotypes Survey 2015 (`--traits 120`).

One chip per person: the 23andMe file with most positions covered (as GET-Evidence counted
them), else the largest chip file between 2 and 30 MB. Files go to <banco>/pgp/chips/<huid>.<ext>
and <banco>/pgp/cg/<huid>.var.tsv.bz2; lists to <banco>/pgp/pairs.tsv and traits.tsv.

Uso: python -I tools/accuracy/pgp_fetch.py <banco> [--pairs 15] [--traits 120] [--no-cg]
"""
import csv
import html
import re
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path

KEEP = "https://collections.ac2it.arvadosapi.com/c={}/_/"
GCS = "https://storage.googleapis.com/pgp-harvard-data-public/"


def arg(name, default):
    a = sys.argv
    return int(a[a.index(name) + 1]) if name in a else default


def covered(note):
    m = re.search(r"([\d,]+)\s+positions\s+covered", note)
    return int(m.group(1).replace(",", "")) if m else 0


def download(url, target, tries=3):
    if target.exists() and target.stat().st_size > 0:
        return target.stat().st_size
    tmp = target.with_suffix(target.suffix + ".part")
    for k in range(tries):
        try:
            with urllib.request.urlopen(url, timeout=600) as r, open(tmp, "wb") as w:
                while True:
                    b = r.read(1 << 20)
                    if not b:
                        break
                    w.write(b)
            tmp.replace(target)
            return target.stat().st_size
        except Exception as e:  # noqa: BLE001 - retry any network error
            print("  reintento", k + 1, url, e)
            time.sleep(5)
    raise RuntimeError("no baja " + url)


def files_in(pdh):
    base = KEEP.format(pdh.replace("+", "-"))
    page = urllib.request.urlopen(base, timeout=120).read().decode("utf-8", "replace")
    return base, [html.unescape(h)[2:] for h in re.findall(r'class="item" href="([^"]+)"', page)]


def main(bench):
    pgp = Path(bench) / "pgp"
    rows = list(csv.DictReader(open(pgp / "candidates.tsv", encoding="utf-8"), delimiter="\t"))
    best = {}
    for r in rows:
        size = int(r["bytes"] or 0)
        if not 2_000_000 <= size <= 30_000_000:
            continue
        key = (r["chip_type"] == "23andMe", covered(r["note"]), size)
        if r["huid"] not in best or key > best[r["huid"]][0]:
            best[r["huid"]] = (key, r)
    chosen = {h: v[1] for h, v in best.items()}
    order = lambda r: (-int(r["survey"]), -covered(r["note"]), r["huid"])  # noqa: E731
    pairs = sorted((r for r in chosen.values() if r["cg_var"] and r["chip_type"] == "23andMe"), key=order)[: arg("--pairs", 15)]
    pair_ids = {r["huid"] for r in pairs}
    traits = [r for r in sorted(chosen.values(), key=order) if r["survey"] == "1"]
    traits = [r for r in traits if r["huid"] in pair_ids] + [r for r in traits if r["huid"] not in pair_ids]
    traits = traits[: arg("--traits", 120)]
    (pgp / "chips").mkdir(exist_ok=True)
    (pgp / "cg").mkdir(exist_ok=True)
    total = 0
    lists = {"pairs": [], "traits": []}
    for kind, group in (("pairs", pairs), ("traits", traits)):
        for r in group:
            hu = r["huid"]
            base, names = files_in(r["pdh"])
            if not names:
                print("sin fichero", hu)
                continue
            name = names[0]
            ext = name.split(".", 1)[1] if "." in name else "txt"
            target = pgp / "chips" / f"{hu}.{ext.lower()}"
            total += download(base + urllib.parse.quote(name), target)
            line = [hu, str(target), r["chip_type"], r["note"]]
            if kind == "pairs" and "--no-cg" not in sys.argv:
                var = r["cg_var"].split(";")[0]
                cg = pgp / "cg" / f"{hu}.var.tsv.bz2"
                total += download(GCS + var, cg)
                line.append(str(cg))
            lists[kind].append(line)
            print(kind, hu, r["chip_type"], covered(r["note"]), f"{total / 1e9:.2f} GB")
    for kind, ls in lists.items():
        (pgp / f"{kind}.tsv").write_text("".join("\t".join(x) + "\n" for x in ls), encoding="utf-8")
    print("bajado", f"{total / 1e9:.2f} GB")


if __name__ == "__main__":
    main(sys.argv[1])
