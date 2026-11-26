"""VCF de GIAB recortados a las regiones fiables que comparten todas las personas dadas.

Un VCF de GIAB solo lista las variantes dentro de las regiones fiables de esa persona, y cada persona tiene
las suyas: fuera, su VCF no dice nada, pero no porque sea la referencia. Un genoma entero de una empresa
llama en todo lo que se puede leer, y lo que no se puede leer suele ser lo mismo en todo el mundo. Para
medir como con esos ficheros, cada VCF se recorta a la intersección de las regiones de todos.

    python -I tools/accuracy/giab_common_bed.py <carpeta giab> HG002 HG003 HG004

Escribe `<muestra>_comun.vcf.gz` en la misma carpeta (fuera del git).
"""

import bisect
import gzip
import os
import sys

G = sys.argv[1]
names = sys.argv[2:]


def bed(name):
    b = {}
    with open(f"{G}/{name}_GRCh37_1_22_v4.2.1_benchmark_noinconsistent.bed", encoding="utf-8") as f:
        for line in f:
            c, s, e = line.split()[:3]
            b.setdefault(c, []).append((int(s), int(e)))
    for c in b:
        b[c].sort()
    return b


def intersect(x, y):
    out = {}
    for c in set(x) & set(y):
        a, b = x[c], y[c]
        i = j = 0
        r = []
        while i < len(a) and j < len(b):
            s, e = max(a[i][0], b[j][0]), min(a[i][1], b[j][1])
            if s < e:
                r.append((s, e))
            if a[i][1] < b[j][1]:
                i += 1
            else:
                j += 1
        out[c] = r
    return out


common = bed(names[0])
for n in names[1:]:
    common = intersect(common, bed(n))
print("regiones comunes:", sum(e - s for v in common.values() for s, e in v) / 1e9, "Gb")


def inside(c, p):
    v = common.get(c, [])
    i = bisect.bisect_right(v, (p, 10**12)) - 1
    return i >= 0 and v[i][0] < p <= v[i][1]


for n in names:
    kept = dropped = 0
    # Se escribe aparte y se pone en su sitio al acabar: si se corta, no queda un .vcf.gz a medias.
    with gzip.open(f"{G}/{n}_GRCh37_1_22_v4.2.1_benchmark.vcf.gz", "rt") as f, gzip.open(f"{G}/{n}_comun.vcf.gz.tmp", "wt", compresslevel=3) as o:
        for line in f:
            if line[0] == "#":
                o.write(line)
                continue
            c, p = line.split("\t", 2)[:2]
            if inside(c, int(p)):
                o.write(line)
                kept += 1
            else:
                dropped += 1
    os.replace(f"{G}/{n}_comun.vcf.gz.tmp", f"{G}/{n}_comun.vcf.gz")
    print(n, "quedan", kept, "fuera", dropped)
