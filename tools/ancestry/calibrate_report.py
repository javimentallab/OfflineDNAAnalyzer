#!/usr/bin/env python3
"""Tables and thresholds from the readings of `examples/calibrate.rs` (see docs/ancestry-calibration.md).

    python -I tools/ancestry/calibrate_report.py readings_kg.csv readings_hgdp.csv ... [--out report.md]
        [--good 0.90] [--fair 0.60] [--min-n 40]

Each line of the files is one component (or country) found by the analysis of a person taken out of
the reference, with the share it truly had. A reading is *right* (acierto) when the component is truly
there and the share shown is not more than double the truth: truth >= 0.5 * share (a component found
where there is none is wrong whatever its size; one shown smaller than it is, as happens with close
populations that share ancestry, is still right: it is in you). It is *exact* when besides the share is
not less than half of the truth either: |share - truth| <= 0.5 * max(share, truth).

The thresholds are searched on a grid: the loosest rule (the one that classes most readings) for
"Fiable" whose readings are right at least `--good` of the times, and then the loosest for "Con dudas"
among the rest whose readings are right at least `--fair` of the times.

The readings are split in two halves by person (`case`, always the same way): thresholds are searched
on one half and measured on the other, so the rate reported for a found rule is not the one it was
picked for. When a half has fewer than `--min-n` readings there is nothing to split and the report
says so. The program's rules (`old_class`, `new_class`) were set from earlier readings like these: the
report measures them on the measuring half and says that they are not independent of it if those
readings are the same. Only the Python standard library is used.
"""
import csv
import itertools
import math
import sys
import zlib
from collections import defaultdict


def half(r):
    """0: readings to search thresholds on; 1: readings to measure them on. By person, so that the
    components of one analysis never fall on both sides."""
    return zlib.crc32(r["case"].encode("utf-8")) % 2

SCALES = {"imputation_panel": "pops", "hgdp": "pops", "sgdp": "pops", "aadr_ho": "countries", "estonian_biocentre": "countries"}


def load(paths):
    rows = []
    for p in paths:
        with open(p, newline="", encoding="utf-8") as f:
            for r in csv.DictReader(f):
                for k in ("share", "se", "low", "high", "truth", "keep", "minor"):
                    r[k] = float(r[k])
                for k in ("samples", "sites"):
                    r[k] = int(r[k])
                for k in ("cont_share", "cont_truth"):
                    r[k] = float(r.get(k) or 0)
                r["scale"] = SCALES.get(r["base"], "pops")
                s = r["share"]
                r["relw"] = 1.96 * r["se"] / s if s > 0 else 9.9
                r["right"] = r["truth"] > 0 and r["truth"] >= 0.5 * s
                r["exact"] = r["truth"] > 0 and abs(s - r["truth"]) <= 0.5 * max(s, r["truth"])
                r["covered"] = r["low"] - 1e-9 <= r["truth"] <= r["high"] + 1e-9
                r["old"] = old_class(r)
                r["new"] = new_class(r)
                rows.append(r)
    return rows


def old_class(r):
    """The rule before the calibration: 0 Fiable, 1 Con dudas, 2 Poco fiable."""
    q, low, m, n = r["share"], r["low"], r["sites"], r["samples"]
    level = 0
    if m < 2000:
        level = 2
    elif m < 10000:
        level = max(level, 1)
    if q < 0.02:
        level = 2
    elif low <= 0:
        level = 2
    else:
        if q < 0.10:
            level = max(level, 1)
        if r["relw"] > 0.5:
            level = max(level, 1)
    if n < 10:
        level = max(level, 1)
    return level


def new_class(r):
    """The rule set from these measurements (the same as `component_reliability` in the program)."""
    q, m, n = r["share"], r["sites"], r["samples"]
    level = 0
    if m < 3000:
        level = 2
    good = 0.50 if r["scale"] == "countries" else 0.40
    if q < 0.30:
        level = 2
    else:
        if q < good:
            level = max(level, 1)
        if r["relw"] > 0.5:
            level = max(level, 1)
    if n < 5:
        level = max(level, 1)
    return level


def wilson_low(k, n, z=1.64):
    if n == 0:
        return 0.0
    p = k / n
    d = 1 + z * z / n
    c = p + z * z / (2 * n)
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n))
    return (c - h) / d


def rate(rows):
    n = len(rows)
    k = sum(1 for r in rows if r["right"])
    return n, k, (100.0 * k / n if n else float("nan"))


def fmt(rows):
    n, k, p = rate(rows)
    cov = 100.0 * sum(1 for r in rows if r["exact"]) / n if n else float("nan")
    err = 100.0 * sum(abs(r["share"] - r["truth"]) for r in rows) / n if n else float("nan")
    return f"{n} | {p:.0f} % | {cov:.0f} % | {err:.1f}"


def table(title, rows, key, bins, labels=None):
    out = [f"#### {title}", "", "| Tramo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |", "|---|---|---|---|---|"]
    for i, (lo, hi) in enumerate(bins):
        sel = [r for r in rows if lo <= r[key] < hi]
        name = labels[i] if labels else f"{lo} - {hi}"
        out.append(f"| {name} | " + fmt(sel) + " |")
    out.append("")
    return out


PCT = [(0.0, 0.02), (0.02, 0.05), (0.05, 0.10), (0.10, 0.20), (0.20, 0.40), (0.40, 0.70), (0.70, 1.01)]
PCT_L = ["menos de 2 %", "2 - 5 %", "5 - 10 %", "10 - 20 %", "20 - 40 %", "40 - 70 %", "70 - 100 %"]
REL = [(0.0, 0.15), (0.15, 0.25), (0.25, 0.35), (0.35, 0.5), (0.5, 0.75), (0.75, 1.0), (1.0, 99)]
REL_L = ["hasta 15 %", "15 - 25 %", "25 - 35 %", "35 - 50 %", "50 - 75 %", "75 - 100 %", "mas de 100 %"]
SITES = [(0, 2000), (2000, 5000), (5000, 10000), (10000, 20000), (20000, 40000), (40000, 10**9)]
SITES_L = ["menos de 2.000", "2.000 - 5.000", "5.000 - 10.000", "10.000 - 20.000", "20.000 - 40.000", "mas de 40.000"]
PEOPLE = [(0, 5), (5, 10), (10, 20), (20, 50), (50, 10**9)]
PEOPLE_L = ["menos de 5", "5 - 9", "10 - 19", "20 - 49", "50 o mas"]

GRID_Q = [0.02, 0.05, 0.10, 0.15, 0.20, 0.30, 0.40, 0.50, 0.60, 0.70, 0.80]
GRID_W = [0.15, 0.25, 0.35, 0.5, 0.75, 1.0]
GRID_M = [2000, 5000, 10000, 20000]
GRID_N = [1, 5, 10, 20]


def rule(r, q, w, m, n):
    return r["share"] >= q and r["relw"] <= w and r["sites"] >= m and r["samples"] >= n


def search(rows, target, taken, min_n):
    """The loosest (q, w, m, n) whose readings, those not already `taken`, are right at least `target` of the times."""
    best = None
    pool = [r for r in rows if id(r) not in taken]
    for q, w, m, n in itertools.product(GRID_Q, GRID_W, GRID_M, GRID_N):
        sel = [r for r in pool if rule(r, q, w, m, n)]
        if len(sel) < min_n:
            continue
        k = sum(1 for r in sel if r["right"])
        if 100.0 * k / len(sel) >= target * 100 and wilson_low(k, len(sel)) >= target - 0.07:
            score = len(sel)
            if best is None or score > best[0]:
                best = (score, (q, w, m, n), len(sel), 100.0 * k / len(sel))
    return best


def main(argv):
    opt = {}
    i = 0
    while i < len(argv):
        if argv[i].startswith("--") and i + 1 < len(argv):
            opt[argv[i]] = argv[i + 1]
            i += 2
        else:
            i += 1
    paths = [p for p in argv if not p.startswith("--") and p not in opt.values()]
    good = float(opt.get("--good", 0.90))
    fair = float(opt.get("--fair", 0.60))
    min_n = int(opt.get("--min-n", 40))
    rows = load(paths)
    out = ["# Calibracion de la fiabilidad de Ascendencia (medida)", "", f"Lecturas: {len(rows)} (componentes y paises encontrados en personas apartadas de su referencia).", ""]
    by_base = defaultdict(list)
    for r in rows:
        by_base[(r["base"], r["level"])].append(r)
    out += ["## Resumen por base", "", "| Base | Nivel | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |", "|---|---|---|---|---|---|"]
    for (b, lv), v in sorted(by_base.items()):
        out.append(f"| {b} | {lv} | " + fmt(v) + " |")
    out.append("")
    for scale in ("pops", "countries"):
        sub = [r for r in rows if r["scale"] == scale]
        if not sub:
            continue
        title = "Bases por poblaciones (1000 Genomes, HGDP, SGDP)" if scale == "pops" else "Bases por paises (AADR Human Origins, Estonian Biocentre)"
        out += [f"## {title}", ""]
        out += table("Por peso del componente", sub, "share", PCT, PCT_L)
        out += table("Por anchura relativa del intervalo (mitad de la anchura / peso)", [r for r in sub if r["share"] >= 0.02], "relw", REL, REL_L)
        out += table("Por numero de posiciones usadas", sub, "sites", SITES, SITES_L)
        out += table("Por personas de referencia detras del componente", sub, "samples", PEOPLE, PEOPLE_L)
        for kind, kname in (("real", "personas de una sola poblacion (lo real: 100 % de su componente)"), ("mixed", "mezclas simuladas de dos personas (lo real: lo que se mezclo)")):
            out += table(f"Por peso, solo {kname}", [r for r in sub if r["kind"] == kind], "share", PCT, PCT_L)
        # The area (continent) of each component: shares of all its components of one case added up.
        seen = {}
        for r in sub:
            seen[(r["base"], r["level"], r["case"], r["continent"])] = r
        area = [dict(x, share=x["cont_share"], truth=x["cont_truth"], right=(x["cont_truth"] > 0 and x["cont_truth"] >= 0.5 * x["cont_share"])) for x in seen.values() if x["cont_share"] >= 0.005]
        out += ["#### Por peso del area (continente) entera, aciertos con la misma vara", "", "| Tramo | Lecturas | Aciertos |", "|---|---|---|"]
        for (lo, hi), name in zip(PCT, PCT_L):
            sel = [x for x in area if lo <= x["share"] < hi]
            n, k, p = rate(sel)
            out.append(f"| {name} | {n} | {p:.0f} % |")
        out.append("")
        # Weight by width.
        out += ["#### Aciertos por peso y anchura del intervalo", "", "| Peso \\ anchura | " + " | ".join(REL_L[:6]) + " |", "|---|" + "---|" * 6]
        for (lo, hi), name in zip(PCT[1:], PCT_L[1:]):
            cells = []
            for (wl, wh) in REL[:6]:
                sel = [r for r in sub if lo <= r["share"] < hi and wl <= r["relw"] < wh]
                n, k, p = rate(sel)
                cells.append(f"{p:.0f} % ({n})" if n >= 5 else f"({n})")
            out.append(f"| {name} | " + " | ".join(cells) + " |")
        out.append("")
        # Search on one half, measure on the other.
        find = [r for r in sub if half(r) == 0]
        test = [r for r in sub if half(r) == 1]
        split = len(find) >= min_n and len(test) >= min_n
        out += ["#### Lecturas para buscar y para medir", ""]
        if split:
            out.append(f"Por persona, en dos mitades: {len(find)} lecturas para buscar los umbrales y {len(test)} para medirlos. Las reglas del programa se miden en la mitad de medida; "
                       "si salieron de estas mismas lecturas (la del 21-nov salio de ellas), esa cifra tampoco es independiente: lo seria con otra tanda de personas.")
        else:
            out.append(f"**No hay lecturas para separar** ({len(find)} y {len(test)}; hacen falta {min_n} en cada mitad): los umbrales se buscan y se miden con las mismas "
                       "lecturas, y el acierto que se da de ellos es optimista.")
            find = test = sub
        out.append("")
        # The old rule.
        out += ["#### La regla anterior, medida", "", "| Nivel anterior | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |", "|---|---|---|---|---|"]
        for lv, name in enumerate(("Fiable", "Con dudas", "Poco fiable")):
            out.append(f"| {name} | " + fmt([r for r in test if r["old"] == lv]) + " |")
        out.append("")
        out += ["#### La regla nueva, medida", "", "| Nivel nuevo | Lecturas | Aciertos | Exactos (share entre la mitad y el doble) | Error medio (puntos) |", "|---|---|---|---|---|"]
        for lv, name in enumerate(("Fiable", "Con dudas", "Poco fiable")):
            out.append(f"| {name} | " + fmt([r for r in test if r["new"] == lv]) + " |")
        out.append("")
        # Thresholds: searched on `find`, measured on `test`.
        measured = lambda sel: f"{rate(sel)[0]} lecturas, {rate(sel)[2]:.1f} % de aciertos"
        taken = set()
        taken_test = set()
        b1 = search(find, good, taken, min_n)
        out += [f"#### Umbrales buscados (Fiable >= {good:.0%} de aciertos; Con dudas >= {fair:.0%})", ""]
        if b1:
            _, (q, w, m, n), cnt, acc = b1
            sel = [r for r in test if rule(r, q, w, m, n)]
            out.append(f"- Fiable: peso >= {q:.0%}, anchura relativa <= {w:.0%}, posiciones >= {m}, personas de referencia >= {n}: al buscar, {cnt} lecturas, {acc:.1f} % de aciertos"
                       + (f"; medida en la otra mitad, {measured(sel)}." if split else "."))
            taken = {id(r) for r in find if rule(r, q, w, m, n)}
            taken_test = {id(r) for r in sel}
        else:
            out.append("- Fiable: ninguna regla de la rejilla llega al objetivo.")
        b2 = search(find, fair, taken, min_n)
        if b2:
            _, (q, w, m, n), cnt, acc = b2
            sel = [r for r in test if id(r) not in taken_test and rule(r, q, w, m, n)]
            out.append(f"- Con dudas (de las que no son Fiable): peso >= {q:.0%}, anchura relativa <= {w:.0%}, posiciones >= {m}, personas >= {n}: al buscar, {cnt} lecturas, {acc:.1f} % de aciertos"
                       + (f"; medida en la otra mitad, {measured(sel)}." if split else "."))
        else:
            out.append("- Con dudas: ninguna regla de la rejilla llega al objetivo.")
        out.append("")
    text = "\n".join(out)
    if "--out" in opt:
        with open(opt["--out"], "w", encoding="utf-8", newline="\n") as f:
            f.write(text + "\n")
    else:
        sys.stdout.write(text + "\n")


if __name__ == "__main__":
    main(sys.argv[1:])
