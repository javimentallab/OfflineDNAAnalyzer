# Revision fase 2 (CPIC y DPWG), finlandes

Filas revisadas: 348 (145 CPIC + 203 DPWG) de `revisar-fase2.tsv`. Corregidas: 11 filas, todas en `crates/dna-health/data/cpic/fi.tsv`. DPWG sin cambios.

Tipos: fuerza de la recomendacion (9), sentido ambiguo de una negacion (2).

| Tabla | Fila | Motivo | Antes -> Despues |
|---|---|---|---|
| cpic | 123 | should -> obligacion | "riski on punnittava huolellisesti" -> "riski tulisi punnita huolellisesti" |
| cpic | 424 | should -> obligacion | idem |
| cpic | 150 | "does not rule out the possibility of MH" quedaba confuso | "maligniin hypertermiaan liittyvää mahdollisuutta" -> "maligniin hypertermian mahdollisuutta" |
| cpic | 301 | idem | idem |
| cpic | 363 | "should not exceed" -> prohibicion tajante | "Kokonaisaloitusannos ei saa ylittää" -> "Kokonaisaloitusannoksen ei tulisi ylittää" |
| cpic | 472 | "emphasis should be" -> obligacion | "painopisteen tulee olla" -> "painopisteen tulisi olla" |
| cpic | 476 | idem | idem |
| cpic | 499 | idem | idem |
| cpic | 526 | idem | idem |
| cpic | 509 | "caution should be taken" -> obligacion | "tulee noudattaa" -> "tulisi noudattaa" |
| cpic | 570 | "should NOT be prescribed" -> obligacion | "EI tule määrätä abakaviiria" -> "EI tulisi määrätä abakaviiria" |

Sin cambios a proposito: "must be measured" (cpic 144, 359, "on mitattava"), "not to exceed 0.3 mg/kg/day" en cpic 283, 435, 591 (tope fijo, "ei saa ylittää"), multiplicadores, fracciones y dosis (todos correctos).

Validacion: mismas 929 lineas, claves intactas, LF, UTF-8 sin BOM, un solo TAB por fila.
