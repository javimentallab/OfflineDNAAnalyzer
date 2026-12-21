# Encargo: traducir a un idioma las recomendaciones de la DPWG escritas con palabras propias

> Nota (21-dic, después del encargo): la columna del original KNMP de `en_propio.tsv` y la 1.ª
> columna de las tablas llevan ahora una huella SHA-256 (16 cifras hexadecimales) del original, no
> su texto; ver `row_key` en `crates/dna-health/src/dpwg.rs`.

Trabajas en la raíz del repo. Reglas generales de
`tools/translate/ENCARGO-IDIOMAS.md`: solo crear ficheros de tu idioma, nada de git, ni cargo, npm o tauri, sin
más subagentes y sin red. Lee también el `tools/translate/<código>/ESTADO.md` de tu idioma, si existe: tiene el
vocabulario ya fijado («metabolizador», «fiable/con dudas», etc.).

## Por qué
Las guías de la DPWG son de la KNMP, que no publica licencia. Por eso no se reparte una traducción de su texto:
cada recomendación se ha reescrito en inglés con palabras propias, con los mismos datos clínicos. Tú traduces ESE
texto propio, no el original de la KNMP.

## Entrada
- `tools/translate/dpwg_propio/en_propio.tsv`: 466 filas, `índice TAB original_KNMP TAB texto_propio_inglés`.
  Traduce la **3.ª columna** (texto propio). La 2.ª es solo la clave de búsqueda del programa: cópiala tal cual,
  byte a byte, sin traducirla (hazlo con un script, nunca a mano).
- `crates/dna-health/data/dpwg/<código>.tsv`: la traducción ANTIGUA del texto original, misma clave y mismo orden.
  Úsala SOLO para mantener las decisiones de vocabulario: nombres de medicamentos en tu idioma, términos de
  fenotipo, abreviaturas. No copies sus frases: el texto que traduces es otro.
- En las 60 filas en las que el texto propio es idéntico al original (guiones, «N/A», nombres de fármaco, frases
  genéricas de una línea), puedes reutilizar la traducción antigua de esa fila.

## Salida
`tools/translate/dpwg_propio/<código>.tsv`: `original_KNMP TAB traducción_del_texto_propio`, 466 filas en el
mismo orden que la entrada, LF, UTF-8 sin BOM, sin cabecera, sin comentarios, sin TAB ni saltos de línea dentro de
un valor. El avance parcial, si lo necesitas, en `tools/translate/dpwg_propio/<código>/`.

## 🛑 Son instrucciones médicas
- Fidelidad absoluta al texto propio: ni añadir ni quitar matices, cautelas o condiciones («if», «unless»,
  «if possible», «as a precaution»), ni cambiar la fuerza de la recomendación («avoid» ≠ «use with caution»;
  «should» = forma de recomendación, condicional, nunca obligación; «must» sí es obligación).
- Números, dosis, unidades, porcentajes, rangos, intervalos y umbrales EXACTAMENTE como en el inglés (solo cambia
  el separador decimal si tu idioma lo exige).
- Genes, alelos y fenotipos tal cual (CYP2D6, *1/*17, HLA-B*1502). Referencias como `[Article:29935043]` tal cual.
- Medicamentos con su nombre genérico habitual en tu idioma, como en la traducción antigua.
- Conserva la estructura de partes «(1)», «(2)» y los separadores « - » del texto propio.
- Registro neutro y claro, para un farmacéutico o un médico. En portugués, portugués de Brasil.

## Al final
Valida con un script: 466 filas, la 1.ª columna idéntica a la 2.ª de `en_propio.tsv` en el mismo orden, sin
vacíos, y que **cada número del texto propio aparece en la traducción** (revisa una a una las excepciones).
Respuesta final corta y EN CASTELLANO: fichero, filas, resultado de la validación y dudas.
