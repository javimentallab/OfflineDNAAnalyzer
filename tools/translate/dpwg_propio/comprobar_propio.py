"""Comprueba loteN_propio.tsv frente a loteN_original.tsv (DPWG, versión con palabras propias).

Uso: python -I -X utf8 comprobar_propio.py        (escribe comprobar_propio_informe.txt al lado)

Comprobaciones:
  1. Cada índice de la entrada aparece una sola vez en la salida (y no sobra ninguno).
  2. La columna 2 de la salida es idéntica byte a byte a la columna 2 de la entrada.
  3. Exactamente 3 columnas por línea: ni tabuladores ni saltos de línea (ni \r) dentro de los campos.
  4. Hechos numéricos: todo número del original aparece también en own_words.
     - Números = cifras no pegadas a una letra por delante (así CYP2D6, NUDT15... no cuentan),
       con decimales (0.43) ; los rangos 40-60 cuentan como 40 y 60.
     - Se quitan antes los numeradores de lista ("1. Choose", "2.If", "(1)"), que no son datos.
     - Equivalencias admitidas en own_words: "once" = 1, "twice" = 2 ("1x daily" -> "once daily").
     - Los números que son claramente año o referencia bibliográfica van en CITAS (con motivo)
       y se listan aparte en el informe.
  También lista (solo como aviso) números que aparecen en own_words y no en el original.
"""
import re
import sys
from pathlib import Path

DIR = Path(__file__).resolve().parent
LOTES = [1, 2, 3, 4]

# (lote, índice) -> {número: motivo}  números del original que no hace falta repetir.
CITAS: dict[tuple[int, str], dict[str, str]] = {}

ENUM_PUNTO = re.compile(r"(?<![0-9.,*/])\b[1-9]\.(?=\s*[A-Za-z(])")  # no toca alelos tipo *3/*3.
ENUM_PAREN = re.compile(r"\([1-9]\)")
NUM = re.compile(r"(?<![A-Za-z0-9.,])\d+(?:[.,]\d+)*")
EQUIV = {"once": "1", "twice": "2"}


def numeros(texto: str, propio: bool = False) -> set[str]:
    t = ENUM_PAREN.sub(" ", ENUM_PUNTO.sub(" ", texto))
    nums = set()
    for m in NUM.finditer(t):
        n = m.group(0).rstrip(".,")
        nums.add(n)
    if propio:
        low = texto.lower()
        for palabra, n in EQUIV.items():
            if re.search(rf"\b{palabra}\b", low):
                nums.add(n)
    return nums


def leer_original(ruta: Path) -> list[tuple[str, bytes]]:
    filas = []
    for linea in ruta.read_bytes().split(b"\n"):
        if not linea:
            continue
        idx, texto = linea.split(b"\t", 1)
        filas.append((idx.decode(), texto))
    return filas


def main() -> int:
    out: list[str] = []
    errores = 0
    resumen = []
    citas_usadas = []
    avisos_extra = []
    for n in LOTES:
        ent = DIR / f"lote{n}_original.tsv"
        sal = DIR / f"lote{n}_propio.tsv"
        if not sal.exists():
            out.append(f"lote {n}: FALTA {sal.name}")
            errores += 1
            continue
        orig = leer_original(ent)
        orig_d = dict(orig)
        vistos: dict[str, int] = {}
        reescritas = copiadas = 0
        datos = sal.read_bytes()
        if b"\r" in datos:
            out.append(f"lote {n}: hay \\r en la salida")
            errores += 1
        for nl, linea in enumerate(datos.split(b"\n"), 1):
            if not linea:
                continue
            campos = linea.split(b"\t")
            if len(campos) != 3:
                out.append(f"lote {n} línea {nl}: {len(campos)} columnas (tabulador dentro de un campo)")
                errores += 1
                continue
            idx = campos[0].decode()
            vistos[idx] = vistos.get(idx, 0) + 1
            if idx not in orig_d:
                out.append(f"lote {n}: índice {idx} no está en la entrada")
                errores += 1
                continue
            if campos[1] != orig_d[idx]:
                out.append(f"lote {n} índice {idx}: la columna 2 NO es idéntica a la entrada")
                errores += 1
            o = campos[1].decode("utf-8")
            p = campos[2].decode("utf-8")
            if not p.strip():
                out.append(f"lote {n} índice {idx}: own_words vacío")
                errores += 1
            if p == o:
                copiadas += 1
            else:
                reescritas += 1
            faltan = numeros(o) - numeros(p, propio=True)
            permitidos = CITAS.get((n, idx), {})
            for num in sorted(faltan):
                if num in permitidos:
                    citas_usadas.append(f"lote {n} índice {idx}: {num} ({permitidos[num]})")
                else:
                    out.append(f"lote {n} índice {idx}: el número {num} del original no está en own_words")
                    errores += 1
            extra = numeros(p, propio=False) - numeros(o)
            if extra:
                avisos_extra.append(f"lote {n} índice {idx}: {', '.join(sorted(extra))}")
        for idx, _ in orig:
            if vistos.get(idx, 0) != 1:
                out.append(f"lote {n} índice {idx}: aparece {vistos.get(idx, 0)} veces")
                errores += 1
        resumen.append(f"lote {n}: {len(orig)} filas en la entrada, {sum(vistos.values())} en la salida; "
                       f"{reescritas} reescritas, {copiadas} copiadas sin cambios")

    informe = ["Comprobación de dpwg_propio (loteN_propio.tsv frente a loteN_original.tsv)", ""]
    informe += resumen + [""]
    informe.append(f"Errores: {errores}")
    informe += ["  " + e for e in out] or ["  ninguno"]
    informe += ["", "Números del original no repetidos por ser cita o referencia (permitidos):"]
    informe += ["  " + c for c in citas_usadas] or ["  ninguno"]
    informe += ["", "Aviso (no es error): números en own_words que no están en el original:"]
    informe += ["  " + a for a in avisos_extra] or ["  ninguno"]
    texto = "\n".join(informe) + "\n"
    (DIR / "comprobar_propio_informe.txt").write_text(texto, encoding="utf-8")
    print(texto)
    return 1 if errores else 0


if __name__ == "__main__":
    sys.exit(main())
