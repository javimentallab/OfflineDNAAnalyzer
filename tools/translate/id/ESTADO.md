# Estado id (indonesio)

Encargo de esta tanda: solo puntos 1, 2, 5 y 6. Lugares de la AADR (3) y nombres de enfermedad (4): NO empezados.

Hecho y validado:
- ui/src/i18n/locales/id.json (4549 claves = 4619 de en.json menos 70 formas `_one`; solo `_other`; CRLF; build_ui.py --write)
- ui/src/i18n/populations/id.json (278; build_pop.py)
- crates/dna-health/data/fda/id.tsv (328), dna-polygenic traits (50), dna-traits gwas (43), dna-archaic effects (7), dna-health defences (8), dna-history texts (12): mismas claves y columnas que es.tsv, LF
- crates/dna-haplo/data/origins/id.tsv (83 filas, mt|y, 5 columnas; Y sin edad)
- README.id.md (rutas tauri.cmd correctas)

Pendiente (otro subagente): places/id.json, conditions/id.tsv.
Dudas: glosario usado: Andal / Sedikit ragu / Tidak andal (Reliable/Some doubt/Unreliable), «Analisis» (botón), «metabolizer» sin traducir, Pribumi Amerika, Asal-usul leluhur (sección Ancestry). Falta si el autor quiere otro término para "keterlaksanaan tindakan" (actionability).
