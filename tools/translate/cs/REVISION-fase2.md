# Revisión fase 2 (cs)

Filas revisadas: 348 (145 CPIC, 203 DPWG) de `revisar-fase2.tsv`. Filas corregidas: 0. Ficheros de datos sin tocar.

Método: lectura a mano de las 145 filas CPIC y de las 203 filas DPWG (las filas 157-348 en una segunda pasada completa, comparando
inglés y checo frase a frase; las frases repetidas entre filas se leyeron la primera vez que aparecieron), más comprobaciones
automáticas de números, negaciones y multiplicadores.

Segunda pasada DPWG: 0 correcciones (sin "very low" perdidos, verbos ausentes ni términos mal traducidos; "bruising" = "modřiny").
Validación de cpic/cs.tsv (928 filas) y dpwg/cs.tsv (466): LF, UTF-8 sin BOM, una tabulación por fila, sin valores vacíos.

Comprobado sin hallazgos:
- should -> "měl(o) by se" / imperativo; must -> "musí / je nutné"; consider -> "zvážit"; not recommended -> "nedoporučuje se";
  contraindicated -> "kontraindikován"; do not -> "nepoužívat / nevolit / nepřekračovat".
- Multiplicadores: "10-fold" -> 10krát (dos veces, reduce 10krát = dividir), "N-fold higher" -> Nkrát vyšší, "N times" -> Nnásobek,
  "double" -> zdvojnásobit, "half" -> polovina, 2/3, 150 %, "reduce to X%" -> snížit na X %, "reduce by 50%" -> o 50 %.
- Números: todos los números de cada fila DPWG coinciden entre inglés y checo (único aviso, fila dpwg 23, es "CYP3A4.2." de la fuente).

Dudas (sin cambio): para "should be considered/evaluated/avoided" varias filas usan "je třeba" (p. ej. cpic 11, 43, 193, 194,
271, 273, 345, 421, 422, 496, 572, 573) en lugar de "měl by se". En checo médico "je třeba" es la forma habitual y más débil que
"musí", así que no se ha tocado, pero es más tajante que "měl by se".
