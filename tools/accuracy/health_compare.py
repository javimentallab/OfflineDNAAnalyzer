"""Salud, Fármacos y Rasgos: el informe de un chip frente al de un genoma de la misma persona.

Dos clases de parejas:

- `pgp`: el fichero de 23andMe real de la persona frente a las mismas líneas con los genotipos de
  su genoma completo (Complete Genomics; `pgp_wgs_at_chip.py`). Mismas posiciones, misma versión
  del genoma, mismos identificadores: cada diferencia es un error del chip. Cada hallazgo del chip
  se mira en los alelos del genoma (`pgp/wgs_at_chip/<huid>.raw.tsv`):
  - real: el genoma lleva el alelo (exacto: con el mismo número de copias);
  - falso: el genoma leyó la posición y no lo lleva;
  - sin cubrir: el genoma no leyó la posición, la leyó con calidad baja (VQLOW) o cae dentro de
    una inserción o una deleción.
- `giab`: un fichero como de chip escrito desde un genoma de referencia de GIAB (sin errores de
  chip) frente al VCF del propio genoma pasado por el apartado: lo que cambia viene del programa
  o de lo que un chip no puede ver.

Los hallazgos del genoma que el chip no da (`solo_verdad`) se apuntan con lo que leyó el chip en
esa posición: no está en el chip, el chip no la leyó, el chip leyó la referencia u otra cosa.

Uso: python -I tools/accuracy/health_compare.py <banco>
Escribe accuracy/health_findings.jsonl, health_classic.jsonl, drugs_pairs.jsonl y traits_pairs.jsonl.
"""
import json
import os
import sys
from pathlib import Path

CHROM = {"23": "X", "24": "Y", "25": "MT"}


def load(p):
    d = json.load(open(p, encoding="utf-8"))
    return {s["section"]: s.get("report") for s in d.get("sections", [])}


def key(f):
    return (str(f["chrom"]), int(f["pos"]), f["alternate"])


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


def pgp_truth(bench, hu):
    """(cromosoma, posición GRCh37) -> alelos del genoma; y lo que leyó el chip en cada posición."""
    raw = {}
    for line in open(bench / "pgp" / "wgs_at_chip" / f"{hu}.raw.tsv", encoding="ascii"):
        if line.startswith("#"):
            continue
        c, p, a1, a2, low, rf = line.rstrip("\n").split("\t")
        raw[(CHROM.get(c, c), int(p))] = ([a1] if not a2 else [a1, a2], low == "1", rf)
    chip = {}
    for line in open(bench / "accuracy" / "pgp_sites" / f"{hu}.sites.tsv", encoding="utf-8"):
        if line.startswith("#"):
            continue
        c, _pos, p37, _rs, gt, _rf = line.rstrip("\n").split("\t")
        if p37:
            chip[(CHROM.get(c, c), int(p37))] = gt
    return raw, chip


def giab_chip(bench, hg):
    chip = {}
    for line in open(bench / "giab" / f"{hg}.chip.txt", encoding="ascii"):
        if line.startswith("#"):
            continue
        _rs, c, p, gt = line.rstrip("\n").split("\t")
        chip[(c, int(p))] = gt
    return chip


def genome_copies(alleles, alt):
    """Copias del alelo en el genoma, o None si el genoma no lo deja saber."""
    if not alleles or any(a not in "ACGT=" or a == "" for a in alleles):
        return None
    return sum(a == alt for a in alleles)


def chip_read(gt, f):
    if gt is None:
        return "no_en_chip"
    if gt in ("--", "", "-", "00") or not all(x in "ACGT" for x in gt):
        return "chip_sin_lectura"
    if f["alternate"] in gt:
        return "chip_lleva_el_alelo"
    if set(gt) == {f["reference"]}:
        return "chip_lee_referencia"
    return "chip_lee_otro"


def compare_health(case, chip, truth, raw, chip_gt, out_f, out_c, kind):
    tf = {key(f): f for f in truth["findings"]}
    for f in chip["findings"]:
        k = key(f)
        t = tf.get(k)
        g = raw.get(k[:2]) if raw is not None else None
        # Una llamada VQLOW del genoma no es verdad: como si no la hubiera leído.
        n = genome_copies(g[0], f["alternate"]) if g and not g[1] else None
        if kind == "pgp":
            if n is None:
                verdict = "sin_cubrir"
            elif n == 0:
                verdict = "falso"
            else:
                verdict = "real_exacto" if n == f["copies"] else "real_otras_copias"
        elif t is not None:
            verdict = "real_exacto" if t["copies"] == f["copies"] else "real_otras_copias"
        else:
            verdict = "no_en_completo"
        out_f.write(json.dumps({
            "case": f"{case}:{k[0]}:{k[1]}:{k[2]}", "kind": kind, "person": case, "side": "chip",
            "chrom": k[0], "pos": k[1], "rsid": f.get("rsid"), "ref": f["reference"], "alt": f["alternate"], "genes": f["genes"],
            "category": f["category"], "significance": f["significance"], "stars": f["stars"], "af": f["allele_frequency"], "rarity": rarity(f["allele_frequency"]),
            "level": f["reliability"], "source_level": f.get("source_level"), "reasons": f["reasons"], "interpretation": f["interpretation"],
            "genotype": f["genotype"], "copies": f["copies"], "genome_alleles": g and g[0], "genome_vqlow": g and g[1], "genome_copies": n,
            "in_truth_report": t is not None, "truth_level": t and t["reliability"], "verdict": verdict,
        }, ensure_ascii=False) + "\n")
    # Hallazgos del genoma que el chip no da.
    cf = {key(f) for f in chip["findings"]}
    for f in truth["findings"]:
        k = key(f)
        if k in cf:
            continue
        cg = chip_gt.get(k[:2]) if chip_gt is not None else None
        out_f.write(json.dumps({
            "case": f"{case}:{k[0]}:{k[1]}:{k[2]}:solo_verdad", "kind": kind, "person": case, "side": "solo_verdad",
            "chrom": k[0], "pos": k[1], "rsid": f.get("rsid"), "ref": f["reference"], "alt": f["alternate"], "genes": f["genes"], "category": f["category"],
            "significance": f["significance"], "stars": f["stars"], "af": f["allele_frequency"], "rarity": rarity(f["allele_frequency"]), "level": f["reliability"],
            "reasons": f["reasons"], "copies": f["copies"], "genotype": f["genotype"], "chip_genotype": cg, "chip_read": chip_read(cg, f),
        }, ensure_ascii=False) + "\n")
    tc = {c["id"]: c for c in truth["classic"]}
    for c in chip["classic"]:
        t = tc.get(c["id"])
        out_c.write(json.dumps({
            "case": f"{case}:{c['id']}", "kind": kind, "person": case, "id": c["id"], "result": c["result"], "level": c["reliability"],
            "observed": c["observed"], "truth_result": t and t["result"], "truth_level": t and t["reliability"], "truth_observed": t and t["observed"],
        }, ensure_ascii=False) + "\n")


def compare_drugs(case, chip, truth, out, kind):
    tc = {c["gene"]: c for c in truth["cpic"]["calls"]}
    for c in chip["cpic"]["calls"]:
        t = tc.get(c["gene"], {})
        out.write(json.dumps({
            "case": f"{case}:{c['gene']}", "kind": kind, "person": case, "gene": c["gene"], "diplotype": c["diplotype"], "phenotype": c["phenotype"],
            "level": c["reliability"], "read": c["positions_read"], "total": c["positions_total"], "truth_diplotype": t.get("diplotype"),
            "truth_phenotype": t.get("phenotype"), "truth_level": t.get("reliability"), "truth_read": t.get("positions_read"), "truth_total": t.get("positions_total"),
        }, ensure_ascii=False) + "\n")


def compare_traits(case, chip, truth, out, kind):
    rows = []
    for m in ("eye", "hair", "skin"):
        a, b = chip.get(m), truth.get(m)
        rows.append({"what": m, "value": a and a["predicted"], "level": a and a["reliability"], "conclusion": a and a["conclusion"],
                     "truth_value": b and b["predicted"], "truth_level": b and b["reliability"], "truth_conclusion": b and b["conclusion"]})
    tt = {x["id"]: x for x in truth["traits"]}
    for x in chip["traits"]:
        t = tt.get(x["id"])
        rows.append({"what": x["id"], "value": x["copies"], "level": x.get("reliability"), "truth_value": t and t["copies"], "truth_level": t and t.get("reliability")})
    tb = {x["id"]: x for x in truth["blood"]["results"]}
    for x in chip["blood"]["results"]:
        t = tb.get(x["id"])
        rows.append({"what": "blood_" + x["id"], "value": x["result"], "level": x.get("reliability"), "truth_value": t and t["result"]})
    for r in rows:
        out.write(json.dumps({"case": f"{case}:{r['what']}", "kind": kind, "person": case, **r}, ensure_ascii=False) + "\n")


def main(bench):
    b = Path(bench)
    acc = b / "accuracy"
    # Se escribe aparte y se pone en su sitio al acabar: si se corta, el fichero de antes queda entero.
    outs = {n: open(str(acc / n) + ".tmp", "w", encoding="utf-8") for n in ("health_findings.jsonl", "health_classic.jsonl", "drugs_pairs.jsonl", "traits_pairs.jsonl")}
    pairs = []
    if (b / "pgp" / "pairs.tsv").exists():
        for line in open(b / "pgp" / "pairs.tsv", encoding="utf-8"):
            hu = line.split("\t")[0]
            if (acc / "pgp_chip" / f"{hu}.json").exists() and (acc / "pgp_wgs" / f"{hu}.json").exists():
                pairs.append(("pgp", hu, acc / "pgp_chip" / f"{hu}.json", acc / "pgp_wgs" / f"{hu}.json"))
    for hg in ("HG001", "HG002"):
        if (acc / "giab" / f"{hg}.chip.json").exists() and (acc / "giab" / f"{hg}.full.json").exists():
            pairs.append(("giab", hg, acc / "giab" / f"{hg}.chip.json", acc / "giab" / f"{hg}.full.json"))
    for kind, case, cp, tp in pairs:
        chip, truth = load(cp), load(tp)
        if kind == "pgp":
            raw, chip_gt = pgp_truth(b, case)
        else:
            raw, chip_gt = None, giab_chip(b, case)
        if chip.get("health") and truth.get("health"):
            compare_health(case, chip["health"], truth["health"], raw, chip_gt, outs["health_findings.jsonl"], outs["health_classic.jsonl"], kind)
        if chip.get("drugs") and truth.get("drugs"):
            compare_drugs(case, chip["drugs"], truth["drugs"], outs["drugs_pairs.jsonl"], kind)
        if chip.get("traits") and truth.get("traits"):
            compare_traits(case, chip["traits"], truth["traits"], outs["traits_pairs.jsonl"], kind)
        print(kind, case)
    for n, f in outs.items():
        f.close()
        os.replace(str(acc / n) + ".tmp", acc / n)


if __name__ == "__main__":
    main(sys.argv[1])
