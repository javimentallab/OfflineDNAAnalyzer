"""Salud, Fármacos and Rasgos: a chip report against a truth report of the same person.

Two kinds of pairs:

- `pgp`: the person's real 23andMe file against the same lines with the genotypes of the
  person's whole genome (Complete Genomics; `pgp_wgs_at_chip.py`). Same positions, same build,
  same identifiers: every difference is a chip error. For each finding of the chip:
  - real: the genome carries the allele (exact: with the same number of copies);
  - false: the genome read the position and does not carry it;
  - not covered: the genome did not read the position (or it is inside an insertion/deletion).
- `giab`: a chip-like file written from a GIAB benchmark genome (no chip errors) against the
  benchmark VCF itself run through the section: what differs comes from the program (or from
  what a chip cannot see).

Uso: python -I tools/accuracy/health_compare.py <banco>
Escribe accuracy/health_findings.jsonl, health_classic.jsonl, drugs_pairs.jsonl y traits_pairs.jsonl.
"""
import json
import sys
from pathlib import Path

DISEASE = {"pathogenic", "likely_pathogenic"}


def load(p):
    d = json.load(open(p, encoding="utf-8"))
    return {s["section"]: s.get("report") for s in d.get("sections", [])}


def key(f):
    return (f["chrom"], f["pos"], f["alternate"])


def rarity(af):
    if af is None:
        return "sin_frecuencia"
    if af < 0.0001:
        return "<0,01 %"
    if af < 0.001:
        return "0,01-0,1 %"
    if af < 0.01:
        return "0,1-1 %"
    if af < 0.05:
        return "1-5 %"
    return ">=5 %"


def wgs_genotypes(bench, hu):
    """(chrom, pos37) -> genotype of the genome at the chip line (or '--')."""
    sites = [l.rstrip("\n").split("\t") for l in open(bench / "accuracy" / "pgp_sites" / f"{hu}.sites.tsv", encoding="utf-8") if not l.startswith("#")]
    wgs = [l.rstrip("\n").split("\t") for l in open(bench / "pgp" / "wgs_at_chip" / f"{hu}.txt", encoding="ascii") if not l.startswith("#")]
    chip = {}
    out = {}
    for s, w in zip(sites, wgs):
        c = {"23": "X", "24": "Y", "25": "MT"}.get(s[0], s[0])
        if s[2]:
            out[(c, int(s[2]))] = w[3]
            chip[(c, int(s[2]))] = s[4]
        if s[3]:
            out.setdefault(("rs", int(s[3])), w[3])
            chip.setdefault(("rs", int(s[3])), s[4])
    return out, chip


COMP = {"A": "T", "C": "G", "G": "C", "T": "A"}


def copies_in(gt, f):
    """Copies of the finding's alternate allele in a genotype written on the plus strand."""
    if not gt or gt == "--" or not all(x in "ACGT" for x in gt):
        return None
    alt = f["alternate"]
    if len(alt) != 1:
        return None
    n = gt.count(alt)
    if "strand_flipped" in f.get("reasons", []):
        n = sum(COMP[x] == alt for x in gt)
    return n


def compare_health(case, chip, truth, gt_of, out_f, out_c, kind):
    tf = {key(f): f for f in truth["findings"]}
    for f in chip["findings"]:
        t = tf.get(key(f))
        g = None
        if gt_of is not None:
            g = gt_of.get((f["chrom"], f["pos"]))
            if g is None and f.get("rsid"):
                g = gt_of.get(("rs", f["rsid"]))
        n = copies_in(g, f) if g is not None else None
        if t is not None:
            verdict = "real_exacto" if t["copies"] == f["copies"] else "real_otras_copias"
        elif kind == "pgp":
            if n is None:
                verdict = "sin_cubrir"
            elif n > 0:
                verdict = "real_exacto" if n == f["copies"] else "real_otras_copias"
            else:
                verdict = "falso"
        else:
            verdict = "no_en_completo"
        out_f.write(json.dumps({
            "case": f"{case}:{f['chrom']}:{f['pos']}:{f['alternate']}", "kind": kind, "person": case, "side": "chip",
            "chrom": f["chrom"], "pos": f["pos"], "rsid": f.get("rsid"), "ref": f["reference"], "alt": f["alternate"], "genes": f["genes"],
            "category": f["category"], "significance": f["significance"], "stars": f["stars"], "af": f["allele_frequency"], "rarity": rarity(f["allele_frequency"]),
            "level": f["reliability"], "source_level": f.get("source_level"), "reasons": f["reasons"], "interpretation": f["interpretation"],
            "genotype": f["genotype"], "copies": f["copies"], "truth_genotype": g, "truth_copies": n if t is None else t["copies"], "verdict": verdict,
        }, ensure_ascii=False) + "\n")
    # Findings of the truth that the chip run does not show.
    cf = {key(f) for f in chip["findings"]}
    for f in truth["findings"]:
        if key(f) in cf:
            continue
        cg = None
        if kind == "pgp":
            cg = gt_of.chip.get((f["chrom"], f["pos"])) if hasattr(gt_of, "chip") else None
        out_f.write(json.dumps({
            "case": f"{case}:{f['chrom']}:{f['pos']}:{f['alternate']}:solo_verdad", "kind": kind, "person": case, "side": "solo_verdad",
            "chrom": f["chrom"], "pos": f["pos"], "rsid": f.get("rsid"), "genes": f["genes"], "category": f["category"], "af": f["allele_frequency"],
            "rarity": rarity(f["allele_frequency"]), "level": f["reliability"], "copies": f["copies"], "genotype": f["genotype"], "chip_genotype": cg,
        }, ensure_ascii=False) + "\n")
    tc = {c["id"]: c for c in truth["classic"]}
    for c in chip["classic"]:
        t = tc.get(c["id"])
        out_c.write(json.dumps({
            "case": f"{case}:{c['id']}", "kind": kind, "person": case, "id": c["id"], "result": c["result"], "level": c["reliability"],
            "observed": c["observed"], "truth_result": t and t["result"], "truth_observed": t and t["observed"],
        }, ensure_ascii=False) + "\n")


def compare_drugs(case, chip, truth, out, kind):
    tc = {c["gene"]: c for c in truth["cpic"]["calls"]}
    for c in chip["cpic"]["calls"]:
        t = tc.get(c["gene"], {})
        out.write(json.dumps({
            "case": f"{case}:{c['gene']}", "kind": kind, "person": case, "gene": c["gene"], "diplotype": c["diplotype"], "phenotype": c["phenotype"],
            "level": c["reliability"], "truth_diplotype": t.get("diplotype"), "truth_phenotype": t.get("phenotype"), "truth_level": t.get("reliability"),
        }, ensure_ascii=False) + "\n")


def compare_traits(case, chip, truth, out, kind):
    rows = []
    for m in ("eye", "hair", "skin"):
        a, b = chip.get(m), truth.get(m)
        rows.append({"what": m, "value": a and a["predicted"], "level": a and a["reliability"], "conclusion": a and a["conclusion"],
                     "truth_value": b and b["predicted"], "truth_conclusion": b and b["conclusion"]})
    tt = {x["id"]: x for x in truth["traits"]}
    for x in chip["traits"]:
        t = tt.get(x["id"])
        rows.append({"what": x["id"], "value": x["copies"], "level": x.get("reliability", x.get("level")), "truth_value": t and t["copies"]})
    tb = {x["id"]: x for x in truth["blood"]["results"]}
    for x in chip["blood"]["results"]:
        t = tb.get(x["id"])
        rows.append({"what": "blood_" + x["id"], "value": x["result"], "level": None, "truth_value": t and t["result"]})
    for r in rows:
        out.write(json.dumps({"case": f"{case}:{r['what']}", "kind": kind, "person": case, **r}, ensure_ascii=False) + "\n")


class Gt(dict):
    chip = {}


def main(bench):
    b = Path(bench)
    acc = b / "accuracy"
    outs = {n: open(acc / n, "w", encoding="utf-8") for n in ("health_findings.jsonl", "health_classic.jsonl", "drugs_pairs.jsonl", "traits_pairs.jsonl")}
    pairs = []
    if (b / "pgp" / "pairs.tsv").exists():
        for l in open(b / "pgp" / "pairs.tsv", encoding="utf-8"):
            hu = l.split("\t")[0]
            if (acc / "pgp_chip" / f"{hu}.json").exists() and (acc / "pgp_wgs" / f"{hu}.json").exists():
                pairs.append(("pgp", hu, acc / "pgp_chip" / f"{hu}.json", acc / "pgp_wgs" / f"{hu}.json"))
    for hg in ("HG001", "HG002"):
        if (acc / "giab" / f"{hg}.chip.json").exists() and (acc / "giab" / f"{hg}.full.json").exists():
            pairs.append(("giab", hg, acc / "giab" / f"{hg}.chip.json", acc / "giab" / f"{hg}.full.json"))
    for kind, case, cp, tp in pairs:
        chip, truth = load(cp), load(tp)
        gt = None
        if kind == "pgp":
            g, c = wgs_genotypes(b, case)
            gt = Gt(g)
            gt.chip = c
        if chip.get("health") and truth.get("health"):
            compare_health(case, chip["health"], truth["health"], gt, outs["health_findings.jsonl"], outs["health_classic.jsonl"], kind)
        if chip.get("drugs") and truth.get("drugs"):
            compare_drugs(case, chip["drugs"], truth["drugs"], outs["drugs_pairs.jsonl"], kind)
        if chip.get("traits") and truth.get("traits"):
            compare_traits(case, chip["traits"], truth["traits"], outs["traits_pairs.jsonl"], kind)
        print(kind, case)
    for f in outs.values():
        f.close()


if __name__ == "__main__":
    main(sys.argv[1])
