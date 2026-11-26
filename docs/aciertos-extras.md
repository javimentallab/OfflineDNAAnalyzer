# Cuántas veces aciertan Extras, Familia, Riesgo poligénico e Historia

Medida del 26-nov-2026 (bases instaladas del 16 al 25-nov: panel de imputación y tabla de 1000 Genomes del 16-nov, mapa genético del
17-nov, PGS Catalog del 24-nov) de **Extras** (sexo, parentesco, tramos de homocigosis e imputación), **Familia**, **Riesgo
poligénico** e **Historia**, con personas públicas de las que se conoce la verdad: las familias que publica 1000 Genomes (tríos, padres
e hijos, hermanos y parientes de segundo grado), el Personal Genome Project de Harvard (PGP: la misma persona con un chip de 23andMe y
un genoma completo de Complete Genomics, y su sexo declarado) y Genome in a Bottle (GIAB: el trío de HG002, con su padre HG003 y su madre
HG004). Es la parte 3 de 3; las otras son `docs/aciertos-origen.md` y `docs/aciertos-salud.md`.

Se mide, no se cambia nada del análisis: los ficheros se leen con el lector del programa y pasan por las mismas funciones de cada
apartado (`dna_extras::analyse` y `compare`, `dna_family::analyse`, `dna_impute::impute`, `run::section`). Las tablas completas, con los
recuentos, se rehacen con el resumen del final («Cómo repetirlo»); los resultados crudos (una línea JSON por caso o un informe por
fichero) están en `testdata/public/testbench/accuracy/` (fuera del git).

## Resumen: cuando sale Fiable, acierta…

- **Sexo**: Fiable acierta **siempre** (2.531 de 2.531 personas de 1000 Genomes; 112 de 113 chips reales del PGP, y el que no, una
  persona que declara mujer y tiene un patrón XY también en su genoma). Nunca da el sexo contrario: lo que no ve claro lo deja «no está
  claro» Poco fiable (4 mujeres de 1000 Genomes con el X casi sin heterocigotas, con el aviso de «posible X0» o «señales mezcladas»).
  FamilyTreeDNA (sin Y) y las mujeres en VCF salen bien pero Con dudas.
- **Parentesco** (1000 Genomes, relaciones publicadas):
  - padre o madre e hijo **Fiable: 14 de 15**; hermanos Fiable: 9 de 9; segundo grado Fiable: 8 de 9;
  - los fallos: un padre o madre e hijo de Sri Lanka sale **hermanos Fiable** (padres emparentados: un error de la regla, ver «Fallos
    encontrados»); un segundo grado, justo en el corte, sale tercer grado Fiable; una «hermana» de la lista no se parece a sus hermanas
    (error de la lista, con probabilidad);
  - **no emparentados**: nunca sale un parentesco cercano; 9 de 52 parejas de la misma población salen «primos lejanos» (7-10 meiosis),
    todas **Poco fiables**; de otra población, nunca;
  - la misma persona con chip y genoma (PGP): 15 de 15 Fiables; chips de personas distintas: 102 de 105 sin parentesco, y las otras 3,
    primos lejanos Poco fiables;
  - **con VCF de genoma completo, todo mal y Fiable**: en el trío de GIAB el hijo sale «la misma persona» que sus padres y los padres
    salen «padre e hijo» (fallo grave, ver «Fallos encontrados»).
- **Tramos de homocigosis**: chip y genoma de la misma persona dan la misma estimación (15 de 15) y casi los mismos tramos; por
  poblaciones, el orden es el esperado (sur de Asia y Perú arriba, África abajo). Con un VCF de genoma salen menos tramos.
- **Imputación** (chip frente al genoma de la misma persona, cromosomas 20-22): lo deducido **Fiable acierta el 99,5 %**, y las
  deducidas con el alelo alternativo, el 99 %; Con dudas, 91-94 %; Poco fiable, 84-88 %; lo que el programa descarta acertaría el
  61-69 %. En las variantes de 0,5-1 % se deduce bien el alternativo solo el 59 % de las veces.
- **Familia** (4 tríos de 1000 Genomes y el de GIAB): con los padres de verdad, **todo lo separado es correcto** (893.687 de 893.687
  posiciones heterocigotas), Fiable, en los cuatro formatos; el origen de las variantes de enfermedad, 12 de 12. Un padre o una madre
  falsos se detectan siempre (Poco fiable). No se detecta un padre y una madre cambiados de papel, ni el hijo marcado como padre.
- **Riesgo poligénico** (sin verdad): chip frente a genoma, el percentil de las puntuaciones Fiables cambia 0,6 puntos de mediana (98
  de cada 100 a 5 puntos o menos; como mucho 10, en celiaquía y diabetes tipo 1); el nivel es el mismo siempre.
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
de 1000 Genomes, por nivel:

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
- Con los ficheros del banco (`prepare`, 1.116 posiciones del X) el sexo sale bien en los 12, pero siempre Con dudas (hacen falta 2.000
  posiciones del X para Fiable): eso es del banco, no del programa.

**PGP, chips reales de 23andMe** (120 personas; 113 con sexo declarado):

| Fiable | Con dudas | Poco fiable | Sin sexo | Todos |
|---|---|---|---|---|
| **99 % (112/113)** | — | — | 0 | 99 % (112/113) |

El único distinto, hu868880, declara «mujer» en su ficha y en su encuesta; su chip y su genoma completo dan un X sin heterocigotas y un
Y leído (63 % de las posiciones del Y en el chip): el patrón XY. El programa mide el sexo cromosómico, no el declarado; no es un fallo
del programa.

**PGP, el genoma en las posiciones del chip** (15): 5 de 15 bien (Fiables) y 10 «no está claro» Poco fiable. El genoma de Complete
Genomics solo lee el 22-28 % de las posiciones del Y del chip, y la regla pide más del 35 % para un hombre (está hecha para chips, que
leen casi todas). Un genoma completo pasado a formato de chip con el Y poco leído sale así; no da el sexo contrario.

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

**PGP** (chips reales de 23andMe v3):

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

### 1.3 Tramos de homocigosis (ROH)

**1000 Genomes por población** (10 personas sin parientes de cada una, posiciones del chip; total de los tramos, mediana):

| Población | Total cM (mediana / máx.) | FROH (mediana) | Tramo más largo (mediana / máx., cM) | Estimación distinta de «sin parentesco cercano» |
|---|---|---|---|---|
| STU (Sri Lanka) | **104** / 337 | 2,68 % | 19,4 / 44,1 | 8 de 10 (primos hermanos 2, primos hermanos una generación 3, lejano 3) |
| ITU (India, telugu) | 55 / 228 | 1,76 % | 5,8 / 49,1 | 4 (primos hermanos, Fiables) |
| PJL (Pakistán) | 45 / 496 | 1,32 % | 8,2 / 38,5 | 4 (segundo grado 1, primos hermanos 1, lejano 2) |
| PEL (Perú) | 42 / 197 | 1,27 % | 8,7 / 25,4 | 3 |
| GIH, FIN, MXL, CDX | 31-36 | 0,8-1,0 % | 3-7 | 0-3 |
| Asia oriental (CHB, CHS, JPT, KHV) | 20-25 | 0,6-0,8 % | 2-2,4 | 0 |
| Europa (GBR, IBS, CEU, TSI) | 11-21 | 0,4-0,8 % | 1,5-4,8 | 0-2 |
| Resto de América (PUR, CLM) | 18-21 | 0,5 % | 3,6-6,1 | 1-2 |
| BEB (Bangladés) | 9 / 114 | 0,49 % | 1,6 / 25,0 | 2 |
| África (YRI, ESN, GWD, MSL, LWK, ACB, ASW) | **4-18** | 0,2-0,5 % | 1,4-2,8 | 0-2 |

Por continente (mediana): Asia del Sur 40 cM, América 24, Asia oriental 23, Europa 19, África 7.

- **El orden es el esperado**: lo más alto en el sur de Asia (Sri Lanka, telugus y Pakistán, donde el matrimonio entre parientes es
  frecuente) y en Perú (ascendencia nativa americana, de poblaciones pequeñas), lo más bajo en África, y Asia oriental y Europa en
  medio. Es lo que se publica de los tramos de homocigosis en poblaciones del mundo (Kirin et al. 2010, *PLoS ONE* 5:e13996: los nativos
  de América, con los tramos más largos; el sur de Asia, más tramos largos por la consanguinidad; África, los menos; de una búsqueda y
  de memoria, sin comprobar sus tablas aquí). Pemberton y Szpiech 2018 (PMC5985279; la revista, *Hum. Hered.*, de memoria), con la
  fase 3 de 1000 Genomes, dicen que los dai (CDX) tienen más homocigosis que el resto de Asia oriental: aquí también (31 cM frente a 20-25). Dicen también que los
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

### 1.4 Imputación

Lo que deduce el programa desde un chip en los cromosomas 20, 21 y 22 (unas 770.000 posiciones del panel; cada cromosoma se imputa por
separado), frente al genoma completo de la misma persona. Niveles de Extras: Fiable desde el 99 % de probabilidad, Con dudas desde el
95 %, Poco fiable desde el 90 %; por debajo, el programa no guarda la posición («descartada»). Frecuencia: la del alelo menos común en
las 2.504 personas del panel (el panel no tiene nada por debajo del 0,5 %).

**PGP (15 chips reales de 23andMe v3), genotipo deducido igual al del genoma:**

| Nivel | 0,5-1 % | 1-5 % | 5-20 % | 20-50 % | Todas |
|---|---|---|---|---|---|
| Fiable (≥ 99 %) | 100 % | 100 % | 99 % | 99 % | **99,5 % (9.601.149/9.651.683)** |
| Con dudas (95-99 %) | 96 % | 95 % | 93 % | 92 % | 94 % (246.789/263.628) |
| Poco fiable (90-95 %) | 92 % | 90 % | 88 % | 86 % | 88 % (96.522/109.554) |
| Descartada (< 90 %) | 75 % | 72 % | 71 % | 66 % | 69 % (204.630/296.291) |

**Solo las deducidas con el alelo alternativo** (lo que se ve en los apartados: la gran mayoría de lo deducido es «igual que la
referencia» y casi siempre acierta):

| Nivel | 0,5-1 % | 1-5 % | 5-20 % | 20-50 % | Todas |
|---|---|---|---|---|---|
| Fiable | 96 % (15.297/15.972) | 97 % | 99 % | 99 % | **99 % (1.559.113/1.578.328)** |
| Con dudas | 78 % | 86 % | 90 % | 92 % | 91 % (94.533/104.105) |
| Poco fiable | 69 % | 77 % | 84 % | 85 % | 84 % (38.791/46.397) |

**GIAB (HG002, HG003 y HG004, ficheros como de chip sin errores de chip)**: casi lo mismo. Todas las deducidas: Fiable 99,4 %, Con dudas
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
de los tríos de 1000 Genomes son mujeres):

| Prueba | Padres confirmados | Nivel | Heterocigotas de la hija separadas | Separadas bien | Incoherentes |
|---|---|---|---|---|---|
| Trío, los tres en 23andMe | 8 de 8 | Fiable (4/4) | 80-83 % | **100 % (893.687/893.687)** | 93-213 (0,01-0,02 %) |
| Hija en AncestryDNA, padres en 23andMe | 8 de 8 | Fiable (4/4) | 80-83 % | 100 % (888.559/888.559) | igual |
| Hija en VCF GRCh38, padres en 23andMe | 8 de 8 | Fiable (4/4) | 80-82 % | 100 % (887.486/887.486) | igual |
| Los tres en FamilyTreeDNA | 8 de 8 | Fiable (4/4) | 80-83 % | 100 % | igual |
| Solo el padre / solo la madre | 4 de 4 / 4 de 4 | Fiable | 49-56 % | 100 % (1.121.620/1.121.620) | 38-80 |
| Padre falso (otro hombre de su población) | el falso: **no** (4/4) | **Poco fiable** (4/4) | — | — | 105.558-124.843 |
| Madre falsa | la falsa: **no** (4/4) | **Poco fiable** (4/4) | — | — | 103.645-125.335 |
| Padre y madre cambiados de papel | 8 de 8 | Fiable | — | todo al revés | igual |
| El padre como «tú» y la hija como su padre | 4 de 4 | Fiable | — | sin sentido | 47-76 |

- Con los padres de verdad, **todo lo que separa está bien** (893.687 de 893.687 posiciones heterocigotas con los tres ficheros en
  23andMe) y solo deja sin separar las que no se pueden saber (los dos padres heterocigotos) y unas pocas incoherentes. Las 93-213
  posiciones incoherentes (0,01-0,02 %) son errores de las llamadas de 1000 Genomes (baja cobertura), no del programa; quedan muy por
  debajo del 1 % que baja el nivel.
- Con la hija en otro formato se separan unas 1.300-1.700 posiciones menos (0,6-0,7 %): las que se pierden al pasar de GRCh38 a GRCh37 y
  las A/T y C/G, que el programa no compara entre empresas distintas por la hebra.
- **Un padre o una madre que no lo son se detectan siempre**: el programa dice que el fichero no parece de su padre (o madre) y pone
  todo en Poco fiable.
- **Lo que no puede ver**: con los papeles cambiados (el padre marcado como madre y al revés) todo sale Fiable y con los orígenes al
  revés; con las hijas no hay forma de saberlo con estas posiciones (el X del padre lo filtra el programa). Y si se marca como «padre» al
  hijo, el parentesco es el mismo (padre e hijo se parecen igual en las dos direcciones) y sale Fiable. Depende de que la persona ponga
  bien quién es quién.
- **De quién viene cada variante de enfermedad** (tríos completos en 23andMe, AncestryDNA y FamilyTreeDNA): 12 de 12 bien (del padre 6,
  Fiables; de la madre 3 y de los dos 3, Con dudas). Con un solo padre, el programa dice que viene de ese padre y lo marca («falta el otro
  padre»); en las dos variantes que tienen los dos padres, eso es medio cierto.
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
- Las Poco fiables que más se mueven son las de pocas variantes (cáncer de próstata, PGS000662, unas 40 leídas: 52 frente a 19; LDL,
  trombosis venosa, Alzheimer, glaucoma), con el aviso «se parece poco a la puntuación entera»: el nivel avisa bien.

**Formatos** (12 personas del banco, 32 puntuaciones, frente a su 23andMe): AncestryDNA, MyHeritage, FamilyTreeDNA, LivingDNA y VCF
GRCh37 dan **exactamente** el mismo percentil y nivel en las 384. El VCF GRCh38 pierde algunas posiciones al volver a GRCh37: mismo
nivel en las 384, 98 % a 5 puntos o menos; las Fiables cambian como mucho 2,8 puntos; la de próstata (Poco fiable, una variante menos)
hasta 13,7.

## 4. Historia

Tampoco hay verdad (son variantes con historia, no un resultado). Las 12 variantes del apartado:

- **Chip frente a genoma** (PGP, 15 personas): leídas por los dos las 180; mismo genotipo, mismas copias y mismo nivel en las **180**.
- **Formatos**: las 144 (12 personas por 12 variantes) iguales en los seis formatos frente al 23andMe, también en el VCF GRCh38.

## Formatos de fichero (Extras)

Los 12 ficheros del banco en cada formato frente a su 23andMe: mismo sexo 12/12 y misma estimación de los tramos de homocigosis 12/12 en
los seis; el total de los tramos, idéntico salvo en VCF GRCh38 (hasta 2,4 cM de diferencia, por las posiciones que se pierden). En
parentesco y Familia, los formatos están dentro de cada tabla (1.2 y 2).

## Fallos encontrados

No se ha cambiado nada del programa. Lo encontrado:

1. **Parentesco y Familia con VCF de genoma completo** (error, grave). `dna_extras::kinship::pair` (`crates/dna-extras/src/kinship.rs`)
   compara solo las posiciones leídas en los dos ficheros, y `place::place` (`crates/dna-extras/src/place.rs`) toma del VCF solo lo que
   lista. Un VCF de genoma (GIAB, y los de las empresas de secuenciación) lista solo las variantes: lo que no lista es la referencia
   (el programa ya lo sabe: `Genome::sparse`), pero aquí no se usa. Resultado, con el trío de GIAB: el hijo sale **«la misma persona»**
   que su padre y que su madre, y los dos padres sin parentesco salen **«padre o madre e hijo»**, todo Fiable; un chip con un VCF da a
   los padres «segundo grado» Fiable. En Familia, con los tres VCF el programa no reconoce a los padres (todo Poco fiable) y con los
   padres en VCF solo separa la mitad. Arreglo posible: con un fichero `sparse`, tomar como referencia/referencia las posiciones del
   otro fichero que el VCF no lista (dentro de lo leído, si el VCF trae regiones), o no dar parentesco con un VCF así sin avisar.
2. **Padre o madre e hijo con padres emparentados sale «hermanos»** (error). En `relationship` de `crates/dna-extras/src/kinship.rs`,
   con parentesco de primer grado es padre e hijo solo si `ibs0 < 0.002 && full_cm < 300.0`; si no, hermanos. HG03948-HG03673 (STU,
   padre o madre e hijo) tiene IBS0 0,0001 pero 552 cM con las dos copias iguales (lo normal si los padres del hijo son parientes) y sale
   **hermanos Fiable**, sin alternativa. Los hermanos de verdad tienen un IBS0 de 0,011-0,020: un IBS0 casi cero ya basta para
   descartarlos (o, al menos, dar las dos como posibles). En Familia, ese padre saldría «no confirmado» y todo bajaría a Poco fiable.
3. **Segundo grado justo en el corte** (para revisar). HG01983-HG01936 (PEL), segundo grado según 1000 Genomes, con parentesco 0,082
   (el corte es 0,0884) y 1.252 cM, sale tercer grado Fiable y sin alternativas; los cortes de primer a tercer grado no ofrecen nunca
   la relación vecina.
4. **Tramos de homocigosis con VCF de genoma completo** (comportamiento, mismo origen que el 1). `roh::detect` solo ve las posiciones que lista
   el fichero: con un VCF de genoma salen menos tramos y más cortos (HG002: 4 tramos y 13 cM frente a 21 y 25 cM con las posiciones del
   chip). La estimación no cambió en estas tres personas, pero la consanguinidad sale por debajo.
5. **Papeles de Familia que no se comprueban** (para revisar). Con el padre y la madre cambiados, o con el hijo marcado como padre, todo
   sale Fiable (`crates/dna-family/src/phase.rs`): el parentesco no dice la dirección. Con un hijo varón el X lo delataría (no medido:
   los cuatro tríos son de hijas); con una hija, el programa filtra las heterocigotas del X del padre y no lo ve. Podría avisar de que
   los papeles los pone la persona.
6. **Puntuaciones poligénicas Fiables con pocas variantes de mucho peso** (para revisar umbrales). La de celiaquía (PGS000040, unas
   200 variantes, muchas del HLA) se mueve 8-10 puntos de percentil entre el chip y el genoma de la misma persona por 3-4 variantes, y
   sale Fiable; la de diabetes tipo 1, 8 puntos. El nivel mira la concordancia de la puntuación parcial con la entera en 1000 Genomes,
   no cuánto pesa cada variante que falta.
7. **Sexo con un genoma pasado a chip**: con el Y poco leído (22-28 %) sale «no está claro» Poco fiable (`crates/dna-extras/src/sex.rs`,
   `y_on` pide más del 35 %). No es un error (no da el sexo contrario), pero un hombre con un genoma así no sabe que es hombre.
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
rem GIAB: HG003 y HG004 v4.2.1 GRCh37 (VCF y regiones) en %B%\giab; ficheros como de chip y listas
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

Cada orden salta lo ya hecho (`--fresh` lo rehace). El código está en
`crates/dna-testbench/src/accuracy/kgfam.rs`, `filefam.rs` e `impute.rs` y en `tools/accuracy/` (`impute_compare.py`,
`listas_extras.py`, `resumen_extras.py`).
