"""Parejas del PGP: el genoma completo (Complete Genomics) leído en las posiciones del chip de la
persona.

Para cada pareja de `pgp/pairs.tsv` lee `accuracy/pgp_sites/<huid>.sites.tsv` (lo que el programa
leyó del chip, con la posición GRCh37 y la referencia; `dna-testbench accuracy chip-sites`) y
escribe:

- `pgp/wgs_at_chip/<huid>.txt`: un fichero de 23andMe con las mismas líneas que el chip (mismas
  posiciones, misma versión del genoma, mismos rsid) pero con los genotipos del genoma completo
  (`--` donde el genoma no leyó la posición, la leyó con calidad baja (VQLOW), tiene allí una
  inserción o una deleción, o no se conoce la base de referencia). Pasado por los apartados, las
  diferencias con el chip son solo los errores del chip. La base de referencia es la de la tabla
  de 1000 Genomes (`ref37` de `pgp_sites`) o la que da el propio genoma en el alelo cambiado; en
  la mitocondria, que esa tabla no trae, la de la rCRS en la posición de GRCh37 (`pos37`, ya en
  la rCRS: `accuracy chip-sites`), la de la mitocondria de Complete Genomics en build 37. Así un
  `=` del genoma (la referencia) se escribe como la base, igual que en los autosomas; antes
  quedaba `--` y el genoma casi no leía MT-RNR1 (0 o 1 posición de 22). En la mitocondria, el
  genotipo es siempre de una letra, como en el chip, también donde el chip no leyó (antes, `AA`).
  En el X y el Y, donde el chip no leyó, tantas letras como alelos da el genoma (Complete Genomics
  da una sola copia en el X de un hombre fuera de las regiones pseudoautosómicas y en su Y, y dos
  en esas regiones y en el X de una mujer), como las escribe el chip donde lee (antes, `AA`).
- `accuracy/pgp_concordance.jsonl`: chip frente a genoma en cada posición que leen los dos. El chip
  dando la otra hebra cuenta como igual donde no se conoce la referencia y en la mitocondria
  (`other_strand_mt`), como lo leen los apartados.

Uso: python -I tools/accuracy/pgp_wgs_at_chip.py <banco> [--jobs 4]
"""
import json
import os
import sys
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cg_lookup  # noqa: E402

CHROM_NAME = {23: "X", 24: "Y", 25: "MT"}
COMP = {"A": "T", "C": "G", "G": "C", "T": "A"}
# La rCRS (NC_012920.1, la mitocondria de GRCh37 y de GRCh38), la misma que usa el programa.
RCRS = (Path(__file__).resolve().parents[2] / "crates" / "dna-core" / "src" / "rcrs.txt").read_text(encoding="ascii").strip()


def rcrs_base(pos):
    """Base de la rCRS en una posición (base 1), o vacía fuera de ella o donde es `N` (3107)."""
    b = RCRS[pos - 1] if 1 <= pos <= len(RCRS) else ""
    return b if b in "ACGT" else ""


def other_strand_mt(c, rf, truth):
    """Si en la mitocondria el chip puede estar dando la otra hebra donde da el complemento del
    genoma. 23andMe da en la otra hebra parte de la mitocondria (unas pocas posiciones fijas;
    en los autosomas, la hebra de la referencia), y el programa lo tiene en cuenta en todos los
    apartados (Haplogrupos, `MtTree::resolve_strand`; Salud y Fármacos, la otra hebra del
    alelo). La misma regla que Haplogrupos: el complemento del genoma solo es la otra hebra si
    la referencia y el genoma no son una pareja complementaria (A/T, C/G), donde el chip leyendo
    la referencia en su hebra y el chip dando la otra hebra no se distinguen; ahí queda como
    distinto."""
    return c == 25 and all(COMP.get(t) != rf for t in truth)


def one(args):
    bench, hu, var = args
    b = Path(bench)
    sites = []
    for line in open(b / "accuracy" / "pgp_sites" / f"{hu}.sites.tsv", encoding="utf-8"):
        if line.startswith("#"):
            continue
        c, pos, p37, rs, gt, rf = line.rstrip("\n").split("\t")
        c, p37 = int(c), int(p37) if p37 else None
        # La mitocondria: la tabla de 1000 Genomes no da su referencia; la de la rCRS.
        if c == 25 and not rf and p37:
            rf = rcrs_base(p37)
        sites.append((c, int(pos), p37, rs, gt, rf))
    wanted = {(c, p37) for c, _, p37, _, _, _ in sites if p37}
    wgs = cg_lookup.lookup(var, wanted)
    out = []
    raw = ["#chrom\tpos37\ta1\ta2\tvqlow\tref\n"]
    conc = Counter()
    for k, (c, pos, p37, rs, gt, rf) in enumerate(sites):
        w = wgs.get((c, p37)) if p37 else None
        letters = None
        if w:
            a1, a2, low, ploidy, refbase = w
            raw.append(f"{c}\t{p37}\t{a1}\t{a2}\t{int(low)}\t{rf or refbase}\n")
            # La base de referencia: la de la tabla de 1000 Genomes o, si no la tiene, la que da
            # el propio genoma en el alelo cambiado.
            rf = rf or refbase
            al = [a1] if ploidy == 1 else [a1, a2]
            # Una llamada VQLOW (calidad baja según Complete Genomics) no es verdad: sin lectura.
            if low:
                conc["genoma_vqlow"] += 1
            elif all(a in "ACGT" or a == "=" for a in al) and (rf or "=" not in al):
                letters = "".join(rf if a == "=" else a for a in al)
                if c == 25:
                    # La mitocondria, siempre una letra, como la da el chip: también donde el chip
                    # no leyó (`--`, de dos), que antes daba `AA`.
                    if len(letters) == 2 and letters[0] == letters[1]:
                        letters = letters[0]
                else:
                    # Con dos letras, como el chip; salvo en el X y el Y donde el chip no leyó (`--`,
                    # de dos), que quedan con los alelos del genoma, como los da el chip donde lee: una
                    # letra en un hombre (una sola copia) y dos en las regiones pseudoautosómicas
                    # (dos copias) y en el X de una mujer. Antes salía la base doblada (`AA`).
                    if len(gt) == 2 and len(letters) == 1 and not (c in (23, 24) and gt == "--"):
                        letters = letters * 2
                    if len(gt) == 1 and len(letters) == 2 and letters[0] == letters[1]:
                        letters = letters[0]
        ident = f"rs{rs}" if rs else f"i9{k:07d}"
        out.append(f"{ident}\t{CHROM_NAME.get(c, str(c))}\t{pos}\t{letters or '--'}")
        # Concordancia donde los dos leen un genotipo simple.
        if gt in ("--", "") or not all(x in "ACGT" for x in gt):
            conc["chip_sin_lectura"] += 1
            continue
        if not letters:
            conc["genoma_sin_lectura"] += 1
            continue
        chip = "".join(sorted(gt))
        truth = "".join(sorted(letters))
        # El tipo, del genoma (antes de tomar la otra hebra del chip por igual).
        kind = "hom_ref" if rf and set(truth) == {rf} else "otro"
        if chip != truth and "".join(sorted(COMP[x] for x in gt)) == truth and (not rf or other_strand_mt(c, rf, truth)):
            truth = chip  # la otra hebra: sin la referencia, o en la mitocondria
        conc["ambos"] += 1
        conc["ambos_" + kind] += 1
        if chip != truth:
            conc["distintos"] += 1
            conc["distintos_" + kind] += 1
            # Un error de aspecto raro: el chip muestra el alelo que no es de referencia donde el genoma
            # es referencia/referencia.
            if kind == "hom_ref":
                conc["falso_alelo_raro"] += 1
    # La línea de la versión va primero: el lector se queda con la primera que encuentra en la cabecera.
    b36 = sum(s[2] != s[1] for s in sites[:2000] if s[2]) > 1000
    head = "# We are using reference human assembly build " + ("36" if b36 else "37") + "\n"
    head += "# This data file generated by 23andMe at: (whole genome of the same person read at the chip positions)\n"
    head += "# OfflineDNAAnalyzer test bench: Harvard PGP Complete Genomics genome at the positions of the same person's 23andMe file.\n"
    head += "# rsid\tchromosome\tposition\tgenotype\n"
    (b / "pgp" / "wgs_at_chip").mkdir(exist_ok=True)
    (b / "pgp" / "wgs_at_chip" / f"{hu}.txt").write_text(head + "\n".join(out) + "\n", encoding="ascii")
    # Los alelos tal como los da el genoma (`=`: la referencia), para mirar los hallazgos del chip.
    (b / "pgp" / "wgs_at_chip" / f"{hu}.raw.tsv").write_text("".join(raw), encoding="ascii")
    return {"case": hu, "huid": hu, **conc}


def main(bench):
    b = Path(bench)
    jobs = int(sys.argv[sys.argv.index("--jobs") + 1]) if "--jobs" in sys.argv else 4
    pairs = [l.rstrip("\n").split("\t") for l in open(b / "pgp" / "pairs.tsv", encoding="utf-8") if l.strip()]
    tasks = [(bench, p[0], p[4]) for p in pairs if len(p) > 4]
    # Se escribe aparte y se pone en su sitio al acabar: si se corta, el fichero de antes queda entero.
    dest = b / "accuracy" / "pgp_concordance.jsonl"
    with ProcessPoolExecutor(jobs) as ex, open(str(dest) + ".tmp", "w", encoding="utf-8") as w:
        for r in ex.map(one, tasks):
            w.write(json.dumps(r) + "\n")
            print(r["huid"], r.get("ambos"), r.get("distintos"), r.get("falso_alelo_raro"), flush=True)
    os.replace(str(dest) + ".tmp", dest)
    (b / "pgp" / "wgs_at_chip.tsv").write_text("".join(f"{p[0]}\t{b / 'pgp' / 'wgs_at_chip' / (p[0] + '.txt')}\n" for p in pairs), encoding="utf-8")


if __name__ == "__main__":
    main(sys.argv[1])
