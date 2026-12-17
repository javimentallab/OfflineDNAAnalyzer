# Encargo: revisión de seguridad de las recomendaciones de fármacos (CPIC y DPWG) de un idioma

Trabajas en la raíz del repo. Reglas de siempre (`tools/translate/ENCARGO-IDIOMAS.md`):
solo tocar ficheros de tu idioma, nada de git ni de cargo/npm/tauri, sin más subagentes, sin red.

Las recomendaciones de las guías de farmacogenética CPIC y DPWG ya están traducidas a tu idioma, en
`crates/dna-health/data/cpic/<c>.tsv` (928 filas) y `crates/dna-health/data/dpwg/<c>.tsv` (466 filas), formato
`inglés TAB traducción`. Son instrucciones médicas: una traducción que cambie su fuerza o su sentido es peligrosa.
Varios traductores cometieron ya estos fallos (p. ej. «should» → «deve»/«kell», que es obligación).

## Qué revisar
La lista de filas a mirar está en `tools/translate/<c>/revisar-fase2.tsv` (tabla, n.º de fila, inglés, traducción),
sacada con `tools/translate/fase2_revisar.py`. Compara cada traducción con el inglés y corrige SOLO si hay:
1. **Fuerza de la recomendación cambiada:** «should» = recomendación (forma de «debería/se recomienda» de tu
   idioma), nunca obligación; «must» = obligación; «may / consider» = posibilidad; «avoid», «contraindicated»,
   «not recommended», «do not use» con su fuerza exacta. Una recomendación no puede quedar como orden tajante.
2. **Negaciones perdidas o añadidas** («do not», «not», «no»).
3. **Multiplicadores y fracciones al revés:** «reduce by 50%» (quitar la mitad) frente a «reduce to 50%» (dejar
   la mitad), «10-fold» (×10 / ÷10 según el verbo), «half», «double», «% of the normal dose».
4. **Números, dosis o unidades cambiados** (el separador decimal de tu idioma sí vale).
No retoques estilo ni vocabulario que no cambie el sentido: no es una revisión de estilo.

🛑 Lee las filas de la lista UNA A UNA, a mano. Un filtro automático puede ayudarte a ordenar, pero no sustituye la
lectura (un revisor se saltó filas por fiarse del filtro).

## Cómo
- Corrige directamente en `crates/dna-health/data/cpic/<c>.tsv` y `.../dpwg/<c>.tsv`, sin cambiar claves, orden
  ni formato (LF, UTF-8 sin BOM, `clave TAB traducción`, sin TAB dentro del valor). Valida con un script al final.
- Apunta cada cambio en `tools/translate/<c>/REVISION-fase2.md`: tabla, fila, motivo, antes → después.
- Respuesta final corta y EN CASTELLANO: cuántas filas revisadas, cuántas corregidas y de qué tipo, dudas.
