# Alemán (de) - estado final de esta pasada

HECHO y validado:
- ui/src/i18n/locales/de.json: mismas claves que el en.json actual (incl. credits.*, family.files.consent_*), CRLF, marcadores {{}} intactos. Generado con tools/translate/de/merge_ui.py desde out_ui_NN.txt y out_ui_rest_NN.txt. ~4.480 valores traducidos; ~135 quedan idénticos al inglés a propósito (nombres de bases, formatos, siglas, poblaciones de 1000 Genomes); lista en kept_from_en.txt.
- ui/src/i18n/populations/de.json (278), LF.
- crates: fda/de.tsv (328), polygenic traits/de.tsv (50), gwas/de.tsv (43 + 2 comentarios), archaic effects/de.tsv (7), defences/de.tsv (8), history texts/de.tsv (12), haplo origins/de.tsv (83). Columnas verificadas.
- README.de.md (rutas tauri.cmd correctas).

NO HECHO (volumen enorme, sin traductor automático disponible):
- ui/src/i18n/places/de.json (3.453 entradas)
- crates/dna-health/data/conditions/de.tsv (7.771 entradas)

DUDAS: trato "Sie"; en traits/de.tsv se conservó la 3.ª columna (automatic/official + id) tal cual; "Dicke Bohnen" para broad beans; la frase de idiomas del README menciona alemán.
