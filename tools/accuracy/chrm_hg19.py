"""Ficheros de prueba en GRCh37 con la mitocondria del `chrM` de hg19 (UCSC): la secuencia Yoruba
NC_001807, de 16.571 bases, la que traen los BAM, CRAM y VCF alineados con hg19. En el banco no hay
ninguno así; se escriben a partir de los del banco (`files/`), que la numeran en la rCRS:

- `files_chrm_hg19/<persona>.vcf37hg19.vcf`: su VCF GRCh37 con la mitocondria llamada `chrM`, con
  `##contig=<ID=chrM,length=16571>` en la cabecera y cada posición pasada a la numeración Yoruba
  (la misma base de referencia: la de la persona no cambia).
- `files_chrm_hg19/<persona>.23andmehg19.txt`: su 23andMe de build 37 con la mitocondria pasada a
  la numeración Yoruba y nada en la cabecera que lo diga (el programa solo lo puede saber por lo
  leído).

Las posiciones de la rCRS sin pareja en la secuencia Yoruba (las dos tiras de C, 303-316 y
16183-16193, y 3107) se quitan. Escribe también `files_chrm_hg19/lista.tsv` para
`dna-testbench accuracy files --list ... --out formats_hdt`: así salen en la tabla de formatos
(`resumen_salud.py`) frente a su 23andMe.

Uso: python -I tools/accuracy/chrm_hg19.py <banco>
     python -I tools/accuracy/chrm_hg19.py <banco> compare <carpeta de accuracy con los informes de hg19>

`compare` pone cada fichero con el `chrM` de hg19 frente al mismo con la rCRS de la carpeta
`formats_hdt` de al lado (`vcf37hg19` frente a `vcf37`, `23andmehg19` frente a `23andme`):
hallazgos de Salud, genes de Fármacos, MT-RNR1, rasgos y haplogrupo mitocondrial (este frente a
`out/`, de `dna-testbench run`; la de al lado si la hay). Con `formats_hdt`, lo de ahora; con
`antes-arreglo-chrm-hg19/formats_hg19`, lo del programa de antes.
"""
import json
import sys
from pathlib import Path


def rcrs_to_yoruba(r):
    """La de `dna_core::mt::rcrs_to_yoruba`."""
    if 1 <= r <= 302:
        return r
    if 317 <= r <= 3106:
        return r + 2
    if 3108 <= r <= 16182:
        return r + 1
    if 16194 <= r <= 16569:
        return r + 2
    return None


def vcf(src, dst):
    out = []
    moved = dropped = 0
    for line in open(src, encoding="utf-8"):
        if line.startswith("##contig=<ID=MT,"):
            out.append("##contig=<ID=chrM,length=16571>\n")
            continue
        if line.startswith("MT\t"):
            c = line.split("\t")
            y = rcrs_to_yoruba(int(c[1]))
            if y is None:
                dropped += 1
                continue
            c[0], c[1] = "chrM", str(y)
            moved += 1
            out.append("\t".join(c))
            continue
        out.append(line)
    dst.write_text("".join(out), encoding="utf-8", newline="\n")
    return moved, dropped


def chip(src, dst):
    out = []
    moved = dropped = 0
    for line in open(src, encoding="utf-8"):
        c = line.rstrip("\n").split("\t")
        if not line.startswith("#") and len(c) >= 4 and c[1] == "MT":
            y = rcrs_to_yoruba(int(c[2]))
            if y is None:
                dropped += 1
                continue
            c[2] = str(y)
            moved += 1
            out.append("\t".join(c) + "\n")
            continue
        out.append(line)
    dst.write_text("".join(out), encoding="utf-8", newline="\n")
    return moved, dropped


def main(bench):
    b = Path(bench)
    src, dst = b / "files", b / "files_chrm_hg19"
    dst.mkdir(exist_ok=True)
    lista = []
    for f in sorted(src.glob("*.vcf37.vcf")):
        person = f.name.split(".")[0]
        v = dst / f"{person}.vcf37hg19.vcf"
        t = dst / f"{person}.23andmehg19.txt"
        mv = vcf(f, v)
        mc = chip(src / f"{person}.23andme.txt", t)
        lista.append(f"{person}.vcf37hg19\t{v.as_posix()}\n")
        lista.append(f"{person}.23andmehg19\t{t.as_posix()}\n")
        print(person, "VCF", *mv, "23andMe", *mc)
    (dst / "lista.tsv").write_text("".join(lista), encoding="utf-8")


def report(path):
    if not path.exists():
        return None
    d = json.load(open(path, encoding="utf-8"))
    return {s["section"]: s.get("report") for s in d.get("sections", [])}


def compare(bench, sub):
    b = Path(bench)
    # Los de la rCRS, de la misma medida: la carpeta de al lado (`antes-…/formats_hdt` y
    # `antes-…/out` para lo de antes).
    hg = b / "accuracy" / sub
    ref = hg.parent / "formats_hdt"
    out = hg.parent / "out" if (hg.parent / "out").exists() else b / "out"
    tot = {}
    for fmt, base in (("vcf37hg19", "vcf37"), ("23andmehg19", "23andme")):
        t = tot.setdefault(fmt, {"personas": 0, "salud_iguales": 0, "salud": 0, "salud_de_mas": 0, "salud_otro_nivel": 0,
                                 "farmacos_iguales": 0, "farmacos": 0, "rasgos_iguales": 0, "rasgos": 0, "mt_haplo_iguales": 0, "mt_haplo": 0})
        for f in sorted(hg.glob(f"*.{fmt}.json")):
            person = f.name.split(".")[0]
            a, r, o = report(f), report(ref / f"{person}.{base}.json"), report(out / f"{person}.{base}.json")
            if not a or not r:
                continue
            t["personas"] += 1
            fa = {(x.get("variation_id") or x.get("rsid"), x["alternate"]): x["reliability"] for x in r["health"]["findings"]}
            fb = {(x.get("variation_id") or x.get("rsid"), x["alternate"]): x["reliability"] for x in a["health"]["findings"]}
            t["salud"] += len(fa)
            t["salud_iguales"] += len(fa.keys() & fb.keys())
            t["salud_de_mas"] += len(fb.keys() - fa.keys())
            t["salud_otro_nivel"] += sum(fa[k] != fb[k] for k in fa.keys() & fb.keys())
            ca = {x["gene"]: (x["diplotype"], x["phenotype"], x["reliability"]) for x in r["drugs"]["cpic"]["calls"]}
            cb = {x["gene"]: (x["diplotype"], x["phenotype"], x["reliability"]) for x in a["drugs"]["cpic"]["calls"]}
            t["farmacos"] += len(ca)
            t["farmacos_iguales"] += sum(ca[g] == cb.get(g) for g in ca)
            mt = lambda rep: next((x for x in rep["drugs"]["cpic"]["calls"] if x["gene"] == "MT-RNR1"), {})
            ma, mb = mt(r), mt(a)
            print(f"{person} {fmt}: MT-RNR1 {mb.get('diplotype')} {mb.get('reliability')} ({mb.get('positions_read')}/{mb.get('positions_total')}, notas {mb.get('notes')})"
                  f" | con la rCRS {ma.get('diplotype')} {ma.get('reliability')} ({ma.get('positions_read')}/{ma.get('positions_total')})")
            ta = {x["id"]: x["copies"] for x in r["traits"]["traits"]}
            tb = {x["id"]: x["copies"] for x in a["traits"]["traits"]}
            t["rasgos"] += len(ta)
            t["rasgos_iguales"] += sum(ta[k] == tb.get(k) for k in ta)
            if o and o.get("haplogroups") and a.get("haplogroups"):
                ha, hb = o["haplogroups"]["mt"], a["haplogroups"]["mt"]
                t["mt_haplo"] += 1
                same = (ha["haplogroup"], ha["reliability"], ha["positions_read"]) == (hb["haplogroup"], hb["reliability"], hb["positions_read"])
                t["mt_haplo_iguales"] += same
                if not same:
                    print(f"  haplogrupo mt {hb['haplogroup']} {hb['reliability']} ({hb['positions_read']}) | con la rCRS {ha['haplogroup']} {ha['reliability']} ({ha['positions_read']})")
    for fmt, t in tot.items():
        print(fmt, json.dumps(t, ensure_ascii=False))


if __name__ == "__main__":
    if len(sys.argv) > 3 and sys.argv[2] == "compare":
        compare(sys.argv[1], sys.argv[3])
    else:
        main(sys.argv[1])
