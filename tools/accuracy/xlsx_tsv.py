"""Escribe cada hoja de un fichero .xlsx como TSV a su lado (sin openpyxl: el fichero es un zip de XML).

Uso: python -I tools/accuracy/xlsx_tsv.py fichero.xlsx
"""
import re
import sys
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path

NS = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
REL = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"


def col_index(ref):
    letters = re.match(r"[A-Z]+", ref).group(0)
    n = 0
    for ch in letters:
        n = n * 26 + ord(ch) - 64
    return n - 1


def main(path):
    path = Path(path)
    z = zipfile.ZipFile(path)
    shared = []
    if "xl/sharedStrings.xml" in z.namelist():
        root = ET.fromstring(z.read("xl/sharedStrings.xml"))
        for si in root.findall("m:si", NS):
            shared.append("".join(t.text or "" for t in si.iter("{%s}t" % NS["m"])))
    wb = ET.fromstring(z.read("xl/workbook.xml"))
    rels = ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))
    target = {r.get("Id"): r.get("Target") for r in rels}
    for sheet in wb.find("m:sheets", NS):
        name = sheet.get("name")
        t = target[sheet.get(REL)].lstrip("/")
        t = t if t.startswith("xl/") else "xl/" + t
        root = ET.fromstring(z.read(t))
        rows = []
        for row in root.iter("{%s}row" % NS["m"]):
            cells = {}
            for c in row.findall("m:c", NS):
                v = c.find("m:v", NS)
                kind = c.get("t")
                if kind == "s" and v is not None:
                    text = shared[int(v.text)]
                elif kind == "inlineStr":
                    text = "".join(x.text or "" for x in c.iter("{%s}t" % NS["m"]))
                else:
                    text = v.text if v is not None else ""
                cells[col_index(c.get("r"))] = (text or "").replace("\t", " ").replace("\r", " ").replace("\n", " ").strip()
            if cells:
                rows.append([cells.get(i, "") for i in range(max(cells) + 1)])
        out = path.with_name(path.stem + "." + re.sub(r"[^\w-]+", "_", name) + ".tsv")
        out.write_text("\n".join("\t".join(r) for r in rows) + "\n", encoding="utf-8")
        print(out.name, len(rows))


if __name__ == "__main__":
    main(sys.argv[1])
