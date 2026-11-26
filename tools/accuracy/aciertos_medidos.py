"""Aciertos medidos de los ojos y del pelo, para las tarjetas de Rasgos.

Lee lo que escribe traits_compare.py (`accuracy/traits_pgp.jsonl`: una línea por persona del PGP y
rasgo, con lo que dio el programa, su nivel y lo que dice la persona en su encuesta) y escribe
`ui/src/assets/measured-accuracy.json`, con los aciertos por nivel de HIrisPlex-S:

- ojos: aparte los que dicen tener los ojos azules o marrones (las dos clases que el modelo separa
  bien) y los que los dicen verdes o avellana (la clase «intermedia», que el modelo casi no da);
- pelo: todos juntos.

No es el nivel de la fuente: el nivel lo da la probabilidad del propio modelo; esto es lo que se
midió con personas reales (ver docs/aciertos-salud.md, apartado 3). La tarjeta enseña las cifras
de su nivel y las de todos los niveles juntos, con la fuente y la fecha de la medida (la del
fichero de la comparación).

Uso: python -I tools/accuracy/aciertos_medidos.py <banco> [salida]
"""
import datetime
import json
import sys
from pathlib import Path

LEVELS = ["good", "fair", "poor"]


def count(rows):
    return {"ok": sum(1 for r in rows if r["ok"]), "n": len(rows)}


def main(bench, out):
    src = Path(bench) / "accuracy" / "traits_pgp.jsonl"
    rows = [json.loads(x) for x in open(src, encoding="utf-8") if x.strip()]
    people = sorted({r["person"] for r in rows if r.get("what") in ("eye", "hair", "abo")})
    chips = sorted({r.get("chip_type") or "" for r in rows if r.get("person") in people} - {""})
    date = datetime.date.fromtimestamp(src.stat().st_mtime).isoformat()
    usable = [r for r in rows if r.get("ok") is not None]

    def groups(what, level):
        sel = [r for r in usable if r["what"] == what and (level == "all" or r["level"] == level)]
        if what == "eye":
            return [
                {"key": "blue_brown", **count([r for r in sel if r["truth"] in ("blue", "brown")])},
                {"key": "green_hazel", **count([r for r in sel if r["truth"] == "intermediate"])},
            ]
        return [{"key": "all", **count(sel)}]

    data = {
        "source": "PGP",
        "source_name": "Harvard Personal Genome Project",
        "people": len(people),
        "chips": chips,
        "date": date,
        "doc": "docs/aciertos-salud.md",
        "models": {
            what: {
                "counted": len({r["person"] for r in usable if r["what"] == what}),
                "levels": {lv: groups(what, lv) for lv in LEVELS + ["all"]},
            }
            for what in ("eye", "hair")
        },
    }
    Path(out).write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(out, data["people"], "personas,", date)
    for what, m in data["models"].items():
        print(" ", what, {lv: [(g["key"], g["ok"], g["n"]) for g in gs] for lv, gs in m["levels"].items()})


if __name__ == "__main__":
    here = Path(__file__).resolve().parents[2]
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else here / "ui" / "src" / "assets" / "measured-accuracy.json")
