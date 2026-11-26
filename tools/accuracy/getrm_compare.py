"""Fármacos against GeT-RM: for every GeT-RM sample in 1000 Genomes and every gene that both
the section and the GeT-RM table give, the diplotype and the phenotype the section shows (with
its level) against the consensus diplotype (and the phenotype CPIC gives to it).

Truth: CDC GeT-RM consolidated PGx table, V4 of 22-jan-2025 (Pratt 2010, 2016, 2021, 2022;
Gaedigk 2019, 2022, 2023, 2024). Alleles in parentheses were confirmed by one assay only; they
are kept and the case is marked. "X or Y" is ambiguous and only counts when every option gives
the same phenotype.

Uso: python -I tools/accuracy/getrm_compare.py <banco>
Escribe accuracy/getrm_compare.jsonl (una línea por muestra, gen y juego de posiciones).
"""
import csv
import json
import os
import re
import sys
from collections import Counter
from pathlib import Path

TABLE = "Consolidated_PGx-HLA_table_1-22-25-V4.PGx_HLA_Genotypes.tsv"
GENES = ["CYP2B6", "CYP2C19", "CYP2C9", "CYP2D6", "CYP3A5", "DPYD", "NAT2", "NUDT15", "SLCO1B1", "TPMT", "UGT1A1"]
# Old names in the GeT-RM table and the CPIC name now (PharmVar). SLCO1B1*1B (c.388A>G alone) is
# *37; *1A is *1. UGT1A1*60 (promoter c.-3279T>G) is not a CPIC allele: it counts as *1, and
# "*28 + *60" as *28. CYP2C19 and the rest keep their names.
ALIAS = {
    "SLCO1B1": {"*1A": "*1", "*1B": "*37"},
    "UGT1A1": {"*60": "*1", "*28+*60": "*28", "*36+*60": "*36", "*37+*60": "*37"},
}
# NAT2 (old nomenclature of the table): rapid groups.
NAT2_RAPID = {"*4", "*11", "*12", "*13"}
NAT2_SLOW = {"*5", "*6", "*7", "*10", "*14", "*17", "*19"}


def norm_allele(gene, a):
    a = a.strip().replace(" ", "")
    confirmed = "(" not in a
    a = a.replace("(", "").replace(")", "")
    a = ALIAS.get(gene, {}).get(a, a)
    if gene == "NAT2":
        a = re.sub(r"(\*\d+)[A-Z]$", r"\1", a)
    return a, confirmed


def parse_truth(gene, text):
    """List of options, each a sorted pair of alleles; and whether all alleles are confirmed."""
    text = text.strip()
    if not text or "undefined" in text:
        return None, True
    options, confirmed = [], True
    for opt in re.split(r"\s+or\s+", text):
        parts = opt.split("/")
        if len(parts) != 2:
            return None, True
        pair = []
        for p in parts:
            a, ok = norm_allele(gene, p)
            confirmed &= ok
            pair.append(a)
        options.append(tuple(sorted(pair)))
    return options, confirmed


class Cpic:
    def __init__(self, path):
        t = json.load(open(path, encoding="utf-8"))
        self.version = t["version"]
        self.method = {g["symbol"]: g.get("lookupmethod") for g in t["gene"]}
        self.allele = {(a["genesymbol"], a["name"]): (a.get("clinicalfunctionalstatus") or "", a.get("activityvalue")) for a in t["allele"]}
        self.results = {r["id"]: r for r in t["gene_result"]}
        self.lookups = t["gene_result_lookup"]

    def phenotype(self, gene, pair):
        act = self.method.get(gene) == "ACTIVITY_SCORE"
        key = Counter()
        for a in pair:
            f = self.allele.get((gene, a))
            if f is None:
                return None
            k = (f[1] or "n/a") if act else f[0]
            key[k] += 1
        for lk in self.lookups:
            r = self.results.get(lk.get("phenotypeid"))
            if r and r["genesymbol"] == gene and dict(lk["lookupkey"]) == dict(key):
                return r["result"]
        return None


def dpyd_truth(text, cpic):
    """DPYD: the variants of the table (HGVS or *names) to CPIC's activity score. With '/' the
    two copies are known; with 'het' lists they are not, and the two worst variants are taken on
    different copies (CPIC's rule for unphased decreased-function variants)."""
    t = text.strip()
    if not t or "deletion" in t:
        return None
    by_hgvs = {}
    for (g, name), (func, act) in cpic.allele.items():
        if g == "DPYD" and act not in (None, "n/a"):
            for m in re.findall(r"c\.[0-9+\-_]+[A-Za-z>]+[A-Z]?", name):
                by_hgvs[m] = float(act)
            for m in re.findall(r"\*(\d+[A-B]?)", name):
                by_hgvs["*" + m] = float(act)
    star = {"*9": "*9A", "*1": None}

    def value(v):
        v = v.strip().replace(" het", "").strip("() ")
        if v in ("", "no variants detected", "no variant detected") or v == "*1":
            return 1.0
        v = star.get(v, v)
        return by_hgvs.get(v)

    if "/" in t:
        hap = []
        for side in t.split("/"):
            vals = [value(x) for x in re.split(r",\s*", side) if x.strip()]
            if any(x is None for x in vals):
                return None
            hap.append(min(vals) if vals else 1.0)
        return sum(hap)
    vals = [value(x) for x in re.split(r",\s*", t) if x.strip()]
    if any(x is None for x in vals):
        return None
    vals = sorted(vals)[:2] + [1.0, 1.0]
    return vals[0] + vals[1]


def dpyd_pheno(score):
    if score is None:
        return None
    return "Normal Metabolizer" if score >= 2 else "Intermediate Metabolizer" if score >= 1 else "Poor Metabolizer"


def nat2_pheno(pair):
    rapid = sum(a in NAT2_RAPID for a in pair)
    if any(a not in NAT2_RAPID | NAT2_SLOW for a in pair):
        return None
    return ["Poor Metabolizer", "Intermediate Metabolizer", "Rapid Metabolizer"][rapid]


def program_pair(gene, diplotype):
    if not diplotype:
        return None
    parts = diplotype.split("/")
    if gene == "NAT2":
        parts = [re.sub(r"(\*\d+)[A-Z]$", r"\1", p) for p in parts]
    return tuple(sorted(p.strip() for p in parts))


def main(bench):
    b = Path(bench)
    cpic = Cpic(b / "accuracy" / "cpic_tables.json")
    rows = list(csv.reader(open(b / "getrm" / TABLE, encoding="utf-8"), delimiter="\t"))
    head = rows[0]
    col = {g: next(i for i, h in enumerate(head) if h.startswith(g) and "Reference" not in h) for g in GENES}
    vk = next(i for i, h in enumerate(head) if h.startswith("VKORC1") and "rs9923231" in h)
    truth = {r[1].strip(): r for r in rows[1:] if len(r) > 1 and r[1].strip()}
    # Se escribe aparte y se pone en su sitio al acabar: si se corta, el fichero de antes queda entero.
    dest = b / "accuracy" / "getrm_compare.jsonl"
    out = open(str(dest) + ".tmp", "w", encoding="utf-8")
    for kind in ("chip", "full"):
        d = b / "accuracy" / f"getrm_{kind}"
        for f in sorted(d.glob("*.json")):
            rep = json.load(open(f, encoding="utf-8"))
            sample = rep["id"]
            r = truth.get(sample)
            sec = next((s for s in rep.get("sections", []) if s["section"] == "drugs"), None)
            if not r or not sec or not sec.get("report"):
                continue
            calls = {c["gene"]: c for c in sec["report"]["cpic"]["calls"]}
            for gene in GENES:
                text = r[col[gene]].strip() if len(r) > col[gene] else ""
                if not text:
                    continue
                c = calls.get(gene)
                rec = {"case": f"{sample}:{kind}:{gene}", "sample": sample, "positions": kind, "gene": gene, "truth": text}
                if gene == "DPYD":
                    score = dpyd_truth(text, cpic)
                    rec["truth_pheno"] = dpyd_pheno(score)
                    rec["truth_score"] = score
                    rec["truth_pair"] = None
                else:
                    options, confirmed = parse_truth(gene, text)
                    rec["confirmed"] = confirmed
                    if options:
                        phs = {nat2_pheno(o) if gene == "NAT2" else cpic.phenotype(gene, o) for o in options}
                        rec["truth_pair"] = ["/".join(o) for o in options]
                        rec["truth_pheno"] = phs.pop() if len(phs) == 1 else None
                    else:
                        rec["truth_pair"], rec["truth_pheno"] = None, None
                if c:
                    rec.update({"diplotype": c["diplotype"], "phenotype": c["phenotype"], "activity": c.get("activity_score"), "level": c["reliability"], "notes": c["notes"], "read": c["positions_read"], "total": c["positions_total"], "missing": c.get("missing", []), "alternatives": c.get("alternatives", [])})
                    pp = program_pair(gene, c["diplotype"])
                    rec["pair_ok"] = None if not rec.get("truth_pair") or not pp else "/".join(pp) in rec["truth_pair"]
                    rec["pheno_ok"] = None if not rec.get("truth_pheno") or not c["phenotype"] else c["phenotype"] == rec["truth_pheno"]
                else:
                    rec.update({"diplotype": None, "phenotype": None, "level": None, "pair_ok": None, "pheno_ok": None})
                out.write(json.dumps(rec, ensure_ascii=False) + "\n")
            # VKORC1 -1639G>A (rs9923231): the genotype DPWG shows.
            vt = r[vk].strip() if len(r) > vk else ""
            if vt:
                shown = None
                for x in sec["report"].get("dpwg", {}).get("findings", []):
                    if x.get("gene") == "VKORC1":
                        shown = x.get("yours") or x.get("label")
                rec = {"case": f"{sample}:{kind}:VKORC1", "sample": sample, "positions": kind, "gene": "VKORC1", "truth": vt, "shown": shown}
                out.write(json.dumps(rec, ensure_ascii=False) + "\n")
    out.close()
    os.replace(str(dest) + ".tmp", dest)
    print("CPIC", cpic.version)


if __name__ == "__main__":
    main(sys.argv[1])
