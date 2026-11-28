"""Filas de ClinVar con el rsid en otra posición del chip (`dna-testbench accuracy rsid-elsewhere`):
de cada sonda (rsid, posición de ClinVar), en cuántos chips sale, a qué distancia, con qué
genotipos y, en las 15 parejas del PGP, qué dice el genoma completo de la misma persona en la
posición de ClinVar y en la de la sonda.

Uso: python -I tools/accuracy/rsid_elsewhere.py <banco> <nombre>   (lee accuracy/<nombre>.tsv;
escribe accuracy/<nombre>_sondas.tsv)
"""
import csv
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cg_lookup  # noqa: E402

CHROM = {str(i): i for i in range(1, 23)} | {"X": 23, "Y": 24, "MT": 25}


def letters(a1, a2, ploidy, ref):
    al = [a1] if ploidy == 1 else [a1, a2]
    if not all(a in "ACGT" or a == "=" for a in al) or ("=" in al and not ref):
        return None
    return "".join(sorted(ref if a == "=" else a for a in al))


def main(bench, name):
    b = Path(bench)
    # Las I/D de un chip (que solo se cuentan) no hace falta mirarlas en el genoma.
    rows = [r for r in csv.DictReader(open(b / "accuracy" / f"{name}.tsv", encoding="utf-8"), delimiter="\t") if r["chip_indel"] == "0"]
    pairs = {l.split("\t")[0]: l.rstrip("\n").split("\t")[4] for l in open(b / "pgp" / "pairs.tsv", encoding="utf-8") if l.strip()}
    # Genoma completo de las parejas en las dos posiciones de cada fila.
    truth = {}
    for hu, var in pairs.items():
        mine = [r for r in rows if r["id"] == hu]
        wanted = set()
        for r in mine:
            wanted.add((CHROM[r["row_chrom"]], int(r["row_pos"])))
            if r["line_pos37"]:
                wanted.add((CHROM[r["line_chrom"]], int(r["line_pos37"])))
        got = cg_lookup.lookup(var, wanted) if wanted else {}
        # La base de referencia de las posiciones del chip, de `accuracy chip-sites` (1000 Genomes).
        sites = b / "accuracy" / "pgp_sites" / f"{hu}.sites.tsv"
        if sites.exists():
            for line in open(sites, encoding="utf-8"):
                f = line.rstrip("\n").split("\t")
                if line.startswith("#") or not f[2] or not f[5]:
                    continue
                k = (int(f[0]), int(f[2]))
                if k in got and not got[k][4]:
                    got[k] = got[k][:4] + (f[5],)
        truth[hu] = got
        print(hu, len(mine), "filas", len(got), "posiciones del genoma", flush=True)
    by = defaultdict(list)
    for r in rows:
        by[(r["rsid"], r["row_chrom"], r["row_pos"], r["ref"], r["alt"])].append(r)
    out = []
    for (rs, c, p, ref, alt), rs_rows in by.items():
        r0 = rs_rows[0]
        diffs = Counter(r["diff"] for r in rs_rows)
        builds = Counter(r["build"] for r in rs_rows)
        gts = Counter("".join(sorted(r["genotype"])) for r in rs_rows)
        copies = Counter(r["copies"] for r in rs_rows)
        # Genoma: [igual en ClinVar, distinto en ClinVar, igual en la sonda, distinto en la sonda, sin leer]
        t = Counter()
        for r in rs_rows:
            got = truth.get(r["id"])
            if got is None:
                continue
            gt = "".join(sorted(r["genotype"]))
            if not all(x in "ACGT" for x in gt):
                t["chip_sin_bases"] += 1
                continue
            at_cv = got.get((CHROM[c], int(p)))
            at_probe = got.get((CHROM[r["line_chrom"]], int(r["line_pos37"]))) if r["line_pos37"] else None
            cv = letters(at_cv[0], at_cv[1], at_cv[3], at_cv[4] or (ref if len(ref) == 1 else "")) if at_cv and not at_cv[2] else None
            pr = letters(at_probe[0], at_probe[1], at_probe[3], at_probe[4]) if at_probe and not at_probe[2] else None
            if len(gt) == 1 and cv and len(cv) == 2 and cv[0] == cv[1]:
                cv = cv[0]
            t["pares"] += 1
            t["cv_" + ("sin" if cv is None else "igual" if cv == gt else "distinto")] += 1
            t["sonda_" + ("sin" if pr is None else "igual" if pr == gt else "distinto")] += 1
        out.append({
            "rsid": rs, "chrom": c, "pos": p, "ref": ref, "alt": alt, "genes": r0["genes"], "sig": r0["sig"], "stars": r0["stars"], "af": r0["af"],
            "files": len(rs_rows), "builds": " ".join(f"{k}:{v}" for k, v in sorted(builds.items())),
            "diff": " ".join(f"{k}:{v}" for k, v in diffs.most_common()), "chip_indel": r0["chip_indel"],
            "taken_now": " ".join(f"{k}:{v}" for k, v in Counter(r["taken_now"] for r in rs_rows).items()),
            "genotypes": " ".join(f"{k}:{v}" for k, v in gts.most_common()), "copies": " ".join(f"{k}:{v}" for k, v in copies.most_common()),
            "pgp": " ".join(f"{k}:{v}" for k, v in sorted(t.items())),
        })
    out.sort(key=lambda x: (x["chip_indel"], x["chrom"], int(x["pos"])))
    dest = b / "accuracy" / f"{name}_sondas.tsv"
    with open(dest, "w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(out[0].keys()), delimiter="\t")
        w.writeheader()
        w.writerows(out)
    print(dest, len(out), "sondas")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
