# Polaco (pl) - estado

Trabajo por tandas. UI: `ui_in.txt` (indice TAB texto en ingles, snapshot de `en.json` guardado en `ui_items.json`; los saltos de
linea van como `\n`; los plurales llevan 2 formas separadas por ` ||| ` y marca `P`). Salidas: `ui_out_*.txt` (indice TAB traduccion;
plurales con 4 formas `one ||| few ||| many ||| other`). `build_ui.py` junta todo en `ui/src/i18n/locales/pl.json` (CRLF, lo que falta
queda en ingles; las claves nuevas de `en.json` posteriores al snapshot, p. ej. `credits.*` y `family.files.consent_*`, tambien).
`validate_ui.py` comprueba claves, marcadores, etiquetas y plurales. `flatten.py` genera el snapshot (no volver a ejecutarlo sin
copiar antes `ui_items.json`: los indices de `ui_out_*` dependen de el).

## Hecho
- UI: COMPLETA (4538 elementos + 11 claves nuevas de en.json en `ui_new.json`): `ui/src/i18n/locales/pl.json`, validada (marcadores, etiquetas, plurales de 4 formas; los 12 avisos de `validate_ui.py` son claves de en.json que acaban en _one/_few/... sin ser plurales).
- Poblaciones: `ui/src/i18n/populations/pl.json` (278 entradas, mismas claves que `es.json`).
- `crates/dna-health/data/fda/pl.tsv` (328), `defences/pl.tsv` (8 filas), `crates/dna-polygenic/data/traits/pl.tsv` (50),
  `crates/dna-traits/data/gwas/pl.tsv` (43), `crates/dna-archaic/data/effects/pl.tsv` (7), `crates/dna-history/data/texts/pl.tsv` (12),
  `crates/dna-haplo/data/origins/pl.tsv` (83), `README.pl.md`.

- Lugares AADR: `ui/src/i18n/places/pl.json` (3453 claves = las de es.json, 3429 traducidas, LF) hecha con `tools/translate/pl/places/translate_pl.py` (adaptacion de aadr_places/translate.py leyendo las claves de es.json; tablas en `places/`: kinds, names, parts, whole, countries (Intl.DisplayNames pl), keep). Sin casos en que el corte por parentesis cambie. Dudas: `Governorate`=muhafaza, `County`=hrabstwo (en Hungria seria komitat), `Oblast`=obwod, `Krai`=kraj, `District`=dystrykt.

## Falta
- Nombres de enfermedad (`crates/dna-health/data/conditions/pl.tsv`, 7771 claves, ~590 KB): SIN EMPEZAR. Es la unica pieza que falta (entrada: las claves de `es.tsv`; sin tabuladores dentro; ver `tools/translate/merge.py`).

## Dudas
- Terminologia fijada: tarjeta=karta, Medicines=Leki, Health=Zdrowie, Extras=Dodatki, Reliable=Wiarygodny,
  Some doubt=Pewne wątpliwości, Unreliable=Niewiarygodny, Unrated=Bez oceny, imputation=imputacja,
  Consanguinity (ROH)=Wsobność (ROH).
- Pestañas traducidas asi (comprobar que coinciden con sus claves reales al terminar): "Badania nad lekami", "Wytyczne międzynarodowe",
  "Wytyczne holenderskie", "Twoje wyniki", "Inne cechy", "Oficjalne komunikaty USA", "Typowanie HLA", "Zbadane warianty".
- En el README original el bloque de `tauri.cmd` tiene caracteres de control (\n, \t) en lugar de barras; en `README.pl.md` va bien.
- `README.pl.md` lleva solo los enlaces a English y Español: los enlaces cruzados con los demas idiomas los pone la sesion principal.
- `fda/pl.tsv`: nombres de principios activos en la forma polaca habitual (DCI); revisar los poco comunes.
