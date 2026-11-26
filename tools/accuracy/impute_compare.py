"""Imputación frente al genoma completo de la misma persona.

Lee lo que dedujo el programa (`dna-testbench accuracy impute`, `accuracy/<nombre>/<id>.imp.tsv.gz`) y
lo compara con la verdad:

- GIAB: el VCF de referencia v4.2.1 (GRCh37) y sus regiones fiables. Una posición del VCF con un cambio
  de una base y los mismos alelos: sus copias; dentro de las regiones y sin registro: la referencia
  (0 copias); fuera, o con una inserción o deleción que la toque: sin verdad.
- PGP: el genoma de Complete Genomics (var-*.tsv.bz2) con `cg_lookup`: `=` es la referencia; una base,
  la suya; borrado, sin leer o dentro de un cambio largo: sin verdad. Las llamadas VQLOW no cuentan.

Cada posición deducida se cuenta por nivel (el de Extras: Fiable desde el 99 %, Con dudas desde el 95 %,
Poco fiable desde el 90 %; por debajo el programa no la guarda) y por la frecuencia del alelo menos
común en las 2.504 personas del panel. Escribe `accuracy/impute_compare.jsonl` (una línea por persona) si el nombre es
`impute`, y si no `accuracy/impute_compare_<nombre>.jsonl`, para no pisar otra medida; `--out` elige otro.

Uso: python -I tools/accuracy/impute_compare.py <banco> <nombre> lista.tsv [--jobs 4] [--out fichero.jsonl]
La lista: identificador, tipo (giab o pgp), ficheros de la verdad (giab: vcf,bed; pgp: var).
"""
import bisect
import gzip
import json
import os
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cg_lookup  # noqa: E402


def band(p):
    return "good" if p >= 0.99 else "fair" if p >= 0.95 else "poor" if p >= 0.90 else "dropped"


def maf_bin(af):
    m = min(af, 1 - af)
    return "<1%" if m < 0.01 else "1-5%" if m < 0.05 else "5-20%" if m < 0.20 else "20-50%"


def read_imp(p):
    rows = []
    with gzip.open(p, "rt", encoding="ascii") as f:
        for line in f:
            if line[0] == "#":
                continue
            c, pos, rf, alt, copies, prob, af = line.rstrip("\n").split("\t")
            rows.append((int(c), int(pos), rf, alt, int(copies), float(prob), float(af)))
    return rows


def giab_truth(vcf, bed, rows):
    chroms = {r[0] for r in rows}
    beds = defaultdict(list)
    for line in open(bed, encoding="ascii"):
        c, s, e = line.split("\t")[:3]
        c = c.removeprefix("chr")
        if c.isdigit() and int(c) in chroms:
            beds[int(c)].append((int(s), int(e)))
    for v in beds.values():
        v.sort()
    starts = {c: [s for s, _ in v] for c, v in beds.items()}
    calls, blocked = {}, set()
    want = {(r[0], r[1]) for r in rows}
    with gzip.open(vcf, "rt", encoding="ascii") as f:
        for line in f:
            if line[0] == "#":
                continue
            c, pos, _id, rf, alt, _q, _flt, _info, fmt, smp = line.rstrip("\n").split("\t")[:10]
            c = c.removeprefix("chr")
            if not c.isdigit() or int(c) not in chroms:
                continue
            c, pos = int(c), int(pos)
            # Una inserción o deleción que toque la posición la deja sin verdad.
            if len(rf) > 1 or any(len(a) != 1 for a in alt.split(",")):
                for k in range(len(rf)):
                    blocked.add((c, pos + k))
                continue
            if (c, pos) not in want:
                continue
            gt = smp.split(":")[fmt.split(":").index("GT")]
            alleles = [rf] + alt.split(",")
            al = [alleles[int(a)] for a in gt.replace("|", "/").split("/") if a.isdigit()]
            calls[(c, pos)] = al

    def truth(c, pos, rf, alt):
        if (c, pos) in blocked:
            return None
        if (c, pos) in calls:
            al = calls[(c, pos)]
            if len(al) != 2 or al[0] != rf and al[0] != alt or al[1] != rf and al[1] != alt:
                return None
            return sum(a == alt for a in al)
        i = bisect.bisect_right(starts.get(c, []), pos - 1) - 1
        inside = i >= 0 and beds[c][i][0] <= pos - 1 < beds[c][i][1]
        return 0 if inside else None

    return truth


def pgp_truth(var, rows):
    got = cg_lookup.lookup(var, {(r[0], r[1]) for r in rows})

    def truth(c, pos, rf, alt):
        w = got.get((c, pos))
        if not w:
            return None
        a1, a2, low, ploidy, refbase = w
        if low or ploidy != 2 or (refbase and refbase != rf):
            return None
        n = 0
        for a in (a1, a2):
            if a == "=":
                continue
            if a == alt:
                n += 1
            else:
                return None
        return n

    return truth


def one(args):
    bench, name, ident, kind, paths = args
    b = Path(bench)
    p = b / "accuracy" / name / f"{ident}.imp.tsv.gz"
    if not p.exists():
        return None
    rows = read_imp(p)
    if kind == "giab":
        vcf, bed = paths.split(",")
        truth = giab_truth(vcf, bed, rows)
    else:
        truth = pgp_truth(paths, rows)
    # counts[nivel][frecuencia] = [posiciones, aciertos, deducidas con el alternativo, de ellas
    # bien, verdad con el alternativo, de ellas deducidas igual, sin verdad]
    counts = defaultdict(lambda: defaultdict(lambda: [0] * 7))
    for c, pos, rf, alt, copies, prob, af in rows:
        t = truth(c, pos, rf, alt)
        k = counts[band(prob)][maf_bin(af)]
        if t is None:
            k[6] += 1
            continue
        k[0] += 1
        k[1] += t == copies
        if copies > 0:
            k[2] += 1
            k[3] += t == copies
        if t > 0:
            k[4] += 1
            k[5] += t == copies
    return {"id": ident, "kind": kind, "counts": {bd: dict(v) for bd, v in counts.items()}}


def main(bench, name, lst):
    from concurrent.futures import ProcessPoolExecutor
    b = Path(bench)
    jobs = int(sys.argv[sys.argv.index("--jobs") + 1]) if "--jobs" in sys.argv else 4
    tasks = []
    for line in open(lst, encoding="utf-8"):
        if not line.strip() or line.startswith("#"):
            continue
        ident, kind, paths = line.rstrip("\n").split("\t")[:3]
        tasks.append((bench, name, ident, kind, paths))
    if "--out" in sys.argv:
        dest = Path(sys.argv[sys.argv.index("--out") + 1])
    else:
        dest = b / "accuracy" / ("impute_compare.jsonl" if name == "impute" else f"impute_compare_{name}.jsonl")
    # Se escribe aparte y se pone en su sitio al acabar: si se corta, el fichero de antes queda entero.
    with ProcessPoolExecutor(jobs) as ex, open(str(dest) + ".tmp", "w", encoding="utf-8") as out:
        for rec in ex.map(one, tasks):
            if not rec:
                continue
            out.write(json.dumps(rec) + "\n")
            out.flush()
            tot = [sum(v[i] for bd in rec["counts"].values() for v in bd.values()) for i in range(7)]
            print(rec["id"], rec["kind"], "posiciones", tot[0], "aciertos", tot[1], "sin verdad", tot[6], flush=True)
    os.replace(str(dest) + ".tmp", dest)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
