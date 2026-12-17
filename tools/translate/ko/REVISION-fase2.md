# Revisión fase 2 (ko): recomendaciones CPIC y DPWG

Filas del listado `revisar-fase2.tsv`: 348 (cpic 145, dpwg 203). Revisadas además todas las filas de ambos ficheros para «consider» y «should».

## Cambios (fuerza de la recomendación)

Motivo: el inglés dice «consider» (posibilidad) o «should» (recomendación) y la traducción lo dejó como orden (`~하십시오`).

- Tabla cpic, filas 5, 6, 7, 8, 10, 12, 13, 14, 15, 19, 30, 31, 33, 34, 35, 36, 37, 73, 77, 80, 81, 101, 102, 103, 119, 148, 156, 157, 159, 160, 163, 164, 165, 168, 170, 181, 182, 184, 185, 186, 187, 188, 209, 210, 223, 224, 227, 228, 231, 232, 236, 252, 253, 254, 270, 284, 298, 299, 300, 306, 308, 309, 310, 311, 314, 315, 316, 319, 320, 331, 332, 333, 334, 335, 336, 337, 338, 361, 373, 378, 379, 382, 383, 403, 404, 457, 458, 460, 461, 462, 464, 465, 466, 467, 471, 475, 482, 483, 484, 486, 487, 488, 489, 499, 527, 529, 532, 533, 554, 555, 556, 571 (112): `고려하십시오 -> 고려할 수 있습니다`
- Tabla dpwg, filas 7, 48, 49, 51, 52, 230, 449, 53, 101 (9): `고려하십시오 -> 고려할 수 있습니다`
- Tabla dpwg, filas 10, 11, 13, 14, 15, 29, 31, 36 (8): `시행하십시오 -> 시행하는 것이 좋습니다`

Ejemplo cpic 80: «…혈장 농도 측정을 고려하십시오» → «…혈장 농도 측정을 고려할 수 있습니다» (EN: consider obtaining a plasma concentration).
Ejemplo dpwg 10: «모니터링은 빈도를 늘려 시행하십시오» → «모니터링은 빈도를 늘려 시행하는 것이 좋습니다» (EN: Monitoring should be performed at an increased frequency).

## Lectura manual completa (segunda pasada)
Leídas una a una y enteras las 348 filas de `revisar-fase2.tsv` (contra el inglés, sin filtros). Una corrección más:
- dpwg 133 (verbo ambiguo): «유전자 변이로 효과가 줄 수 있습니다» → «유전자 변이로 효과가 감소할 수 있습니다» (EN: Efficacy can be reduced). «줄 수» podía leerse como «dar».
Sin hallazgos de «very low» perdido, verbo ausente, «contraindicated» con palabra que no signifique prohibición, ni términos mal traducidos (bruising = «멍», intolerant = «내약성이 없습니다», etc.).

## Revisado y sin cambios
- Números, dosis y unidades: comparados por script todas las filas; sin diferencias (solo números escritos con letra en inglés: «once daily», «thrice weekly»).
- Multiplicadores y fracciones (10-fold, 1.75×, doble, mitad, 3.ª parte, «reduce by/to X%»): revisados a mano, correctos.
- Negaciones (avoid, do not, not recommended, contraindicated, not an alternative): sin pérdidas ni añadidos.
- «should» traducido con `~해야 합니다` (p. ej. cpic 12, 43, 193, 194): se deja; es la forma habitual coreana de «should». «must» (cpic 144 y similares) también `~해야 합니다`.
- `고려하십시오` en dpwg 439 y 442 se deja: el inglés es «take … into account» (orden directa).
