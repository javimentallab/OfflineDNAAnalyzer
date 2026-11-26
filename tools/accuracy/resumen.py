"""Tablas de aciertos de los apartados de origen (docs/aciertos-origen.md).

Lee las líneas JSON que escribe `dna-testbench accuracy …` en
testdata/public/testbench/accuracy/ y escribe en la misma carpeta `resumen.md` (las tablas) y
`resumen_*.tsv` (los recuentos). Uso:

    python -I tools/accuracy/resumen.py [carpeta del banco]

La verdad de cada población de 1000 Genomes está en POP (país de sus antepasados, región del
mundo, componente de 1000 Genomes y continente, como los nombra el programa).
"""

import collections
import json
import os
import sys

BENCH = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "..", "..", "testdata", "public", "testbench")
ACC = os.path.join(BENCH, "accuracy")
LEVELS = ["good", "fair", "poor"]
LEVEL_ES = {"good": "Fiable", "fair": "Con dudas", "poor": "Poco fiable", "all": "Todos"}
# Tramos de la suma de la región o el continente, que el programa no clasifica: se cuentan por
# su valor, sin nivel de fiabilidad (Fiable / Con dudas / Poco fiable son solo los del programa).
SHARE_BANDS = ["50+", "30-50", "<30"]
SHARE_ES = {"50+": "Suma desde el 50 %", "30-50": "Del 30 al 50 %", "<30": "Menos del 30 %"}


def share_band(share):
    return "50+" if share >= 0.5 else "30-50" if share >= 0.3 else "<30"

# Población: país (ISO), región del mundo, componente de 1000 Genomes, continente. Las
# mezcladas (MIX) solo cuentan para la población más parecida.
POP = {
    "GBR": ("GB", "british_isles", "kg_nw_europe", "europe"),
    "CEU": (None, "british_isles|west_central_europe|north_europe", "kg_nw_europe", "europe"),
    "FIN": ("FI", "north_europe", "kg_finland", "europe"),
    "IBS": ("ES", "iberia", "kg_iberia", "europe"),
    "TSI": ("IT", "italy", "kg_italy", "europe"),
    "YRI": ("NG", "west_central_africa", "kg_nigeria", "africa"),
    "ESN": ("NG", "west_central_africa", "kg_nigeria", "africa"),
    "GWD": ("GM", "west_central_africa", "kg_west_africa", "africa"),
    "MSL": ("SL", "west_central_africa", "kg_west_africa", "africa"),
    "LWK": ("KE", "east_africa", "kg_east_africa", "africa"),
    "CHB": ("CN", "east_asia", "kg_china", "east_asia"),
    "CHS": ("CN", "east_asia", "kg_china", "east_asia"),
    "CDX": ("CN", "east_asia", "kg_se_asia", "east_asia"),
    "KHV": ("VN", "southeast_asia", "kg_se_asia", "east_asia"),
    "JPT": ("JP", "east_asia", "kg_japan", "east_asia"),
    "GIH": ("IN", "south_asia", "kg_gujarat", "south_asia"),
    "PJL": ("PK", "south_asia", "kg_punjab", "south_asia"),
    "BEB": ("BD", "south_asia", "kg_bengal", "south_asia"),
    "STU": ("LK", "south_asia", "kg_south_india", "south_asia"),
    "ITU": ("IN", "south_asia", "kg_south_india", "south_asia"),
}
MIX = {"ASW", "ACB", "MXL", "PUR", "CLM", "PEL"}

out_md = []


def say(s=""):
    out_md.append(s)


def load(name):
    p = os.path.join(ACC, name)
    if not os.path.exists(p):
        return []
    # Un caso repetido (una medida que se volvió a lanzar) cuenta una vez: la última.
    by = {}
    with open(p, encoding="utf8") as f:
        for l in f:
            if l.strip():
                r = json.loads(l)
                by[r.get("case")] = r
    return list(by.values())


def num(x):
    """Entero con punto de millares."""
    return f"{x:,}".replace(",", ".")


def pct(h, n):
    return "—" if n == 0 else f"{100 * h / n:.0f} %"


class Tally:
    """Aciertos por clave (tabla) y nivel."""

    def __init__(self):
        self.n = collections.Counter()
        self.h = collections.Counter()

    def add(self, key, level, hit):
        for lv in (level, "all"):
            self.n[(key, lv)] += 1
            self.h[(key, lv)] += bool(hit)

    def row(self, key, levels=LEVELS):
        return [f"{pct(self.h[(key, lv)], self.n[(key, lv)])} ({self.h[(key, lv)]}/{self.n[(key, lv)]})" for lv in levels + ["all"]]

    def keys(self):
        seen = []
        for k, _ in self.n:
            if k not in seen:
                seen.append(k)
        return seen


def table(title, tally, key_names, first_col, levels=LEVELS, names=LEVEL_ES):
    say(f"**{title}**")
    say()
    say(f"| {first_col} | " + " | ".join(names[lv] for lv in levels) + " | Todos |")
    say("|---|" + "---|" * (len(levels) + 1))
    for k in tally.keys():
        say("| " + " | ".join([key_names(k)] + tally.row(k, levels)) + " |")
    say()


def tsv(name, rows, header):
    with open(os.path.join(ACC, name), "w", encoding="utf8", newline="\n") as f:
        f.write("\t".join(header) + "\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")


# --------------------------------------------------------------------------- Ascendencia

def ho_people_path():
    """`people.tsv` de la AADR Human Origins instalada: `DNA_HO_PEOPLE`, o la carpeta de
    `aadr_ho` en la vista de las bases del banco (`store-view/manifest.json`)."""
    if os.environ.get("DNA_HO_PEOPLE"):
        return os.environ["DNA_HO_PEOPLE"]
    try:
        with open(os.path.join(BENCH, "store-view", "manifest.json"), encoding="utf8") as f:
            folder = json.load(f).get("folders", {}).get("aadr_ho")
    except (OSError, ValueError):
        folder = None
    return os.path.join(folder, "aadr_ho.dataset", "people.tsv") if folder else None


def ho_labels():
    """Etiquetas de la AADR Human Origins de la gente de cada población de 1000 Genomes, o
    None si no se encuentra la lista de la AADR (entonces ese acierto no se puede contar)."""
    panel = os.path.join(BENCH, "kg", "integrated_call_samples_v3.20130502.ALL.panel")
    pop_of = {}
    with open(panel, encoding="utf8") as f:
        next(f)
        for l in f:
            c = l.split("\t")
            pop_of[c[0]] = c[1]
    ho = ho_people_path()
    if not ho or not os.path.exists(ho):
        print(f"AVISO: no encuentro la lista de personas de la AADR Human Origins ({ho or 'sin carpeta de aadr_ho'}; "
              "DNA_HO_PEOPLE): la población más parecida de AADR HO y Estonian Biocentre no se cuenta", file=sys.stderr)
        return None
    labels = collections.defaultdict(set)
    with open(ho, encoding="utf8") as f:
        for l in f:
            if l.startswith("#"):
                continue
            c = l.rstrip("\n").split("\t")
            if c[0] in pop_of:
                labels[pop_of[c[0]]].add(c[2])
    return labels


def ancestry():
    rows = load("ancestry.jsonl") + [r for r in load("ancestry_formats.jsonl") if r.get("refs")]
    if not rows:
        return
    labels = ho_labels()
    say("## Ascendencia")
    say()
    n_people = len({r["sample"] for r in rows if r["positions"] == "chip"})
    say(f"Personas con las posiciones del chip: {n_people}; con todas las posiciones: {len({r['sample'] for r in rows if r['positions'] == 'full'})}.")
    say()
    t_top = Tally()  # componente o país más grande
    t_pop = Tally()  # población más parecida
    t_reg = Tally()  # región o continente
    errors = collections.Counter()
    tie = collections.Counter()
    sites = collections.defaultdict(list)
    detail = []
    for r in rows:
        pop = r["pop"]
        pos = r["positions"]
        truth = POP.get(pop)
        for ref in r["refs"]:
            tab = ref["tab"]
            sites[(tab, pos)].append(ref["sites"])
            # Población más parecida.
            if ref["pops"]:
                p0 = ref["pops"][0]
                if tab == "kg":
                    hit = p0[0] == pop
                elif tab in ("ho", "ebc") and labels is not None:
                    hit = p0[1] in labels.get(pop, set())
                else:
                    hit = None
                if hit is not None:
                    t_pop.add((tab, pos, "mix" if pop in MIX else "pure"), p0[4], hit)
                    if not hit:
                        errors[(f"{tab} población", pop, p0[1] or p0[0])] += 1
            if truth is None:
                continue
            country, region, comp, cont = truth
            if tab in ("ho", "ebc"):
                if ref["countries"] and country:
                    c0 = ref["countries"][0]
                    hit = c0[0] == country
                    t_top.add((tab, pos), c0[4], hit)
                    detail.append((r["sample"], pop, tab, pos, "país", c0[0], f"{c0[1]:.3f}", c0[4], int(hit)))
                    if not hit:
                        errors[(f"{tab} país", pop, c0[0])] += 1
                        own = next((c for c in ref["countries"] if c[0] == country), None)
                        if own and own[2] >= c0[1] or own and own[3] >= c0[2]:
                            tie[(tab, pos)] += 1
                by = collections.Counter()
                for c in ref["comps"]:
                    if c[7]:
                        by[c[7]] += c[1]
                if by:
                    reg, share = by.most_common(1)[0]
                    t_reg.add((tab, pos), share_band(share), reg in region.split("|"))
                    if reg not in region.split("|"):
                        errors[(f"{tab} región", pop, reg)] += 1
            else:
                comps = ref["comps"]
                if not comps:
                    continue
                if tab == "kg":
                    c0 = comps[0]
                    hit = c0[0] == comp
                    t_top.add((tab, pos), c0[4], hit)
                    detail.append((r["sample"], pop, tab, pos, "componente", c0[0], f"{c0[1]:.3f}", c0[4], int(hit)))
                    if not hit:
                        errors[("kg componente", pop, c0[0])] += 1
                        own = next((c for c in comps if c[0] == comp), None)
                        if own and own[3] >= c0[2]:
                            tie[(tab, pos)] += 1
                by = collections.Counter()
                for c in comps:
                    by[c[5]] += c[1]
                cont0, share = by.most_common(1)[0]
                t_reg.add((tab, pos), share_band(share), cont0 == cont)
                if cont0 != cont:
                    errors[(f"{tab} continente", pop, cont0)] += 1
                if tab != "kg":
                    # El componente más grande de HGDP y SGDP: ¿de su continente?
                    c0 = comps[0]
                    t_top.add((tab, pos), c0[4], c0[5] == cont)
    tab_es = {"kg": "1000 Genomes", "hgdp": "HGDP", "sgdp": "SGDP", "ho": "AADR Human Origins", "ebc": "Estonian Biocentre"}
    name = lambda k: f"{tab_es.get(k[0], k[0])}, {k[1]}" + (f", {'mezcladas' if k[2] == 'mix' else 'sin mezcla'}" if len(k) > 2 else "")
    table("Lo más grande de la mezcla: componente de su población (1000 Genomes), país de sus antepasados (AADR HO, Estonian Biocentre) o componente de su continente (HGDP, SGDP). Nivel: el de esa tarjeta.", t_top, name, "Referencia, posiciones")
    table("Población más parecida (la primera de la lista): la suya (1000 Genomes) o una etiqueta de su gente (AADR HO, Estonian Biocentre). Nivel: el de esa tarjeta.", t_pop, name, "Referencia, posiciones")
    if labels is None:
        say("**Sin la lista de personas de la AADR Human Origins: la población más parecida de AADR HO y Estonian Biocentre no se ha contado.**")
        say()
    table("Región del mundo (AADR HO, Estonian Biocentre) o continente (1000 Genomes, HGDP, SGDP) que suma más. El programa no da nivel a esta suma: por tramos de la suma, sin nivel.", t_reg, name, "Referencia, posiciones", SHARE_BANDS, SHARE_ES)
    say("Fallos en los que el valor verdadero cabe en el margen de error del mostrado (empate dentro del intervalo):")
    say()
    for k, v in sorted(tie.items()):
        say(f"- {name(k)}: {v}")
    say()
    say("Posiciones usadas (mediana) por referencia:")
    say()
    for k, v in sorted(sites.items()):
        v = sorted(v)
        say(f"- {name(k)}: {num(v[len(v) // 2])}")
    say()
    say("Errores más frecuentes (referencia y lectura, población, lo que sale):")
    say()
    for (what, pop, got), n in errors.most_common(25):
        say(f"- {what}: {pop} → {got} ({n})")
    say()
    tsv("resumen_ancestry_top.tsv", detail, ["sample", "pop", "tab", "positions", "kind", "top", "share", "level", "hit"])
    # Formatos.
    fm = load("ancestry_formats.jsonl")
    if fm:
        say("Formatos (12 personas del banco):")
        say()
        by = collections.defaultdict(list)
        for r in fm:
            by[r["positions"]].append(r)
        say("| Formato | Posiciones leídas (mediana) | Igual que | Faltan / sobran / distintas frente a 23andMe (mediana) |")
        say("|---|---|---|---|")
        for f, rs in by.items():
            med = lambda k: sorted(x.get(k, 0) for x in rs)[len(rs) // 2]
            same = collections.Counter(x.get("same_as") or "—" for x in rs).most_common(1)[0][0]
            say(f"| {f} | {num(med('read'))} | {same} | {med('missing_vs_23andme')} / {med('extra_vs_23andme')} / {med('differ_vs_23andme')} |")
        say()


# --------------------------------------------------------------------------- Neandertal

# Sankararaman et al. 2014, Nature 507:354, tabla 1 (neandertal, % de autosomas).
SANK2014 = {"CEU": 1.17, "FIN": 1.20, "GBR": 1.15, "IBS": 1.07, "TSI": 1.11, "CHB": 1.40, "CHS": 1.37, "JPT": 1.38, "CLM": 1.14, "MXL": 1.22, "PUR": 1.05, "LWK": 0.08, "ASW": 0.34}


def archaic():
    rows = load("archaic.jsonl")
    if not rows:
        return
    say("## Neandertal y denisovano")
    say()
    by = collections.defaultdict(lambda: collections.defaultdict(list))
    # El chip de las personas que también se midieron con todas las posiciones: completo y chip
    # se comparan en las mismas personas (las de completo son solo la primera de cada población).
    full_people = {r["sample"] for r in rows if r["positions"] == "full"}
    levels = collections.Counter()
    for r in rows:
        for e in r["estimates"]:
            by[(r["positions"], e["class"])][r["pop"]].append(e["percent"])
            by[(r["positions"], e["class"])]["#" + r["super_pop"]].append(e["percent"])
            if r["positions"] == "chip" and r["sample"] in full_people:
                by[("chip_of_full", e["class"])][r["pop"]].append(e["percent"])
                by[("chip_of_full", e["class"])]["#" + r["super_pop"]].append(e["percent"])
            levels[(r["positions"], e["class"], e["level"])] += 1
    order = ["#EUR", "#EAS", "#SAS", "#AMR", "#AFR", "IBS", "TSI", "CEU", "GBR", "FIN", "CHB", "CHS", "CDX", "JPT", "KHV", "BEB", "GIH", "ITU", "PJL", "STU", "MXL", "PUR", "CLM", "PEL", "YRI", "LWK", "GWD", "MSL", "ESN", "ACB", "ASW"]
    say("Completo: media de las personas medidas con todas las posiciones y, entre paréntesis, la del chip en esas mismas personas.")
    say()
    say("| Población | n chip | Neandertal chip | n completo | Neandertal completo (chip) | Sankararaman 2014 | Denisovano chip | Denisovano completo (chip) |")
    say("|---|---|---|---|---|---|---|---|")
    rows_tsv = []
    m = lambda v: sum(v) / len(v) if v else float("nan")
    for p in order:
        nc = by[("chip", "neanderthal")].get(p, [])
        if not nc:
            continue
        keys = [("chip", "neanderthal"), ("full", "neanderthal"), ("chip_of_full", "neanderthal"), ("chip", "denisovan"), ("full", "denisovan"), ("chip_of_full", "denisovan")]
        vals = [m(by[k].get(p, [])) for k in keys]
        nf = len(by[("full", "neanderthal")].get(p, []))
        ref = SANK2014.get(p, "")
        f = lambda x: "—" if x != x else f"{x:.2f} %"
        say(f"| {p.lstrip('#') + (' (media)' if p.startswith('#') else '')} | {len(nc)} | {f(vals[0])} | {nf} | {f(vals[1])} ({f(vals[2])}) | {ref and f'{ref:.2f} %'} | {f(vals[3])} | {f(vals[4])} ({f(vals[5])}) |")
        rows_tsv.append([p, len(nc), nf] + [f"{v:.4f}" for v in vals] + [ref])
    say()
    tsv("resumen_archaic.tsv", rows_tsv, ["pop", "n", "n_full", "nea_chip", "nea_full", "nea_chip_of_full", "den_chip", "den_full", "den_chip_of_full", "sankararaman2014"])
    say("Niveles:")
    say()
    for (pos, c, lv), n in sorted(levels.items()):
        say(f"- {pos}, {c}: {LEVEL_ES[lv]} {n}")
    say()


# --------------------------------------------------------------------------- Haplogrupos

def haplo():
    rows = load("haplo_kg.jsonl")
    old = load("haplo_aadr.jsonl")
    if not rows and not old:
        return
    say("## Haplogrupos")
    say()
    kinds = ["exact", "descendant", "ancestor", "other", "missing"]
    kind_es = {"exact": "exacto", "descendant": "más concreto", "ancestor": "antepasado", "other": "otra rama", "missing": "sin dato"}

    def tab(title, items):
        c = collections.Counter()
        lv_n = collections.Counter()
        anc_levels = collections.Counter()
        for lv, rel in items:
            k = rel["kind"] if rel else "missing"
            c[(lv, k)] += 1
            c[("all", k)] += 1
            lv_n[lv] += 1
            lv_n["all"] += 1
            if k == "ancestor":
                anc_levels[min(rel["levels"], 6)] += 1
        say(f"**{title}**")
        say()
        say("| Nivel | n | " + " | ".join(kind_es[k] for k in kinds) + " |")
        say("|---|---|" + "---|" * len(kinds))
        for lv in LEVELS + ["all"]:
            if lv_n[lv]:
                say(f"| {LEVEL_ES[lv]} | {lv_n[lv]} | " + " | ".join(f"{pct(c[(lv, k)], lv_n[lv])} ({c[(lv, k)]})" for k in kinds) + " |")
        say()
        if anc_levels:
            say("Antepasado correcto, niveles por encima de la verdad: " + ", ".join(f"{k if k < 6 else '6 o más'}: {v}" for k, v in sorted(anc_levels.items())))
            say()

    for pos in ["chip", "full"]:
        ys = [(r[pos]["y"]["level"], r[pos].get("y_rel")) for r in rows if r["male"] and pos in r and "y" in r[pos] and r[pos]["y"]["status"] == "ok"]
        noy = sum(1 for r in rows if r["male"] and pos in r and r[pos].get("y", {}).get("status") != "ok")
        if ys:
            tab(f"Y de 1000 Genomes, {pos} (frente a la rama de YFull del SNP de Poznik et al. 2016); sin resultado: {noy}", ys)
    mts = [(r["chip"]["mt"]["level"], r["chip"].get("mt_rel")) for r in rows if "chip" in r and "mt" in r["chip"] and r["chip"]["mt"]["status"] == "ok"]
    if mts:
        tab("Mitocondria de 1000 Genomes, chip (frente a la secuencia completa clasificada por el programa)", mts)
    for pos in ["chip", "full"]:
        ys = [(r[pos]["y"]["level"], r[pos].get("y_rel")) for r in old if pos in r and r[pos]["y"]["status"] == "ok" and r.get("y_truth")]
        noy = sum(1 for r in old if pos in r and r[pos]["y"]["status"] != "ok")
        if ys:
            tab(f"Y de hombres antiguos de la AADR, {pos} (frente al haplogrupo terminal de la AADR); sin resultado: {noy}", ys)


# --------------------------------------------------------------------------- Poblaciones antiguas

def ancient_near():
    rows = load("ancient_near.jsonl")
    if not rows:
        return
    say("## Poblaciones antiguas: grupos más cercanos")
    say()
    t = Tally()
    t_lv = Tally()
    for r in rows:
        own = r["group"]
        cult = set(r["cultures"])
        g0 = r["top_groups"][0]
        same = g0["group"] == own
        close = same or (g0["period"] == r["period"] and g0["region"] == r["region"])
        cultural = same or bool(cult & set(g0["cultures"]))
        t.add((r["positions"], "su grupo"), g0["level"], same)
        t.add((r["positions"], "su grupo, entre los 5 primeros"), g0["level"], r["own_rank"] is not None and r["own_rank"] <= 5)
        t.add((r["positions"], "mismo periodo y región"), g0["level"], close)
        t.add((r["positions"], "misma región (cualquier periodo)"), g0["level"], same or g0["region"] == r["region"])
        t.add((r["positions"], "misma cultura"), g0["level"], cultural)
        p0 = r["top_people"][0]
        t.add((r["positions"], "persona más cercana de su grupo"), g0["level"], p0["group"] == own)
        t.add((r["positions"], "persona más cercana del mismo periodo y región"), g0["level"], p0["group"] == own or (p0["period"] == r["period"] and p0["region"] == r["region"]))
        for lv, g in r["first_of_level"].items():
            t_lv.add((r["positions"], "su grupo"), lv, g["group"] == own)
            t_lv.add((r["positions"], "mismo periodo y región"), lv, g["group"] == own or (g["period"] == r["period"] and g["region"] == r["region"]))
    table("El primero de la lista (nivel: el de ese grupo)", t, lambda k: f"{k[0]}: {k[1]}", "Posiciones: acierto")
    table("El primero de cada pestaña de nivel", t_lv, lambda k: f"{k[0]}: {k[1]}", "Posiciones: acierto")
    by_period = collections.defaultdict(lambda: [0, 0])
    for r in rows:
        if r["positions"] == "chip":
            g0 = r["top_groups"][0]
            by_period[r["period"]][0] += 1
            by_period[r["period"]][1] += g0["group"] == r["group"] or (g0["period"] == r["period"] and g0["region"] == r["region"])
    ranks = sorted(r["own_rank"] or 10**6 for r in rows if r["positions"] == "chip")
    say(f"Puesto de su propio grupo (chip), entre {num(rows[0]['groups'])} grupos: mediana {ranks[len(ranks) // 2]}, el 75 % en el puesto {ranks[3 * len(ranks) // 4]} o antes.")
    say()
    say("Por periodo (chip, mismo periodo y región): " + "; ".join(f"{p} {pct(h, n)} ({h}/{n})" for p, (n, h) in sorted(by_period.items())))
    say()


def share_of(fit, key):
    if not fit:
        return None
    return sum(p[1] for p in fit["parts"] if p[0] == key)


def ancient_peoples():
    rows = load("ancient_peoples.jsonl")
    if not rows:
        return
    say("## Pueblos de la historia (personas antiguas apartadas)")
    say()
    t = Tally()
    cand = collections.Counter()
    errors = collections.Counter()
    empty = collections.Counter()
    for r in rows:
        key = r["people"]
        for scope, fit_key, cond in [("época", "era_fit", True), ("todas las épocas", "all", r["in_all_eras"])]:
            if not cond:
                continue
            for zone in ["world", "area"]:
                f = r[fit_key][zone]
                if f and not f["parts"]:
                    empty[(r["positions"], scope, zone)] += 1
                if not f or not f["parts"]:
                    continue
                listed = key in (f["candidates"] if zone == "area" else f["pool"])
                pre = key in f["candidates"]
                cand[(r["positions"], scope, zone, "candidato")] += listed
                cand[(r["positions"], scope, zone, "preseleccionado")] += pre
                cand[(r["positions"], scope, zone, "n")] += 1
                s = share_of(f, key) or 0
                top = max(f["parts"], key=lambda p: p[1])
                k = (r["positions"], scope, "mundial" if zone == "world" else "su zona")
                t.add(k + ("la mayor parte",), f["level"], top[0] == key)
                t.add(k + ("50 % o más",), f["level"], s >= 0.5)
                t.add(k + ("algo (más de 0)",), f["level"], s > 0)
                if top[0] != key:
                    errors[(scope, zone, key, top[0])] += 1
    table("¿Su pueblo es la mayor parte de la mezcla? (nivel: el del ajuste)", t, lambda k: f"{k[0]}, {k[1]}, {k[2]}: {k[3]}", "Posiciones, mezcla, zona: acierto")
    say("Sin resultado (muy pocas posiciones en común): " + "; ".join(f"{k[0]}, {k[1]}, {k[2]}: {v}" for k, v in sorted(empty.items())) + ".")
    say()
    say("Su pueblo entre los candidatos (zona: lista de la zona; mundial: los 77 pueblos y, entre paréntesis, los 16 preseleccionados):")
    say()
    seen = sorted({k[:3] for k in cand})
    for k in seen:
        n = cand[k + ("n",)]
        say(f"- {k[0]}, {k[1]}, {k[2]}: {pct(cand[k + ('candidato',)], n)} ({pct(cand[k + ('preseleccionado',)], n)} preseleccionado)")
    say()
    say("Errores más frecuentes (mezcla, zona, pueblo verdadero → mayor parte):")
    say()
    for (scope, zone, key, got), n in errors.most_common(25):
        say(f"- {scope}, {zone}: {key} → {got} ({n})")
    say()
    by_era = collections.defaultdict(lambda: [0, 0])
    for r in rows:
        f = r["era_fit"]["area"]
        if r["positions"] == "chip" and f and f["parts"]:
            by_era[r["era"]][0] += 1
            by_era[r["era"]][1] += max(f["parts"], key=lambda p: p[1])[0] == r["people"]
    say("Por época (chip, su zona, la mayor parte): " + "; ".join(f"{e} {pct(h, n)} ({h}/{n})" for e, (n, h) in by_era.items()))
    say()
    pos_n = collections.defaultdict(list)
    for r in rows:
        pos_n[r["positions"]].append(r["calls"])
    for k, v in pos_n.items():
        v = sorted(v)
        say(f"Posiciones de cada prueba, {k}: mediana {num(v[len(v) // 2])}, de {num(v[0])} a {num(v[-1])}.")
    say()


# Mathieson et al. 2015 (Nature 528:499, Métodos): HG / EF / estepa en 1000 Genomes.
MATHIESON = {"CEU": (0.196, 0.257, 0.547), "GBR": (0.362, 0.229, 0.409), "IBS": (0.0, 0.686, 0.314), "TSI": (0.0, 0.645, 0.355)}
# Haak et al. 2015 (SI 9, figura S9.25c): WHG / EN / Yamnaya, en la población más cercana.
HAAK = {"GBR": ("English", 0.139, 0.446, 0.415), "IBS": ("Spanish", 0.0, 0.777, 0.223), "TSI": ("Tuscan", 0.0, 0.728, 0.272), "FIN": ("Finnish", 0.322, 0.0, 0.678)}


def ancient_kg():
    rows = load("ancient_kg.jsonl")
    if not rows:
        return
    say("## Poblaciones antiguas con personas de 1000 Genomes")
    say()
    eu = collections.defaultdict(lambda: collections.defaultdict(list))
    fits = collections.Counter()
    for r in rows:
        m = next((x for x in r["models"] if x["id"] == "europe"), None)
        if m and m["parts"]:
            d = {p[0]: p[1] for p in m["parts"]}
            eu[(r["pop"], r["positions"])]["whg"].append(d.get("whg", 0))
            eu[(r["pop"], r["positions"])]["anatolia_n"].append(d.get("anatolia_n", 0))
            eu[(r["pop"], r["positions"])]["steppe"].append(d.get("steppe", 0))
            eu[(r["pop"], r["positions"])]["level"].append(m["level"])
    say("Modelo de Europa (Haak et al. 2015: WHG, agricultores de Anatolia, estepa), media de las personas:")
    say()
    say("| Población | Posiciones | n | WHG | Agricultores | Estepa | Fiable | Mathieson 2015 (HG / EF / estepa) | Haak 2015, fig. S9.25c (WHG / EN / Yamnaya) |")
    say("|---|---|---|---|---|---|---|---|---|")
    m = lambda v: sum(v) / len(v) if v else float("nan")
    for pop in ["CEU", "GBR", "IBS", "TSI", "FIN"]:
        for pos in ["full", "chip"]:
            d = eu.get((pop, pos))
            if not d:
                continue
            mt = MATHIESON.get(pop)
            hk = HAAK.get(pop)
            good = sum(1 for x in d["level"] if x == "good")
            say(f"| {pop} | {pos} | {len(d['whg'])} | {100 * m(d['whg']):.0f} % | {100 * m(d['anatolia_n']):.0f} % | {100 * m(d['steppe']):.0f} % | {good} | "
                + (" / ".join(f"{100 * x:.0f} %" for x in mt) if mt else "—") + " | " + (f"{hk[0]}: " + " / ".join(f"{100 * x:.0f} %" for x in hk[1:]) if hk else "—") + " |")
    say()
    # Estabilidad de los pueblos: la mayor parte con el chip y con todas las posiciones.
    by = collections.defaultdict(dict)
    for r in rows:
        by[r["sample"]][r["positions"]] = r
    same = collections.Counter()
    diffs = collections.defaultdict(list)
    for s, d in by.items():
        if "full" not in d or "chip" not in d:
            continue
        pairs = [("todas las épocas, mundial", d["full"]["peoples_world"], d["chip"]["peoples_world"])]
        for ef in d["full"]["by_era"] or []:
            ec = next((x for x in d["chip"]["by_era"] or [] if x["era"] == ef["era"]), None)
            if ec:
                pairs.append((f"{ef['era']}, mundial", ef["world"], ec["world"]))
        for name, a, b in pairs:
            if not a or not b or not a["parts"] or not b["parts"]:
                continue
            ta = max(a["parts"], key=lambda p: p[1])[0]
            tb = max(b["parts"], key=lambda p: p[1])[0]
            same[(name, "n")] += 1
            same[(name, "igual")] += ta == tb
            keys = {p[0] for p in a["parts"]} | {p[0] for p in b["parts"]}
            diffs[name].append(sum(abs((share_of(a, k) or 0) - (share_of(b, k) or 0)) for k in keys) / 2)
            same[(name, "nivel igual")] += a["level"] == b["level"]
    say("Pueblos de la historia de la gente de 1000 Genomes: ¿sale el mismo pueblo como mayor parte con el chip que con todas las posiciones?")
    say()
    say("| Mezcla | Personas | Misma mayor parte | Mismo nivel | Diferencia media de las partes |")
    say("|---|---|---|---|---|")
    for name in diffs:
        n = same[(name, "n")]
        dv = diffs[name]
        say(f"| {name} | {n} | {pct(same[(name, 'igual')], n)} | {pct(same[(name, 'nivel igual')], n)} | {100 * sum(dv) / len(dv):.0f} puntos |")
    say()


def formats():
    """Los 12 ficheros del banco en cada formato (`dna-testbench run`, carpeta out/): ¿da cada
    formato lo mismo que el 23andMe en Haplogrupos, Neandertal y Poblaciones antiguas?"""
    d = os.path.join(BENCH, "out")
    if not os.path.isdir(d):
        return
    vals = collections.defaultdict(dict)
    for f in os.listdir(d):
        if not f.endswith(".json") or ".imp." in f:
            continue
        with open(os.path.join(d, f), encoding="utf8") as fh:
            r = json.load(fh)
        v = {}
        for sec in r.get("sections", []):
            rep = sec.get("report")
            if not rep:
                continue
            if sec["section"] == "haplogroups":
                v["Y"] = rep["y"]["haplogroup"] or rep["y"]["status"]
                v["mt"] = rep["mt"]["haplogroup"] or rep["mt"]["status"]
            elif sec["section"] == "archaic":
                for e in rep["estimates"]:
                    v[e["class"]] = round(e["percent"], 2)
            elif sec["section"] == "ancient":
                pw = (rep.get("peoples") or {}).get("world")
                if pw and pw["parts"]:
                    v["pueblos (mundial)"] = max(pw["parts"], key=lambda p: p["share"])["key"]
                for e in (rep.get("peoples") or {}).get("by_period", []):
                    w = e.get("world")
                    if w and w["parts"]:
                        v[f"pueblos ({e['period']})"] = max(w["parts"], key=lambda p: p["share"])["key"]
                eu = next((m for m in rep["models"] if m["id"] == "europe" and m["parts"]), None)
                if eu:
                    v["estepa (Europa)"] = round(next((p["share"] for p in eu["parts"] if p["key"] == "steppe"), 0), 2)
        vals[r["sample"]][r["format"]] = v
    if not vals:
        return
    say()
    same = collections.Counter()
    tot = collections.Counter()
    diffs = []
    for sample, by in vals.items():
        base = by.get("23andme", {})
        for fmt, v in by.items():
            if fmt == "23andme":
                continue
            for k, x in v.items():
                if k not in base:
                    continue
                tot[(fmt, k)] += 1
                same[(fmt, k)] += x == base[k]
                if x != base[k]:
                    diffs.append(f"{sample} {fmt} {k}: {base[k]} → {x}")
    keys = sorted({k for _, k in tot})
    fmts = sorted({f for f, _ in tot})
    if not keys:
        return
    say("## Formatos de fichero (12 personas del banco)")
    say()
    say("| Formato | " + " | ".join(keys) + " |")
    say("|---|" + "---|" * len(keys))
    for f in fmts:
        say(f"| {f} | " + " | ".join(f"{same[(f, k)]}/{tot[(f, k)]}" if tot[(f, k)] else "—" for k in keys) + " |")
    say()
    say("Cada casilla: personas con el mismo resultado que con el 23andMe / personas. Diferencias:")
    say()
    for x in diffs[:40]:
        say(f"- {x}")
    say()


if __name__ == "__main__":
    ancestry()
    ancient_near()
    ancient_peoples()
    ancient_kg()
    archaic()
    haplo()
    formats()
    text = "\n".join(out_md) + "\n"
    with open(os.path.join(ACC, "resumen.md"), "w", encoding="utf8", newline="\n") as f:
        f.write(text)
    sys.stdout.reconfigure(encoding="utf-8")
    print(text)
