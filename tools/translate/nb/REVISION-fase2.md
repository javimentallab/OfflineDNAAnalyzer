# Revisión fase 2 (nb): seguridad de CPIC y DPWG

Filas revisadas: 348 (cpic y dpwg de `revisar-fase2.tsv`). Corregidas: 2 (ambas en `cpic/nb.tsv`).

| Tabla | Fila | Motivo | Antes -> después |
|---|---|---|---|
| cpic | 363 | «should not exceed» (recomendación) traducido como obligación | «Total startdose skal ikke overstige» -> «Total startdose bør ikke overstige» |
| cpic | 376 | «reduce by 10-fold» ambiguo (podía leerse «reducir 10 veces» o «restar 10») | «Reduser startdosen 10 ganger» -> «Reduser startdosen til en tiendedel» (igual que la fila 499) |

Resto sin cambios: should/must/may/avoid/not recommended, negaciones, porcentajes («by»/«to»), fracciones, multiplicadores y números coinciden con el inglés.

## Segunda pasada a mano (filas que el filtro no marcó)

Se leyeron una a una las 164 filas sin patrón de dosis/multiplicador (todas las cpic y dpwg restantes), más una comprobación automática de calificadores (very, only, greatly, possibly, if possible, at least...) sobre las 348. Sin fallos de fuerza, negación, número ni calificador perdido.

| Tabla | Filas | Motivo | Antes -> después |
|---|---|---|---|
| cpic | 59, 397, 406 (y otras 6 ocurrencias en el mismo fichero) | Nombre de fármaco incorrecto: «oksykarbazepin» no existe; oxcarbazepina es «okskarbazepin» (como ya en cpic 511/548 y dpwg) | oksykarbazepin -> okskarbazepin (9 ocurrencias en `cpic/nb.tsv`) |
