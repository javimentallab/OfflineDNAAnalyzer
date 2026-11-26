# Cuántas veces aciertan Salud, Fármacos y Rasgos

Medida del 26-nov-2026 (ClinVar GRCh37 del 22-nov, CPIC del 25-nov, HIrisPlex-S del 17-nov) de **Salud**, **Fármacos** y **Rasgos**,
con personas públicas de las que se conoce la verdad: el Personal Genome Project de Harvard (PGP: la misma persona con un chip de 23andMe y
un genoma completo de Complete Genomics, y lo que declara en sus encuestas), Genome in a Bottle (GIAB: genomas de referencia «verdad») y
las muestras de referencia de farmacogenética de GeT-RM (CDC), que están en 1000 Genomes. Es la parte 2 de 3; la parte 1 es
`docs/aciertos-origen.md`.

Se mide, no se cambia nada del análisis: los ficheros se abren como los abre el programa y pasan por las mismas funciones de cada apartado
(`run::section`). Las tablas completas, con los recuentos, se rehacen con el resumen del final («Cómo repetirlo»); los resultados crudos
(un informe JSON por fichero y una línea JSON por caso) están en `testdata/public/testbench/accuracy/` (fuera del git).

## Resumen: cuando sale Fiable, acierta…

- **Salud** (15 personas del PGP con chip de 23andMe v3 y genoma completo; 1.289 hallazgos del chip):
  - hallazgos de enfermedad (patogénicos y probablemente patogénicos) **Fiables: 4 de 4 reales**; Con dudas: 1 de 1; **Poco fiables:
    0 de 32** (dos sondas del chip que fallan en las 15 personas, más dos variantes raras sueltas). El nivel separa justo lo que debe;
  - todos los hallazgos: Fiables 10 de 10 reales; Con dudas 133 de 134; Poco fiables 1.103 de 1.135 (los factores de riesgo, protectores y
    «otros» salen Poco fiables por ClinVar, no por el chip: son reales casi siempre);
  - lo que el chip **no ve**: de los 16 hallazgos de enfermedad del genoma en las posiciones del chip, el chip da 5; los otros 11 son
    posiciones que el chip no leyó (8) o leyó como referencia (3), y varios de ellos son, con probabilidad, errores del propio genoma
    (pseudogenes). Con un genoma GIAB, el chip del banco ve **1 de los 4** hallazgos de enfermedad (los otros 3 no están en el chip);
  - genotipos chip frente a genoma: distintos en el **0,064 %** de 14 millones de posiciones leídas por los dos;
  - pruebas clásicas (APOE, F5 Leiden, HFE, SERPINA1, G6PD, BCHE, lactasa, HLA-DQ, ABO): **iguales en el chip y en el genoma siempre**.
- **Fármacos** (173 muestras de GeT-RM en 1000 Genomes, 669 casos gen-muestra):
  - **Fiable: 38 de 38** con el fenotipo de consenso (solo NAT2 sale Fiable);
  - Con dudas: 87 de cada 100 con el chip y 89 con todas las posiciones; Poco fiable: 12-15 de cada 100 (UGT1A1 \*28 y los genes que no se
    pueden leer);
  - por gen, con el chip: CYP2C9 97, TPMT 88, CYP3A5 92, SLCO1B1 94, CYP2B6 89, DPYD 83, NAT2 95, UGT1A1 40, **CYP2C19 65**; CYP2D6 no se
    da (bien: el chip no lo puede leer); VKORC1 −1639: 60 de 60;
  - **CYP2C19\*2 no sale nunca** (0 de 24 portadores), tampoco con todas las posiciones: es un fallo del programa (ver «Fallos
    encontrados»). Pasa lo mismo con NUDT15\*3 con un genoma completo;
  - chip frente a genoma de la misma persona (PGP): el mismo fenotipo en **190 de 192** genes (Fiable 38 de 38).
- **Rasgos** (120 personas del PGP con chip de 23andMe y encuesta):
  - color de ojos Fiable: **56 de 56** cuando los ojos son azules o marrones; **0 de 25** cuando son verdes o avellana (el modelo no da casi
    nunca «intermedio», y los da Fiables como azules o marrones). En total, 69 de cada 100 Fiables;
  - color de pelo: 63 de cada 100, con poca diferencia entre niveles (Fiable 67, Con dudas 61, Poco fiable 62); lo más frecuente es dar
    rubio a quien dice castaño;
  - grupo ABO: **97 de 100** (uno de los 3 «fallos» lo contradice también su genoma: es la encuesta la que falla);
  - chip frente a genoma de la misma persona: los 17 rasgos iguales en las 15 personas.
- **Formatos**: dan lo mismo (AncestryDNA, MyHeritage, LivingDNA, VCF GRCh37 y GRCh38, iguales al 100 %; FamilyTreeDNA pierde los hallazgos
  de la mitocondria, que no trae).
- Encontrado: CYP2C19\*2 y otros alelos definidos con códigos IUPAC no se llaman nunca; NUDT15\*3 tampoco; con un VCF que solo trae
  variantes, Fármacos y las pruebas clásicas casi no leen nada; y un fallo de la herramienta de medida (tramos de tabix cortos), ya
  arreglado (ver «Fallos encontrados»).

## Cómo se ha medido

**Personas y ficheros.**

- **PGP, parejas** (15 personas): las que tienen a la vez un fichero de 23andMe y un genoma de Complete Genomics públicos, con encuesta
  primero. Son las 15 de un 23andMe v3 (build 36, unas 960.000 posiciones). De cada una, su fichero real y un **genoma en las posiciones
  del chip**: un fichero de 23andMe con las mismas líneas (mismas posiciones, mismo ensamblaje, mismos rsid) y los genotipos del genoma
  completo (`--` donde el genoma no lee la posición o tiene una inserción o deleción). Pasados los dos por los apartados, lo que cambia son
  los errores del chip. Cada hallazgo del chip se mira además en los alelos del genoma tal como vienen en su fichero `var`.
- **PGP, rasgos** (120 personas): las que tienen un 23andMe y la encuesta «Basic Phenotypes Survey 2015» (las 15 parejas primero). 56 con
  ficheros en build 36 (v3) y 64 en build 37 (v4 y v5).
- **GIAB** (HG001 y HG002, v4.2.1, GRCh37): un fichero como de chip con las posiciones del chip del banco (el 23andMe público CC0 de
  `prepare`; unas 911.000 posiciones), con el genotipo del genoma de referencia donde lo da, la referencia dentro de sus regiones fiables y
  `--` fuera. No tiene errores de chip: lo que cambia frente al VCF entero viene del programa o de lo que un chip no ve.
- **GeT-RM** (173 muestras de Coriell que están en 1000 Genomes): con sus genotipos de la fase 3 en los genes de farmacogenética se
  escriben dos ficheros por muestra: **chip** (un 23andMe con las posiciones del chip del banco en esos genes; donde la fase 3 no tiene
  variante, la referencia) y **completo** (un VCF con todos los registros de la fase 3 en esos genes, con las inserciones y deleciones, y la
  referencia en las posiciones de las tablas de CPIC que la fase 3 no tiene: lo que diría una secuenciación que las lee).
- **Formatos**: los 12 ficheros del banco (`prepare`) en los 7 formatos (23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA, LivingDNA, VCF
  GRCh37 y GRCh38), comparados con su 23andMe.

**Verdad.**

- Salud: el genoma completo de la misma persona (PGP) o el genoma de referencia (GIAB). Un hallazgo del chip es **real** si el genoma lleva
  el alelo, **falso** si el genoma leyó la posición y no lo lleva, y **sin cubrir** si el genoma no la leyó.
- Fármacos: el diplotipo de consenso de GeT-RM (tabla consolidada del CDC, versión 4 del 22-ene-2025) y el fenotipo que le da CPIC con
  las mismas tablas que usa el programa (para NAT2, los grupos rápido/lento de la nomenclatura antigua de la tabla; para DPYD, la
  puntuación de actividad de CPIC con las variantes que da la tabla). Los nombres antiguos de la tabla se pasan a los de ahora (SLCO1B1\*1B
  = \*37; UGT1A1\*60 = \*1). Un «X o Y» solo cuenta si las dos opciones dan el mismo fenotipo.
- Rasgos: lo que declara la persona. Ojos: la descripción con sus palabras de cada ojo, pasada a las tres clases de HIrisPlex-S (verde o
  avellana, intermedio; azul o gris sin marrón, azul; marrón o negro sin azul, gris ni verde, marrón; lo demás no cuenta). Pelo: el color
  natural de ahora (las canas no cuentan). ABO: el de la encuesta o, si no lo da, el de la ficha del participante.

**Acierto.** Lo que el apartado enseña, contado por el nivel de fiabilidad con el que lo enseña (Fiable, Con dudas, Poco fiable).

## 1. Salud

### 1.1 Lo que da el chip: ¿es real? (PGP, 15 personas)

Unos 86 hallazgos por persona (Fiable 10 en total, Con dudas 141, Poco fiable 1.138).

| Categoría | Fiable | Con dudas | Poco fiable | Todos |
|---|---|---|---|---|
| Patogénico | **4/4** | 1/1 | **0 % (0/16)** | 24 % (5/21) |
| Probablemente patogénico | — | — | **0 % (0/16)** | 0 % (0/16) |
| Factor de riesgo | — | 4/4 | 100 % (453/453) | 100 % (457/457) |
| Clasificaciones en conflicto | — | 99 % (71/72) | 4/4 | 99 % (75/76) |
| Protector | — | — | 100 % (20/20) | 100 % (20/20) |
| Otros | 6/6 | 100 % (57/57) | 100 % (626/626) | 100 % (689/689) |
| **Todos** | **100 % (10/10)** | 99 % (133/134) | 97 % (1.103/1.135) | 97 % (1.246/1.279) |

Reales de los que el genoma lee (los «sin cubrir», 10, no cuentan). Todos los reales lo son con el mismo número de copias.

Los hallazgos de enfermedad, por frecuencia del alelo:

| Frecuencia | Nivel | Hallazgos | Reales | Falsos |
|---|---|---|---|---|
| 0,1-1 % | Fiable | 4 | 4 | 0 |
| 0,01-0,1 % | Con dudas | 1 | 1 | 0 |
| < 0,01 % | Poco fiable | 1 | 0 | 1 |
| sin frecuencia | Poco fiable | 31 | 0 | 31 |

Los 32 falsos son cuatro variantes, todas Poco fiables por «variante rara leída con chip» (`chip_rare`):

- **ABCC6 rs61731973** (G>C): el chip lee CC en las 15 personas; el genoma, referencia en las 15. Es un cambio G/C, que no se puede
  distinguir de la otra hebra: con probabilidad la sonda da la hebra contraria.
- **VHL rs5030814** (T>G): el chip lee GG en las 15; el genoma, referencia. Una sonda que falla siempre.
- SDHA rs1061517 (1 persona) y GUCY2D rs61749668 (1 persona): errores sueltos del chip en variantes raras.

Es lo que se esperaba (Weedon et al., BMJ 2021, cita de memoria sin comprobar aquí, ya vieron que las variantes muy raras de un chip son falsas casi siempre) y el programa ya
las baja a Poco fiable: con chip, **lo Fiable de enfermedad era real y lo Poco fiable, falso**. El único falso Con dudas es una
clasificación en conflicto de CYP21A2 (gen con pseudogén, donde el genoma tampoco es seguro).

### 1.2 Lo que da el genoma: ¿lo ve el chip?

**PGP** (hallazgos que da el genoma en las posiciones del chip de la persona; nivel del genoma):

| Categoría | Nivel | Del genoma | También en el chip | El chip no la lee | El chip lee la referencia |
|---|---|---|---|---|---|
| Enfermedad | Fiable | 12 | 4 | 8 | 0 |
| Enfermedad | Con dudas | 3 | 1 | 0 | 2 |
| Enfermedad | Poco fiable | 1 | 0 | 0 | 1 |
| Todos | Fiable | 18 | 10 | 8 | 0 |
| Todos | Con dudas | 142 | 136 | 4 | 2 |
| Todos | Poco fiable | 1.123 | 1.101 | 21 | 1 |

De los 11 hallazgos de enfermedad que el chip no da, 6 son el mismo: **GBA1 rs421016** (L444P), que el genoma da en dos copias a 6 de las
15 personas. Dos copias de L444P son enfermedad de Gaucher; en 6 de 15 personas sanas no puede ser: es, con mucha probabilidad, el
pseudogén GBAP1 mal alineado en el genoma (el chip, con razón, no lo lee). Los otros: MUTYH rs34612342 (el chip no lo lee), CBS
rs5742905 en dos personas (el chip lee la referencia; la región tiene la duplicación 844ins68, donde el genoma también puede fallar) y
VWF rs2363337 (gen con pseudogén). Ninguno se puede dar por un fallo del chip sin otra prueba.

**GIAB** (el chip del banco, sin errores, frente al VCF entero): el chip da 183 hallazgos, todos también en el genoma (mismas copias). El
genoma da 247; los 64 que faltan **no están en las posiciones del chip**. De enfermedad, el chip ve 1 de 4 (PLG en HG001); no ve PAH
rs5030860 ni TPP1 rs56144125 (HG001) ni F11 rs121965063 (HG002). El chip del banco es un 23andMe antiguo con las posiciones que conoce 1000
Genomes; los chips nuevos llevan sondas de variantes raras de ClinVar que verían más (y fallarían más, como en 1.1).

### 1.3 Pruebas clásicas

| Prueba | PGP: leída en los dos | Igual | Nivel del chip |
|---|---|---|---|
| APOE | 11 de 15 | 11/11 | Con dudas |
| F5 Leiden, HFE C282Y, SERPINA1 Z y S, G6PD A− y mediterránea, BCHE atípica | 15 de 15 | 15/15 cada una | Fiable |
| HFE H63D, BCHE K | 15 de 15 | 15/15 | Con dudas |
| Lactasa | 15 de 15 | 15/15 | Poco fiable |
| HLA-DQ2.5 / DQ8 | 14 / 2 de 15 | 14/14 y 2/2 | sin nivel |
| ABO | 15 de 15 | 15/15 | sin nivel |
| F2 G20210A | 0 (no la lee ninguno de estos chips) | — | — |

Con GIAB, el VCF entero solo trae las variantes: las pruebas que dependen de leer la referencia salen «sin probar» (12 de 15 en HG002;
ver «Fallos encontrados»). Las que se leen en los dos coinciden.

### 1.4 Genotipos del chip frente al genoma

En las 15 parejas, 13.977.976 posiciones leídas por los dos: **8.885 distintas (0,064 %)**; de ellas, 2.235 son el chip dando un alelo
donde el genoma es referencia/referencia (de 7.056.778 posiciones así, el 0,03 %). El chip no leyó 112.783 posiciones y el genoma 463.346.

## 2. Fármacos

### 2.1 Frente al consenso de GeT-RM

Fenotipo igual al de consenso, por gen y nivel (muestras con fenotipo de consenso):

| Gen | Chip: Fiable | Chip: Con dudas | Chip: Poco fiable | Chip: todos | Completo: Con dudas | Completo: todos |
|---|---|---|---|---|---|---|
| CYP2B6 | — | 90 % (46/51) | 1/2 | 89 % (47/53) | 90 % (45/50) | 87 % (46/53) |
| CYP2C19 | — | **64 % (45/70)** | 2/2 | 65 % (47/72) | 64 % (45/70) | 65 % (47/72) |
| CYP2C9 | — | 97 % (69/71) | — | 97 % (69/71) | 97 % (69/71) | 97 % (69/71) |
| CYP2D6 | — | — | sin diplotipo (91) | — | — | — |
| CYP3A5 | — | 92 % (54/59) | — | 92 % (54/59) | 92 % (54/59) | 92 % (54/59) |
| DPYD | — | 83 % (54/65) | sin diplotipo (15) | 83 % (54/65) | 98 % (59/60) | 98 % (59/60) |
| NAT2 | **100 % (38/38)** | 4/6 | — | 95 % (42/44) | 4/6 | 95 % (42/44) |
| NUDT15 | — | — | sin diplotipo (11) | — | **27 % (3/11)** | 27 % (3/11) |
| SLCO1B1 | — | 98 % (50/51) | 0/2 | 94 % (50/53) | 92 % (44/48) | 85 % (44/52) |
| TPMT | — | 88 % (60/68) | 1/1 | 88 % (61/69) | 100 % (66/66) | 100 % (69/69) |
| UGT1A1 | — | 100 % (18/18) | 0 % (0/27) | 40 % (18/45) | 100 % (18/18) | 40 % (18/45) |
| **Todos** | **100 % (38/38)** | **87 % (400/459)** | 12 % (4/34) | 83 % (442/531) | 89 % (407/459) | 84 % (451/536) |

Con todas las posiciones, NAT2 sigue siendo el único Fiable (38/38) y lo Poco fiable acierta 6 de 39. El diplotipo exacto coincide menos
(68 de cada 100 con el chip) que el fenotipo, sobre todo por los nombres: CYP2B6, SLCO1B1 y NAT2 dan otro alelo con la misma función
(CYP2B6 \*9 por \*6, porque ni el chip ni la fase 3 tienen rs2279343, la segunda variante de \*6; SLCO1B1 \*37 por \*1, que en la tabla de GeT-RM usa la
nomenclatura antigua; NAT2 \*16 por \*5…).

**VKORC1 −1639G>A** (rs9923231, warfarina): el genotipo que enseña el programa es el de GeT-RM en 60 de 60 muestras, con chip y completo.

**Por qué falla cada gen**:

- **CYP2C19**: los 24 portadores de \*2 de GeT-RM salen sin \*2 (\*1/\*2 como \*1/\*1, Normal en vez de Intermedio; \*2/\*2 como Normal en
  vez de Lento), con chip y con todas las posiciones. Es un fallo del programa (ver «Fallos encontrados»): el chip sí lee rs4244285.
- **NUDT15** con todas las posiciones: \*3 (rs116855232) y \*2 no salen; 8 de 11 portadores salen Normales Con dudas. Con chip no sale
  diplotipo (Poco fiable). Mismo origen.
- CYP3A5 \*7 (una inserción), TPMT \*16, \*21, \*40, \*46…, CYP2C9 \*6 (una deleción) y DPYD \*13 (c.1679T>G): el chip no tiene esas
  posiciones y el programa da el alelo normal **Con dudas**, avisando de las posiciones que faltan. Con todas las posiciones, TPMT y DPYD
  aciertan casi siempre.
- UGT1A1 \*28 es una repetición TA que un chip no lee: sale «Indeterminado» Poco fiable (bien).
- CYP2B6 \*18 tampoco sale nunca (mismo fallo que CYP2C19\*2).

### 2.2 Chip frente a genoma de la misma persona (PGP)

| Nivel del chip | Genes con fenotipo en el genoma | Diplotipo igual | Fenotipo igual |
|---|---|---|---|
| Fiable | 38 | 100 % (38/38) | **100 % (38/38)** |
| Con dudas | 145 | 97 % (140/145) | 99 % (143/145) |
| Poco fiable | 9 | 9/9 | 9/9 |

Los dos fenotipos distintos: CYP2C9 \*1/\*3 en el genoma y \*1/\*1 en el chip (hu3CAB43) y CFTR R75Q, que el chip no lee. Chip y genoma
coinciden también en el fallo de CYP2C19\*2 (no lo da ninguno), así que esta comparación no lo ve: para eso está GeT-RM.

## 3. Rasgos

### 3.1 Frente a lo que declaran (PGP, 120 personas)

| Rasgo | Fiable | Con dudas | Poco fiable | Todos |
|---|---|---|---|---|
| Ojos | 69 % (56/81) | 79 % (11/14) | 0 % (0/10) | 64 % (67/105) |
| Ojos azules o marrones | **100 % (56/56)** | 100 % (11/11) | — | 100 % (67/67) |
| Ojos verdes o avellana | **0 % (0/25)** | 0/3 | 0 % (0/10) | 0 % (0/38) |
| Pelo | 67 % (14/21) | 61 % (30/49) | 62 % (13/21) | 63 % (57/91) |
| Grupo ABO (sin nivel) | | | | 97 % (97/100) |

- **Ojos**: el modelo no da nunca «intermedio»; a los 38 con ojos verdes o avellana les da azul (24) o marrón (14), y 25 de ellos Fiables.
  Los Poco fiables son todos ojos intermedios: el nivel bajo sí avisa en esos casos, pero no en la mayoría.
- **Pelo**: castaño leído como rubio 25 veces (5 Fiables), negro como castaño 5. El modelo de HIrisPlex-S tiene AUC de 0,80 para rubio y
  castaño; los niveles casi no separan aciertos de fallos. 7 personas sin resultado porque al chip le faltan rs2402130 y rs2378249.
- **ABO**: los 3 fallos dicen B o AB en la encuesta y el programa da A. Para huC92BC9, que es una de las parejas, el genoma completo es
  también referencia en las dos posiciones del alelo B (rs8176746 y rs8176747): falla la encuesta, no el programa. Las otras dos no
  tienen genoma.
- Los 120 ficheros dan los mismos aciertos en build 36 y 37.

### 3.2 Chip frente a genoma de la misma persona

En las 15 parejas del PGP y las 2 de GIAB, los 17 rasgos con resultado en los dos (ojos, pelo, cafeína, alcohol, oreja, sabor amargo,
lactasa, ACTN3, EDAR, pelo rizado, calvicie, pecas, piel SLC24A5 y SLC45A2) y los 14 grupos sanguíneos salen **iguales siempre**.

## Formatos de fichero

Los 12 ficheros del banco en cada formato frente a su 23andMe:

| Formato | Hallazgos de Salud iguales | De más | Con otro nivel | Genes de Fármacos iguales | Rasgos iguales |
|---|---|---|---|---|---|
| AncestryDNA | 100 % (1.003/1.003) | 0 | 0 | 100 % (240/240) | 100 % (216/216) |
| MyHeritage | 100 % | 0 | 0 | 100 % | 100 % |
| LivingDNA | 100 % | 0 | 0 | 100 % | 100 % |
| VCF GRCh37 | 100 % | 0 | 0 | 100 % | 100 % |
| VCF GRCh38 | 100 % | 0 | 0 | 100 % | 100 % |
| FamilyTreeDNA | 99 % (995/1.003) | 0 | 0 | 100 % | 100 % |

Los 8 que faltan con FamilyTreeDNA son de la mitocondria, que ese formato no trae. Igual que en la parte 1: el banco escribe en cada formato
las posiciones del mismo 23andMe, así que lo que se mide es la lectura del fichero, no otro chip. Los 120 chips reales del PGP son todos de
23andMe (v3, v4 y v5).

## Fallos encontrados

No se ha cambiado nada del programa. Lo encontrado:

1. **CYP2C19\*2 no se llama nunca** (error, grave). En `crates/dna-health/src/cpic.rs` (bucle de candidatos de `analyse_with`, la línea
   `let snv = !structural && … "ACGT".contains(va.as_str())`), un alelo solo es candidato si todas sus variantes son una base A, C, G o T.
   La tabla de CPIC define CYP2C19\*2 con códigos IUPAC («R» = A o G en rs12769205, rs58973490 y rs3758581: la posición puede tener
   cualquiera de las dos), así que \*2 se trata como «tipo de alelo que no se ve» y se salta. Pasa igual con CYP2C19\*4 y \*35, CYP2B6\*18,
   SLCO1B1\*45 y CYP2C9\*36 (y 15 alelos de CYP2D6, que no se lee). Efecto: los 24 portadores de \*2 de GeT-RM salen Normales (o Rápidos
   con \*17) Con dudas; CYP2C19 es el gen del clopidogrel. Arreglo posible: aceptar los códigos IUPAC como «cualquiera de estas bases» (o
   no exigir esa posición).
2. **NUDT15\*3 no se llama nunca** (error). Mismo sitio: \*3 lleva en la tabla, además de rs116855232, la repetición rs746071566 con el
   valor «GAGTCG(3) or GAGTCG(4)», que no es una base; y \*2 no tiene posiciones en la tabla. Con todas las posiciones, 8 de 11 portadores
   de GeT-RM salen Normales Con dudas (tiopurinas; \*3 es frecuente en Asia oriental).
3. **Un VCF con solo las variantes casi no se lee en Fármacos ni en las pruebas clásicas** (comportamiento, no error de código). Los VCF de
   un genoma suelen traer solo las posiciones donde la persona difiere de la referencia (GIAB, y los de las empresas de secuenciación). El
   programa no da por referencia una posición que el VCF no trae: con HG002, 13 de 20 genes de Fármacos «sin posiciones leídas» y 12 de 15
   pruebas clásicas «sin probar»; con HG001, CYP2C19 sale de 2 posiciones de 43. Una opción «este VCF es un genoma entero: lo que no está
   es referencia» lo resolvería (con cuidado con las regiones no leídas).
4. **Sondas de 23andMe v3 que fallan siempre**: ABCC6 rs61731973 y VHL rs5030814 dan el alelo raro en las 15 personas. El programa ya los
   pone Poco fiables; una lista de sondas malas conocidas los podría quitar.
5. **Ojos intermedios dados como Fiables** (para revisar umbrales): 25 de las 81 predicciones Fiables de ojos son ojos verdes o avellana
   predichos azules o marrones. El nivel mira la probabilidad de la clase ganadora, pero el modelo casi nunca da «intermedio».
6. **Pelo**: el nivel no separa (Fiable 67 %, Poco fiable 62 %).
7. **Pseudogenes con un genoma completo**: GBA1 L444P en dos copias en 6 de 15 genomas de Complete Genomics. Quien suba un VCF así vería
   un hallazgo patogénico Fiable falso; Salud no avisa de los genes con pseudogén (GBA1, CYP21A2, VWF, PMS2…).
8. En la herramienta de medida (arreglado): `tabix::fetch_region` (`crates/dna-testbench/src/tabix.rs`) calculaba el final del tramo con el
   índice lineal, que en los VCF de 1000 Genomes queda corto (las variantes estructurales largas hacen que una ventana posterior apunte a un
   registro anterior). En el cromosoma 10 faltaban 2.654 de 8.563 registros, entre ellos CYP2C9\*2 y \*3; ahora pide el doble hasta pasar
   el final. `prepare` usa la misma función para los tramos del X de los ficheros del banco: puede que a esos ficheros les falten registros
   del X (no se ha rehecho `prepare`, para no cambiar los datos de la parte 1). También: `accuracy files` no admitía columnas detrás de la
   ruta y la descarga del PGP fallaba con nombres que ya traían escapes (`%5B`).

## Lo que no dice

- **La verdad no es perfecta**: los genomas de Complete Genomics fallan en pseudogenes y duplicaciones (1.2); la encuesta del PGP la
  rellena cada persona (el ABO de huC92BC9 está mal; «castaño» y «rubio oscuro» se solapan); GeT-RM da varios alelos «confirmados por un
  solo método» (entre paréntesis), que se han contado igual.
- Las parejas del PGP son 15 personas de un solo chip (23andMe v3), casi todas de origen europeo; con 4 hallazgos de enfermedad Fiables,
  el «4 de 4» es una señal, no una tasa. Con otros chips (v5, con más sondas de ClinVar) saldrían más hallazgos raros, y más falsos.
- Los ficheros de GeT-RM se escriben desde la fase 3 de 1000 Genomes (sin errores de chip, pero con los de la fase 3, que no tiene todas las
  variantes raras ni las estructurales). La parte «completo» es la cota de arriba con estos datos, no un genoma real.
- **No se ha podido medir**: CYP2D6, G6PD y HLA en Fármacos (el programa no los da con chip ni con estos ficheros; GeT-RM tiene CYP2D6 de
  91 muestras); el color de piel (la encuesta no lo pregunta); los rasgos de la tabla (cafeína, oreja, lactasa, amargo…), que el PGP no
  pregunta de forma que sirva (la lactosa sale en otra encuesta solo como «intolerante», y no decirlo no quiere decir tolerante); chips
  reales de AncestryDNA, MyHeritage o FamilyTreeDNA con genoma de la misma persona (el PGP casi no tiene). La web del PGP
  (my.pgp-hms.org) daba un bucle de redirecciones el 26-nov: la lista de ficheros y las encuestas salen de la copia de untap y los
  ficheros, de Arvados y del almacén público de Google del PGP.

## Tiempo y descargas

Unas 2 horas de reloj en el mismo equipo, con varias medidas a la vez; lo que más pesa son las descargas:

- PGP: lista de ficheros 2 min; descargas 5,4 GB (15 genomas de Complete Genomics, 3,5 GB, y 135 chips, 1,5 GB) en una hora (los 105 chips
  de rasgos, en 10 min con 8 conexiones; Arvados da poco por conexión); leer cada genoma en las posiciones del chip, 9 min las 15 (6 a la
  vez; descomprimir el `var` de 250 MB); los 15 chips por los tres apartados, 6 min (24 s cada uno); los 15 genomas en posiciones del chip,
  3 min; los 120 chips por Rasgos, 3 min (1,5 s cada uno).
- GIAB: 330 MB (HG001 y HG002, VCF y regiones); cada pareja, 35 s (13 s el chip y 22 s el VCF entero).
- GeT-RM: tabla del CDC (0,2 MB) y tramos de 13 cromosomas de la fase 3 (guardados con solo las 173 muestras, 0,5 GB en disco), 15 min la
  primera vez y 2 min con la caché; Fármacos con chip, 13 min, y completo, 14 min (4-5 s por fichero).
- Formatos: 84 ficheros por los tres apartados, 23 min (16 s cada uno).
- Las comparaciones y las tablas, segundos.

## Cómo repetirlo

Todo en solo lectura sobre las bases instaladas (vista propia del banco en `testdata/public/testbench/store-view`), sin escribir en la
carpeta de datos del programa ni en `D:\dna-bbdd`. Con `DNA_TESTBENCH_DIR` apuntando a la carpeta del banco del checkout principal (`%B%`):

```text
set DNA_TESTBENCH_DIR=<repo>\testdata\public\testbench
set B=%DNA_TESTBENCH_DIR%
set CARGO_PROFILE_RELEASE_LTO=false
set CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
cargo build -p dna-testbench --release
rem PGP: lista (necesita la copia de untap en %B%\pgp\untap) y descargas
python -I tools/accuracy/pgp_list.py %B%
python -I tools/accuracy/pgp_fetch.py %B% --pairs 15 --traits 120 --jobs 8
dna-testbench accuracy chip-sites --list %B%\pgp\pairs.tsv --out pgp_sites
python -I tools/accuracy/pgp_wgs_at_chip.py %B% --jobs 6
dna-testbench accuracy files --list %B%\pgp\pairs.tsv --out pgp_chip
dna-testbench accuracy files --list %B%\pgp\wgs_at_chip.tsv --out pgp_wgs
dna-testbench accuracy files --list %B%\pgp\traits.tsv --out pgp_traits --sections traits
rem GIAB (VCF y regiones de v4.2.1 en %B%\giab), con listas «HG001.chip / HG001.full» de los ficheros
python -I tools/accuracy/giab_chip.py %B% HG001 HG002
dna-testbench accuracy files --list lista_giab.tsv --out giab
rem GeT-RM (tabla del CDC en %B%\getrm, pasada a TSV con xlsx_tsv.py)
python -I tools/accuracy/getrm_samples.py %B%
dna-testbench accuracy cpic-export
dna-testbench accuracy getrm-files --samples %B%\getrm\samples_1000g.txt
dna-testbench accuracy files --list %B%\accuracy\getrm\getrm_chip.tsv --out getrm_chip --sections drugs
dna-testbench accuracy files --list %B%\accuracy\getrm\getrm_full.tsv --out getrm_full --sections drugs
rem Formatos: los 84 ficheros de %B%\files en una lista
dna-testbench accuracy files --list formatos.tsv --out formats_hdt
rem Comparaciones y tablas: accuracy/resumen_salud.md
python -I tools/accuracy/health_compare.py %B%
python -I tools/accuracy/getrm_compare.py %B%
python -I tools/accuracy/traits_compare.py %B%
python -I tools/accuracy/resumen_salud.py %B%
```

Cada `accuracy files` salta los ficheros ya hechos (`--fresh` los rehace); las descargas siguen donde se quedaron. El código está en
`crates/dna-testbench/src/accuracy/files.rs` y `getrm.rs` y en `tools/accuracy/`.
