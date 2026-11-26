# Cuántas veces acierta cada apartado de origen

Medida del 26-nov-2026 (AADR v66.p1, bases instaladas el 25-nov) de **Ascendencia**, **Poblaciones antiguas**, **Neandertal y
denisovano** y **Haplogrupos**, con personas públicas cuyo origen se conoce: 1000 Genomes (fase 3, consentimiento abierto) y la AADR.
Es la parte 1 de 3; Salud, Fármacos y Rasgos, y Extras, Familia, Poligénicos e Historia van aparte.

Se mide, no se cambia nada del análisis. Cada persona se aparta de todas las referencias en las que está (si no, el resultado sale
inflado: la persona se parece a sí misma). Las tablas completas, con los recuentos, se rehacen con el resumen del final («Cómo repetirlo»);
los resultados crudos (una línea JSON por caso) están en `testdata/public/testbench/accuracy/` (fuera del git).

{{RESUMEN}}

## Cómo se ha medido

**Personas.** De 1000 Genomes, solo las que no tienen ningún pariente en la fase 3 (lista publicada `20140625_related_individuals.txt`),
elegidas al azar con una semilla fija dentro de cada una de las 26 poblaciones (siempre las mismas). De la AADR, personas antiguas de
calidad «Pass» elegidas al azar por periodo y región del mundo, o por pueblo y época.

**Posiciones.** Tres juegos:

- **chip**: las posiciones de un chip de 23andMe real (el fichero público CC0 del banco, build 36 pasado a GRCh37, el mismo de
  `dna-testbench prepare`): unas 900.000 posiciones autosómicas que tiene el panel de 1000 Genomes.
- **completo**: todas las posiciones de la referencia (el panel de 1000 Genomes, la AADR de esa persona, todo el VCF del Y), la cota de
  arriba de lo que se puede esperar.
- **formatos**: los 12 ficheros del banco (`prepare`) de cada formato (23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA, LivingDNA, VCF
  GRCh37 y GRCh38). El banco solo tiene un juego de posiciones (el del 23andMe) escrito en cada formato: no hay otro chip con posiciones
  distintas, así que lo que cambia entre formatos es la lectura del fichero (columnas, cromosomas, cambio de ensamblaje del VCF GRCh38,
  FamilyTreeDNA sin Y ni mitocondria), no el chip.

**Acierto.** Lo que el apartado enseña primero (la parte más grande de la mezcla, la población o el grupo más parecido, el haplogrupo) es
el de la persona. Se cuenta por el nivel de fiabilidad (Fiable, Con dudas, Poco fiable) con el que el apartado lo enseña. Los detalles de
cada apartado van en su sección.

## 1. Ascendencia

**Quién.** 78 personas de 1000 Genomes, 3 de cada una de las 26 poblaciones, sin parientes. Con todas las posiciones, la primera de cada
población (26). Con los formatos, las 12 del banco.

**Cómo se aparta a la persona** (`dna_ancestry::leave_out`, el análisis del programa sin tocar):

- 1000 Genomes: fuera de los recuentos de su población y, si es latinoamericana (MXL, PUR, CLM, PEL), también de la gente de la que se
  deduce el componente nativo americano.
- AADR Human Origins: fuera por su identificador. Este conjunto tiene unas 2.500 personas de 1000 Genomes (las mismas que se prueban, con
  la etiqueta de su población): sin apartarlas, cada persona se encontraría a sí misma.
- Estonian Biocentre: el programa lo analiza junto con la AADR Human Origins; la persona sale de las dos.
- HGDP y SGDP no tienen personas de 1000 Genomes.

Es la misma forma de apartar de la calibración de 2025 (`docs/ancestry-calibration.md`), salvo que allí 1000 Genomes no probaba a los
latinoamericanos.

**Verdad.** La población de la persona; el país de sus antepasados (GBR Reino Unido, IBS España, TSI Italia, FIN Finlandia, YRI y ESN
Nigeria, GWD Gambia, MSL Sierra Leona, LWK Kenia, CHB, CHS y CDX China, KHV Vietnam, JPT Japón, GIH e ITU India, PJL Pakistán, BEB
Bangladés, STU Sri Lanka; CEU, de Utah con antepasados del noroeste de Europa, no tiene país); su región del mundo y su continente. Las
seis poblaciones mezcladas (ASW, ACB, MXL, PUR, CLM, PEL) solo cuentan para la población más parecida, que sí está bien definida.

**Acierto**, en cada pestaña:

- **Mezcla**: el componente o país con más parte es el suyo (1000 Genomes: el componente de su población; AADR HO y Estonian Biocentre: su
  país; HGDP y SGDP, que no tienen sus poblaciones: un componente de su continente). Nivel: el de esa tarjeta. Si el primero y el suyo
  tienen intervalos que se solapan, sigue contando como fallo (se dice aparte cuántos son así).
- **Población más parecida**: la primera de la lista es la suya (1000 Genomes) o una etiqueta de la AADR de su propia gente (AADR HO,
  Estonian Biocentre: «GBR», «Spanish»…). Nivel: el de esa tarjeta.
- **Región o continente**: la región del mundo (AADR HO, Estonian Biocentre) o el continente (1000 Genomes, HGDP, SGDP) que suma más
  parte. La página no da nivel a esta suma; aquí se pone Fiable desde el 50 % y Con dudas del 30 al 50 %.

### Lo más grande de la mezcla

| Referencia | Chip: Fiable | Chip: Con dudas | Chip: Poco fiable | Chip: todos | Completo: Fiable | Completo: todos |
|---|---|---|---|---|---|---|
| 1000 Genomes (componente) | 98 % (55/56) | 2/2 | 2/2 | 98 % (59/60) | 18/18 | 20/20 |
| HGDP (continente del componente) | 100 % (49/49) | 7/7 | 3/4 | 98 % (59/60) | 17/17 | 20/20 |
| SGDP (continente del componente) | 100 % (31/31) | 18/18 | 8/11 | 95 % (57/60) | 12/12 | 19/20 |
| AADR Human Origins (país) | **100 % (38/38)** | 67 % (12/18) | 1/1 | 89 % (51/57) | 13/13 | 16/19 |
| Estonian Biocentre (país) | **87 % (34/39)** | 82 % (14/17) | 1/1 | 86 % (49/57) | 11/13 | 16/19 |

### Población más parecida

| Referencia | Chip, sin mezcla | Chip, mezcladas | Completo, sin mezcla | Completo, mezcladas |
|---|---|---|---|---|
| 1000 Genomes | 98 % (59/60) | 72 % (13/18) | 20/20 | 4/6 |
| AADR Human Origins | 85 % (51/60) | 72 % (13/18) | 17/20 | 4/6 |
| Estonian Biocentre | 88 % (53/60) | 67 % (12/18) | 19/20 | 4/6 |

Todas estas tarjetas salen Fiables (las poblaciones de 1000 Genomes y de la AADR tienen gente de sobra).

### Región del mundo o continente

Acierta en **todos** los casos (60 de 60 con el chip y 20 de 20 completo, en las cinco referencias), con cualquier suma.

### Posiciones y formatos

Posiciones que usa cada referencia (mediana; el análisis toma una cada 20.000 bases): 1000 Genomes 108.401 con el chip y 129.286
completo; HGDP 107.544 y 128.315; SGDP 103.239 y 121.049; AADR Human Origins 64.650 y 88.197; Estonian Biocentre 37.059 y 37.802.
Con todas las posiciones se usan un 20-35 % más (en el Estonian Biocentre, casi las mismas: su límite son sus propios sitios), y los
aciertos no cambian de forma apreciable: lo que decide es la parte del componente, como ya decía la calibración.

Formatos: los cinco formatos de chip y el VCF GRCh37 dan exactamente las mismas posiciones y genotipos que el 23andMe (911.234 posiciones
autosómicas leídas, ninguna distinta) y, por tanto, el mismo resultado. El VCF GRCh38 pierde unas 1.030 posiciones al volver a GRCh37
(0,1 %) y gana 4; {{FORMATOS_ANC}}

### Errores más frecuentes

- **Sur de Asia por países**: casi todos los fallos de país son de Bangladés, Sri Lanka y Pakistán, que salen como India (AADR HO: 4 de
  los 6 fallos; Estonian Biocentre: 7 de los 8). En el Estonian Biocentre 5 de ellos salen **Fiables** (India con el 50-56 %): son los 5
  fallos de Fiable de esa referencia. India tiene muchos más componentes y gente que sus vecinos y se lleva la parte.
- **Vietnam como China** (KHV, AADR HO y Estonian Biocentre), con partes parecidas (43-47 % frente a 34-43 %): salen Con dudas.
- **Población vecina**: CEU como GBR (las dos del noroeste de Europa), ESN como YRI (las dos de Nigeria), STU como ITU, CHS como CHB, IBS
  como TSI. En 1000 Genomes solo falla una de las 60 sin mezcla.
- **Mezcladas entre sí**: ASW y ACB se confunden (las dos afroamericanas), CLM sale MXL; una persona PUR sale ASW (la que tiene más
  ascendencia africana).
- **Empates**: de los fallos de país, 4 (AADR HO) y 4 (Estonian Biocentre) con el chip tienen el país verdadero dentro del margen del
  mostrado.
- En 1000 Genomes, el único fallo de componente Fiable es una persona BEB con el sur de la India al 42 % (Bengala, 26 %).

### Qué quiere decir

- **Cuando el país más grande de la AADR Human Origins (la pestaña que se abre primero) sale Fiable, acierta 100 de cada 100** en esta
  medida (38 de 38); Con dudas, 67 de cada 100. En el Estonian Biocentre, Fiable acierta 87 de cada 100: falla sobre todo con el sur de
  Asia.
- El componente de 1000 Genomes Fiable acierta 98 de cada 100 (la calibración, con su vara más estricta, daba 93).
- La región del mundo y el continente aciertan siempre en estas personas.
- La población más parecida es la suya en 98 de cada 100 en 1000 Genomes y en 85-88 en las bases por países (lo demás, una vecina).

## 2. Poblaciones antiguas

### 2.1 Grupos y personas antiguas más cercanos

**Quién.** 481 personas antiguas de la AADR de calidad «Pass», con 100.000 posiciones leídas o más y de grupos con al menos otras tres
personas: hasta 4 de cada combinación de periodo y región del mundo (125 combinaciones), de grupos distintos cuando se puede.

**Cómo.** Como el apartado: la persona se sitúa entre los componentes principales de la AADR con sus propias posiciones (todas, o solo las
del chip: mediana de 670.936 y 348.483 posiciones; de ellas, 570.704 y 324.789 con peso en los componentes), y se ordenan los grupos por la distancia al centro de cada uno (pesado por la raíz de
las posiciones de su gente). La persona se quita de la lista de personas y del centro de su grupo. Esto se calcula en el banco
(`accuracy/ancient.rs`) con las mismas fórmulas, porque `analyse_excluding` aparta a la persona de los modelos y los pueblos, pero la
deja en la lista de personas (a distancia cero de sí misma) y dentro del centro de su grupo (ver «Cosas encontradas»). Los componentes
principales se calcularon al instalar la AADR con todas las personas: eso no se puede rehacer sin ella.

**Acierto**: el primer grupo de la lista es el suyo, uno del mismo periodo y región, uno de la misma región o uno de su cultura. Nivel: el
del grupo (en este apartado, la calidad de la AADR de la mayoría de su gente, no la cercanía).

| Acierto del primer grupo | Chip: Fiable | Chip: Con dudas | Chip: todos | Completo: todos |
|---|---|---|---|---|
| Su propio grupo | 24 % (105/431) | 2 % (1/50) | 22 % | 27 % |
| Su grupo entre los 5 primeros | 52 % (223/431) | 32 % (16/50) | 50 % | 51 % |
| Mismo periodo y región | 43 % (185/431) | 20 % (10/50) | 41 % | 44 % |
| Misma región, cualquier periodo | **71 % (307/431)** | 58 % (29/50) | 70 % | 72 % |
| Misma cultura | 28 % (122/431) | 4 % (2/50) | 26 % | 31 % |
| Persona más cercana de su grupo | 29 % (124/431) | 16 % (8/50) | 27 % | 28 % |
| Persona más cercana del mismo periodo y región | 42 % (183/431) | 30 % (15/50) | 41 % | 40 % |

Su propio grupo está, entre 3.536, en el puesto 6 de mediana (el 75 % en el 23 o antes). Por periodo, el mismo periodo y región acierta
más en el Neolítico (57 %), el Holoceno africano (78-91 %) y el Paleolítico superior (61 %) que en las épocas históricas: Edad del Hierro
28 %, época romana 4 % (1 de 24), Antigüedad tardía 22 %, Edad Media 35 %, Edad Moderna 30 %.

**Errores.** De los 481 (completo), el primer grupo es del mismo periodo y región en 202, de la misma región y otro periodo en 142, del
mismo periodo y otra región en 52 y de ambos distintos en 85. Lo más común es un grupo del mismo sitio de la época de antes o de después
(continuidad: Yamnaya del Don temprano frente a Yamnaya del Don medio, Irlanda megalítica frente al Neolítico de Escocia) o, en épocas con
mucha gente que se movía (romanos, medievales), uno de lejos (conquistadores húngaros cerca de la Edad del Hierro de Bulgaria). El chip
casi no cambia nada (2-5 puntos menos).

**Qué quiere decir.** El grupo más cercano no es «tu» grupo: con estas personas de origen conocido, el primero es el suyo 1 de cada 4
veces y es de su misma región 7 de cada 10. El nivel Fiable no habla de la cercanía sino de la calidad de los genomas del grupo.

### 2.2 Modelos publicados (personas de 1000 Genomes)

{{MODELOS}}

### 2.3 Pueblos de la historia, de todas las épocas y por épocas

**Quién.** De cada pueblo de cada época con al menos 6 personas útiles (para que, apartada una, queden las 5 que pide el programa), una
persona al azar: 119 personas antiguas de 119 pueblos-época. Cada una con todas sus posiciones de la
AADR (mediana 596.070, de 5.850 a 1.134.853) y solo con las del chip (mediana 311.745, de 3.138 a 603.496: casi todos los genomas
antiguos leen menos posiciones que un chip, y el chip solo lee la mitad de las suyas).

**Cómo.** `dna_ancient::leave_out::peoples_excluding`: el recuento y los ajustes del apartado (`count`, `fit_peoples`, la parte de pueblos
de `fit_world` y `fit_by_era`) con la persona fuera de todos los grupos y pueblos. Se miran cuatro mezclas: la de su época (mundial y de su
zona del mundo) y la de todas las épocas (mundial y de su zona); en la de todas las épocas solo las personas de las etiquetas de siempre
de su pueblo (no las que solo usan las épocas). Las personas con muy pocas posiciones (4-6 casos según la mezcla) no tienen resultado y
no cuentan.

**Acierto**: su pueblo es la parte más grande. (Ser el 50 % o más da casi lo mismo, porque las mezclas son de dos pueblos.) Nivel: el
del ajuste, que sale del valor p (si el modelo encaja), no de si el pueblo es el bueno.

| Mezcla | Chip: Fiable | Chip: Con dudas | Chip: Poco fiable | Chip: todos | Completo: todos | Su pueblo tiene algo (chip) |
|---|---|---|---|---|---|---|
| Su época, su zona | **68 % (60/88)** | 75 % (6/8) | 57 % (8/14) | 67 % (74/110) | 69 % (77/111) | 80 % |
| Su época, mundial | **63 % (64/101)** | 60 % (6/10) | 2/2 | 64 % (72/113) | 65 % (73/113) | 73 % |
| Todas las épocas, su zona | 58 % (35/60) | 17 % (1/6) | 50 % (7/14) | 54 % (43/80) | 58 % (47/81) | 66 % |
| Todas las épocas, mundial | 62 % (46/74) | 50 % (2/4) | 50 % (2/4) | 61 % (50/82) | 52 % (43/83) | 66 % |

Por época (chip, su zona): Edad del Hierro 72 % (18/25), época romana 67 % (20/30), Antigüedad tardía 56 % (10/18), Edad Media 70 %
(26/37).

**Su pueblo no era candidato** en su zona en el 6-8 % de los casos: personas cuyo lugar cae en una zona que no lista su pueblo (ávaros,
hunos, sármatas y húngaros hallados en Hungría, que es «Europa central y occidental»; sakas de Xinjiang, que es «Asia oriental»; los del
Antiguo Mar de Bering, por el error de la región de Chukotka de «Cosas encontradas»). En la mezcla mundial su pueblo siempre está, y la
preselección de 16 lo deja dentro el 90-100 % de las veces.

**Errores más frecuentes** (pueblo verdadero → mayor parte): pueblos vecinos y emparentados que los propios artículos separan con
dificultad: tibetanos ↔ Nepal, germanos ↔ nórdicos antes de los vikingos, romanos de los Balcanes → bizantinos, ávaros → romanos de los
Balcanes, escitas → sármatas, sakas → Sargat, galos → britanos, etruscos, griegos y púnicos entre sí (y con tracios y romanos), celtas
de Europa central → íberos, anatolios → persas. Cuando falla, su pueblo sigue en la mezcla con alguna parte en 14 de 36 casos (chip, su
época y zona).

**Qué quiere decir.** Cuando la mezcla de tu época sale Fiable, el pueblo con más parte es el de una persona de ese pueblo unas 2 de cada
3 veces (68 de cada 100 en su zona, 63 en el mundo); Fiable quiere decir que el modelo encaja, no que el nombre del pueblo sea seguro. La
mezcla de todas las épocas acierta menos (55-60 de cada 100), porque compiten pueblos de épocas distintas del mismo sitio. Con el chip
sale lo mismo que con todas las posiciones.

{{PUEBLOS_KG}}

## 3. Neandertal y denisovano

{{ARCAICO}}

## 4. Haplogrupos

**Quién.** 520 personas de 1000 Genomes (20 por población, al azar): 254 hombres para el Y y las 520 para el mt; con todo el VCF del Y,
los 2 primeros hombres de cada población (52). Y 200 hombres antiguos de la AADR, al azar, de calidad «Pass» y con haplogrupo del Y
publicado.

**Verdad.**

- Y de 1000 Genomes: la rama de YFull del SNP más derivado que observaron Poznik et al. 2016 (*Nat. Genet.* 48:593) en cada hombre (base
  `kg_haplogroups`; la misma regla que `checks::expectations` del banco).
- mt de 1000 Genomes: la secuencia mitocondrial completa de 1000 Genomes clasificada con PhyloTree por el propio programa. Mide lo que se
  pierde por leer solo las posiciones de un chip. No hay fila «completo» porque sería la verdad misma.
- Y antiguo: el haplogrupo terminal que da la AADR (`R-M417`…, base `aadr_haplogroups`), situado en YFull como el de Poznik. La AADR
  instalada no tiene posiciones mitocondriales: el mt antiguo no se puede medir con genotipos.

El apartado compara tu haplogrupo con los de 1000 Genomes y la AADR, pero no los usa para decidirlo: no hace falta apartar a nadie.

**Posiciones.** Y de 1000 Genomes: las del Y del 23andMe que tiene el VCF del Y de la fase 3 (como `prepare`; mediana de 804
marcadores del árbol leídos) o todo el VCF (mediana de 36.839 marcadores del árbol). mt: las 2.578 del chip (782 del árbol). Y antiguo: sus posiciones del Y de la AADR (todas,
mediana de 11.951) o solo las del chip (mediana de 397).

**Acierto**, en el árbol: **exacto**; **más concreto** (una rama por debajo de la verdad: el programa baja más que la llamada publicada,
que con YFull suele ser lo esperable, pero no se puede comprobar); **antepasado** (correcto pero menos concreto); **otra rama** (error).

| Haplogrupo | Nivel | n | Exacto | Más concreto | Antepasado | Otra rama |
|---|---|---|---|---|---|---|
| Y 1000 Genomes, chip | Fiable (todos) | 254 | 50 % | 12 % | 37 % | **0 %** |
| Y 1000 Genomes, todo el VCF | Fiable (todos) | 52 | 4 % | 96 % | 0 % | **0 %** |
| mt 1000 Genomes, chip | Fiable | 482 | 38 % | 2 % | 54 % | **6 %** |
| mt 1000 Genomes, chip | Con dudas | 38 | 11 % | 5 % | 84 % | 0 % |
{{HAPLO_AADR}}

(En el Y de 1000 Genomes, 2 hombres sin rama de YFull para comparar.) Antepasado correcto, niveles por encima de la verdad: Y chip, 30 de
los 95 a 6 o más niveles (por ejemplo, R-L657 y R-Y7 que se quedan en R-M417, 11 hombres); mt chip, 150 de 291 a 1-2 niveles.

**Errores del mt** (6 % de los Fiables): una rama hermana o prima elegida con muchos marcadores a favor y casi ninguno en contra en las
posiciones del chip (D1 → D4j3, M35 → C1d1c1, T2b → T2e1a1a, U3a1a → U4a2a, HV15 → HV4a2a, C7a1 → C7b, C1c3 → C1d1a). Se comprobó que no
vienen de la corrección de hebra ni de la numeración Yoruba (`dna-testbench accuracy haplo mt-check …`: las mismas llamadas sin darles la
vuelta dan lo mismo): son marcadores que el chip lee de la rama equivocada (recurrentes) y que le faltan de la buena.

**Qué quiere decir.**

- **Y**: con un chip, el haplogrupo Fiable está en tu línea verdadera en todos los hombres medidos (0 de 254 en otra rama); la mitad de las
  veces es exactamente el publicado y un tercio se queda más arriba. Con el Y entero (secuenciación) baja más que el estudio.
- **mt**: con un chip, el Fiable está en tu línea 94 de cada 100 veces, pero solo 38 de cada 100 es la rama exacta (más de la mitad se
  queda 1-3 niveles por encima); 6 de cada 100 es una rama vecina equivocada.

{{FORMATOS}}

## Cosas encontradas

{{BUGS}}

## Lo que no dice

- Son personas de poblaciones que las referencias tienen. Alguien de un país sin referencia, o muy mezclado, saldrá peor.
- Las de 1000 Genomes en Ascendencia se leen del panel en las posiciones del chip; las del chip que el panel no tiene (variantes raras,
  que un chip lee casi siempre como la referencia) no se dan. Las 12 del banco, leídas de sus ficheros, dan lo mismo.
- No hay un segundo chip con otras posiciones (AncestryDNA, MyHeritage…): el banco las escribe todas con las del 23andMe.
- Los componentes principales de la AADR y Sprime se calcularon con la gente que aquí se prueba: no se pueden apartar.

## Tiempo y descargas

Unas 2 horas de cálculo en total, varias medidas a la vez en el mismo equipo (lo que más pesa es la lectura del disco de las bases):
Ascendencia 51 min (unos 25 s por persona), pueblos de la historia 49 min (unos 12 s por prueba), Haplogrupos de 1000 Genomes 29 min
(28 s cada Y completo: el apartado busca en YBrowse cada posición), {{TIEMPOS}}.

Descargado (en `testdata/public/testbench/`, fuera del git): la lista de muestras y la de parientes de 1000 Genomes (menos de 1 MB), los
VCF del Y y del mt de la fase 3 (6 MB) y unos tramos del VCF del X para los ficheros del banco (70 MB, de `prepare`). Nada más.

## Cómo repetirlo

Todo en solo lectura sobre las bases instaladas (vista propia del banco en `testdata/public/testbench/store-view`), sin escribir en la
carpeta de datos del programa ni en `D:\dna-bbdd`. Con `DNA_TESTBENCH_DIR` apuntando a la carpeta del banco del checkout principal:

```text
set DNA_TESTBENCH_DIR=<repo>\testdata\public\testbench
set CARGO_PROFILE_RELEASE_LTO=false
set CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build -p dna-testbench --release
dna-testbench prepare                                   # los ficheros del banco (si no están)
dna-testbench accuracy ancestry --per-pop 3 --full-per-pop 1
dna-testbench accuracy ancestry-formats
dna-testbench accuracy ancient near --per-cell 4
dna-testbench accuracy ancient peoples --per-people 1
dna-testbench accuracy ancient kg --per-pop 4 --others 1
dna-testbench accuracy archaic --per-pop 3 --full-per-pop 1
dna-testbench accuracy haplo kg --per-pop 20 --full-per-pop 2
dna-testbench accuracy haplo aadr --n 200
dna-testbench run --sections haplogroups,archaic        # formatos: 12 personas x 7 formatos
dna-testbench run --formats 23andme,ancestrydna,vcf38 --sections ancient
python -I tools/accuracy/resumen.py %DNA_TESTBENCH_DIR%  # tablas: accuracy/resumen.md y resumen_*.tsv
```

Cada orden sigue donde se quedó si se corta (salvo `ancient near` y `haplo`, que son rápidas y empiezan de cero); `--fresh` empieza de
nuevo. El código está en `crates/dna-testbench/src/accuracy/` y, para apartar a la persona dentro del análisis sin tocarlo, en
`crates/dna-ancestry/src/leave_out.rs` y `crates/dna-ancient/src/leave_out.rs` (solo herramientas de desarrollo: usan las funciones del
apartado tal cual).
