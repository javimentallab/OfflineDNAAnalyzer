"""GeT-RM: las muestras de la tabla consolidada (CDC, V4 del 22-ene-2025) que están en la fase 3 de
1000 Genomes, una por línea, para `dna-testbench accuracy getrm-files --samples`.

Uso: python -I tools/accuracy/getrm_samples.py <banco>
"""
import csv
import sys
from pathlib import Path

TABLE = "Consolidated_PGx-HLA_table_1-22-25-V4.PGx_HLA_Genotypes.tsv"


def main(bench):
    b = Path(bench)
    kg = {l.split("\t")[0] for l in (b / "kg" / "integrated_call_samples_v3.20130502.ALL.panel").read_text(encoding="utf-8").splitlines()[1:]}
    rows = list(csv.reader(open(b / "getrm" / TABLE, encoding="utf-8"), delimiter="\t"))
    ids = sorted({r[1].strip() for r in rows[1:] if len(r) > 1 and r[1].strip() in kg})
    (b / "getrm" / "samples_1000g.txt").write_text("\n".join(ids) + "\n")
    print(len(ids), "muestras en 1000 Genomes")


if __name__ == "__main__":
    main(sys.argv[1])
