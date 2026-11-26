"""Tablas de la parte 3 (Extras, Familia, Riesgo poligénico e Historia) a partir de lo medido.

Lee de `accuracy/`:
- `kgfam_sex.jsonl`, `kgfam_roh.jsonl`, `kgfam_kinship.jsonl`, `kgfam_family.jsonl` (`accuracy kgfam`);
- `pgp_kin.jsonl`, `giab_kin.jsonl` (`accuracy pairs`), `giab_trio.jsonl` (`accuracy trio`);
- `pgp_chip_ehp/`, `pgp_wgs_ehp/`, `formats_ehp/`, `pgp_traits_ext/`, `giab_ext/` (`accuracy files`);
- `impute_compare.jsonl` (`impute_compare.py`).

Escribe `accuracy/resumen_extras.md`.

Uso: python -I tools/accuracy/resumen_extras.py <banco>
"""
import csv
import json
import statistics as st
import sys
from collections import Counter, defaultdict
from pathlib import Path

LEVEL = {"good": "Fiable", "fair": "Con dudas", "poor": "Poco fiable"}
LEVELS = ["good", "fair", "poor"]
OUT = []


def p(*a):
    OUT.append(" ".join(str(x) for x in a))


def pct(a, b):
    if not b:
        return "—"
    if b < 20:
        return f"{a}/{b}"
    return f"{round(100 * a / b)} % ({a:,}/{b:,})".replace(",", ".")


def jl(path):
    if not path.exists():
        return []
    return [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()]


def table(head, rows):
    p("| " + " | ".join(head) + " |")
    p("|" + "---|" * len(head))
    for r in rows:
        p("| " + " | ".join(str(x) for x in r) + " |")
    p("")


def reports(d):
    """id -> {apartado: informe}"""
    out = {}
    if not d.exists():
        return out
    for f in sorted(d.glob("*.json")):
        v = json.load(open(f, encoding="utf-8"))
        out[v["id"]] = {s["section"]: s.get("report") for s in v.get("sections", [])} | {"_seconds": v.get("seconds"), "_sex": v.get("sex")}
    return out


# ---------------------------------------------------------------- sexo
def sex_part(b):
    p("## Sexo")
    rows = jl(b / "accuracy" / "kgfam_sex.jsonl")
    if rows:
        p("### 1000 Genomes (2.535 personas, X e Y en las posiciones del chip)")
        by = defaultdict(Counter)
        for r in rows:
            call = r["call"]
            ok = call == r["truth"]
            key = (r["format"], r["reliability"] if call in ("male", "female") else "sin sexo")
            by[key]["n"] += 1
            by[key]["ok"] += ok
            by[(r["format"], "todos")]["n"] += 1
            by[(r["format"], "todos")]["ok"] += ok
            by[(r["format"], "genome_sex")]["n"] += 1
            by[(r["format"], "genome_sex")]["ok"] += str(r["genome_sex"]).lower() == r["truth"]
        fmts = sorted({r["format"] for r in rows}, key=lambda f: (f != "23andme", f))
        tab = []
        for f in fmts:
            tab.append([f] + [pct(by[(f, l)]["ok"], by[(f, l)]["n"]) for l in LEVELS] + [by[(f, "sin sexo")]["n"], pct(by[(f, "todos")]["ok"], by[(f, "todos")]["n"]), pct(by[(f, "genome_sex")]["ok"], by[(f, "genome_sex")]["n"])])
        table(["Formato", "Fiable", "Con dudas", "Poco fiable", "Sin sexo (unclear)", "Todos", "Sexo del lector (Genome.sex)"], tab)
        bad = [r for r in rows if r["format"] == "23andme" and r["call"] != r["truth"]]
        p(f"Fallos con 23andMe: {len(bad)}.", "; ".join(f"{r['sample']} ({r['pop']}, {r['truth']}): {r['call']} {r['reliability']}, X het {r['x_het_rate']:.3f}, Y {r['y_rate']:.2f}" for r in bad[:20]))
        p("")
        xs = [r["x_called"] for r in rows if r["format"] == "23andme"]
        p(f"Posiciones del X leídas (mediana): {st.median(xs):.0f}.")
        hm = [r["x_het_rate"] for r in rows if r["format"] == "23andme" and r["truth"] == "male"]
        hf = [r["x_het_rate"] for r in rows if r["format"] == "23andme" and r["truth"] == "female"]
        p(f"Heterocigosis del X: hombres máx. {max(hm):.4f}, mujeres mín. {min(hf):.4f} (mediana {st.median(hf):.3f}).")
        p("")
    # PGP: chips reales y el genoma en sus posiciones.
    demo = {}
    up = b / "pgp" / "untap"
    if (up / "demographics.tsv").exists():
        for r in csv.DictReader(open(up / "demographics.tsv", encoding="utf-8"), delimiter="\t"):
            demo[r["human_id"]] = (r.get("Gender") or "").strip().lower()
    survey = {}
    if (up / "PGP_Participant_Survey.csv").exists():
        for r in csv.DictReader(open(up / "PGP_Participant_Survey.csv", encoding="utf-8", errors="replace")):
            g = (r.get("Sex/Gender") or "").strip().lower()
            if g:
                survey[r["Participant"]] = g
    for name, d in [("chips de 23andMe (120 personas, rasgos)", "pgp_traits_ext"), ("genoma completo en las posiciones del chip (15)", "pgp_wgs_ehp"), ("chips de las 15 parejas", "pgp_chip_ehp")]:
        reps = reports(b / "accuracy" / d)
        if not reps:
            continue
        cnt = defaultdict(Counter)
        bad = []
        nodecl = 0
        for hu, s in reps.items():
            e = s.get("extras")
            if not e:
                continue
            truth = demo.get(hu) or survey.get(hu) or ""
            truth = "male" if truth.startswith("male") else "female" if truth.startswith("female") else ""
            if not truth:
                nodecl += 1
                continue
            f = e["sex"]["findings"][0]
            lv = f["reliability"] if f["kind"] in ("male", "female") else "sin sexo"
            cnt[lv]["n"] += 1
            cnt[lv]["ok"] += f["kind"] == truth
            cnt["todos"]["n"] += 1
            cnt["todos"]["ok"] += f["kind"] == truth
            if f["kind"] != truth:
                bad.append(f"{hu} (dice {truth}): {f['kind']} {f['reliability']}, X het {e['sex']['x_het_rate']:.3f}, Y {e['sex']['y_rate']:.2f}, avisos {[x['kind'] for x in e['sex']['findings'][3:]]}")
            cnt["y_women"]["n"] += truth == "female"
            if truth == "female":
                cnt["y_women_rate"]["sum"] += e["sex"]["y_rate"]
        p(f"### PGP, {name}")
        table(["Fiable", "Con dudas", "Poco fiable", "Sin sexo", "Todos", "Sin sexo declarado"], [[pct(cnt[l]["ok"], cnt[l]["n"]) for l in LEVELS] + [cnt["sin sexo"]["n"], pct(cnt["todos"]["ok"], cnt["todos"]["n"]), nodecl]])
        if bad:
            p("Distintos de lo declarado:", "; ".join(bad))
            p("")
    # Formatos del banco.
    reps = reports(b / "accuracy" / "formats_ehp")
    if reps:
        p("### Formatos del banco (12 personas; el banco solo tiene 1.116 posiciones del X)")
        cnt = defaultdict(Counter)
        for k, s in reps.items():
            sample, fmt = k.split(".", 1)
            e = s.get("extras")
            if not e:
                continue
            f = e["sex"]["findings"][0]
            cnt[fmt][f"{f['kind']} {f['reliability']}"] += 1
        table(["Formato", "Resultado"], [[f, ", ".join(f"{k}: {v}" for k, v in sorted(c.items()))] for f, c in sorted(cnt.items())])


# ---------------------------------------------------------------- parentesco
EXPECT = {"parent_child": "parent_child", "siblings": "full_siblings", "siblings_deduced": "full_siblings", "second_degree": "second_degree", "spouses": "not_detected", "unrelated": "not_detected", "unrelated_other_pop": "not_detected", "same_person": "same_person"}
KIND = {"parent_child": "Padre o madre e hijo", "siblings": "Hermanos", "siblings_deduced": "Hermanos (de la misma persona)", "second_degree": "Segundo grado", "spouses": "Padres de un trío (pareja)", "unrelated": "Sin parentesco, misma población", "unrelated_other_pop": "Sin parentesco, otra población", "same_person": "La misma persona"}


def kin_table(rows, by_format=True):
    groups = defaultdict(list)
    for r in rows:
        key = (r["kind"], f"{r.get('format_a', '')}-{r.get('format_b', '')}" if by_format else "")
        groups[key].append(r)
    tab = []
    order = list(KIND)
    for (kind, fm), v in sorted(groups.items(), key=lambda x: (order.index(x[0][0]) if x[0][0] in order else 99, x[0][1])):
        exp = EXPECT.get(kind)
        cells = []
        for l in LEVELS:
            w = [r for r in v if r.get("reliability") == l]
            cells.append(pct(sum(r.get("relationship") == exp for r in w), len(w)))
        ok = sum(r.get("relationship") == exp for r in v)
        got = Counter(r.get("relationship", "error") for r in v if r.get("relationship") != exp)
        tab.append([KIND.get(kind, kind), fm] + cells + [pct(ok, len(v)), ", ".join(f"{k} {n}" for k, n in got.most_common())])
    table(["Relación", "Formatos", "Fiable", "Con dudas", "Poco fiable", "Todos", "Lo que sale cuando falla"], tab)


def kinship_part(b):
    p("## Parentesco")
    rows = jl(b / "accuracy" / "kgfam_kinship.jsonl")
    if rows:
        p("### 1000 Genomes (relaciones publicadas)")
        kin_table(rows)
        same = [r for r in rows if r["format_a"] == "23andme" and r["format_b"] == "23andme"]
        for kind in KIND:
            v = [r for r in same if r["kind"] == kind and "kinship" in r]
            if v:
                p(f"- {KIND[kind]} ({len(v)}): parentesco {min(r['kinship'] for r in v):.3f}-{max(r['kinship'] for r in v):.3f}, IBS0 {min(r['ibs0'] for r in v):.4f}-{max(r['ibs0'] for r in v):.4f}, total {min(r['total_cm'] for r in v):.0f}-{max(r['total_cm'] for r in v):.0f} cM, posiciones {st.median(r['markers'] for r in v):.0f}")
        p("")
        bad = [r for r in same if r.get("relationship") != EXPECT.get(r["kind"])]
        if bad:
            p("Fallos con 23andMe frente a 23andMe:")
            for r in bad:
                p(f"- {r['a']}-{r['b']} ({r['pop_a']}/{r['pop_b']}, {KIND.get(r['kind'])}): {r.get('relationship')} {r.get('reliability')} (alternativas {r.get('alternatives')}), parentesco {r.get('kinship', 0):.3f}, total {r.get('total_cm', 0):.0f} cM en {r.get('count')} tramos, el más largo {r.get('longest_cm', 0):.0f} cM")
            p("")
    for name, f in [("PGP (chip frente al genoma de la misma persona; chips de personas distintas)", "pgp_kin.jsonl"), ("GIAB (trío de HG002)", "giab_kin.jsonl")]:
        rows = jl(b / "accuracy" / f)
        if not rows:
            continue
        p(f"### {name}")
        for r in rows:
            r.setdefault("format_a", "")
        kin_table(rows, by_format=False)
        for r in rows:
            if r.get("relationship") != EXPECT.get(r["kind"]) or "giab" in f:
                p(f"- {r['case']}: {r.get('relationship', r.get('error'))} {r.get('reliability', '')}, posiciones {r.get('markers')}, discordantes {r.get('discordant')}, parentesco {r.get('kinship', 0):.3f}, IBS0 {r.get('ibs0', 0):.4f}, total {r.get('total_cm', 0):.0f} cM ({r.get('count')} tramos), entero {r.get('full_cm', 0):.0f} cM")
        p("")


# ---------------------------------------------------------------- ROH
EXPECTED_ORDER = None


def roh_part(b):
    p("## Tramos de homocigosis (ROH)")
    rows = [r for r in jl(b / "accuracy" / "kgfam_roh.jsonl") if r["format"] == "23andme" and not r["related"]]
    if rows:
        p("### 1000 Genomes por población (10 por población sin parientes, posiciones del chip)")
        byp = defaultdict(list)
        for r in rows:
            byp[(r["super_pop"], r["pop"])].append(r)
        tab = []
        for (sp, pop), v in sorted(byp.items(), key=lambda x: -st.median(r["total_cm"] for r in x[1])):
            est = Counter(r["estimate"] for r in v)
            tab.append([pop, sp, len(v), f"{st.median(r['froh'] for r in v) * 100:.2f} %", f"{st.median(r['total_cm'] for r in v):.0f}", f"{max(r['total_cm'] for r in v):.0f}", f"{st.median(r['longest_cm'] for r in v):.1f}", f"{max(r['longest_cm'] for r in v):.1f}", ", ".join(f"{k} {n}" for k, n in est.most_common()), ", ".join(f"{LEVEL[k]} {n}" for k, n in Counter(r['estimate_reliability'] for r in v).most_common())])
        table(["Población", "Continente", "n", "FROH (mediana)", "Total cM (mediana)", "Total cM (máx.)", "Más largo cM (mediana)", "Más largo (máx.)", "Estimación", "Nivel"], tab)
        bysp = defaultdict(list)
        for r in rows:
            bysp[r["super_pop"]].append(r["total_cm"])
        p("Por continente (total cM, mediana):", ", ".join(f"{k} {st.median(v):.0f}" for k, v in sorted(bysp.items(), key=lambda x: -st.median(x[1]))))
        p("")
    rel = [r for r in jl(b / "accuracy" / "kgfam_roh.jsonl") if r["format"] == "23andme" and r["related"]]
    if rel:
        est = Counter(r["estimate"] for r in rel)
        p(f"Personas de las familias ({len(rel)}): estimación {dict(est)}.")
        p("")
    # PGP chip frente a genoma.
    chip, wgs = reports(b / "accuracy" / "pgp_chip_ehp"), reports(b / "accuracy" / "pgp_wgs_ehp")
    pairs = [(hu, chip[hu]["extras"]["roh"], wgs[hu]["extras"]["roh"]) for hu in chip if hu in wgs and chip[hu].get("extras") and wgs[hu].get("extras")]
    if pairs:
        p(f"### PGP: chip frente al genoma de la misma persona en las mismas posiciones ({len(pairs)} personas)")
        tab = []
        for hu, c, w in pairs:
            ov = overlap(c["tracts"], w["tracts"])
            tab.append([hu, f"{c['froh'] * 100:.2f} / {w['froh'] * 100:.2f} %", f"{c['total_cm']:.0f} / {w['total_cm']:.0f}", f"{c['longest_cm']:.1f} / {w['longest_cm']:.1f}", len(c["tracts"]), len(w["tracts"]), ov, f"{c['estimate']} / {w['estimate']}", f"{LEVEL[c['estimate_reliability']]} / {LEVEL[w['estimate_reliability']]}"])
        table(["Persona", "FROH chip / genoma", "Total cM", "Más largo cM", "Tramos chip", "Tramos genoma", "Del chip en el genoma (cM)", "Estimación", "Nivel"], tab)
        same = sum(c["estimate"] == w["estimate"] for _, c, w in pairs)
        p(f"Misma estimación: {same} de {len(pairs)}. Diferencia de total cM (mediana): {st.median(abs(c['total_cm'] - w['total_cm']) for _, c, w in pairs):.1f}.")
        p("")
    giab = reports(b / "accuracy" / "giab_ext")
    if giab:
        p("### GIAB: como de chip frente al VCF entero")
        tab = []
        for k, s in sorted(giab.items()):
            e = s.get("extras")
            if not e:
                continue
            r = e["roh"]
            tab.append([k, r["markers"], f"{r['froh'] * 100:.2f} %", f"{r['total_cm']:.0f}", f"{r['longest_cm']:.1f}", len(r["tracts"]), r["estimate"], LEVEL[r["estimate_reliability"]], f"{e['sex']['findings'][0]['kind']}"])
        table(["Fichero", "Posiciones", "FROH", "Total cM", "Más largo cM", "Tramos", "Estimación", "Nivel", "Sexo"], tab)


def overlap(a, b):
    """cM de los tramos del chip que caen dentro de tramos del genoma, sobre el total del chip."""
    tot = sum(t["length_cm"] for t in a)
    if not tot:
        return "—"
    inside = 0.0
    for t in a:
        best = 0
        for u in b:
            if u["chrom_index"] != t["chrom_index"]:
                continue
            lo, hi = max(t["start"], u["start"]), min(t["end"], u["end"])
            if hi > lo:
                best += (hi - lo) / max(1, t["end"] - t["start"])
        inside += t["length_cm"] * min(1, best)
    return f"{round(100 * inside / tot)} %"


# ---------------------------------------------------------------- imputación
def impute_part(b):
    rows = jl(b / "accuracy" / "impute_compare.jsonl")
    if not rows:
        return
    p("## Imputación (cromosomas 20, 21 y 22)")
    bands = ["good", "fair", "poor", "dropped"]
    bname = {"good": "Fiable (≥ 99 %)", "fair": "Con dudas (95-99 %)", "poor": "Poco fiable (90-95 %)", "dropped": "Descartada (< 90 %)"}
    bins = ["<1%", "1-5%", "5-20%", "20-50%"]
    for kind, label in [("giab", "GIAB HG002, HG003 y HG004 (ficheros como de chip, sin errores de chip)"), ("pgp", "PGP: 15 chips de 23andMe v3 frente a su genoma")]:
        v = [r for r in rows if r["kind"] == kind]
        if not v:
            continue
        agg = defaultdict(lambda: [0] * 7)
        for r in v:
            for bd, d in r["counts"].items():
                for mb, c in d.items():
                    for i in range(7):
                        agg[(bd, mb)][i] += c[i]
                        agg[(bd, "all")][i] += c[i]
                        agg[("all_kept" if bd != "dropped" else "x", mb)][i] += c[i]
                        if bd != "dropped":
                            agg[("all_kept", "all")][i] += c[i]
        p(f"### {label}")
        p("Genotipo deducido igual al del genoma (todas las posiciones deducidas, con la referencia incluida):")
        table(["Nivel"] + [f"Frecuencia {x}" for x in bins] + ["Todas"], [[bname[bd]] + [pct(agg[(bd, mb)][1], agg[(bd, mb)][0]) for mb in bins + ["all"]] for bd in bands] + [["**Lo que guarda el programa (≥ 90 %)**"] + [pct(agg[("all_kept", mb)][1], agg[("all_kept", mb)][0]) for mb in bins + ["all"]]])
        p("Solo las deducidas con el alelo alternativo (lo que se ve en los apartados):")
        table(["Nivel"] + [f"Frecuencia {x}" for x in bins] + ["Todas"], [[bname[bd]] + [pct(agg[(bd, mb)][3], agg[(bd, mb)][2]) for mb in bins + ["all"]] for bd in bands] + [["**≥ 90 %**"] + [pct(agg[("all_kept", mb)][3], agg[("all_kept", mb)][2]) for mb in bins + ["all"]]])
        p("Del alelo alternativo que tiene el genoma, cuánto deduce igual el programa con ≥ 90 % (sensibilidad):")
        tot_alt = {mb: sum(agg[(bd, mb)][4] for bd in bands) for mb in bins + ["all"]}
        kept_alt = {mb: sum(agg[(bd, mb)][5] for bd in bands if bd != "dropped") for mb in bins + ["all"]}
        table(["", *[f"Frecuencia {x}" for x in bins], "Todas"], [["Deducido igual"] + [pct(kept_alt[mb], tot_alt[mb]) for mb in bins + ["all"]]])
        share = {bd: agg[(bd, "all")][0] for bd in bands}
        tot = sum(share.values())
        p("Reparto de las posiciones con verdad:", ", ".join(f"{bname[bd]} {100 * share[bd] / tot:.1f} %" for bd in bands), f"(total {tot:,}).".replace(",", "."))
        p("")
    s = jl(b / "accuracy" / "impute.jsonl")
    if s:
        p("Tiempo de imputación (3 cromosomas):", ", ".join(f"{r['id']} {r['impute_seconds']:.0f} s" for r in s))
        p("")


# ---------------------------------------------------------------- familia
def family_part(b):
    rows = jl(b / "accuracy" / "kgfam_family.jsonl")
    if not rows:
        return
    p("## Familia")
    p("### Tríos de 1000 Genomes")
    tab = []
    for r in rows:
        pc = r.get("phase_check") or {}
        c = pc.get("counts", {})
        het_ok, het_bad = c.get("het_right", 0), c.get("het_wrong", 0)
        guess = c.get("het_right_unknowable_with_these_files", 0) + c.get("het_wrong_unknowable_with_these_files", 0) + c.get("het_unknowable", 0)
        conf = ", ".join(f"{'sí' if ok else 'no' if ok is False else '?'}" for _, ok in (r.get("parents_confirmed") or []))
        kf = r.get("kin_father") or {}
        km = r.get("kin_mother") or {}
        tab.append([r["child"], r["pop"], r["test"], r["child_format"], conf, f"{kf.get('relationship', '—')} / {km.get('relationship', '—')}", LEVEL.get(r.get("phase_reliability"), "—"), r.get("compared"), r.get("het"), r.get("phased"), r.get("inconsistent"),
                    pct(het_ok, het_ok + het_bad) if pc else "—", guess if pc else "—", f"{pc.get('knowable_het_not_phased', '—')}/{pc.get('knowable_het', '—')}" if pc else "—"])
    table(["Hijo", "Población", "Prueba", "Formato del hijo", "Padres confirmados", "Parentesco padre / madre", "Nivel", "Comparadas", "Heterocigotas", "Separadas", "Incoherentes", "Separadas bien", "Separadas sin poder saberlo", "Separables no separadas"], tab)
    orig = Counter()
    for r in rows:
        # Con el hijo en GRCh38 la posición de la variante es la de GRCh38 (la verdad está en
        # GRCh37), y con un solo padre la verdad «los dos» no se puede ver: solo los tríos.
        if r["test"] not in ("trio", "trio_child_ancestrydna", "trio_ftdna"):
            continue
        for o in r.get("origins") or []:
            if o.get("truth"):
                orig[(o["origin"], o["truth"], o["reliability"])] += 1
    if orig:
        p("Origen de las variantes de enfermedad (programa, verdad, nivel):", ", ".join(f"{a}/{t}/{LEVEL.get(l, l)} {n}" for (a, t, l), n in orig.most_common()))
        p("")
    g = jl(b / "accuracy" / "giab_trio.jsonl")
    if g:
        p("### GIAB: HG002 con HG003 (padre) y HG004 (madre)")
        tab = []
        for r in g:
            conf = ", ".join(f"{'sí' if ok else 'no' if ok is False else '?'}" for _, ok in (r.get("parents_confirmed") or []))
            kf, km = r.get("kin_father") or {}, r.get("kin_mother") or {}
            tab.append([r["case"], conf, f"{kf.get('relationship', kf.get('error', '—'))} / {km.get('relationship', km.get('error', '—'))}", LEVEL.get(r.get("phase_reliability"), "—"), r.get("compared"), r.get("het"), r.get("phased"), r.get("inconsistent"), f"{100 * (r.get('inconsistent') or 0) / max(1, r.get('compared') or 0):.3f} %", f"{r['seconds']:.0f} s"])
        table(["Caso", "Padres confirmados", "Parentesco", "Nivel", "Comparadas", "Heterocigotas", "Separadas", "Incoherentes", "% incoherentes", "Tiempo"], tab)


# ---------------------------------------------------------------- poligénico e historia
def poly_compare(a, c):
    """Puntuaciones en los dos informes: lista de (id, nivel a, nivel c, percentil a, percentil c)."""
    sa = {s["id"]: s for s in a["scores"]}
    out = []
    for s in c["scores"]:
        if s["id"] in sa:
            x = sa[s["id"]]
            out.append((s["id"], x["reliability"], s["reliability"], x["percentile"], s["percentile"], x["z"], s["z"]))
    return out


def poly_table(pairs_list, label):
    by = defaultdict(list)
    for a, c in pairs_list:
        for sid, ra, rc, pa, pc_, za, zc in poly_compare(a, c):
            d = abs(pa - pc_)
            by[ra].append((d, ra == rc, abs(za - zc)))
            by["all"].append((d, ra == rc, abs(za - zc)))
    tab = []
    for l in LEVELS + ["all"]:
        v = by[l]
        if not v:
            continue
        ds = [x[0] for x in v]
        tab.append([LEVEL.get(l, "Todas"), len(v), f"{st.median(ds):.1f}", f"{max(ds):.1f}", pct(sum(d <= 5 for d in ds), len(ds)), pct(sum(d <= 10 for d in ds), len(ds)), pct(sum(x[1] for x in v), len(v)), f"{st.median(x[2] for x in v):.3f}"])
    p(f"Percentil de cada puntuación, {label}:")
    table(["Nivel (del primero)", "Puntuaciones", "Diferencia (mediana, puntos)", "Diferencia máx.", "≤ 5 puntos", "≤ 10 puntos", "Mismo nivel", "Diferencia de z (mediana)"], tab)


def hist_table(pairs_list, label):
    n = same_gt = same_copies = only_a = only_c = same_ev = 0
    diffs = []
    for name, a, c in pairs_list:
        va = {v["id"]: v for v in a["variants"]}
        vc = {v["id"]: v for v in c["variants"]}
        for k, v in va.items():
            if k not in vc:
                only_a += 1
                continue
            w = vc[k]
            n += 1
            same_gt += "".join(sorted(v["genotype"])) == "".join(sorted(w["genotype"]))
            same_copies += v["copies"] == w["copies"]
            same_ev += v["evidence"] == w["evidence"]
            if v["copies"] != w["copies"]:
                diffs.append(f"{name} {k} {v['genotype']}/{w['genotype']}")
        only_c += sum(k not in va for k in vc)
    p(f"Variantes de Historia, {label}: {n} leídas en los dos; mismo genotipo {pct(same_gt, n)}; mismas copias {pct(same_copies, n)}; mismo nivel de la prueba {pct(same_ev, n)}; solo en el primero {only_a}; solo en el segundo {only_c}.")
    if diffs:
        p("Copias distintas:", "; ".join(diffs[:30]))
    p("")


def poly_hist_part(b):
    chip, wgs = reports(b / "accuracy" / "pgp_chip_ehp"), reports(b / "accuracy" / "pgp_wgs_ehp")
    both = [hu for hu in chip if hu in wgs]
    p("## Riesgo poligénico")
    if both:
        poly_table([(chip[h]["polygenic"], wgs[h]["polygenic"]) for h in both if chip[h].get("polygenic") and wgs[h].get("polygenic")], f"chip frente al genoma de la misma persona (PGP, {len(both)} personas)")
        anc = []
        for h in both:
            ca = {c["code"]: c["share"] for c in chip[h]["polygenic"]["ancestry"]["components"]}
            wa = {c["code"]: c["share"] for c in wgs[h]["polygenic"]["ancestry"]["components"]}
            anc.append(max(abs(ca.get(k, 0) - wa.get(k, 0)) for k in set(ca) | set(wa)))
        p(f"Mezcla de continentes que usa el apartado: diferencia máxima entre chip y genoma {max(anc) * 100:.1f} puntos (mediana {st.median(anc) * 100:.1f}).")
        p("")
    fm = reports(b / "accuracy" / "formats_ehp")
    if fm:
        byf = defaultdict(list)
        for k, s in fm.items():
            sample, f = k.split(".", 1)
            base = fm.get(f"{sample}.23andme")
            if f != "23andme" and base and s.get("polygenic") and base.get("polygenic"):
                byf[f].append((base["polygenic"], s["polygenic"]))
        for f, v in sorted(byf.items()):
            poly_table(v, f"23andMe frente a {f} (12 personas del banco)")
    p("## Historia")
    if both:
        hist_table([(h, chip[h]["history"], wgs[h]["history"]) for h in both if chip[h].get("history") and wgs[h].get("history")], f"chip frente al genoma de la misma persona (PGP, {len(both)} personas)")
    if fm:
        byf = defaultdict(list)
        for k, s in fm.items():
            sample, f = k.split(".", 1)
            base = fm.get(f"{sample}.23andme")
            if f != "23andme" and base and s.get("history") and base.get("history"):
                byf[f].append((sample, base["history"], s["history"]))
        for f, v in sorted(byf.items()):
            hist_table(v, f"23andMe frente a {f}")
        # ROH y sexo por formato.
        p("## Extras por formato (frente a 23andMe)")
        tab = []
        for f in sorted({k.split(".", 1)[1] for k in fm}):
            if f == "23andme":
                continue
            n = sex_eq = est_eq = 0
            dcm = []
            for k, s in fm.items():
                sample, g = k.split(".", 1)
                base = fm.get(f"{sample}.23andme")
                if g != f or not base or not s.get("extras") or not base.get("extras"):
                    continue
                n += 1
                sex_eq += s["extras"]["sex"]["findings"][0]["kind"] == base["extras"]["sex"]["findings"][0]["kind"]
                est_eq += s["extras"]["roh"]["estimate"] == base["extras"]["roh"]["estimate"]
                dcm.append(abs(s["extras"]["roh"]["total_cm"] - base["extras"]["roh"]["total_cm"]))
            if n:
                tab.append([f, n, f"{sex_eq}/{n}", f"{est_eq}/{n}", f"{max(dcm):.1f}"])
        table(["Formato", "Personas", "Mismo sexo", "Misma estimación de ROH", "Diferencia máx. de ROH (cM)"], tab)
    secs = defaultdict(list)
    for d in ("pgp_chip_ehp", "pgp_wgs_ehp", "formats_ehp"):
        for f in (b / "accuracy" / d).glob("*.json") if (b / "accuracy" / d).exists() else []:
            v = json.load(open(f, encoding="utf-8"))
            for s in v.get("sections", []):
                secs[s["section"]].append(s["seconds"])
    if secs:
        p("Tiempo por fichero (mediana):", ", ".join(f"{k} {st.median(v):.1f} s" for k, v in secs.items()))
        p("")


def main(bench):
    b = Path(bench)
    for f in (sex_part, kinship_part, roh_part, impute_part, family_part, poly_hist_part):
        try:
            f(b)
        except Exception as e:  # una parte sin datos no tumba las demás
            p(f"(error en {f.__name__}: {e!r})")
            raise
    (b / "accuracy" / "resumen_extras.md").write_text("\n".join(OUT) + "\n", encoding="utf-8")
    print("\n".join(OUT))


if __name__ == "__main__":
    main(sys.argv[1])
