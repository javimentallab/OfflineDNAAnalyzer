# Hindi (hi): estado

Validado tras el reinicio de las 17:02: todos los ficheros listados existen, completos y se leen.

## Hecho
- `crates/dna-health/data/fda/hi.tsv`: 328 filas (nombres de medicamentos en latino; frases traducidas).
- `crates/dna-polygenic/data/traits/hi.tsv`: 50 filas (columnas 3 y 4 conservadas).
- `crates/dna-traits/data/gwas/hi.tsv`: 41 filas + 2 de cabecera.
- `crates/dna-archaic/data/effects/hi.tsv`: 7 filas.
- `crates/dna-health/data/defences/hi.tsv`: 8 filas (10 columnas).
- `crates/dna-history/data/texts/hi.tsv`: 12 filas.
- `crates/dna-haplo/data/origins/hi.tsv`: 83 filas (29 mt, 54 y).
- `ui/src/i18n/populations/hi.json`: 278 entradas (mismas claves que es.json).
- `README.hi.md`: completo, con las rutas `ui\node_modules\.bin\tauri.cmd` bien escritas.
- `ui/src/i18n/locales/hi.json`: generado por clave con `build_ui.py` (CRLF, sin BOM). 2989 de 4619 claves traducidas; el resto cae en inglés.

## Falta
- UI: 1630 claves en inglés (lista en `missing_ui.txt`): `guide.*` (~232), `ancient.*` (~596), `tip.*` (~312), `ancestry.*` (~554). Pendientes de traducir; el fichero ya sirve con el inglés de reserva.
- `ui/src/i18n/places/hi.json` (3455 claves de la AADR): no empezado.
- `crates/dna-health/data/conditions/hi.tsv` (~7770 nombres): no empezado.

## Cómo seguir
- `python -I -X utf8 tools/translate/hi/todo.py <prefijo>` saca lo que falta (clave TAB json); se escribe en `ui_bN.tsv` (clave TAB cadena JSON) y se regenera con `build_ui.py`, que avisa de marcadores `{{…}}` perdidos.
- El trabajo va por claves, no por índice, porque en.json cambia (credits.*, family.files.consent_*).

## Dudas
- «Cousins once removed» y términos de parentesco: traducidos de forma descriptiva.
- Nombres de fármacos se dejan en latino; términos como «metabolizer» como «मेटाबोलाइज़र».
- Plurales: hi usa `_one`/`_other`, conservados.
- UI: ancestry.* terminado (ui_c1, ui_c2). Siguen tip, ancient, guide.
- UI: tip.* terminado (ui_d1..d3). Siguen ancient, guide.
- UI: ancient.* sin model/peoples terminado (ui_e1). Siguen ancient.model*, ancient.peoples, guide.
- UI: ancient.* terminado (ui_e*, ui_f1). Solo queda guide.*.
- UI COMPLETA (ui_c*, d*, e*, f1, g*): 4619/4619 claves, build_ui.py sin avisos. Quedan solo places y conditions (otro subagente).
