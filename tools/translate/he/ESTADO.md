# Estado he (hebreo)
Hecho y validado (puntos 1, 2, 5 y 6 del encargo):
- ui/src/i18n/locales/he.json (4510 cadenas traducidas, CRLF, plurales _one/_two/_other; assemble_ui.py --write; 0 problemas de marcadores/saltos). Retoques en ui_delta_out.txt.
- ui/src/i18n/populations/he.json (278; build_pop.py)
- crates/dna-health/data/fda/he.tsv (328), dna-polygenic/data/traits/he.tsv (50), dna-traits/data/gwas/he.tsv (43), dna-archaic/data/effects/he.tsv (7), dna-health/data/defences/he.tsv (8), dna-history/data/texts/he.tsv (12), dna-haplo/data/origins/he.tsv (83: 30 mt + 53 y)
- README.he.md
NO hecho (lo hace otro subagente): places/he.json (punto 3) y conditions/he.tsv (punto 4).
Dudas: ver respuesta final. Nombres de fármacos transliterados al hebreo; traits.tsv conserva columna 3 (official/automatic) y 4 tal cual; "Extras"=תוספות; "Ancestry"=מוצא; "Present-day ancestry"=מוצא בן זמננו.
