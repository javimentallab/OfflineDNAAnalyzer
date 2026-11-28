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
"""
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


if __name__ == "__main__":
    main(sys.argv[1])
