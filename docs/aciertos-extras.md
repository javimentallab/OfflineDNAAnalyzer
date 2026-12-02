# Cuántas veces aciertan Extras, Familia, Riesgo poligénico e Historia

Medida del 26-nov-2026 (bases instaladas del 16 al 25-nov: panel de imputación y tabla de 1000 Genomes del 16-nov, mapa genético del
17-nov, PGS Catalog del 24-nov) de **Extras** (sexo, parentesco, tramos de homocigosis e imputación), **Familia**, **Riesgo
poligénico** e **Historia**, con personas públicas de las que se conoce la verdad: las familias que publica 1000 Genomes (tríos, padres
e hijos, hermanos y parientes de segundo grado), el Personal Genome Project de Harvard (PGP: la misma persona con un chip de 23andMe y
un genoma completo de Complete Genomics, y su sexo declarado) y Genome in a Bottle (GIAB: el trío de HG002, con su padre HG003 y su madre
HG004). Es la parte 3 de 3; las otras son `docs/aciertos-origen.md` y `docs/aciertos-salud.md`.

Por la mañana se midió sin cambiar nada del análisis (por la tarde se arreglaron los fallos, ver abajo): los ficheros se leen con el lector del programa y pasan por las mismas funciones de cada
apartado (`dna_extras::analyse` y `compare`, `dna_family::analyse`, `dna_impute::impute`, `run::section`). Las tablas completas, con los
recuentos, se rehacen con el resumen del final («Cómo repetirlo»); los resultados crudos (una línea JSON por caso o un informe por
fichero) están en `testdata/public/testbench/accuracy/` (fuera del git).

**Puesta al día del 26-nov, por la tarde**: se han arreglado los siete fallos de «Fallos encontrados» y se han repetido las medidas que
cambian (GIAB entero, Familia y parentesco de 1000 Genomes, PGP por Extras y Riesgo poligénico, sexo de los chips del PGP). Cada
apartado da primero lo medido por la mañana y después, marcado **Arreglado el 26-nov** o **Revisado el 26-nov**, lo de ahora; lo
que no se ha repetido no cambia con los arreglos (chips y VCF hechos de chip no son genomas enteros en VCF). Los resultados de la
mañana que se han rehecho con el mismo nombre se guardan como `*.antes-26nov.jsonl`; los nuevos de GIAB y del PGP llevan `_26nov`.

**Vuelto a medir el 28-nov sobre main 5876ce5**, con los arreglos del 26-nov por la noche (programa y banco) y el PGS Catalog vuelto a
importar con su esquema 2 (en una carpeta propia del banco, `bases-propias/`, sin tocar la del programa): ficheros del banco escritos
otra vez (`prepare`), caché de 1000 Genomes (`kgfam build`, con el X ya guardado: no ha hecho falta el VCF entero del X), GIAB como de
chip, genomas del PGP sin las llamadas VQLOW, y con ellos todo lo de esta página. Lo de antes está en `accuracy/antes-28nov/`. Las
cifras de las tablas son ya las del 28-nov donde lo dice; lo que cambia, en «Cambios frente a la medida anterior».

**Arreglados el 28-nov los fallos 9 y 10 de `docs/aciertos-salud.md`** (rama `worktree-agent-a5a768447e990e281`: a2f64fd en el
programa, ab12883 en el banco) y vuelto a medir lo que cambia, **medido el 28-nov sobre ab12883**: la caché de 1000 Genomes (`kgfam
build`, ya con todas las posiciones del chip), Familia de 1000 Genomes y el trío, las parejas y Extras de GIAB como de chip. Ya no
salen los orígenes falsos de GBA1 L444P y GIAB como de chip da otra vez lo del 26-nov. Lo de la primera medida del 28-nov está en
`accuracy/antes-arreglo-gba1/`.

## Resumen: cuando sale Fiable, acierta…

- **Sexo**: Fiable acierta **siempre** (2.531 de 2.531 personas de 1000 Genomes; 112 de 113 chips reales del PGP, y el que no, una
  persona que declara mujer y tiene un patrón XY también en su genoma). Nunca da el sexo contrario: lo que no ve claro lo deja «no está
  claro» Poco fiable (4 mujeres de 1000 Genomes con el X casi sin heterocigotas, con el aviso de «posible X0» o «señales mezcladas»).
  FamilyTreeDNA (sin Y) y las mujeres en VCF salen bien pero Con dudas. **26-nov**: un genoma pasado a formato de chip con el Y poco
  leído ya no se queda en «no está claro»: decide el X (10 de 10 hombres del PGP, Con dudas).
- **Parentesco** (1000 Genomes, relaciones publicadas):
  - padre o madre e hijo **Fiable: 14 de 15**; hermanos Fiable: 9 de 9; segundo grado Fiable: 8 de 9 (**26-nov**: padre o madre
    e hijo 15 de 15; segundo grado, 8 de 8 Fiables, y el del corte, tercer grado Con dudas con el segundo como alternativa);
  - los fallos: un padre o madre e hijo de Sri Lanka sale **hermanos Fiable** (padres emparentados: un error de la regla, ver «Fallos
    encontrados»); un segundo grado, justo en el corte, sale tercer grado Fiable; una «hermana» de la lista no se parece a sus hermanas
    (error de la lista, con probabilidad);
  - **no emparentados**: nunca sale un parentesco cercano; 9 de 52 parejas de la misma población salen «primos lejanos» (7-10 meiosis),
    todas **Poco fiables**; de otra población, nunca;
  - la misma persona con chip y genoma (PGP): 15 de 15 Fiables; chips de personas distintas: 102 de 105 sin parentesco, y las otras 3,
    primos lejanos Poco fiables;
  - **con VCF de genoma completo, todo mal y Fiable**: en el trío de GIAB el hijo sale «la misma persona» que sus padres y los padres
    salen «padre e hijo» (fallo grave, ver «Fallos encontrados»). **Arreglado el 26-nov**: con un chip y un VCF, todo bien (padre e
    hijo 2 de 2, los padres sin parentesco, la misma persona 3 de 3); con dos VCF de GIAB recortados a las regiones fiables comunes,
    todo bien; con los VCF de GIAB enteros, el coeficiente ya es el bueno pero padre e hijo salen «hermanos», por las regiones de GIAB,
    distintas en cada persona (no pasaría con un genoma de una empresa; ver 1.2).
- **Tramos de homocigosis**: chip y genoma de la misma persona dan la misma estimación (15 de 15) y casi los mismos tramos; por
  poblaciones, el orden es el esperado (sur de Asia y Perú arriba, África abajo). Con un VCF de genoma salen menos tramos.
  **Arreglado el 26-nov**: con un VCF de genoma, una rejilla de posiciones comunes; HG002, 27 cM frente a 25 con el chip (antes 13).
- **Imputación** (chip frente al genoma de la misma persona, cromosomas 20-22): lo deducido **Fiable acierta el 99,5 %**, y las
  deducidas con el alelo alternativo, el 99 %; Con dudas, 91-94 %; Poco fiable, 84-88 %; lo que el programa descarta acertaría el
  61-69 %. En las variantes de 0,5-1 % se deduce bien el alternativo solo el 59 % de las veces.
- **Familia** (4 tríos de 1000 Genomes y el de GIAB): con los padres de verdad, **todo lo separado es correcto** (893.687 de 893.687
  posiciones heterocigotas), Fiable, en los cuatro formatos; el origen de las variantes de enfermedad, 12 de 12. Un padre o una madre
  falsos se detectan siempre (Poco fiable). No se detecta un padre y una madre cambiados de papel, ni el hijo marcado como padre.
  **Arreglado el 26-nov**: por el sexo de cada fichero, padre y madre cambiados se detectan y se corrigen (4 de 4) y la hija marcada
  como padre se detecta (4 de 4, Poco fiable); con los padres en VCF de genoma se separa el 81 % (antes el 42 %). **28-nov**: lo
  separado, 893.294 de 893.294 bien; los **12 orígenes falsos** de GBA1 L444P («de los dos padres», Con dudas) de la primera medida del
  28-nov, por el fallo de Salud del rsid de otra posición, ya no salen (arreglado el mismo día, medido sobre ab12883).
- **Riesgo poligénico** (sin verdad): chip frente a genoma, el percentil de las puntuaciones Fiables cambia 0,6 puntos de mediana (98
  de cada 100 a 5 puntos o menos; como mucho 10, en celiaquía y diabetes tipo 1); el nivel es el mismo siempre. **Revisado el
  26-nov**: lo de celiaquía y diabetes tipo 1 viene de la región HLA, difícil de leer; esas puntuaciones lo avisan y bajan a Con
  dudas (las Fiables se mueven ahora como mucho 8,3 puntos). **28-nov** (PGS Catalog de esquema 2, genoma sin VQLOW): Fiables, 0,8 de
  mediana y como mucho 8,1, 98 de cada 100 a 5 puntos o menos; Con dudas, como mucho 18,1 (antes 10,0), por el HLA; el chip da lo mismo
  que el 26-nov.
- **Historia** (sin verdad): chip y genoma, 180 de 180 iguales.
- **Formatos**: dan lo mismo en los cuatro apartados (el VCF GRCh38 mueve unas décimas el percentil poligénico y hasta 2,4 cM los
  tramos de homocigosis; FamilyTreeDNA deja el sexo en Con dudas).

## Cómo se ha medido

**Personas y ficheros.**

- **1000 Genomes, familias**: las 31 personas que 1000 Genomes dejó fuera de las 2.504 de la fase 3 por tener un pariente dentro
  (`20140625_related_individuals.txt`); sus genotipos están aparte (`supporting/related_samples_vcf`, 1,2 GB, bajado entero) y sus
  parientes sí están entre las 2.504. Salen 4 tríos (padre, madre e hija: HG00733 PUR, HG02024 KHV, NA19240 YRI y NA19675 MXL), 7
  parejas más de padre o madre e hijo, 10 de hermanos (más 1 de dos hermanas de la misma persona) y 9 de segundo grado. Los padres de
  cada trío hacen de pareja sin parentesco conocido.
- **1000 Genomes, sin parentesco**: 10 personas al azar de cada una de las 26 poblaciones (semilla fija, sin las de las familias): 260.
  Con ellas, 2 parejas de la misma población y 1 de otra por población (78).
- **1000 Genomes, sexo**: las 2.535 personas (las 2.504 y las 31).
- Cada persona de 1000 Genomes se escribe **en memoria** en el formato que toca (`formats::render`, el mismo del banco) y se lee con el
  lector del programa. Posiciones: las del chip del banco (el 23andMe público CC0, las mismas de `prepare`) en los autosomas y el Y; en
  el X, las 23.765 posiciones del chip que tiene el VCF del X de la fase 3 (`prepare` solo baja unos tramos del X, 1.116 posiciones, y
  con ellas el sexo no llega a Fiable). Autosomas de las 2.504 del panel de imputación (como `prepare`: donde el panel no tiene la
  variante, la referencia); de las 31, de su VCF en las mismas posiciones y con la misma regla. Sin mitocondria.
- **PGP**: las 15 parejas de la parte 2 (un 23andMe v3 y un genoma de Complete Genomics; del genoma, un fichero de 23andMe con las
  mismas líneas que el chip y los genotipos del genoma) y los 120 chips de 23andMe de la parte 2 (rasgos) para el sexo.
- **GIAB**: HG002 (hijo), HG003 (padre) y HG004 (madre), v4.2.1 en GRCh37 (HG003 y HG004 bajados ahora, 340 MB): un fichero como de
  chip con las posiciones del chip del banco (`tools/accuracy/giab_chip.py`: el genotipo del genoma donde lo da, la referencia dentro de
  sus regiones fiables y `--` fuera) y el VCF entero, que solo lista las variantes. Solo autosomas.
- **Formatos**: los 12 ficheros del banco en los 7 formatos (84), comparados con su 23andMe.

**Verdad.**

- Sexo: el de 1000 Genomes (su lista de muestras) y el declarado en el PGP (ficha del participante, si no la encuesta de participante).
- Parentesco: la relación publicada por 1000 Genomes; en GIAB, la de la familia; en el PGP, la misma persona (chip frente a su genoma) o
  ninguna conocida (chips de personas distintas).
- Familia: los genotipos de los tres. En una posición heterocigota del hijo, el alelo de cada padre se sabe cuando uno de los dos padres
  es homocigoto; con eso se mira lo que separa el programa (`phased_table`) y de quién dice que viene cada variante de enfermedad.
- Tramos de homocigosis: no hay una verdad por persona. Se mira que el chip dé lo mismo que el genoma de la misma persona (PGP, GIAB) y
  que las poblaciones con más homocigosis conocida salgan más altas.
- Imputación: el genoma completo de la misma persona: el VCF de GIAB (dentro de sus regiones fiables) o el genoma de Complete Genomics
  del PGP. Ninguna de estas 18 personas está en el panel de 1000 Genomes que usa la imputación (1000 Genomes no sirve aquí: cada persona
  estaría en el panel con su propio genoma).
- Riesgo poligénico e Historia: no hay verdad con la que comparar; se mide que el chip dé lo mismo que el genoma de la misma persona
  (PGP) y que los formatos den lo mismo.

**Acierto.** Lo que el apartado enseña, contado por el nivel de fiabilidad con el que lo enseña (Fiable, Con dudas, Poco fiable).

## 1. Extras

### 1.1 Sexo

**1000 Genomes** (2.535 personas; con 23andMe las 2.535, con los demás formatos una de cada diez, 254). Sexo que da Extras frente al
de 1000 Genomes, por nivel (medido el 28-nov sobre main 5876ce5: igual, persona a persona):

| Formato | Fiable | Con dudas | Poco fiable | Sin sexo («no está claro») | Todos |
|---|---|---|---|---|---|
| 23andMe | **100 % (2.531/2.531)** | — | — | 4 | 100 % (2.531/2.535) |
| AncestryDNA, MyHeritage, LivingDNA | 100 % (253/253) | — | — | 1 | 253/254 |
| VCF GRCh37 y GRCh38 | 100 % (123/123, hombres) | 100 % (130/130, mujeres) | — | 1 | 253/254 |
| FamilyTreeDNA | — | 100 % (253/253) | — | 1 | 253/254 |

- **No da nunca un sexo equivocado**: lo que no acierta lo deja «no está claro» Poco fiable. Son 4 mujeres con el X casi sin
  heterocigotas (0,3-1,4 %, cuando la mediana de las mujeres es 28,5 % y el máximo de los hombres 0,0 %): HG03511 (ESN) y NA19332
  (LWK), con el aviso «posible X0» (Con dudas), y NA20506 y NA20530 (TSI), con «señales mezcladas». Con estos datos no se puede saber
  si son mujeres con un solo X en parte de las células (las muestras son líneas celulares) o un fallo de la llamada del X; el aviso
  es el que corresponde.
- FamilyTreeDNA no trae el Y y el VCF no escribe las posiciones sin lectura (el Y de una mujer): el sexo sale solo del X y el programa
  lo deja en Con dudas, como dice su regla.
- El sexo que da el lector del fichero (`Genome::sex`, el que usan Familia y Riesgo poligénico) coincide con 1000 Genomes en las mismas
  2.531 y es «desconocido» en las mismas 4.
- Con los ficheros del banco (`prepare`, 1.116 posiciones del X; 1.117 desde el 28-nov) el sexo sale bien en los 12, pero siempre Con dudas (hacen falta 2.000
  posiciones del X para Fiable): eso es del banco, no del programa.

**PGP, chips reales de 23andMe** (120 personas; 113 con sexo declarado; medido el 28-nov sobre main 5876ce5: igual):

| Fiable | Con dudas | Poco fiable | Sin sexo | Todos |
|---|---|---|---|---|
| **99 % (112/113)** | — | — | 0 | 99 % (112/113) |

El único distinto, hu868880, declara «mujer» en su ficha y en su encuesta; su chip y su genoma completo dan un X sin heterocigotas y un
Y leído (63 % de las posiciones del Y en el chip): el patrón XY. El programa mide el sexo cromosómico, no el declarado; no es un fallo
del programa.

**PGP, el genoma en las posiciones del chip** (15): 5 de 15 bien (Fiables) y 10 «no está claro» Poco fiable. El genoma de Complete
Genomics solo lee el 22-28 % de las posiciones del Y del chip, y la regla pide más del 35 % para un hombre (está hecha para chips, que
leen casi todas). Un genoma completo pasado a formato de chip con el Y poco leído sale así; no da el sexo contrario.

**Arreglado el 26-nov** (fallo 7): con el Y a medio leer (15-35 % de sus posiciones, que no dice ni una cosa ni otra), al menos 2.000
posiciones del X y casi sin heterocigotas, decide el X, como en un fichero sin Y, y sale Con dudas. Ahora los 15 genomas salen con el
sexo de su chip: **5 mujeres Fiables y 10 hombres Con dudas** (antes «no está claro»; el 28-nov, con el genoma sin VQLOW, igual); frente al sexo declarado, 14 de 15 (hu868880, la
del patrón XY de arriba). Dos X con el Y a medio leer siguen sin estar claros: nunca da el sexo contrario. El sexo que da el lector
(`Genome::sex`, el de Familia y Riesgo poligénico) sigue la misma regla. Los chips no cambian: leen el Y casi entero (en 1000 Genomes nadie tiene el Y entre el 15 y el 35 %; los 120 chips del PGP,
repetidos, dan lo mismo que por la mañana).

### 1.2 Parentesco

**1000 Genomes** (relaciones publicadas; las dos personas en 23andMe; con la segunda en AncestryDNA, VCF GRCh38, o MyHeritage frente a
FamilyTreeDNA, sale lo mismo en todas las parejas salvo una sin parentesco, que con el VCF GRCh38 pasa a «primos lejanos» Poco
fiable):

| Relación | n | Fiable | Con dudas | Poco fiable | Todos | Lo que sale cuando falla |
|---|---|---|---|---|---|---|
| Padre o madre e hijo | 15 | **14/15** | — | — | 14/15 | hermanos (Fiable) 1 |
| Hermanos | 10 | **9/9** | 0/1 | — | 9/10 | sin parentesco (Con dudas) 1 |
| Hermanos de la misma persona | 1 | — | 0/1 | — | 0/1 | sin parentesco 1 |
| Segundo grado | 9 | **8/9** | — | — | 8/9 | tercer grado (Fiable) 1 |
| Padres de un trío (sin parentesco conocido) | 4 | — | 3/4 | — | 3/4 | 6 meiosis, Con dudas (primos segundos) 1 |
| Sin parentesco, misma población | 52 | — | **100 % (43/43)** | 0/9 | 83 % (43/52) | 7-10 meiosis, todas **Poco fiables** |
| Sin parentesco, otra población | 26 | — | 100 % (26/26) | — | 26/26 | — |

(La pareja de hermanos HG00702-HG00658 no se puede medir: HG00658 no está en la fase 3.)

**Arreglado el 26-nov** (fallos 2 y 3; repetidas las 468 comparaciones): cambian 8, las dos parejas de abajo en los cuatro pares de
formatos; las demás, igual. **Medido otra vez el 28-nov sobre main 5876ce5**, con los ficheros nuevos (902.307 posiciones comparadas en
vez de 911.234): la misma relación y el mismo nivel en las 468, salvo lo que ya decía la tarde (HG01983-HG01936 Con dudas); las cifras
de parentesco, IBS0 y cM se mueven en el tercer decimal.

| Relación | n | Fiable | Con dudas | Lo que sale cuando falla |
|---|---|---|---|---|
| Padre o madre e hijo | 15 | **15/15** (antes 14/15) | — | — |
| Segundo grado | 9 | 8/8 | 0/1 | tercer grado, **Con dudas y con el segundo grado como alternativa** (antes Fiable, sin alternativa) |

- HG03948-HG03673 sale ya padre o madre e hijo, Fiable: manda el IBS0 (0,0001; los hermanos, 0,011-0,020), no los 552 cM con las dos
  copias iguales.
- HG01983-HG01936 (0,082, a un 7 % del corte de 0,0884) sale tercer grado con el segundo como alternativa y el motivo «las cifras
  quedan cerca del corte», y Con dudas por el criterio común de niveles (ver «Niveles»).

- Los valores son los que tocan: padre e hijo, parentesco 0,24-0,28, IBS0 0,0000-0,0001 y unos 3.530 cM compartidos; hermanos,
  0,23-0,27, IBS0 0,011-0,020 y 2.440-2.840 cM (con 590-1.000 cM de tramos con las dos copias iguales); segundo grado, 0,10-0,16 y
  1.500-2.200 cM.
- **Fallos**:
  - HG03948 y HG03673 (STU), padre o madre e hijo según 1000 Genomes, salen **hermanos, Fiable**, con un IBS0 de 0,0001 (el de padre e
    hijo; los hermanos de esta medida tienen 0,011-0,020) y 552 cM con las dos copias iguales. Un hijo de padres emparentados comparte
    a veces las dos copias con uno de ellos; la regla del programa pide menos de 300 cM así para «padre o madre e hijo» (ver «Fallos
    encontrados»).
  - HG01983 y HG01936 (PEL), segundo grado, salen tercer grado Fiable: parentesco 0,082, justo por debajo del corte de 0,088, y
    1.252 cM. Está en la frontera; el programa no ofrece el segundo grado como alternativa.
  - NA20344 (ASW), hermana de NA20334 según la lista, no se parece ni a NA20334 ni a NA20336 (la otra hermana de NA20334, que sí sale
    hermana): parentesco 0,004-0,007, ningún tramo. Con los genotipos, la relación de la lista no se sostiene; es más probable un error
    de la lista o de la muestra que del programa.
- **No emparentados que no deben salir**: entre poblaciones distintas, nunca. Dentro de la misma población, 9 de 52 parejas salen
  «parientes lejanos» (7 a 10 meiosis, primos segundos a cuartos, con 1-6 tramos de 10-44 cM), **todas Poco fiables**, con varias
  alternativas; el resto, «sin parentesco» Con dudas. Ni una sale a 6 meiosis o menos. Dentro de una población parte de eso puede ser
  parentesco real y lejano (1000 Genomes solo quitó los parientes cercanos), y el nivel lo dice bien. La pareja de un trío de Puerto
  Rico (HG00731-HG00732, 130 cM en 12 tramos, primos segundos o terceros Con dudas) puede ser un parentesco real.

**PGP** (chips reales de 23andMe v3; medido el 28-nov sobre main 5876ce5, con el genoma sin VQLOW: igual):

| Pareja | n | Fiable | Con dudas | Poco fiable | Todos |
|---|---|---|---|---|---|
| Chip frente al genoma de la misma persona | 15 | **15/15** «la misma persona» | — | — | 15/15 |
| Chips de dos personas distintas | 105 | — | **100 % (102/102)** «sin parentesco» | 0/3 | 97 % (102/105) |

- La misma persona: parentesco 0,499 y 29-56 posiciones discordantes de unas 900.000 (los errores del chip): bien.
- Los 3 «fallos» son parentescos lejanos (9 y 10 meiosis, primos terceros o más) con un tramo o dos de 20-28 cM, **Poco fiables**; el
  coeficiente de parentesco de las 105 parejas no pasa de 0,008. Lo que dice el nivel es justo: no hay parentesco probado y el programa
  no lo da por seguro.
- «Sin parentesco» sale siempre Con dudas, y es lo esperado: el programa avisa de que los parientes lejanos a menudo no comparten nada
  medible.

**GIAB** (HG002 hijo, HG003 padre, HG004 madre):

| Pareja | Como de chip | VCF entero | Chip frente a VCF |
|---|---|---|---|
| HG002-HG003 (hijo y padre) | padre o madre e hijo, Fiable | **la misma persona**, Fiable | padre o madre e hijo, Fiable |
| HG002-HG004 (hijo y madre) | padre o madre e hijo, Fiable | **la misma persona**, Fiable | padre o madre e hijo, Fiable |
| HG003-HG004 (los padres) | sin parentesco, Con dudas | **padre o madre e hijo**, Fiable | **segundo grado**, Fiable |
| Cada uno consigo mismo | — | — | la misma persona, Fiable (3/3) |

Con los ficheros como de chip, todo bien. **Con los VCF enteros, todo mal y Fiable**: el hijo sale «la misma persona» que cada padre
y los dos padres, sin parentesco, salen padre e hijo. Un VCF de un genoma lista solo las posiciones donde la persona no es la
referencia; el programa compara las posiciones leídas en los dos ficheros, que con dos VCF así son solo las que tienen una variante en
las dos personas, y ahí casi nunca hay homocigotos opuestos (IBS0 de 0,0001 en vez del 0,06 de dos personas sin parentesco). Mezclando
un chip y un VCF el error es menor pero sigue (los padres, «segundo grado» Fiable, con un parentesco de 0,117). Ver «Fallos
encontrados».

**Arreglado el 26-nov** (fallo 1): un genoma entero en VCF recibe la referencia en las posiciones que el otro fichero lista y él no,
donde el programa puede darla por hecha (`Genome::absent_is_reference`: variantes a menos de 50 kb a los dos lados).

| Pareja | Chip frente a VCF, antes | Chip frente a VCF, ahora | VCF entero, antes | VCF entero, ahora | VCF recortado a lo común, ahora |
|---|---|---|---|---|---|
| HG002-HG003 (hijo y padre) | padre o madre e hijo, Fiable (0,291) | **padre o madre e hijo**, Fiable (0,246; IBS0 0,0007) | la misma persona, Fiable | hermanos, Fiable (0,232; IBS0 0,0066) | **padre o madre e hijo**, Fiable (0,247; IBS0 0,0000; 3.535 cM) |
| HG002-HG004 (hijo y madre) | padre o madre e hijo, Fiable (0,293) | **padre o madre e hijo**, Fiable (0,248) | la misma persona, Fiable | hermanos, Fiable (0,235; IBS0 0,0067) | **padre o madre e hijo**, Fiable (0,251; 3.535 cM) |
| HG003-HG004 (los padres) | segundo grado, Fiable (0,117) | **sin parentesco**, Con dudas (−0,008) | padre o madre e hijo, Fiable | **sin parentesco**, Con dudas (−0,021) | **sin parentesco**, Con dudas (−0,005) |
| Cada uno consigo mismo | la misma persona, Fiable (3/3) | la misma persona, Fiable (3/3; 0,500) | — | — | — |

(Entre paréntesis, el coeficiente de parentesco; el que toca es 0,25 para padre e hijo y 0 sin parentesco. Ahora se comparan unas
893.000 posiciones con chip y VCF, antes 444.000, y unos 4 millones con dos VCF. Medido otra vez el 28-nov sobre main 5876ce5, con los
ficheros como de chip escritos de nuevo: las mismas relaciones, niveles y coeficientes; con chip y VCF se comparan unas 885.000.)

- Con un chip y un VCF, todo bien. Con dos VCF, el coeficiente es ya el bueno (0,23 en vez de 0,37), pero padre e hijo salen
  **hermanos**: sobran homocigotos opuestos (IBS0 0,0066) y los tramos compartidos se cortan (56 cM en vez de 3.500). **No es del
  programa, es de los VCF de GIAB**: solo listan las variantes dentro de las regiones que GIAB da por seguras en cada persona, y cada
  persona tiene las suyas. De los 29.690 homocigotos opuestos que salen de tomar la referencia (uno homocigoto de la variante y el otro
  sin nada en su VCF) entre HG002 y HG003, **29.310 caen fuera de las regiones de GIAB del que no lista nada** (`tools/accuracy/giab_ibs0_bed.py`):
  ahí su VCF no dice nada porque GIAB no lo da por seguro, no porque sea la referencia.
- Un genoma de una empresa llama en todo lo que se puede leer, y lo que no se puede leer suele ser lo mismo para todo el mundo. Para
  medir así, los tres VCF se han recortado a las regiones que GIAB da por seguras en los tres (2,47 Gb; `tools/accuracy/giab_common_bed.py`):
  **todo bien**, con las cifras de padre e hijo de libro (IBS0 0,0000 y 3.535 cM).
- Con VCF de genoma que no cubran lo mismo en las dos personas (como los de GIAB) el parentesco puede seguir saliendo mal; el informe
  avisa ahora de cuántas posiciones se han tomado como referencia (motivo «se ha tomado la referencia»).

### 1.3 Tramos de homocigosis (ROH)

**1000 Genomes por población** (10 personas sin parientes de cada una, posiciones del chip; total de los tramos, mediana; medido el
28-nov sobre main 5876ce5, con 902.307 posiciones en vez de 911.234; entre paréntesis, lo del 26-nov cuando cambia):

| Población | Total cM (mediana / máx.) | FROH (mediana) | Tramo más largo (mediana / máx., cM) | Estimación distinta de «sin parentesco cercano» |
|---|---|---|---|---|
| STU (Sri Lanka) | **103** (104) / 337 | 2,65 % (2,68) | 19,4 / 44,1 | 8 de 10 (primos hermanos 2, primos hermanos una generación 3, lejano 3) |
| ITU (India, telugu) | 55 / 228 | 1,70 % (1,76) | 5,8 / 49,1 | 4 (primos hermanos, Fiables) |
| PJL (Pakistán) | 44 (45) / 496 | 1,29 % (1,32) | 8,2 / 38,5 | 4 (segundo grado 1, primos hermanos 1, lejano 2) |
| PEL (Perú) | 42 / 197 | 1,18 % (1,27) | 5,5 (8,7) / 25,4 | 2 (3) |
| GIH, FIN, MXL, CDX | 30-36 | 0,7-1,0 % | 3-6 | 0-3 |
| Asia oriental (CHB, CHS, JPT, KHV) | 20-25 | 0,6-0,7 % | 2-2,4 | 0 |
| Europa (GBR, IBS, CEU, TSI) | 11-21 | 0,4-0,8 % | 1,5-4,8 | 0-2 |
| Resto de América (PUR, CLM) | 18-21 | 0,5 % | 3,6-6,1 | 1-2 |
| BEB (Bangladés) | 9 / 114 | 0,39 % (0,49) | 1,4 (1,6) / 25,0 | 1 (2) |
| África (YRI, ESN, GWD, MSL, LWK, ACB, ASW) | **4-18** | 0,2-0,4 % | 1,4-2,8 | 0-2 |

Por continente (mediana): Asia del Sur 38 cM (40), América 24, Asia oriental 22 (23), Europa 19, África 7.

- **El orden es el esperado**: lo más alto en el sur de Asia (Sri Lanka, telugus y Pakistán, donde el matrimonio entre parientes es
  frecuente) y en Perú (ascendencia nativa americana, de poblaciones pequeñas), lo más bajo en África, y Asia oriental y Europa en
  medio. Es lo que se publica de los tramos de homocigosis en poblaciones del mundo (Kirin et al. 2010, *PLoS ONE* 5:e13996, PMID
  21085596, comprobada: los nativos de América, con los tramos más largos; el sur de Asia, más tramos largos por la consanguinidad;
  África, los menos). Pemberton y Szpiech 2018 (*Am. J. Hum. Genet.* 102:658-675, PMID 29551419, PMC5985279, comprobada), con la
  fase 3 de 1000 Genomes, dicen que los dai (CDX) tienen más homocigosis que todas las demás poblaciones de 1000 Genomes; aquí tienen más que el resto de
  Asia oriental (30 cM frente a 20-25), pero quedan por debajo del sur de Asia (38 cM). Dicen también que los
  CHS tienen más que los CHB; aquí casi igual (22 y 21 cM). No se ha encontrado una tabla publicada por población con la que comparar
  las cifras.
- BEB (Bangladés) sale bajo (9 cM), lejos de sus vecinos; con 10 personas no se puede decir si es de la muestra o del programa.
- El nivel: la estimación «sin parentesco cercano» sale Fiable siempre; las de primos hermanos, Fiables cuando hay un tramo de 20 cM o
  más, y las demás Con dudas. No hay verdad persona a persona (1000 Genomes no dice quién tiene padres emparentados).

**PGP: chip frente al genoma de la misma persona** (15 personas, mismas posiciones):

- La estimación («padres sin parentesco cercano», Fiable) es la misma en las 15.
- El total de los tramos cambia 0,2 cM de mediana (de 9 a 32 cM según la persona; como mucho, 20 frente a 15 cM) y el FROH, como mucho
  0,2 puntos (0,83 % frente a 0,63 %).
- De la longitud de los tramos del chip, el 77-100 % (mediana 98 %) cae dentro de tramos del genoma: los errores del chip apenas
  cortan o alargan tramos.

**GIAB: como de chip frente al VCF entero** (3 personas):

| Persona | Como de chip: tramos / total cM / FROH | VCF entero: tramos / total cM / FROH |
|---|---|---|
| HG002 | 21 / 25 / 0,58 % | 4 / 13 / 0,37 % |
| HG003 | 39 / 52 / 1,10 % | 14 / 37 / 0,74 % |
| HG004 | 22 / 23 / 0,52 % | 4 / 15 / 0,41 % |

La estimación es la misma («sin parentesco cercano», Fiable), pero con el VCF entero salen menos tramos y más cortos: el VCF no lista
las posiciones iguales a la referencia, que son las que forman los tramos. El tramo más largo sí coincide (4,7, 6,0-6,1 y 10,0-10,1
cM). Con un genoma en VCF, la consanguinidad sale por debajo; con padres emparentados se podría quedar corta (no medido: no hay un
genoma público así con su VCF).

**Arreglado el 26-nov** (fallo 4): con un genoma entero en VCF, los tramos se buscan en una rejilla de posiciones comunes de 1000
Genomes (la primera con el alelo menos común al 5 % o más en cada tramo de 3.000 bases: unas 858.000, como un chip), con la
referencia donde el VCF no trae nada:

| Persona | Como de chip | VCF entero, antes | VCF entero, ahora | VCF recortado a lo común, ahora |
|---|---|---|---|---|
| HG002 | 21 / 25 / 0,58 % | 4 / 13 / 0,37 % | **27 / 27 / 0,78 %** | 28 / 28 / 0,68 % |
| HG003 | 39 / 52 / 1,10 % (primera medida del 28-nov: 38 / 50 / 1,10 %) | 14 / 37 / 0,74 % | **49 / 58 / 1,30 %** | 51 / 59 / 1,25 % |
| HG004 | 22 / 23 / 0,52 % (primera medida del 28-nov: 23 / 24 / 0,52 %) | 4 / 15 / 0,41 % | **34 / 34 / 0,89 %** | 32 / 32 / 0,82 % |

(Medido otra vez el 28-nov sobre main 5876ce5: los VCF dan lo mismo; los ficheros como de chip, escritos de nuevo con unas 8.900
posiciones menos, mueven 1-2 tramos y 1-2 cM en HG003 y HG004. Medido el 28-nov sobre ab12883, con esas posiciones de vuelta
(fallo 10 de Salud arreglado): otra vez las cifras del 26-nov.)

(Tramos / total cM / FROH.) Ahora sale algo **por encima** del chip (+2 a +11 cM) en vez de la mitad, con la misma estimación
(«sin parentesco cercano», Fiable) y el mismo tramo más largo (4,8, 6,2 y 10,3 cM). Aquí las regiones de GIAB apenas importan. Con una posición cada 5.000 bases (520.000) salía más (HG002, 32 cM): por eso
la rejilla es tan densa como un chip. Lo que queda por encima se debe a que la rejilla solo tiene posiciones comunes y el chip
también raras, casi siempre homocigotas.

### 1.4 Imputación

Lo que deduce el programa desde un chip en los cromosomas 20, 21 y 22 (unas 770.000 posiciones del panel; cada cromosoma se imputa por
separado), frente al genoma completo de la misma persona. Niveles de Extras: Fiable desde el 99 % de probabilidad, Con dudas desde el
95 %, Poco fiable desde el 90 %; por debajo, el programa no guarda la posición («descartada»). Frecuencia: la del alelo menos común en
las 2.504 personas del panel (el panel no tiene nada por debajo del 0,5 %).

**PGP (15 chips reales de 23andMe v3), genotipo deducido igual al del genoma** (medido el 28-nov sobre main 5876ce5, con el genoma
sin VQLOW y la imputación sin huecos entre ventanas: los mismos porcentajes, con unas 10.000 posiciones deducidas más):

| Nivel | 0,5-1 % | 1-5 % | 5-20 % | 20-50 % | Todas |
|---|---|---|---|---|---|
| Fiable (≥ 99 %) | 100 % | 100 % | 99 % | 99 % | **99,5 % (9.611.067/9.661.653)** |
| Con dudas (95-99 %) | 96 % | 95 % | 93 % | 92 % | 94 % (247.059/263.904) |
| Poco fiable (90-95 %) | 92 % | 90 % | 88 % | 86 % | 88 % (96.635/109.687) |
| Descartada (< 90 %) | 75 % | 72 % | 71 % | 66 % | 69 % (204.917/296.714) |

**Solo las deducidas con el alelo alternativo** (lo que se ve en los apartados: la gran mayoría de lo deducido es «igual que la
referencia» y casi siempre acierta):

| Nivel | 0,5-1 % | 1-5 % | 5-20 % | 20-50 % | Todas |
|---|---|---|---|---|---|
| Fiable | 96 % (15.331/16.007) | 97 % | 99 % | 99 % | **99 % (1.560.627/1.579.858)** |
| Con dudas | 78 % | 86 % | 90 % | 92 % | 91 % (94.624/104.202) |
| Poco fiable | 69 % | 77 % | 84 % | 85 % | 84 % (38.832/46.452) |

**GIAB (HG002, HG003 y HG004, ficheros como de chip sin errores de chip)** (28-nov: exactamente las mismas cifras; las posiciones que
ya no tiene el chip del banco no están en el panel y la imputación no las usa): casi lo mismo. Todas las deducidas: Fiable 99,4 %, Con dudas
93 %, Poco fiable 88 %, descartadas 68 %; con el alelo alternativo: Fiable **99 % (305.157/308.285)** (96 % en las de 0,5-1 %), Con dudas
91 %, Poco fiable 85 %.

- **El nivel separa bien**: Fiable acierta 99 de cada 100 veces, Con dudas unas 91-94, Poco fiable unas 84-88, y lo que el programa
  descarta acertaría solo unas 2 de cada 3. Fiable es el 93-94 % de lo deducido.
- **Las variantes poco frecuentes se deducen peor** cuando salen con el alelo alternativo: Con dudas 78 % y Poco fiable 69 % entre las
  de 0,5-1 % (PGP), frente a 92 % y 85 % entre las comunes. El nivel ya las baja, pero el mismo nivel acierta menos en las raras.
- **Lo que se pierde**: del alelo alternativo que lleva el genoma, el programa lo deduce bien (con ≥ 90 %) el 89 % de las veces; en las
  variantes de 0,5-1 %, solo el 59 %, y en las de 1-5 %, el 74 % (el resto sale como referencia o se descarta).
- Los chips reales del PGP y los de GIAB sin errores dan casi lo mismo: los errores del chip apenas cambian la imputación.
- Tiempo: 4-11 s por persona para los tres cromosomas.

## 2. Familia

**1000 Genomes, los 4 tríos** (las hijas HG00733 PUR, HG02024 KHV, NA19240 YRI y NA19675 MXL, con su padre y su madre; los cuatro hijos
de los tríos de 1000 Genomes son mujeres; medido el 28-nov sobre main 5876ce5, con los ficheros nuevos):

| Prueba | Padres confirmados | Nivel | Heterocigotas de la hija separadas | Separadas bien | Incoherentes |
|---|---|---|---|---|---|
| Trío, los tres en 23andMe | 8 de 8 | Fiable (4/4) | 80-83 % | **100 % (893.294/893.294)** (antes 893.687) | 92-212 (0,01-0,02 %) |
| Hija en AncestryDNA, padres en 23andMe | 8 de 8 | Fiable (4/4) | 80-83 % | 100 % (888.187/888.187) | 92-208 |
| Hija en VCF GRCh38, padres en 23andMe | 8 de 8 | Fiable (4/4) | 80-82 % | 100 % (887.114/887.114) | 90-205 |
| Los tres en FamilyTreeDNA | 8 de 8 | Fiable (4/4) | 80-83 % | 100 % | 92-212 |
| Solo el padre / solo la madre | 4 de 4 / 4 de 4 | Fiable | 49-56 % | 100 % (1.121.126/1.121.126) | 37-80 |
| Padre falso (otro hombre de su población) | el falso: **no** (4/4) | **Poco fiable** (4/4) | — | — | 105.514-124.796 |
| Madre falsa | la falsa: **no** (4/4) | **Poco fiable** (4/4) | — | — | 103.618-125.292 |
| Padre y madre cambiados de papel (antes) | 8 de 8 | Fiable | — | todo al revés | igual |
| Padre y madre cambiados de papel (**26-nov**) | 8 de 8 | Fiable, con «estaban cambiados» (4/4) | — | **corregido** (se usan al revés) | igual |
| El padre como «tú» y la hija como su padre (antes) | 4 de 4 | Fiable | — | sin sentido | 47-76 |
| El padre como «tú» y la hija como su padre (**26-nov**) | 4 de 4 | **Poco fiable**, «es de una mujer» (4/4) | — | sin sentido, avisado | 47-76 |

- Con los padres de verdad, **todo lo que separa está bien** (893.687 de 893.687 posiciones heterocigotas con los tres ficheros en
  23andMe) y solo deja sin separar las que no se pueden saber (los dos padres heterocigotos) y unas pocas incoherentes. Las 93-213
  posiciones incoherentes (0,01-0,02 %) son errores de las llamadas de 1000 Genomes (baja cobertura), no del programa; quedan muy por
  debajo del 1 % que baja el nivel.
- Con la hija en otro formato se separan unas 1.300-1.700 posiciones menos (0,6-0,7 %): las que se pierden al pasar de GRCh38 a GRCh37 y
  las A/T y C/G, que el programa no compara entre empresas distintas por la hebra.
- **Un padre o una madre que no lo son se detectan siempre**: el programa dice que el fichero no parece de su padre (o madre) y pone
  todo en Poco fiable.
- **Lo que no puede ver** (antes del 26-nov): con los papeles cambiados (el padre marcado como madre y al revés) todo sale Fiable y con
  los orígenes al revés; con las hijas no hay forma de saberlo con estas posiciones (el X del padre lo filtra el programa). Y si se marca
  como «padre» al hijo, el parentesco es el mismo (padre e hijo se parecen igual en las dos direcciones) y sale Fiable. Depende de que la
  persona ponga bien quién es quién.
- **Arreglado el 26-nov** (fallo 5): el programa mira el sexo de cada fichero (X e Y, `Genome::sex`). Padre y madre cambiados: **4 de 4
  detectados y corregidos** (se usan al revés, con el aviso «estaban cambiados»; el nivel sigue Fiable porque ya están bien). La hija
  marcada como padre del padre: **4 de 4 detectados**, con el aviso «el fichero marcado como padre es de una mujer» y todo Poco fiable.
  Con los padres de verdad nada cambia (893.687 de 893.687 bien). Sigue sin verse un padre y un hijo varones intercambiados en un dúo, o
  una madre y una hija (comparten lo mismo en las dos direcciones y tienen el mismo sexo); con los dos padres, el que no es pariente lo
  delata («no parece tu padre»).
- **De quién viene cada variante de enfermedad** (tríos completos en 23andMe, AncestryDNA y FamilyTreeDNA): 12 de 12 bien (del padre 6,
  Fiables; de la madre 3 y de los dos 3, Con dudas). Con un solo padre, el programa dice que viene de ese padre y lo marca («falta el otro
  padre»); en las dos variantes que tienen los dos padres, eso es medio cierto. **28-nov**: las mismas 12 bien y **12 falsas más**, una
  por trío y formato: GBA1 L444P en dos copias «de los dos padres», Con dudas, que no lleva nadie. Es el hallazgo falso de Salud por el
  rsid de otra posición (`docs/aciertos-salud.md`, «Fallos encontrados», 9), que Familia hereda: los ficheros nuevos del banco ya no tienen
  la posición buena de L444P. Arreglado el mismo día (medido sobre ab12883): otra vez 12 de 12, sin ninguna falsa.
- Lados de la familia y triangulación: no se han podido medir (hace falta un tercer pariente con los padres; ninguna familia de 1000
  Genomes lo tiene).

**GIAB, el trío de HG002** (genomas de referencia):

| Ficheros | Padres confirmados | Nivel | Heterocigotas separadas | Incoherentes |
|---|---|---|---|---|
| Los tres como de chip | sí, sí | Fiable | 80 % (218.377 de 271.716) | **1 de 895.813** |
| Hijo en VCF entero, padres como de chip | sí, sí | Fiable | 80 % (217.027 de 270.064) | 0 |
| Hijo como de chip, padres en VCF entero | sí, sí | Fiable | **42 %** (112.804 de 269.628) | 1 |
| Los tres en VCF entero | **no, no** («la misma persona») | **Poco fiable** | 36 % | 13 |

Con genomas de referencia casi no hay incoherencias (1 de casi 900.000). Con los VCF enteros pasa lo de 1.2: el padre y la madre salen
«la misma persona» que el hijo, el programa no los da por padres y lo baja todo a Poco fiable; con los padres en VCF entero se separa la
mitad, porque las posiciones donde el padre es referencia/referencia no están en su fichero.

**Arreglado el 26-nov** (fallo 1, la referencia donde un genoma en VCF no lista nada):

| Ficheros | Antes: padres / nivel / separadas / incoherentes | Ahora: padres / nivel / separadas / incoherentes |
|---|---|---|
| Los tres como de chip | sí, sí / Fiable / 80 % / 1 | igual |
| Hijo en VCF entero, padres como de chip | sí, sí / Fiable / 80 % (de 446.176 comparadas) / 0 | sí, sí / Fiable / 80 % (de 896.852 comparadas) / 645 |
| Hijo como de chip, padres en VCF entero | sí, sí / Fiable / **42 %** / 1 | sí, sí / Fiable / **81 %** (217.926 de 270.171) / 1.764 |
| Los tres en VCF entero | **no, no** («la misma persona») / Poco fiable / 36 % / 13 | no, no («hermanos») / Poco fiable / 82 % / 69.741 (1,5 %) |
| Los tres en VCF recortado a lo común | — | **sí, sí / Fiable / 83 %** (1.648.747 de 1.991.378) / 1.151 (0,03 %) |

Medido otra vez el 28-nov sobre main 5876ce5 (ficheros como de chip escritos de nuevo): lo mismo en las cinco pruebas; con chip, 80 %
(217.156 de 270.206) y 1 incoherente; hijo en VCF, 80 % (215.850 de 268.605) y 635; padres en VCF, 81 % (216.747 de 268.711) y 1.734;
los tres VCF enteros y los recortados, idénticos. En esa medida salía además, con los tres como de chip, un origen falso de GBA1 L444P
(«de los dos padres», Con dudas; con el hijo como de chip, «sin saber», Poco fiable), por el fallo 9 de Salud. Medido el 28-nov sobre
ab12883, con los fallos 9 y 10 arreglados: con chip, 80 % (218.377 de 271.716) y 1 incoherente, como el 26-nov; hijo en VCF, 80 %
(217.027 de 270.064) y 639; padres en VCF, 81 % (217.926 de 270.171) y 1.751; sin ningún origen de GBA1.

Con los tres VCF de GIAB enteros sigue sin reconocer a los padres por lo de 1.2 (las regiones de GIAB, distintas en cada persona,
dan un 1,5 % de incoherencias); recortados a las regiones comunes, como sería un genoma de una empresa, todo bien. Las incoherencias que
aparecen al mezclar chip y VCF (645 y 1.764, un 0,1-0,2 %) son de lo mismo: posiciones del chip fuera de las regiones de GIAB del VCF,
tomadas como referencia; quedan por debajo del 1 % que baja el nivel.

## 3. Riesgo poligénico

No hay verdad con la que comparar el percentil de una persona. Se mide si el chip da lo mismo que el genoma de la misma persona en las
mismas posiciones (PGP; lo que cambia son los errores del chip) y si los formatos dan lo mismo.

**Chip frente a genoma** (15 personas del PGP, 32 puntuaciones cada una, 480):

| Nivel del chip | Puntuaciones | Diferencia del percentil (mediana) | Máxima | A 5 puntos o menos | A 10 o menos | Mismo nivel |
|---|---|---|---|---|---|---|
| Fiable | 306 | 0,6 puntos | 10,0 | **98 % (299/306)** | 100 % (305/306) | 100 % |
| Con dudas | 24 | 0,5 | 6,1 | 23/24 | 24/24 | 100 % |
| Poco fiable | 150 | 0,2 | 33,6 | 91 % (137/150) | 97 % (146/150) | 100 % |

- La mezcla de continentes con la que se compara cambia como mucho 0,8 puntos.
- Las 7 Fiables que se mueven más de 5 puntos: diabetes tipo 1 (PGS002025, 12 frente a 4) y celiaquía (PGS000040, dos veces 8-10 puntos),
  con muchas variantes del HLA, y triglicéridos, tensión sistólica e inflamación intestinal (5-8 puntos), con cientos de miles de
  variantes. En la de celiaquía, el chip lee 4 variantes más que el genoma (195 de 228) y eso basta para mover el percentil 10 puntos:
  es una puntuación con pocas variantes de mucho peso que sale Fiable.
- **Revisado el 26-nov** (fallo 6): no es por las variantes que faltan. En la celiaquía la puntuación con lo que lee el fichero
  concuerda **1,000** con la entera en 1000 Genomes, en el chip y en el genoma (falte lo que falte, no pesa); lo que cambia son los
  genotipos de la **región HLA**, la más difícil de leer para chips y genomas: en hu034DB1 (72 frente a 62), 21 posiciones del HLA
  con genotipo distinto entre chip y genoma (varias de HLA-DQ, las de la celiaquía) y 535 que el genoma no lee. Ahora cada puntuación
  dice qué parte de su variación sale del HLA (`hla_share`) y, desde la mitad, lo explica y **baja un nivel** como problema de lectura,
  con el aviso de bajada (el nivel de la puntuación es el de lo que dice el PGS Catalog; ver «Niveles»). Lo llevan 5 de las 32: celiaquía (94 %), esclerosis
  múltiple (88 %), diabetes tipo 1 (86 %), psoriasis (73 %) y artritis reumatoide (67 %), entre ellas las 3 Fiables que más se
  movían por el HLA (celiaquía 10 y 8,3 puntos; diabetes tipo 1, 8,1). Las otras 4 Fiables que se mueven más de 5 puntos
  (triglicéridos, tensión sistólica, inflamación intestinal) tienen el HLA por debajo del 10 % y cientos de miles de variantes.
  Con el programa del 26-nov, la tabla queda así (480 de 480 con el mismo nivel en chip y genoma):

  | Nivel del chip | Puntuaciones | Diferencia (mediana) | Máxima | A 5 puntos o menos | A 10 o menos |
  |---|---|---|---|---|---|
  | Fiable | 246 (antes 306) | 0,6 | **8,3** (antes 10,0) | 98 % (242/246) | 100 % |
  | Con dudas | 84 (antes 24) | 0,4 | 10,0 | 95 % (80/84) | 83/84 |
  | Poco fiable | 150 | 0,2 | 33,6 | 91 % (137/150) | 146/150 |

  Las 60 que pasan de Fiable a Con dudas son las 15 de celiaquía, diabetes tipo 1, esclerosis múltiple y psoriasis; la de artritis
  reumatoide ya era Poco fiable.

  **Medido el 28-nov sobre main 5876ce5**, con el PGS Catalog importado otra vez (esquema 2) y el genoma sin las llamadas VQLOW (480 de
  480 con el mismo nivel en chip y genoma):

  | Nivel del chip | Puntuaciones | Diferencia (mediana) | Máxima | A 5 puntos o menos | A 10 o menos |
  |---|---|---|---|---|---|
  | Fiable | 246 | 0,8 | **8,1** | 98 % (241/246) | 100 % (246/246) |
  | Con dudas | 84 | 0,6 | **18,1** | 92 % (77/84) | 95 % (80/84) |
  | Poco fiable | 150 | 0,2 | 33,6 | 87 % (130/150) | 97 % (145/150) |

  El chip da exactamente el mismo percentil que el 26-nov en las 480 puntuaciones, y los mismos niveles que la tabla de arriba: el
  esquema 2 del PGS Catalog no cambia ninguna cifra de estas puntuaciones. Lo que se mueve es el genoma, que ya no lee las llamadas
  VQLOW (en la celiaquía, PGS000040, lee 185-190 de sus variantes y el chip 188-195), y la diferencia con el chip sube en las Con dudas por el HLA (hu76CAA5, 65 frente a 47; hu627574, 64
  frente a 52; hu034DB1, 72 frente a 61), que ya salen Con dudas con el aviso del HLA; en las Poco fiables de pocas variantes, la de
  próstata de hu627574 pasa a 83 frente a 57 y la de LDL de hu1F73AB a 57 frente a 74. Las Fiables, igual que antes (la que más, la
  tensión sistólica de hu72C17A, 35 frente a 27).
- Las Poco fiables que más se mueven son las de pocas variantes (cáncer de próstata, PGS000662, unas 40 leídas: 52 frente a 19; LDL,
  trombosis venosa, Alzheimer, glaucoma), con el aviso «se parece poco a la puntuación entera»: el nivel avisa bien.

**Formatos** (12 personas del banco, 32 puntuaciones, frente a su 23andMe; medido el 28-nov sobre main 5876ce5, con los ficheros
escritos otra vez y el PGS Catalog de esquema 2: las mismas cifras): AncestryDNA, MyHeritage, FamilyTreeDNA, LivingDNA y VCF
GRCh37 dan **exactamente** el mismo percentil y nivel en las 384. El VCF GRCh38 pierde algunas posiciones al volver a GRCh37: mismo
nivel en las 384, 98 % a 5 puntos o menos; las Fiables cambian como mucho 2,8 puntos; la de próstata (Poco fiable, una variante menos)
hasta 13,7.

## 4. Historia

Tampoco hay verdad (son variantes con historia, no un resultado). Las 12 variantes del apartado:

- **Chip frente a genoma** (PGP, 15 personas): leídas por los dos las 180; mismo genotipo, mismas copias y mismo nivel en las **180**
  (medido el 28-nov sobre main 5876ce5, con el genoma sin VQLOW: igual).
- **Formatos**: las 144 (12 personas por 12 variantes) iguales en los seis formatos frente al 23andMe, también en el VCF GRCh38
  (28-nov: igual).

## Formatos de fichero (Extras)

Los 12 ficheros del banco en cada formato frente a su 23andMe (medido el 28-nov sobre main 5876ce5: igual): mismo sexo 12/12 y misma
estimación de los tramos de homocigosis 12/12 en los seis; el total de los tramos, idéntico salvo en VCF GRCh38 (hasta 2,4 cM de diferencia, por las posiciones que se pierden). En
parentesco y Familia, los formatos están dentro de cada tabla (1.2 y 2).

## Niveles (normalizados el 26-nov)

Como en el resto del programa, el nivel sale de la clasificación de la fuente cuando la hay, y lo que mide la lectura del fichero solo
lo baja, con `source_level` y el aviso ámbar «la base lo clasifica como… y aquí baja a…». Donde ninguna base clasifica el resultado
(los métodos propios de Extras y Familia), un criterio común, en `crates/dna-extras/src/level.rs`: el método da el nivel por sus
cortes publicados y las pruebas que lo sostienen (Fiable: lejos de los cortes y con las pruebas de acuerdo; Con dudas: una sola
prueba, cerca de un corte o varias respuestas posibles; Poco fiable: las pruebas no deciden), y la lectura solo baja.

| Resultado | Etiqueta o criterio de la fuente o del método | Nivel | La lectura lo baja con |
|---|---|---|---|
| Riesgo poligénico | PGS Catalog: desarrollada y evaluada en tu ascendencia, con evaluación publicada | Fiable | margen del percentil (en 9 de cada 10 personas de referencia, lo que se aparta el percentil con lo leído del de la puntuación entera) desde 23 puntos (Con dudas) o desde 36 (Poco fiable); variantes en el panel < 80 % / < 50 %; nada leído (Poco fiable); la mitad o más de la variación en el HLA (un nivel) |
| | PGS Catalog: 20 % o más de tu ascendencia en grupos con menos del 10 % de las personas de desarrollo; o sin evaluación publicada; o 80 % o más pero evaluada en ellos | Con dudas | |
| | PGS Catalog: 80 % o más de tu ascendencia sin representar y sin evaluar; o la puntuación es del otro sexo | Poco fiable | |
| Sexo | X e Y de acuerdo (XX sin Y, XY con el Y leído) | Fiable | menos de 2.000 posiciones del X (Con dudas) |
| | solo el X (sin Y en el fichero, o el Y a medio leer); posible XXY o X0 | Con dudas | pocas posiciones del X o del Y (Poco fiable, en los posibles) |
| | ni XX ni XY; señales mezcladas | Poco fiable | |
| Parentesco | grado de KING (misma persona a tercer grado) lejos de los cortes | Fiable | menos de 20.000 posiciones en común (un nivel); sin mapa genético (un nivel, salvo misma persona, padre e hijo y hermanos) |
| | grado de KING a menos de un 11 % de un corte, o padre e hijo / hermanos sin decidir; 5-6 meiosis de ERSA; sin parentesco detectable | Con dudas | |
| | 7 meiosis o más (ERSA) | Poco fiable | |
| Segmento compartido | 12 cM o más (Durand et al. 2014, ISOGG) | Fiable | menos de 500 marcadores informativos (Con dudas) o de 300 (Poco fiable); sin mapa genético (Con dudas) |
| | 7-12 cM | Con dudas | |
| | menos de 7 cM | Poco fiable | |
| Tramo de homocigosis | 5 cM o más | Fiable | menos de 300 marcadores, menos de 50 por Mb, LOD < 10 o sin mapa (Con dudas); menos de 150 marcadores (Poco fiable) |
| | 2-5 cM | Con dudas | |
| | menos de 2 cM | Poco fiable | |
| Estimación de consanguinidad | sin consanguinidad reciente; primos hermanos o más cercano con un tramo de 20 cM o más | Fiable | menos de 100.000 posiciones (Poco fiable); sin mapa genético (Con dudas) |
| | el resto (parientes lejanos y poblaciones pequeñas se parecen) | Con dudas | |
| Tus dos copias separadas (Familia) | separación por los genotipos de los padres | Fiable | más del 1 % de posiciones que no encajan o pocas comparadas (Con dudas); más del 5 % (Poco fiable); padre no confirmado o del sexo que no toca (Poco fiable) |
| Origen de tus variantes (Familia) | vista en el fichero de un padre | Fiable | deducida por imputación (Poco fiable); muy rara y leída por chips, o Poco fiable en Salud (Con dudas); padre no confirmado (Poco fiable) |
| | deducida porque no la tiene el único padre cargado; la tienen los dos | Con dudas | |
| | no la tiene ninguno; no leída en los padres | Poco fiable | |
| Imputación | probabilidad del genotipo deducido ≥ 99 % / ≥ 95 % / ≥ 90 % | Fiable / Con dudas / Poco fiable | — |

Cambios de la revisión de los crates (26-nov por la noche), con el mismo criterio:

| Resultado | Antes | Ahora |
|---|---|---|
| Sexo | dos reglas (la del fichero y la de Extras) | una sola (`dna_core::sex`), por el X; en un VCF de diferencias el Y no cuenta: el X solo, Con dudas, con el aviso «El cromosoma Y no se puede medir» |
| Parentesco | tercer grado de ERSA, Fiable aunque KING no llegue a su corte | Con dudas (al límite), con 5 meiosis como alternativa |
| Origen de tus variantes (Familia) | dos copias con un padre que lleva la variante y el otro leído sin ninguna: «del padre», Fiable | no encaja con la herencia: Poco fiable (aviso «not_mendelian»); con un solo padre cargado: de los dos, Con dudas |
| Portadores de la pareja | ninguno de los padres la lleva: Poco fiable sin decir de dónde | Poco fiable, con `source_level` (el de ClinVar) y el aviso |
| Riesgo poligénico | GWAS «multiascendencia» contado solo como europeo | para las demás ascendencias, desconocido: Con dudas («ancestry_multi»), no Poco fiable |

Con esto cambian dos cosas frente a la mañana: un grado de parentesco cerca de un corte pasa a Con dudas, y las puntuaciones con la
mitad o más en el HLA bajan un nivel. Lo demás da los mismos niveles, con el aviso de bajada cuando es la lectura la que baja.

## Fallos encontrados

Lo encontrado por la mañana, con lo que se ha hecho el 26-nov por la tarde (los siete, con el sí del autor):

1. **Parentesco y Familia con VCF de genoma completo** (error, grave). `dna_extras::kinship::pair` (`crates/dna-extras/src/kinship.rs`)
   compara solo las posiciones leídas en los dos ficheros, y `place::place` (`crates/dna-extras/src/place.rs`) toma del VCF solo lo que
   lista. Un VCF de genoma (GIAB, y los de las empresas de secuenciación) lista solo las variantes: lo que no lista es la referencia
   (el programa ya lo sabe: `Genome::sparse`), pero aquí no se usa. Resultado, con el trío de GIAB: el hijo sale **«la misma persona»**
   que su padre y que su madre, y los dos padres sin parentesco salen **«padre o madre e hijo»**, todo Fiable; un chip con un VCF da a
   los padres «segundo grado» Fiable. En Familia, con los tres VCF el programa no reconoce a los padres (todo Poco fiable) y con los
   padres en VCF solo separa la mitad. Arreglo posible: con un fichero `sparse`, tomar como referencia/referencia las posiciones del
   otro fichero que el VCF no lista (dentro de lo leído, si el VCF trae regiones), o no dar parentesco con un VCF así sin avisar.
   **Arreglado el 26-nov**: `place::place_all` (`crates/dna-extras/src/place.rs`), que usan Extras y Familia, da la referencia a un
   fichero donde `Genome::absent_is_reference` lo permite (gVCF, o genoma entero con variantes a menos de 50 kb a los dos lados; nunca
   chips, exomas ni paneles), en las posiciones que listan los otros ficheros. La base de referencia sale de los propios VCF GRCh37 y de
   1000 Genomes; en un fichero GRCh38 o GRCh36, solo donde 1000 Genomes da esa base como la común (GRCh38 cambió la referencia en
   algunas posiciones de alelo raro), y la posición vuelve al genoma del fichero con la inversa de su cadena (`Liftover::inverse`). El
   informe dice cuántas posiciones se han tomado así (motivo `reference_assumed`). Resultados en 1.2 y 2: con chip y VCF, bien; con
   dos VCF de GIAB enteros sigue saliendo mal por las regiones fiables de GIAB, distintas en cada persona (29.310 de 29.690
   homocigotos opuestos caen fuera de ellas), y bien con los VCF recortados a las regiones comunes.
2. **Padre o madre e hijo con padres emparentados sale «hermanos»** (error). En `relationship` de `crates/dna-extras/src/kinship.rs`,
   con parentesco de primer grado es padre e hijo solo si `ibs0 < 0.002 && full_cm < 300.0`; si no, hermanos. HG03948-HG03673 (STU,
   padre o madre e hijo) tiene IBS0 0,0001 pero 552 cM con las dos copias iguales (lo normal si los padres del hijo son parientes) y sale
   **hermanos Fiable**, sin alternativa. Los hermanos de verdad tienen un IBS0 de 0,011-0,020: un IBS0 casi cero ya basta para
   descartarlos (o, al menos, dar las dos como posibles). En Familia, ese padre saldría «no confirmado» y todo bajaría a Poco fiable.
   **Arreglado el 26-nov**: padre o madre e hijo con IBS0 por debajo de 0,002, hermanos desde 0,005; en medio, los tramos con las dos
   copias iguales y la otra relación como alternativa. HG03948-HG03673: padre o madre e hijo, Fiable, en los cuatro pares de formatos.
3. **Segundo grado justo en el corte** (para revisar). HG01983-HG01936 (PEL), segundo grado según 1000 Genomes, con parentesco 0,082
   (el corte es 0,0884) y 1.252 cM, sale tercer grado Fiable y sin alternativas; los cortes de primer a tercer grado no ofrecen nunca
   la relación vecina.
   **Arreglado el 26-nov**: a menos de un 11 % de un corte de KING (0,15 en log2) se da el grado vecino como alternativa, con el
   motivo «cerca del corte», y el nivel es Con dudas (ver «Niveles»). HG01983-HG01936: tercer grado, Con dudas, alternativa segundo.
4. **Tramos de homocigosis con VCF de genoma completo** (comportamiento, mismo origen que el 1). `roh::detect` solo ve las posiciones que lista
   el fichero: con un VCF de genoma salen menos tramos y más cortos (HG002: 4 tramos y 13 cM frente a 21 y 25 cM con las posiciones del
   chip). La estimación no cambió en estas tres personas, pero la consanguinidad sale por debajo.
   **Arreglado el 26-nov**: con un genoma entero en VCF, los tramos se buscan en una rejilla de posiciones comunes de 1000 Genomes (una
   cada 3.000 bases, unas 858.000), con la referencia donde el VCF no lista nada (`Freqs::grid` y `place::add_reference`; aviso
   `reference_grid` en «Lo que tu fichero puede decir»). HG002: 27 tramos y 27 cM (antes 4 y 13; con el chip, 21 y 25).
5. **Papeles de Familia que no se comprueban** (para revisar). Con el padre y la madre cambiados, o con el hijo marcado como padre, todo
   sale Fiable (`crates/dna-family/src/phase.rs`): el parentesco no dice la dirección. Con un hijo varón el X lo delataría (no medido:
   los cuatro tríos son de hijas); con una hija, el programa filtra las heterocigotas del X del padre y no lo ve. Podría avisar de que
   los papeles los pone la persona.
   **Arreglado el 26-nov**: `phase::check_roles` mira el sexo de los ficheros marcados como padre y madre (`Genome::sex`): los dos al
   revés se usan cambiados, con el aviso; uno solo que no encaja (la hija marcada como padre) avisa y baja todo a Poco fiable, como un
   padre no confirmado. 1000 Genomes: 4 de 4 y 4 de 4. Lo que no se puede ver: padre e hijo varones, o madre e hija, intercambiados en
   un dúo.
6. **Puntuaciones poligénicas Fiables con pocas variantes de mucho peso** (para revisar umbrales). La de celiaquía (PGS000040, unas
   200 variantes, muchas del HLA) se mueve 8-10 puntos de percentil entre el chip y el genoma de la misma persona por 3-4 variantes, y
   sale Fiable; la de diabetes tipo 1, 8 puntos. El nivel mira la concordancia de la puntuación parcial con la entera en 1000 Genomes,
   no cuánto pesa cada variante que falta.
   **Revisado el 26-nov**: no es por las variantes que faltan (la puntuación parcial concuerda 1,000 con la entera), sino por genotipos
   distintos entre chip y genoma en la región HLA. Cada puntuación dice ahora qué parte de su variación sale del HLA (`hla_share`) y,
   desde la mitad, lo explica (`hla_heavy`) y baja un nivel como problema de lectura, con el aviso de bajada: el nivel de la puntuación
   es el de lo que dice el PGS Catalog (ver «Niveles»). Lo llevan celiaquía, esclerosis múltiple, diabetes tipo 1, psoriasis y artritis
   reumatoide. Ver 3.
   **Revisado el 2-dic** (bilirrubina, PGS000697, de las del 1-dic): Fiable y 12,8 puntos entre el chip y el genoma de hu3C0611.
   Los genotipos leídos coinciden; el chip no leyó rs11045819 (SLCO1B1, la tercera de más peso) y el genoma da una copia del alelo
   que la baja. El nivel ya no lo pone la concordancia sino el margen del percentil (`percentile_shift`): en las personas de
   referencia, los puntos que se aparta el percentil con tus variantes del de la entera, en 9 de cada 10. Límites 23 y 36, lo que
   da una puntuación en campana con concordancia 0,9 y 0,75 (simulado con 503 personas: 22,9 y 35,6), así que en las puntuaciones
   normales nada cambia. La bilirrubina da 13,5 con chip: los 12,8 de hu3C0611 son el 1 de cada 10 que más se mueve, y sigue Fiable.
   15 chips del PGP y sus genomas, 50 puntuaciones: calcio (37 puntos) y lipoproteína(a) (42) pasan de Con dudas a Poco fiable;
   PGS002030 (20) de Con dudas a Fiable en 12 de 15; ictus (GIGASTROKE, 24) de Fiable a Con dudas en los 3 de 15 que salían Fiable.
   Mayor diferencia chip-genoma: Fiable 12,8 (bilirrubina), Con dudas 18,1, Poco fiable 33,6.
7. **Sexo con un genoma pasado a chip**: con el Y poco leído (22-28 %) sale «no está claro» Poco fiable (`crates/dna-extras/src/sex.rs`,
   `y_on` pide más del 35 %). No es un error (no da el sexo contrario), pero un hombre con un genoma así no sabe que es hombre.
   **Arreglado el 26-nov**: con el Y a medio leer (15-35 %), 2.000 posiciones del X o más y casi sin heterocigotas, decide el X y sale
   XY Con dudas (como sin Y); también en `Genome::sex`. PGP: 10 de 10 hombres bien, Con dudas; ninguna persona cambia de sexo.
8. En la herramienta de medida (arreglado): `kgfam::truth_phase` miraba la primera letra de un genotipo vacío; la descarga del VCF del X
   por tramos en paralelo trajo un bloque dañado (se comprobó bloque a bloque y se volvió a bajar ese trozo). Y `giab_chip.py` reescribe
   sus dos listas con las muestras que se le dan (se le dieron las tres).

## Lo que no dice

- **La verdad no es perfecta**: la lista de parientes de 1000 Genomes tiene al menos una relación que no se ve en los genotipos
  (NA20344 y NA20334, «hermanos», con un parentesco de 0,007: sin parentesco); las llamadas de 1000 Genomes son de baja cobertura (las
  93-213 incoherencias de cada trío); el sexo del PGP es el declarado.
- Las personas de 1000 Genomes se escriben desde la fase 3 en las posiciones del chip: no tienen errores de chip (salvo los de la fase
  3) ni las variantes que el panel no tiene. Los chips con errores reales son los del PGP, todos de 23andMe v3 y casi todos de origen
  europeo.
- **No se ha podido medir**: un hijo varón en un trío (los cuatro de 1000 Genomes son hijas; GIAB HG002 es varón pero sus ficheros no
  tienen X); los lados de la familia y la triangulación (hace falta un tercer pariente); los tramos de homocigosis de personas con padres
  emparentados de verdad (1000 Genomes no los marca; solo se ve que las poblaciones con más homocigosis salen más altas); la imputación
  de personas de origen no europeo con genoma completo (las 18 son de origen europeo; HG002-HG004, asquenazíes); el Riesgo
  poligénico y la Historia frente a una verdad (no la hay); chips reales de otras empresas (el PGP casi no tiene).
- Imputación solo en los cromosomas 20, 21 y 22 (un 5 % del panel), para no guardar millones de posiciones por persona: el resultado de
  cada cromosoma no depende de los demás, pero los otros cromosomas podrían ir algo mejor o peor.

## Cambios frente a la medida anterior (28-nov, main 5876ce5)

Rehecho todo lo pendiente tras los arreglos de las herramientas del 26-nov por la noche: `prepare`, `kgfam build` y sus cuatro medidas,
`giab_chip.py` y las medidas de GIAB, `pgp_wgs_at_chip.py` (sin VQLOW) y las del PGP, la imputación y los formatos, con el PGS
Catalog importado otra vez (esquema 2). Las personas elegidas son las mismas. Los ficheros del banco tienen 8.927 posiciones del chip
menos (las de genotipo desconocido; ver `docs/aciertos-origen.md`, «Cambios frente a la medida anterior»).

- **Sexo**: igual en las 2.535 de 1000 Genomes, los 120 chips y los 15 genomas del PGP (Fiable 2.531 de 2.531; 112 de 113).
- **Parentesco**: la misma relación y el mismo nivel en las 468 parejas de 1000 Genomes (las cifras se mueven en el tercer decimal), en
  las 120 del PGP y en las 15 de GIAB.
- **Tramos de homocigosis**: casi igual (STU 103 cM en vez de 104; PEL y BEB, una persona menos con una estimación distinta de «sin
  parentesco cercano»; Asia del Sur 38 cM en vez de 40); en los ficheros como de chip de GIAB, 1-2 cM. Las estimaciones del PGP y de
  GIAB, iguales.
- **Imputación**: los mismos porcentajes por nivel (Fiable 99,5 %; con el alelo alternativo, 99 %); unas 10.000 posiciones deducidas más
  en el PGP por el arreglo de las ventanas del 26-nov; GIAB, idéntico.
- **Familia**: todo lo separado sigue bien (893.294 de 893.294) y los papeles, padres falsos e hija como padre se detectan igual. **Peor**:
  12 orígenes de variante falsos (GBA1 L444P «de los dos padres», Con dudas), por el fallo de Salud del rsid de otra posición
  (`docs/aciertos-salud.md`, «Fallos encontrados», 9); los ficheros nuevos ya no tienen la posición buena de L444P y el programa toma la
  de 23andMe en el pseudogén. Arreglado el mismo día (abajo).
- **Riesgo poligénico**: con el chip, el mismo percentil y el mismo nivel en las 480 puntuaciones del PGP y en las 384 de los formatos:
  el esquema 2 no cambia ninguna cifra. Frente al genoma, ahora sin las llamadas VQLOW, las Con dudas se separan más (máximo 18,1 puntos en
  vez de 10,0; 92 % a 5 puntos o menos en vez de 95 %), por el HLA de la celiaquía, que ya llevan el aviso; las Fiables, máximo 8,1.
- **Historia**: igual (180 de 180; 144 de 144 por formato).
- «Riesgo poligénico frente a la encuesta» no existe en esta página: el PGP no pregunta nada que sirva de verdad para estas
  puntuaciones; lo medido es chip frente a genoma y formatos.

No se ha encontrado ningún fallo nuevo propio de Extras, Familia o Riesgo poligénico; el GBA1 falso de Familia viene de Salud.

### Tras arreglar los fallos 9 y 10 de Salud (28-nov, ab12883)

Familia busca ahora las variantes en los ficheros de los padres con la misma regla que Salud (una línea con el rsid solo vale en la
posición de ClinVar), y `kgfam build` toma las posiciones del chip de su fuente. Antes → ahora:

- **`kgfam build`**: 902.307 → 911.234 posiciones autosómicas del chip; las 8.927 de más van sin lectura en todas las personas (fuera
  del panel y con frecuencias que no dicen el genotipo: no hay verdad); las del panel, las mismas.
- **Familia** (los 40 casos de los 4 tríos): orígenes de variante 79 → 39; se van los 40 de GBA1 L444P (los 12 de los tríos con los
  padres de verdad, «de los dos padres» Con dudas, y los de los casos con un solo padre o con padres falsos); los 39 que quedan,
  iguales. Lo separado (4.683.015 de 4.683.015 heterocigotas comprobadas en los 40 casos), los papeles, los padres falsos y la hija
  como padre, iguales casilla a casilla.
- **Trío de GIAB**: se van los dos orígenes de GBA1; los tres como de chip separan 218.377 de 271.716 (primera medida del 28-nov,
  217.156 de 270.206), como el 26-nov.
- **Parejas de GIAB**: la misma relación y el mismo nivel en las 15; el coeficiente cambia en el cuarto decimal.
- **Extras de GIAB como de chip**: tramos de homocigosis de HG003, 52 cM (primera medida, 50), y de HG004, 23 (24), como el 26-nov;
  HG002, 25; las mismas estimaciones; sexo y novedades de ClinVar, iguales.
- No se han repetido sexo, parentesco y tramos de homocigosis de 1000 Genomes (las posiciones que vuelven no tienen lectura en sus
  ficheros), ni Extras, Riesgo poligénico e Historia del PGP y de los formatos, ni la imputación (lo que cambia en ellos con el arreglo 1
  son las novedades de ClinVar, que no se miden aquí).

## Tiempo y descargas

Algo menos de 1 hora y 45 minutos de reloj en el mismo equipo, con varias medidas a la vez:

- Descargas (en `testdata/public/testbench/`, fuera del git): los VCF de las 31 personas emparentadas de 1000 Genomes (1,2 GB, 7 min con 6
  conexiones); el VCF del X de la fase 3 (1,9 GB, en `kg/`: al vuelo daba 0,56 MB/s, unos 55 min; por 24 tramos en paralelo, 5 min, y un
  bloque que llegó dañado se volvió a bajar); HG003 y HG004 de GIAB (340 MB, 10 min). Se puede borrar el X entero después de `kgfam
  build` (la caché, `accuracy/kgfam`, ocupa 0,7 GB y ya lleva lo necesario).
- `kgfam build`: 8 min (el X de disco, 27 s; los autosomas de 323 personas, 7 min).
- Sexo de 1000 Genomes: 3 min (4.059 lecturas de X e Y). Parentesco: 25 min (468 comparaciones, unos 3 s cada una, con las dos
  personas escritas y leídas en memoria). Tramos de homocigosis: 31 min (323 personas, 6 s cada una: el apartado Extras entero).
  Familia: 8 min (40 casos, 10-18 s cada uno).
- PGP y formatos por Extras, Riesgo poligénico e Historia: 25 s por fichero (Riesgo poligénico 15 s, Extras 5,5 s, Historia 1,4 s); los
  30 del PGP, 13 min, y los 84 de los formatos, 35 min. Sexo de los 120 chips del PGP: 14 min (4 s cada uno, con otras medidas a la
  vez).
- Parentesco del PGP: 8 min (120 parejas, 3,4 s cada una); GIAB: Extras 1,5 min, parejas 2,5 min, tríos 2 min (10 s con los ficheros
  como de chip y 40 s con los tres VCF enteros).
- Imputación: 18 chips en unos 7 min (4-11 s la imputación de los tres cromosomas; el resto, leer el fichero y escribir 720.000
  posiciones); la comparación con los genomas, 4 min (6 a la vez).
- Las tablas, segundos.
- **28-nov** (una medida tras otra, `CARGO_BUILD_JOBS=2`): 2 horas y 6 minutos, más 18 min de bajar (323 MB) e importar el PGS Catalog
  en `bases-propias/`. `kgfam build` 2 min (el X, de la caché); sexo 2 min; Familia 6 min; parentesco 22 min; tramos de homocigosis 28
  min; Extras, parejas y tríos de GIAB y parejas del PGP, 11 min; PGP por Extras, Riesgo poligénico e Historia y sexo de los 120 chips,
  18 min; imputación y su comparación (`--jobs 2`), 14 min; formatos, 36 min (15-18 s por fichero).
- **28-nov, tras arreglar los fallos 9 y 10 de Salud** (una tras otra): `kgfam build` 2,5 min; Familia 6,5 min; trío, parejas y
  Extras de GIAB, 5 min, y sus casos con los VCF recortados, 1 min.
- **26-nov por la tarde**: recortar los VCF de GIAB, 4 min; parejas de GIAB, 3 min (unos 20 s cada una con dos VCF: se comparan 4
  millones de posiciones); tríos de GIAB, 1,5 min; Extras de GIAB, 12-14 s por VCF (la rejilla de 1000 Genomes se lee entera);
  Familia de 1000 Genomes, 8 min; PGP por Extras y Riesgo poligénico, 8 min; parentesco de 1000 Genomes, 25 min; sexo de los 120
  chips, 8 min.

## Cómo repetirlo

Todo en solo lectura sobre las bases instaladas (vista propia del banco en `testdata/public/testbench/store-view`), sin escribir en la
carpeta de datos del programa ni en `D:\dna-bbdd`. Con `DNA_TESTBENCH_DIR` apuntando a la carpeta del banco del checkout principal
(`%B%`) y lo de la parte 2 ya hecho (descargas del PGP, `pgp/wgs_at_chip`, `accuracy/formats_list.tsv`):

```text
set DNA_TESTBENCH_DIR=<repo>\testdata\public\testbench
set B=%DNA_TESTBENCH_DIR%
set CARGO_PROFILE_RELEASE_LTO=false
set CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build -p dna-testbench --release
rem 1000 Genomes: baja los VCF de las 31 emparentadas (1,2 GB) y lee el X entero de la fase 3 (1,9 GB; de kg\ si ya
rem está, si no al vuelo); escribe la caché en accuracy\kgfam (0,7 GB)
dna-testbench accuracy kgfam build --per-pop 10
dna-testbench accuracy kgfam sex
dna-testbench accuracy kgfam kinship
dna-testbench accuracy kgfam roh
dna-testbench accuracy kgfam family
rem GIAB: HG003 y HG004 v4.2.1 GRCh37 (VCF y regiones) en %B%\giab; ficheros como de chip (con las posiciones del chip de
rem bench-chip-sites) y listas
dna-testbench accuracy bench-chip-sites
python -I tools/accuracy/giab_chip.py %B% HG002 HG003 HG004
python -I tools/accuracy/listas_extras.py %B%
dna-testbench accuracy files --list %B%\accuracy\listas3\giab_ext.tsv --out giab_ext --sections extras
dna-testbench accuracy pairs --list %B%\accuracy\listas3\pgp_kin.tsv --out pgp_kin
dna-testbench accuracy pairs --list %B%\accuracy\listas3\giab_kin.tsv --out giab_kin
dna-testbench accuracy trio --list %B%\accuracy\listas3\giab_trio.tsv --out giab_trio
rem PGP y formatos por Extras, Riesgo poligénico e Historia; sexo de los 120 chips
dna-testbench accuracy files --list %B%\pgp\pairs.tsv --out pgp_chip_ehp --sections extras,polygenic,history
dna-testbench accuracy files --list %B%\pgp\wgs_at_chip.tsv --out pgp_wgs_ehp --sections extras,polygenic,history
dna-testbench accuracy files --list %B%\accuracy\formats_list.tsv --out formats_ehp --sections extras,polygenic,history
dna-testbench accuracy files --list %B%\pgp\traits.tsv --out pgp_traits_ext --sections extras
rem Imputación (cromosomas 20-22) y su comparación con el genoma
dna-testbench accuracy impute --list %B%\accuracy\listas3\impute.tsv --out impute
python -I tools/accuracy/impute_compare.py %B% impute %B%\accuracy\listas3\impute_truth.tsv --jobs 6
rem Tablas: accuracy/resumen_extras.md
python -I tools/accuracy/resumen_extras.py %B%
```

Lo repetido el 26-nov por la tarde, con el programa ya arreglado (unos 50 minutos; antes, copiar `kgfam_kinship.jsonl` y
`kgfam_family.jsonl` a `*.antes-26nov.jsonl`):

```text
rem GIAB: VCF recortados a las regiones fiables de los tres (2,47 Gb) y homocigotos opuestos fuera de ellas
python -I tools/accuracy/giab_common_bed.py %B%\giab HG002 HG003 HG004
python -I tools/accuracy/giab_ibs0_bed.py %B%\giab HG002 HG003
rem listas3\giab_kin_comun.tsv, giab_trio_comun.tsv y giab_ext_comun.tsv: las de GIAB con *_comun.vcf.gz (solo VCF)
dna-testbench accuracy pairs --list %B%\accuracy\listas3\giab_kin.tsv --out giab_kin_26nov
dna-testbench accuracy pairs --list %B%\accuracy\listas3\giab_kin_comun.tsv --out giab_kin_26nov
dna-testbench accuracy trio --list %B%\accuracy\listas3\giab_trio.tsv --out giab_trio_26nov
dna-testbench accuracy trio --list %B%\accuracy\listas3\giab_trio_comun.tsv --out giab_trio_26nov
dna-testbench accuracy files --list %B%\accuracy\listas3\giab_ext.tsv --out giab_ext_26nov --sections extras
dna-testbench accuracy files --list %B%\accuracy\listas3\giab_ext_comun.tsv --out giab_ext_26nov --sections extras
dna-testbench accuracy kgfam family --fresh
dna-testbench accuracy kgfam kinship --fresh
dna-testbench accuracy files --list %B%\pgp\wgs_at_chip.tsv --out pgp_wgs_ep_26nov --sections extras,polygenic
dna-testbench accuracy files --list %B%\pgp\pairs.tsv --out pgp_chip_ep_26nov --sections extras,polygenic
dna-testbench accuracy files --list %B%\pgp\traits.tsv --out pgp_traits_ext_26nov --sections extras
```

Las cifras del 26-nov por la tarde se han sacado de esos ficheros a mano (unas líneas de Python); `resumen_extras.py` lee los
`kgfam_*.jsonl` (ya los nuevos) y, de GIAB y del PGP, los de la mañana.

La medida del 28-nov, en el banco principal (lo de antes, en `accuracy/antes-28nov/`), con las mismas órdenes y `--fresh` en las de
`kgfam`, `pairs` y `trio`. El PGS Catalog con el esquema 2 se importó aparte para el banco, sin tocar la carpeta del programa:
`cargo run --release -p dna-db --example fetch_bases -- %B%\bases-propias pgs_catalog` (323 MB); la vista de bases del banco
(`paths::store_view`) toma de `bases-propias/` lo que haya allí. El VCF entero del X no hace falta mientras esté
`accuracy\kgfam\chrX.chip.tsv.gz`. `resumen_extras.py` se pasa con `python -I -X utf8` (sin él, en la consola de Windows falla al
escribir «≥»).

La medida tras arreglar los fallos 9 y 10 de Salud (ab12883), en el mismo banco (lo de antes, en `accuracy/antes-arreglo-gba1/`; el
registro, en `accuracy/arreglo-gba1-28nov.log`): `kgfam build` y `kgfam family --fresh`, `giab_chip.py` con HG001 a HG004, y `trio`,
`pairs` y `files --sections extras` de GIAB con `--fresh`. Hasta aa1bf3f, con `--fresh`, `trio` y `pairs` reescribían su fichero solo
con los casos de la lista y había que pasar después sin `--fresh` `giab_trio_comun.tsv` y `giab_kin_comun.tsv` para que volvieran los
casos recortados; desde aa1bf3f, `--fresh` rehace los casos de la lista y deja los demás del fichero como estaban.

Tras los arreglos de la tarde del 28-nov (rama `worktree-agent-a38e70977ed57610b`, **medido el 28-nov sobre e7f5b52**; lo de antes,
en `accuracy/antes-arreglo-rsid/`; el registro, en `accuracy/arreglo-rsid-28nov.log`): `trio` con `giab_trio.tsv` y `pairs` con
`giab_kin.tsv`, los dos con `--fresh`. Salen iguales, caso a caso, y los casos «comun» (de `giab_trio_comun.tsv` y
`giab_kin_comun.tsv`) siguen en los ficheros. Lo demás de esta página no lee la mitocondria ni busca marcadores por su rsid fuera de
`findings::file_lines` (que no cambia), y no se ha repetido.

Con el arreglo del fallo 12 de `docs/aciertos-salud.md` (rama `worktree-agent-aeb1e2463a0038a0c`, fc6b9d4: la mitocondria ya no se
lleva de un ensamblaje a otro con las cadenas de UCSC) cambia en esta página solo la mitocondria del genoma imputado de un fichero en
GRCh38 o en build 36, que ahora queda en la rCRS. Nada de lo que se mide aquí la lee (Familia y el parentesco dejan fuera la
mitocondria, la imputación se mide en los autosomas): no se ha repetido.

Con el arreglo de los fallos 13 y 14 de `docs/aciertos-salud.md` (rama `worktree-agent-a8ed27a4ca869b932`, b4a4aed y 81183e8: la
numeración de la mitocondria es de cada fichero, también el `chrM` de hg19 en GRCh37, y el genoma del PGP escribe la referencia de la
mitocondria) cambia en esta página solo la mitocondria del genoma imputado de un fichero en GRCh37 con el `chrM` de hg19, que ahora
pasa también a la rCRS. Por lo mismo de arriba, no se ha repetido (comprobado el 28-nov sobre 81183e8 con los formatos, los 15 chips
del PGP y los 120 de Fármacos: lo que no es la mitocondria sale igual).

Cada orden salta lo ya hecho (`--fresh` lo rehace). El código está en
`crates/dna-testbench/src/accuracy/kgfam.rs`, `filefam.rs` e `impute.rs` y en `tools/accuracy/` (`impute_compare.py`,
`listas_extras.py`, `resumen_extras.py`).
