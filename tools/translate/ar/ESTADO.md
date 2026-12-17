# Estado ar (árabe estándar moderno)
HECHO (puntos 1, 2, 5 y 6 del encargo; validado con scripts):
- ui/src/i18n/locales/ar.json (4619 claves; plurales _zero/_one/_two/_few/_many/_other; CRLF). Se regenera con assemble_ui.py --write (ui_out_*.txt + ui_delta_out.txt).
- ui/src/i18n/populations/ar.json (278; build_pop.py + pop_out.tsv). LF, como es.json.
- crates/dna-health/data/fda/ar.tsv (328; build_fda.py + fda_out.txt)
- crates/dna-polygenic/data/traits/ar.tsv (50), crates/dna-traits/data/gwas/ar.tsv (43), crates/dna-archaic/data/effects/ar.tsv (7), crates/dna-health/data/defences/ar.tsv (8), crates/dna-history/data/texts/ar.tsv (12): small_tables.py, tables2.py, tables3.py
- crates/dna-haplo/data/origins/ar.tsv (83 filas, mt+y): origins_ar.py
- README.ar.md
NO HECHO (otro subagente): lugares AADR (places/ar.json) y nombres de enfermedad (conditions/ar.tsv).
DUDAS / NOTAS:
- Avisos del validador "..._one sin {{count}}" son intencionados (en árabe la forma _one es solo n=1).
- ui_in_*.txt traen saltos de línea reales (fallo de escapado en prep_ui.py); assemble_ui.py los tolera.
- Terminología: هابلوغروب (haplogroup), الاستكمال (imputation), مستنتَج (deduced), موثوق/فيه شك/غير موثوق (Reliable/Some doubt/Unreliable), الإضافات (Extras).
- Los números y las siglas (rsID, genes, bases) van en caracteres latinos; la dirección RTL la pone la sesión principal.
