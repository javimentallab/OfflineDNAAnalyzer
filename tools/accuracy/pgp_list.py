"""Harvard PGP: qué participantes públicos tienen un fichero de chip de consumo (23andMe,
AncestryDNA…), un genoma completo de Complete Genomics (cubo público de Google Cloud) y la
encuesta Basic Phenotypes.

La web del PGP (my.pgp-hms.org) respondía con un bucle de redirecciones el 26-nov-2026, así que
la lista de ficheros sale de la copia de untap (una colección de Arvados con las tablas
extraídas de la web) y los ficheros, de las colecciones de Arvados donde Tapestry los guarda
("Tapestry--my.pgp-hms.org--UserFile--N", la N de /user_file/download/N), leídas con el token
anónimo que el propio clúster publica en su configuración.

Uso: python -I tools/accuracy/pgp_list.py <carpeta del banco>
Escribe <banco>/pgp/collections.json, <banco>/pgp/gcs.json y <banco>/pgp/candidates.tsv.
"""
import csv
import json
import os
import re
import sys
import urllib.parse
import urllib.request
from pathlib import Path

API = "https://ac2it.arvadosapi.com/arvados/v1"
GCS = "https://storage.googleapis.com/storage/v1/b/pgp-harvard-data-public/o"


def anon_token():
    cfg = json.load(urllib.request.urlopen(API + "/config", timeout=60))
    return cfg["Users"]["AnonymousUserToken"]


def get(url, token=None):
    req = urllib.request.Request(url, headers={"Authorization": "Bearer " + token} if token else {})
    return json.load(urllib.request.urlopen(req, timeout=180))


def collections(token):
    out, offset = [], 0
    sel = urllib.parse.quote(json.dumps(["uuid", "name", "portable_data_hash", "file_size_total"]))
    flt = urllib.parse.quote(json.dumps([["name", "like", "Tapestry--my.pgp-hms.org--UserFile--%"]]))
    while True:
        d = get(f"{API}/collections?limit=1000&offset={offset}&select={sel}&filters={flt}&count=none", token)
        out += d["items"]
        if len(d["items"]) < 1000:
            return out
        offset += len(d["items"])


def gcs_objects():
    items, tok = [], None
    while True:
        u = GCS + "?maxResults=1000&fields=nextPageToken,items(name,size)"
        if tok:
            u += "&pageToken=" + urllib.parse.quote(tok)
        d = get(u)
        items += d.get("items", [])
        tok = d.get("nextPageToken")
        if not tok:
            return items


def main(bench):
    pgp = Path(bench) / "pgp"
    pgp.mkdir(parents=True, exist_ok=True)
    token = anon_token()
    cols = collections(token)
    (pgp / "collections.json").write_text(json.dumps(cols))
    gcs = gcs_objects()
    (pgp / "gcs.json").write_text(json.dumps(gcs))
    by_file = {}
    for c in cols:
        m = re.search(r"UserFile--(\d+)$", c["name"])
        if m:
            by_file[int(m.group(1))] = c
    var = {}
    for o in gcs:
        if re.search(r"/var-GS\d+-ASM\.tsv\.bz2$", o["name"]):
            var.setdefault(o["name"].split("/")[0], []).append(o)
    survey = {}
    with open(pgp / "untap" / "PGP_Basic_Phenotypes_Survey_2015.csv", encoding="utf-8") as f:
        for r in csv.DictReader(f):
            survey[r["Participant"]] = r
    chips = {}
    with open(pgp / "untap" / "uploaded_data.tsv", encoding="utf-8") as f:
        for r in csv.reader(f, delimiter="\t"):
            if len(r) < 7 or r[2] not in ("23andMe", "AncestryDNA", "Ancestry DNA", "Family Tree DNA"):
                continue
            m = re.search(r"/user_file/download/(\d+)", r[6])
            if not m or int(m.group(1)) not in by_file:
                continue
            c = by_file[int(m.group(1))]
            chips.setdefault(r[0], []).append((r[2], r[1], r[4], c["portable_data_hash"], c["file_size_total"], r[7] if len(r) > 7 else ""))
    # Se escribe aparte y se pone en su sitio al acabar: si se corta, el fichero de antes queda entero.
    with open(pgp / "candidates.tsv.tmp", "w", encoding="utf-8") as w:
        w.write("huid\tchip_type\tdate\tname\tpdh\tbytes\tnote\tcg_var\tsurvey\n")
        for hu, files in sorted(chips.items()):
            for t, date, name, pdh, size, note in files:
                cg = ";".join(o["name"] for o in var.get(hu, []))
                w.write(f"{hu}\t{t}\t{date}\t{name}\t{pdh}\t{size}\t{note}\t{cg}\t{int(hu in survey)}\n")
    os.replace(pgp / "candidates.tsv.tmp", pgp / "candidates.tsv")
    both = [h for h in chips if h in var]
    print("colecciones", len(cols), "chips", len(chips), "con CG", len(both), "con encuesta", sum(h in survey for h in chips))


if __name__ == "__main__":
    main(sys.argv[1])
