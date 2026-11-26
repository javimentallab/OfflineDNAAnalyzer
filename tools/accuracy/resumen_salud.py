"""Tablas de aciertos de Salud, Fármacos y Rasgos (docs/aciertos-salud.md).

Lee lo que escriben health_compare.py, getrm_compare.py y traits_compare.py (y los informes de
los ficheros del banco por formato, `accuracy/formats_hdt/`) y escribe
`accuracy/resumen_salud.md`. Uso:

    python -I tools/accuracy/resumen_salud.py <carpeta del banco>
"""
import collections
import json
import sys
from pathlib import Path

LEVELS = ["good", "fair", "poor"]
DISEASE = {"pathogenic", "likely_pathogenic"}
LEVEL_ES = {"good": "Fiable", "fair": "Con dudas", "poor": "Poco fiable", None: "sin nivel", "all": "Todos"}
OUT = []


def p(*a):
    OUT.append(" ".join(str(x) for x in a))


def rows(path):
    if not path.exists():
        return []
    return [json.loads(line) for line in open(path, encoding="utf-8") if line.strip()]


def pct(a, b):
    if not b:
        return "—"
    if b < 10:
        return f"{a}/{b}"
    return f"{round(100 * a / b)} % ({a}/{b})"


def table(head, body):
    p("| " + " | ".join(head) + " |")
    p("|" + "---|" * len(head))
    for r in body:
        p("| " + " | ".join(str(x) for x in r) + " |")
    p("")


def health(acc):
    f = rows(acc / "health_findings.jsonl")
    if not f:
        return
    p("## Salud\n")
    for kind, title in (("pgp", "PGP: chip real frente al genoma de la misma persona"), ("giab", "GIAB: chip sin errores frente al genoma")):
        chip = [r for r in f if r["kind"] == kind and r["side"] == "chip"]
        only = [r for r in f if r["kind"] == kind and r["side"] == "solo_verdad"]
        if not chip and not only:
            continue
        people = sorted({r["person"] for r in chip + only})
        p(f"### {title} ({len(people)} personas)\n")
        cats = ["pathogenic", "likely_pathogenic", "risk_factor", "conflicting", "protective", "other"]
        body = []
        for cat in cats + ["all"]:
            for lv in LEVELS + ["all"]:
                sel = [r for r in chip if (cat == "all" or r["category"] == cat) and (lv == "all" or r["level"] == lv)]
                if not sel:
                    continue
                v = collections.Counter(r["verdict"] for r in sel)
                real = v["real_exacto"] + v["real_otras_copias"]
                body.append([cat, LEVEL_ES[lv], len(sel), v["real_exacto"], v["real_otras_copias"], v["falso"], v["sin_cubrir"] + v["no_en_completo"], pct(real, real + v["falso"])])
        table(["categoría", "nivel", "hallazgos del chip", "reales (mismas copias)", "reales (otras copias)", "falsos", "sin cubrir", "reales de los mirados"], body)
        if kind == "pgp":
            # Patogénicos por rareza.
            body = []
            for rar in ["<0,01 %", "0,01-0,1 %", "0,1-1 %", "1-5 %", ">=5 %", "sin_frecuencia"]:
                for lv in LEVELS:
                    sel = [r for r in chip if r["category"] in DISEASE and r["rarity"] == rar and r["level"] == lv]
                    if not sel:
                        continue
                    v = collections.Counter(r["verdict"] for r in sel)
                    real = v["real_exacto"] + v["real_otras_copias"]
                    body.append([rar, LEVEL_ES[lv], len(sel), real, v["falso"], v["sin_cubrir"], pct(real, real + v["falso"])])
            p("Patogénicos y probablemente patogénicos, por frecuencia del alelo:\n")
            table(["frecuencia", "nivel", "hallazgos", "reales", "falsos", "sin cubrir", "reales de los mirados"], body)
            fx = [r for r in chip if r["verdict"] == "falso" and r["category"] in DISEASE]
            if fx:
                p("Falsos patogénicos:\n")
                table(["persona", "gen", "rs", "chip", "genoma", "frecuencia", "nivel", "motivos"],
                      [[r["person"], ",".join(r["genes"]), r["rsid"], r["genotype"], "".join(r["genome_alleles"] or []), r["rarity"], LEVEL_ES[r["level"]], ",".join(r["reasons"])] for r in fx])
        # Lo que da el genoma y el chip no.
        body = []
        for cat in cats + ["all"]:
            for lv in LEVELS + ["all"]:
                sel = [r for r in only if (cat == "all" or r["category"] == cat) and (lv == "all" or r["level"] == lv)]
                both = [r for r in chip if r.get("in_truth_report", r["verdict"].startswith("real")) and (cat == "all" or r["category"] == cat) and (lv == "all" or (r.get("truth_level") or r["level"]) == lv)]
                if not sel and not both:
                    continue
                c = collections.Counter(r["chip_read"] for r in sel)
                body.append([cat, LEVEL_ES[lv], len(sel) + len(both), len(both), c["no_en_chip"], c["chip_sin_lectura"], c["chip_lee_referencia"], c["chip_lee_otro"] + c["chip_lleva_el_alelo"]])
        p("Hallazgos del genoma (nivel del genoma) y si el chip los da:\n")
        table(["categoría", "nivel", "del genoma", "también en el chip", "posición no está en el chip", "el chip no la lee", "el chip lee la referencia", "otra lectura"], body)
        if kind == "giab":
            for r in only:
                if r["category"] in DISEASE:
                    p(f"- {r['person']}: {','.join(r['genes'])} rs{r['rsid']} {r['genotype']} ({r['rarity']}, {LEVEL_ES[r['level']]}): {r['chip_read']}")
            p("")
    c = rows(acc / "health_classic.jsonl")
    if c:
        p("### Pruebas clásicas (chip frente a genoma)\n")
        body = []
        for kind in ("pgp", "giab"):
            for cid in sorted({r["id"] for r in c if r["kind"] == kind}):
                sel = [r for r in c if r["kind"] == kind and r["id"] == cid]
                tested = [r for r in sel if r["result"] != "not_tested" and r["truth_result"] not in (None, "not_tested")]
                same = sum(r["result"] == r["truth_result"] for r in tested)
                lv = collections.Counter(LEVEL_ES[r["level"]] for r in tested)
                body.append([kind, cid, len(sel), len(tested), pct(same, len(tested)), ", ".join(f"{k} {v}" for k, v in lv.items())])
        table(["pareja", "prueba", "personas", "leída en los dos", "igual", "niveles del chip"], body)
        diff = [r for r in c if r["result"] != "not_tested" and r["truth_result"] not in (None, "not_tested") and r["result"] != r["truth_result"]]
        for r in diff:
            p(f"- {r['kind']} {r['person']} {r['id']}: chip {r['result']} ({LEVEL_ES[r['level']]}), genoma {r['truth_result']}")
        p("")


def concordance(acc):
    c = rows(acc / "pgp_concordance.jsonl")
    if not c:
        return
    p("### Genotipos: chip frente a genoma en las mismas posiciones (PGP)\n")
    s = collections.Counter()
    for r in c:
        s.update({k: v for k, v in r.items() if isinstance(v, int)})
    table(["leídas por los dos", "distintas", "de ellas, genoma referencia/referencia", "chip sin lectura", "genoma sin lectura"],
          [[s["ambos"], f"{s['distintos']} ({100 * s['distintos'] / max(s['ambos'], 1):.3f} %)", f"{s['distintos_hom_ref']} de {s['ambos_hom_ref']}", s["chip_sin_lectura"], s["genoma_sin_lectura"]]])


def drugs(acc):
    g = rows(acc / "getrm_compare.jsonl")
    if g:
        p("## Fármacos frente a GeT-RM\n")
        for kind in ("chip", "full"):
            sel = [r for r in g if r["positions"] == kind and r["gene"] != "VKORC1"]
            if not sel:
                continue
            p(f"### Posiciones: {kind}\n")
            body = []
            for gene in sorted({r["gene"] for r in sel}) + ["all"]:
                for lv in LEVELS + [None, "all"]:
                    s = [r for r in sel if (gene == "all" or r["gene"] == gene) and (lv == "all" or r.get("level") == lv)]
                    if not s:
                        continue
                    pair = [r for r in s if r.get("pair_ok") is not None]
                    ph = [r for r in s if r.get("pheno_ok") is not None]
                    none = sum(r.get("diplotype") is None for r in s)
                    body.append([gene, LEVEL_ES.get(lv, lv), len(s), none, pct(sum(r["pair_ok"] for r in pair), len(pair)), pct(sum(r["pheno_ok"] for r in ph), len(ph))])
            table(["gen", "nivel", "muestras", "sin diplotipo", "diplotipo igual", "fenotipo igual"], body)
            bad = [r for r in sel if r.get("pheno_ok") is False and r.get("level") == "good"]
            if bad:
                p("Fiables con otro fenotipo:\n")
                for r in bad[:40]:
                    p(f"- {r['sample']} {r['gene']}: programa {r['diplotype']} ({r['phenotype']}), GeT-RM {r['truth']} ({r.get('truth_pheno')})")
                p("")
        vk = [r for r in g if r["gene"] == "VKORC1"]
        if vk:
            # GeT-RM lo escribe en la hebra del gen (c.-1639G>A); el programa, en la de GRCh37 (C>T).
            comp = {"G": "C", "A": "T", "C": "G", "T": "A"}
            for kind in ("chip", "full"):
                s = [r for r in vk if r["positions"] == kind]
                ok = sum(("".join(sorted(comp.get(x, x) for x in r["truth"])) == "".join(sorted(r["shown"] or "")) or (r["truth"] == "GG" and not r["shown"])) for r in s)
                if s:
                    p(f"VKORC1 rs9923231 ({kind}): igual {pct(ok, len(s))}\n")
    d = rows(acc / "drugs_pairs.jsonl")
    if d:
        p("### Fármacos: chip frente a genoma de la misma persona\n")
        body = []
        for kind in ("pgp", "giab"):
            for lv in LEVELS + ["all"]:
                s = [r for r in d if r["kind"] == kind and (lv == "all" or r["level"] == lv) and r["truth_phenotype"]]
                if not s:
                    continue
                body.append([kind, LEVEL_ES[lv], len(s), pct(sum(r["diplotype"] == r["truth_diplotype"] for r in s), len(s)), pct(sum(r["phenotype"] == r["truth_phenotype"] for r in s), len(s))])
        table(["pareja", "nivel del chip", "genes con fenotipo en el genoma", "diplotipo igual", "fenotipo igual"], body)
        for r in d:
            if r["truth_phenotype"] and r["phenotype"] != r["truth_phenotype"] and r["level"] == "good":
                p(f"- {r['kind']} {r['person']} {r['gene']}: chip {r['diplotype']} ({r['phenotype']}), genoma {r['truth_diplotype']} ({r['truth_phenotype']})")
        p("")


def traits(acc):
    t = rows(acc / "traits_pgp.jsonl")
    if t:
        people = {r["person"] for r in t}
        p(f"## Rasgos frente a la encuesta del PGP ({len(people)} personas)\n")
        body = []
        for what in ("eye", "hair", "abo"):
            for lv in LEVELS + [None, "all"]:
                s = [r for r in t if r["what"] == what and (lv == "all" or r.get("level") == lv) and r.get("ok") is not None]
                if not s:
                    continue
                body.append([what, LEVEL_ES.get(lv, lv), len(s), pct(sum(r["ok"] for r in s), len(s))])
            nt = sum(bool(r["what"] == what and r.get("truth") and r.get("value") is None) for r in t)
            body.append([what, "sin resultado (con respuesta en la encuesta)", nt, ""])
        table(["rasgo", "nivel", "personas", "acierta"], body)
        # Ojos azules o marrones (sin los verdes y avellana, que el modelo casi nunca da).
        body = []
        for lv in LEVELS + ["all"]:
            s = [r for r in t if r["what"] == "eye" and r.get("ok") is not None and r["truth"] != "intermediate" and (lv == "all" or r["level"] == lv)]
            i = [r for r in t if r["what"] == "eye" and r.get("ok") is not None and r["truth"] == "intermediate" and (lv == "all" or r["level"] == lv)]
            body.append([LEVEL_ES[lv], pct(sum(r["ok"] for r in s), len(s)), pct(sum(r["ok"] for r in i), len(i))])
        table(["nivel (ojos)", "azules o marrones: acierta", "verdes o avellana: acierta"], body)
        for what in ("eye", "hair"):
            m = collections.Counter((r["truth"], r["value"], LEVEL_ES[r["level"]]) for r in t if r["what"] == what and r.get("ok") is not None)
            p(f"{what}: " + "; ".join(f"{a}→{b} ({c}) {n}" for (a, b, c), n in sorted(m.items(), key=str)) + "\n")
        m = collections.Counter((r["format"], r["note"].split("•")[-1].strip() if r["note"] else "") for r in t if r["what"] == "eye")
        p("Ficheros: " + "; ".join(f"{a} {b}: {n}" for (a, b), n in m.most_common()) + "\n")
    d = rows(acc / "traits_pairs.jsonl")
    if d:
        p("### Rasgos: chip frente a genoma de la misma persona\n")
        body = []
        for kind in ("pgp", "giab"):
            for what in sorted({r["what"] for r in d if r["kind"] == kind}):
                s = [r for r in d if r["kind"] == kind and r["what"] == what and r["value"] is not None and r["truth_value"] is not None]
                if s:
                    body.append([kind, what, len(s), pct(sum(r["value"] == r["truth_value"] for r in s), len(s))])
        table(["pareja", "rasgo", "con resultado en los dos", "igual"], body)


def formats(acc):
    d = acc / "formats_hdt"
    if not d.exists():
        return
    reps = {}
    for f in d.glob("*.json"):
        r = json.load(open(f, encoding="utf-8"))
        person, fmt = r["id"].split(".", 1)
        reps[(person, fmt)] = {s["section"]: s.get("report") for s in r.get("sections", [])}
    fmts = sorted({k[1] for k in reps})
    people = sorted({k[0] for k in reps})
    p(f"## Formatos ({len(people)} personas del banco, igual que su 23andMe)\n")
    body = []
    for fmt in fmts:
        if fmt == "23andme":
            continue
        same_f = tot_f = extra = lvl = 0
        same_d = tot_d = 0
        same_t = tot_t = 0
        for person in people:
            a, b = reps.get((person, "23andme")), reps.get((person, fmt))
            if not a or not b:
                continue
            if a.get("health") and b.get("health"):
                fa = {(x.get("variation_id") or x.get("rsid"), x["alternate"]): x["reliability"] for x in a["health"]["findings"]}
                fb = {(x.get("variation_id") or x.get("rsid"), x["alternate"]): x["reliability"] for x in b["health"]["findings"]}
                tot_f += len(fa)
                same_f += len(fa.keys() & fb.keys())
                extra += len(fb.keys() - fa.keys())
                lvl += sum(fa[k] != fb[k] for k in fa.keys() & fb.keys())
            if a.get("drugs") and b.get("drugs"):
                ca = {x["gene"]: (x["diplotype"], x["phenotype"]) for x in a["drugs"]["cpic"]["calls"]}
                cb = {x["gene"]: (x["diplotype"], x["phenotype"]) for x in b["drugs"]["cpic"]["calls"]}
                tot_d += len(ca)
                same_d += sum(ca[g] == cb.get(g) for g in ca)
            if a.get("traits") and b.get("traits"):
                ta = {x["id"]: x["copies"] for x in a["traits"]["traits"]}
                tb = {x["id"]: x["copies"] for x in b["traits"]["traits"]}
                for m in ("eye", "hair", "skin"):
                    ta[m] = a["traits"].get(m) and a["traits"][m]["predicted"]
                    tb[m] = b["traits"].get(m) and b["traits"][m]["predicted"]
                tot_t += len(ta)
                same_t += sum(ta[k] == tb.get(k) for k in ta)
        body.append([fmt, pct(same_f, tot_f), extra, lvl, pct(same_d, tot_d), pct(same_t, tot_t)])
    table(["formato", "hallazgos de Salud iguales", "hallazgos de más", "con otro nivel", "genes de Fármacos iguales", "rasgos iguales"], body)


def main(bench):
    acc = Path(bench) / "accuracy"
    health(acc)
    concordance(acc)
    drugs(acc)
    traits(acc)
    formats(acc)
    (acc / "resumen_salud.md").write_text("\n".join(OUT) + "\n", encoding="utf-8")
    print(acc / "resumen_salud.md")


if __name__ == "__main__":
    main(sys.argv[1])
