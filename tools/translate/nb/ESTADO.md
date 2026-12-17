# Estado de la traducción al noruego bokmål (nb)

Validado tras el reinicio de las 17:02 (script `validate_all.py` y `validate_ui.py`): los ficheros listados están completos.

## Hecho y validado
- `ui/src/i18n/locales/nb.json`: 4619 claves, mismo orden y anidado que `en.json` actual (incluye credits.* y family.files.consent_*), marcadores `{{…}}` idénticos, CRLF. Plurales: `_one`/`_other`. Se regenera con `merge_ui.py` (usa `state.json` y `extra_nb.json`); si `en.json` cambia otra vez, hay que añadir las claves nuevas a `extra_nb.json` y volver a ejecutarlo.
- `ui/src/i18n/populations/nb.json` (278 entradas).
- `crates/dna-health/data/fda/nb.tsv` (328), `crates/dna-polygenic/data/traits/nb.tsv` (50), `crates/dna-traits/data/gwas/nb.tsv` (43 + 2 comentarios), `crates/dna-archaic/data/effects/nb.tsv` (7), `crates/dna-health/data/defences/nb.tsv` (8), `crates/dna-history/data/texts/nb.tsv` (12), `crates/dna-haplo/data/origins/nb.tsv` (83: 29 mt + 54 y).
- `README.nb.md` (rutas de tauri.cmd escritas bien).

## Hecho con salvedades
- `ui/src/i18n/places/nb.json` (3453 claves, LF, mismas claves que es.json): generado por regla con `places/translate_nb.py` (tipos de lugar, países vía CLDR de Node, ~300 exónimos y partes a mano en `places/res_nb.txt`). Unas 257 partes sueltas quedan con palabras inglesas (ver `places/left_nb.tsv`); los nombres propios van como los escribe la AADR. Convendría un repaso.

## Falta
- `crates/dna-health/data/conditions/nb.tsv` (7771 nombres de enfermedad, ~590 KB).

## Dudas para el autor
- Nombres de apartados usados en el texto: Helse, Legemidler, Polygen risiko, Egenskaper, Herkomst (Ancestry), Eldgamle befolkninger, Egenskapene dine i historien, Neandertaler og denisovan, Haplogrupper, Ekstra, Familie og partner. Los textos de `texts/nb.tsv` hablan de corregido.
- Se dejan sin traducir los términos técnicos habituales también en noruego (Program, Variant, Genotype, Median) y los nombres de bases.
- Una frase de ancestry (2464) menciona España tal cual el original.
