"""Listas de ficheros de la parte 3 (Extras, Familia, imputación) en `accuracy/listas3/`.

- `pgp_kin.tsv`: parentesco del PGP; cada chip con el genoma de la misma persona en sus posiciones
  (la misma persona) y los chips de las 15 personas entre sí (sin parentesco conocido).
- `giab_kin.tsv`: el trío de GIAB (HG002 hijo, HG003 padre, HG004 madre), con los ficheros como de
  chip y con los VCF enteros, y cada uno frente a sí mismo (chip frente a VCF).
- `giab_ext.tsv`: los tres de GIAB como de chip y en VCF entero, para Extras.
- `giab_trio.tsv`: el trío de GIAB para Familia, con los ficheros como de chip, con los VCF y mezclado.
- `impute.tsv` e `impute_truth.tsv`: los chips que se imputan y su verdad (GIAB HG002-HG004 y las 15
  parejas del PGP; ninguna está en el panel de 1000 Genomes).

Uso: python -I tools/accuracy/listas_extras.py <banco>
"""
import sys
from pathlib import Path


def main(bench):
    b = Path(bench)
    d = b / "accuracy" / "listas3"
    d.mkdir(parents=True, exist_ok=True)
    pairs = [l.rstrip("\n").split("\t") for l in open(b / "pgp" / "pairs.tsv", encoding="utf-8") if l.strip()]
    wgs = dict(l.rstrip("\n").split("\t")[:2] for l in open(b / "pgp" / "wgs_at_chip.tsv", encoding="utf-8") if l.strip())
    kin = []
    for p in pairs:
        kin.append(f"{p[0]}-chip-wgs\t{p[1]}\t{wgs[p[0]]}\tsame_person")
    for i, p in enumerate(pairs):
        for q in pairs[i + 1:]:
            kin.append(f"{p[0]}-{q[0]}\t{p[1]}\t{q[1]}\tunrelated")
    (d / "pgp_kin.tsv").write_text("\n".join(kin) + "\n", encoding="utf-8")

    g = b / "giab"
    chip = {h: str(g / f"{h}.chip.txt") for h in ("HG002", "HG003", "HG004")}
    vcf = {h: str(g / f"{h}_GRCh37_1_22_v4.2.1_benchmark.vcf.gz") for h in ("HG002", "HG003", "HG004")}
    rel = [("HG002", "HG003", "parent_child"), ("HG002", "HG004", "parent_child"), ("HG003", "HG004", "spouses")]
    kin = []
    for a, c, k in rel:
        kin.append(f"{a}-{c}:chip\t{chip[a]}\t{chip[c]}\t{k}")
        kin.append(f"{a}-{c}:vcf\t{vcf[a]}\t{vcf[c]}\t{k}")
        kin.append(f"{a}-{c}:chip-vcf\t{chip[a]}\t{vcf[c]}\t{k}")
    for h in chip:
        kin.append(f"{h}:chip-vcf\t{chip[h]}\t{vcf[h]}\tsame_person")
    (d / "giab_kin.tsv").write_text("\n".join(kin) + "\n", encoding="utf-8")
    ext = [f"{h}.chip\t{chip[h]}" for h in chip] + [f"{h}.vcf\t{vcf[h]}" for h in vcf]
    (d / "giab_ext.tsv").write_text("\n".join(ext) + "\n", encoding="utf-8")
    trio = [
        f"HG002:chip\t{chip['HG002']}\t{chip['HG003']}\t{chip['HG004']}",
        f"HG002:vcf\t{vcf['HG002']}\t{vcf['HG003']}\t{vcf['HG004']}",
        f"HG002:child-vcf\t{vcf['HG002']}\t{chip['HG003']}\t{chip['HG004']}",
        f"HG002:child-chip\t{chip['HG002']}\t{vcf['HG003']}\t{vcf['HG004']}",
    ]
    (d / "giab_trio.tsv").write_text("\n".join(trio) + "\n", encoding="utf-8")

    imp, truth = [], []
    for h in chip:
        imp.append(f"{h}\t{chip[h]}")
        truth.append(f"{h}\tgiab\t{vcf[h]},{g / (h + '_GRCh37_1_22_v4.2.1_benchmark_noinconsistent.bed')}")
    for p in pairs:
        imp.append(f"{p[0]}\t{p[1]}")
        truth.append(f"{p[0]}\tpgp\t{p[4]}")
    (d / "impute.tsv").write_text("\n".join(imp) + "\n", encoding="utf-8")
    (d / "impute_truth.tsv").write_text("\n".join(truth) + "\n", encoding="utf-8")
    print("listas en", d)


if __name__ == "__main__":
    main(sys.argv[1])
