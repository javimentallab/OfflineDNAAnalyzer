"""Harvard PGP: baja los ficheros de chip (y, en las parejas, el fichero var de Complete Genomics)
de los participantes elegidos de `candidates.tsv` (lo escribe pgp_list.py). Todo es CC0.

- parejas: participantes con un fichero de 23andMe y un genoma de Complete Genomics, primero los
  de la encuesta (`--pairs 15`).
- rasgos: participantes con un fichero de chip y la encuesta Basic Phenotypes 2015 (`--traits 120`).

Un chip por persona: el fichero de 23andMe con más posiciones cubiertas (según las contaba
GET-Evidence) y, si no hay, el fichero de chip más grande de entre 2 y 30 MB. Los ficheros van a
<banco>/pgp/chips/<huid>.<ext> y <banco>/pgp/cg/<huid>.var.tsv.bz2; las listas, a
<banco>/pgp/pairs.tsv y traits.tsv.

Uso: python -I tools/accuracy/pgp_fetch.py <banco> [--pairs 15] [--traits 120] [--no-cg]
"""
import csv
import html
import re
import sys
import time
from concurrent.futures import ThreadPoolExecutor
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
        except Exception as e:  # noqa: BLE001 - reintenta ante cualquier error de red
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
    jobs = arg("--jobs", 1)

    def fetch(kind, r):
        hu = r["huid"]
        base, names = files_in(r["pdh"])
        if not names:
            print("sin fichero", hu, flush=True)
            return None, 0
        name = names[0]
        ext = name.split(".", 1)[1] if "." in name else "txt"
        target = pgp / "chips" / f"{hu}.{ext.lower()}"
        # La página ya da algunos nombres con escapes (`%5B`): se quitan antes de volver a ponerlos.
        try:
            size = download(base + urllib.parse.quote(urllib.parse.unquote(name)), target)
        except RuntimeError as e:
            print("no se pudo bajar", hu, e, flush=True)
            return None, 0
        line = [hu, str(target), r["chip_type"], r["note"]]
        if kind == "pairs" and "--no-cg" not in sys.argv:
            var = r["cg_var"].split(";")[0]
            cg = pgp / "cg" / f"{hu}.var.tsv.bz2"
            size += download(GCS + var, cg)
            line.append(str(cg))
        print(kind, hu, r["chip_type"], covered(r["note"]), f"{size / 1e6:.0f} MB", flush=True)
        return line, size

    total = 0
    # Varias descargas a la vez (`--jobs`): el servidor de Arvados da poco por conexión. Cada
    # lista se escribe en cuanto acaba su grupo, en el orden de elección.
    for kind, group in (("pairs", pairs), ("traits", traits)):
        with ThreadPoolExecutor(jobs) as ex:
            done = list(ex.map(lambda r: fetch(kind, r), group))
        total += sum(s for _, s in done)
        lines = [x for x, _ in done if x]
        (pgp / f"{kind}.tsv").write_text("".join("\t".join(x) + "\n" for x in lines), encoding="utf-8")
    print("bajado", f"{total / 1e9:.2f} GB")


if __name__ == "__main__":
    main(sys.argv[1])
