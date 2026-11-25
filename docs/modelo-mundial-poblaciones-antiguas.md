# Modelos mundiales de Poblaciones antiguas

En Poblaciones antiguas hay dos modelos hechos por el programa, no publicados, que juntan lo que la sección ya tenía:

- **Modelo mundial de fuentes antiguas** (pestaña AADR): las fuentes de los 11 modelos publicados, todas a la vez.
- **Pueblos de la historia, mundial** (pestaña «Pueblos de la historia»): los 81 pueblos de la Edad del Hierro a la Edad Media, todos a la vez
  (los que tienen al menos 5 personas útiles en la AADR instalada: 77 en la v66).

El método sí es publicado: qpAdm por rotación (Harney et al. 2021, *Genetics* 217:iyaa045, doi:10.1093/genetics/iyaa045). Cada fuente
cita el artículo del modelo del que viene. Los modelos regionales (11 y 17 zonas) siguen calculándose igual y se pueden elegir en el
selector. El código está en `crates/dna-ancient/src/world_model.rs`; la rotación y la regla de elección, en `peoples.rs` (`Search`).

## Regla de elección (la misma que «Pueblos de la historia»)

1. Se prueban todas las combinaciones de 1 a 3 fuentes (4 solo si no encaja ninguna de 1 a 3). Las candidatas que no entran en la
   combinación pasan a la derecha, junto con los outgroups fijos.
2. Encaja el modelo con p ≥ 0,01 y porcentajes entre 0 y 100 %.
3. Siempre una mezcla cuando alguna encaja: la de menos fuentes (2, luego 3, luego 4), con al menos el 5 % cada parte; a igual tamaño, la
   de mayor p.
4. Una sola fuente solo si no encaja ninguna mezcla, y se dice. Si no encaja nada, se enseña la que más se acerca, como Poco fiable.
5. El nivel (Fiable / Con dudas / Poco fiable) sale solo del p: ≥ 0,05, de 0,01 a 0,05 y < 0,01. La imprecisión va como motivo.

## Bolsa de fuentes (26)

Las fuentes distintas (por etiquetas AADR) de los 11 modelos de `models.rs`:

| Fuente | Modelos de los que viene |
|---|---|
| WHG (cazadores-recolectores de Europa occidental) | Europa, Europa y norte de África |
| Agricultores de Anatolia | Europa, Europa y norte de África |
| Yamnaya (estepa) | Europa, Europa y norte de África |
| Iberomaurusiense (Taforalt) | Europa y norte de África |
| Andamaneses (AASI) | Asia del Sur |
| Indus Periphery (I8726) | Asia del Sur |
| Estepa del Bronce medio-tardío | Asia del Sur |
| Agricultores del río Amarillo | Asia oriental |
| Liangdao | Asia oriental, Sudeste asiático |
| Boshan | Sudeste asiático |
| Hòabìnhienses | Sudeste asiático |
| Neolítico del Levante | Oriente Medio, África oriental |
| Neolítico de Irán | Oriente Medio |
| EHG (cazadores-recolectores de Europa oriental) | Oriente Medio |
| Mota | Oriente Medio, África oriental |
| Cazadores-recolectores del sur de África | África meridional |
| Mende | África meridional |
| Luxmanda | África meridional |
| Indígenas del Caribe (Edad Cerámica) | América |
| CEU | América |
| YRI | América |
| Ami | Oceanía |
| Papúes | Oceanía |
| Puerta del Diablo (Devil's Gate) | Siberia |
| Afanasievo | Siberia |
| Kolyma | Siberia |

Hay fuentes profundas (cazadores-recolectores, primeros agricultores, estepa) y próximas (CEU, YRI, Mende, Ami, papúes, el Caribe): con la
rotación, una persona de población mezclada puede salir con fuentes de varios continentes.

## Outgroups profundos fijos (10)

Elegidos entre los `right` de los 11 modelos. Siguen a Harney et al. 2021 en lo que importa para una rotación: un conjunto base de
outgroups profundos, igual de lejanos de todas las fuentes, con Mbuti de base, al que la rotación suma las candidatas que quedan fuera.

| Outgroup | Por qué |
|---|---|
| Mbuti (base) | Base africana profunda. |
| Ust'-Ishim | Euroasiático muy antiguo, antes de la separación de oeste y este. |
| Kostenki 14 | Paleolítico superior del oeste de Eurasia: separa a los europeos de los asiáticos orientales. |
| MA1 | Paleolítico superior de Siberia, emparentado con europeos y con nativos americanos. |
| Tianyuan | Asiático oriental antiguo. |
| Yana | Siberianos del Norte antiguos. |
| USR1 (beringiano antiguo) | Base de los nativos americanos. |
| Cazadores-recolectores del Cáucaso | Separa la ascendencia de Irán y de la estepa. |
| Natufienses | Separa el Levante y el norte de África de los demás. |
| Denisovano | Señal de Oceanía. |

Se han dejado fuera a propósito:

- Los grupos que son fuente de algún modelo (papúes, andamaneses, Mota, Neolítico del Levante y de Irán, EHG, WHG): un grupo no puede ser
  fuente y outgroup a la vez.
- Los actuales que representan un continente (Han, Karitiana, Mixe, Yakut, Yoruba, Chukchi, Dai…): serían parientes cercanos de alguna fuente
  de la bolsa y rechazarían cualquier modelo que la tuviera.
- El Mirón y Vestonice 16: los usa el modelo de Europa, pero son personas sueltas con pocas posiciones leídas (la mitad de las del chip de
  600.000). Con ellos las posiciones comunes de la bolsa y los outgroups bajan de unas 98.000 a unas 76.000 en la muestra pública, para casi
  nada: Kostenki y MA1 ya separan a los WHG.

## Preselección (para que no tarde)

Probar de 2 a 4 de 26 fuentes (o de 77 pueblos) con todo lo demás a la derecha tardaría minutos. Se hace así:

1. **Una sola vez** se suman, por bloque del jackknife, los productos de frecuencias alélicas de ti, de todos los grupos de la bolsa (o de los
   pueblos) y de Mbuti, en las posiciones que comparten (el `Gram` de `peoples.rs`).
2. De esos productos salen, sin ajustar nada, dos puntuaciones de cada candidata: el f3 de salida `f3(Tú; S, Mbuti)` (la deriva que compartes con
   ella; no depende de cuánta gente tenga el grupo) y unos mínimos cuadrados no negativos de tus frecuencias sobre toda la bolsa, con la
   diagonal corregida por la varianza de muestreo de cada grupo. El f3 por sí solo pondría por debajo de todos los europeos a una
   ascendencia menor (un 10 % africano en alguien casi europeo); la regresión la encuentra.
3. Se quedan las que tienen parte en la regresión (≥ 1 %) y, hasta 16, las de mayor f3. Las otras 10 (de la bolsa) o 61 (de los pueblos) quedan
   fuera de la rotación (ni a la derecha): son las menos parecidas a ti.
4. La rotación corre sobre esas 16 (hasta 16 + 120 + 560 combinaciones, y 1.820 de cuatro solo si ninguna de 1 a 3 encaja), en todos los núcleos,
   con las estadísticas f4 de cada modelo sumadas por bloque desde los mismos productos.

Los dos modelos usan las posiciones que comparten las 16 candidatas y los 10 outgroups (de 160.000 a 415.000 con una persona de
1000 Genomas; unas 190.000 con la muestra pública, de chip).

## Medidas (25-nov-2026, AADR v66.p1)

Tiempo del análisis completo de Poblaciones antiguas con la muestra pública (chip de 600.000 posiciones, cadena 36 → 37; PC del autor): 7,5 s
antes y 9,2 s después (medido dos veces; los modelos mundiales suman de 1 a 6 s según cuántas combinaciones hay que probar: con personas de 1000 Genomas,
de 2 a 6,5 s).

Diez personas de 1000 Genomas (GBR, IBS, MXL, PUR, PEL, ASW, ACB, CHB, JPT y GIH; cada una se deja fuera de todos los grupos): el modelo
mundial de fuentes encaja (p ≥ 0,05) en 9 de 10; el modelo publicado de su región, en 5 de 10 (y en dos de ellos, ASW y ACB, el de América
dice que no es para ellos). La excepción del mundial es MXL (p = 0,004, Poco fiable). Las personas de poblaciones europeas salen con CEU (un
grupo actual) como fuente principal.

## Límites

- Parecerse a un grupo no es descender de él. Con grupos tan parecidos entre sí la rotación suele aceptar varios modelos: se muestran los
  mejores en «Otros modelos que también encajan».
- Las fuentes actuales (CEU, YRI, Mende, Ami, papúes) absorben a la gente de su misma población: es lo esperable de pedir que compitan con
  las antiguas, pero hace que el resultado de un europeo sea «CEU» más poco.
- El Caribe de la Edad Cerámica es la única fuente indígena americana de la bolsa (el modelo de América lo marca «Con dudas»): una persona
  con ascendencia de México o de los Andes solo queda aproximada. El modelo mundial lo repite como aviso en esa fuente, sin tocar el nivel
  (que sale solo del p).
