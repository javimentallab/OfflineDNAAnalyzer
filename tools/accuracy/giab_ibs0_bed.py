"""Homocigotos opuestos entre dos VCF de GIAB que salen de tomar la referencia donde uno no lista nada:
cuántos caen dentro de las regiones fiables de la persona que no la lista y cuántos fuera (donde su VCF
no dice nada porque GIAB no lo da por seguro, no porque sea la referencia).

    python -I tools/accuracy/giab_ibs0_bed.py <carpeta giab> HG002 HG003
"""

import bisect
import gzip
import sys

G = sys.argv[1]


def vcf(name):
    d = {}
    with gzip.open(f"{G}/{name}_GRCh37_1_22_v4.2.1_benchmark.vcf.gz", "rt") as f:
        for line in f:
            if line[0] == "#":
                continue
            c, p, _, r, a, _, _, _, _, s = line.rstrip("\n").split("\t")[:10]
            if len(r) != 1 or any(len(x) != 1 for x in a.split(",")):
                continue
            d[(c, int(p))] = s.split(":")[0].replace("|", "/")
    return d


def bed(name):
    b = {}
    with open(f"{G}/{name}_GRCh37_1_22_v4.2.1_benchmark_noinconsistent.bed", encoding="utf-8") as f:
        for line in f:
            c, s, e = line.split()[:3]
            b.setdefault(c, []).append((int(s), int(e)))
    for c in b:
        b[c].sort()
    return b


def inside(b, c, p):
    v = b.get(c, [])
    i = bisect.bisect_right(v, (p, 10**12)) - 1
    return i >= 0 and v[i][0] < p <= v[i][1]


A, B = sys.argv[2], sys.argv[3]
va, vb, ba, bb = vcf(A), vcf(B), bed(A), bed(B)
cnt = {}
for mine, other, other_bed in [(va, vb, bb), (vb, va, ba)]:
    for k, g in mine.items():
        if g == "1/1" and k not in other:
            key = "dentro" if inside(other_bed, *k) else "fuera"
            cnt[key] = cnt.get(key, 0) + 1
print(A, B, cnt, "posiciones", len(set(va) | set(vb)))
