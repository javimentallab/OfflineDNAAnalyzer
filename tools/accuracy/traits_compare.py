"""Rasgos frente a lo que declaran los participantes del Harvard PGP.

Para cada persona de `pgp/traits.tsv` (escrita por pgp_fetch.py) se lee el informe de Rasgos de
su chip (`accuracy/pgp_traits/<huid>.json`, de `dna-testbench accuracy files`) y se compara con
la encuesta «Basic Phenotypes Survey 2015» (`pgp/untap/PGP_Basic_Phenotypes_Survey_2015.csv`):

- ojos: la descripción con sus palabras de cada ojo, pasada a las tres clases de HIrisPlex-S
  (azul, intermedio, marrón). Verde o avellana es intermedio; azul sin marrón ni gris, azul;
  marrón o negro sin azul, gris ni verde, marrón. El gris (sin verde) no cuenta: la fuente no
  dice en qué clase va. Lo demás (ámbar solo, «oscuro», mezclas que no encajan) tampoco cuenta,
  ni si los dos ojos no caen en la misma clase.
- pelo: el color natural de ahora (rubio, castaño, pelirrojo, negro); las canas no cuentan.
- grupo ABO: el de la encuesta o, si no lo da, el de la ficha del participante
  (`demographics.tsv`). «not_o» (A o B sin poder decir cuál) acierta si no es O.

Uso: python -I tools/accuracy/traits_compare.py <banco>
Escribe accuracy/traits_pgp.jsonl (una línea por persona y rasgo).
"""
import csv
import json
import os
import re
import sys
from pathlib import Path

HAIR = {"blonde": "blond", "brown": "brown", "red": "red", "black": "black"}
ABO = {"o": "O", "a": "A", "b": "B", "ab": "AB"}


def eye_class(text):
    t = text.strip().lower()
    if not t:
        return None
    words = set(re.findall(r"[a-z]+", t))
    has = lambda *w: any(x in words or any(y.startswith(x) for y in words) for x in w)  # noqa: E731
    green = has("green", "hazel", "havel", "aqua", "teal")
    blue = has("blue")
    brown = has("brown", "black")
    if green:
        return "intermediate"
    # El gris no cuenta (26-nov): los autores de IrisPlex no dicen en qué clase va (Rotterdam: «según
    # el color predominante») y los estudios que usan HIrisPlex-S lo ponen unos en azul y otros en
    # intermedio. Ni la medida ni el texto de la tarjeta lo asignan.
    if has("grey", "gray"):
        return None
    if blue and not brown and not has("amber", "gold", "golden", "yellow"):
        return "blue"
    if brown and not blue:
        return "brown"
    return None


SAME = re.compile(r"\s*(same|similar|identical|ditto)\b", re.I)


def eyes_truth(left, right):
    """La clase de los dos ojos: la de los que la encuesta describe (uno solo si el otro está en
    blanco o dice que es igual, «same»), si todos caen en la misma. Un ojo descrito que no cuenta
    (gris, ámbar…) deja a la persona fuera, sea el izquierdo o el derecho: antes, un ojo gris
    contaba como el otro si era el derecho y dejaba fuera a la persona si era el izquierdo."""
    classes = [eye_class(t) for t in (left, right) if t.strip() and not SAME.match(t)]
    if not classes or any(c is None or c != classes[0] for c in classes):
        return None
    return classes[0]


def blood_group(text):
    m = re.match(r"\s*(AB|A|B|O)\s*[+-]?", text or "")
    return m.group(1) if m else None


def main(bench):
    b = Path(bench)
    pgp = b / "pgp"
    survey = {r["Participant"]: r for r in csv.DictReader(open(pgp / "untap" / "PGP_Basic_Phenotypes_Survey_2015.csv", encoding="utf-8"))}
    demo = {}
    for r in csv.DictReader(open(pgp / "untap" / "demographics.tsv", encoding="utf-8"), delimiter="\t"):
        demo.setdefault(r["human_id"], r)
    col = lambda r, p: next((r[k] for k in r if k.startswith(p)), "")  # noqa: E731
    # Se escribe aparte y se pone en su sitio al acabar: si se corta, el fichero de antes queda entero.
    dest = b / "accuracy" / "traits_pgp.jsonl"
    out = open(str(dest) + ".tmp", "w", encoding="utf-8")
    n = 0
    for line in open(pgp / "traits.tsv", encoding="utf-8"):
        f = line.rstrip("\n").split("\t")
        if not f[0]:
            continue
        hu, chip_type, note = f[0], f[2] if len(f) > 2 else "", f[3] if len(f) > 3 else ""
        rep_path = b / "accuracy" / "pgp_traits" / f"{hu}.json"
        if not rep_path.exists():
            continue
        rep = json.load(open(rep_path, encoding="utf-8"))
        sec = next((s for s in rep.get("sections", []) if s["section"] == "traits"), None)
        base = {"person": hu, "chip_type": chip_type, "note": note, "format": rep.get("format"), "build": rep.get("build"), "variants": rep.get("variants")}
        if not sec or not sec.get("report"):
            out.write(json.dumps({"case": f"{hu}:error", **base, "what": "error", "error": rep.get("open_error") or (sec or {}).get("error")}, ensure_ascii=False) + "\n")
            continue
        t = sec["report"]
        s = survey.get(hu, {})
        n += 1
        # Ojos.
        le, re_ = col(s, "2.3"), col(s, "2.4")
        truth = eyes_truth(le, re_)
        e = t.get("eye")
        out.write(json.dumps({"case": f"{hu}:eye", **base, "what": "eye", "truth_text": f"{le} | {re_}", "truth": truth,
                              "value": e and e["predicted"], "probability": e and e["probability"], "level": e and e["reliability"],
                              "reasons": e and e["reasons"], "blocked": [x for x in t.get("blocked", []) if x["model"] == "eye"],
                              "ok": None if not truth or not e else e["predicted"] == truth}, ensure_ascii=False) + "\n")
        # Pelo.
        h_text = col(s, "3.1").strip().lower()
        truth = HAIR.get(h_text)
        h = t.get("hair")
        out.write(json.dumps({"case": f"{hu}:hair", **base, "what": "hair", "truth_text": h_text + " | " + col(s, "3.2"), "truth": truth,
                              "value": h and h["predicted"], "conclusion": h and h["conclusion"], "probability": h and h["probability"],
                              "level": h and h["reliability"], "reasons": h and h["reasons"], "blocked": [x for x in t.get("blocked", []) if x["model"] == "hair"],
                              "ok": None if not truth or not h else h["predicted"] == truth}, ensure_ascii=False) + "\n")
        # Grupo ABO.
        bt = col(s, "1.1")
        truth = blood_group(bt) or blood_group(demo.get(hu, {}).get("Blood Type", ""))
        abo = next((x for x in t.get("blood", {}).get("results", []) if x["id"] == "abo"), None)
        val = abo and abo["result"]
        ok = None
        if truth and val in ABO:
            ok = ABO[val] == truth
        elif truth and val == "not_o":
            ok = truth != "O"
        out.write(json.dumps({"case": f"{hu}:abo", **base, "what": "abo", "truth_text": bt or demo.get(hu, {}).get("Blood Type", ""), "truth": truth,
                              "value": val, "reasons": abo and abo["reasons"], "level": abo and abo.get("reliability"), "ok": ok}, ensure_ascii=False) + "\n")
    out.close()
    os.replace(str(dest) + ".tmp", dest)
    print(n, "personas")


if __name__ == "__main__":
    main(sys.argv[1])
