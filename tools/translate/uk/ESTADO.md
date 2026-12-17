# Ucraniano (uk) - estado (tras el corte de las 17:02; todo lo de abajo verificado en disco)

HECHO y validado:
- ui/src/i18n/locales/uk.json: 4759 entradas (one/few/many/other), CRLF, mismas claves que en.json actual (incl. credits.*, family.files.consent_*), placeholders OK. Scripts: tools/translate/uk/build.py (--write regenera) y validate_ui.py. Alineado por clave/texto (align.py + mapping.json), no por línea.
- ui/src/i18n/populations/uk.json (278)
- crates/dna-health/data/fda/uk.tsv (328 filas, 2 cols)
- crates/dna-polygenic/data/traits/uk.tsv (50; 4.ª columna de las "official" conservada)
- crates/dna-traits/data/gwas/uk.tsv (43 + 2 comentarios)
- crates/dna-archaic/data/effects/uk.tsv (7 + cabecera)
- crates/dna-health/data/defences/uk.tsv (8 + cabecera; columna final vacía conservada)
- crates/dna-history/data/texts/uk.tsv (12 + cabecera)
- README.uk.md (rutas tauri.cmd escritas bien)

- crates/dna-haplo/data/origins/uk.tsv (83 filas, mismo orden que de.tsv)

HECHO también: crates/dna-health/data/conditions/uk.tsv (7771 de 7771; cond_00..cond_18; build_cond.py: "conditions written 7771 of 7771 bad 0"). Sin revisión nativa.

FALTA:
- ui/src/i18n/places/uk.json (3455 claves; sin hacer)

DUDAS: «Yi» (pop.Yi) puesto como «і (народ)»; nombres de pueblos/poblaciones en ucraniano revisables por un nativo; traducciones de UI hechas a mano (sin revisión nativa).
(origins.txt/pop.txt/fda.txt en out/ = fuentes de traducción; conditions: in/cond_NN.txt -> out/cond_NN.txt "id|traducción", merge con build_cond.py)
