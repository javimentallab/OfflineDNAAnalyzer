# Cuántas veces aciertan Salud, Fármacos y Rasgos

Medida del 26-nov-2026 (ClinVar GRCh37 del 22-nov, CPIC del 25-nov, HIrisPlex-S del 17-nov) de **Salud**, **Fármacos** y **Rasgos**,
con personas públicas de las que se conoce la verdad: el Personal Genome Project de Harvard (PGP: la misma persona con un chip de 23andMe y
un genoma completo de Complete Genomics, y lo que declara en sus encuestas), Genome in a Bottle (GIAB: genomas de referencia «verdad») y
las muestras de referencia de farmacogenética de GeT-RM (CDC), que están en 1000 Genomes. Es la parte 2 de 3; la parte 1 es
`docs/aciertos-origen.md`.

Se mide, no se cambia nada del análisis: los ficheros se abren como los abre el programa y pasan por las mismas funciones de cada apartado
(`run::section`). Las tablas completas, con los recuentos, se rehacen con el resumen del final («Cómo repetirlo»); los resultados crudos
(un informe JSON por fichero y una línea JSON por caso) están en `testdata/public/testbench/accuracy/` (fuera del git).

**Puesta al día del 26-nov (tarde).** Arreglados cuatro de los fallos que encontró esta medida (CYP2C19\*2 y los demás alelos con códigos
IUPAC, NUDT15\*3, los VCF que solo traen variantes y los genes con pseudogén) y vuelta a medir lo que cambia: GeT-RM con chip y con todas
las posiciones, GIAB HG001 y HG002 y las parejas del PGP. Las cifras de abajo son ya las nuevas; lo de antes, en «Arreglado el 26-nov:
antes y después». Los niveles de los ojos y del pelo no se han cambiado (no hay forma de hacerlo con lo que dice la fuente; ver «Fallos
encontrados», 5 y 6). Rasgos con chip, Salud con chip y los formatos no cambian con estos arreglos y no se han vuelto a medir.

**Puesta al día del 26-nov (noche).** Dos cambios por la norma del autor (el nivel sale solo de la clasificación de la fuente):

- **Fármacos**: el nivel de cada gen de CPIC ya no lo pone el programa según lo leído; es la fuerza de la evidencia con la que CPIC
  da su función a cada alelo (columna `strength` de su tabla de alelos), la más baja de los que CPIC gradúa, y la lectura solo lo
  baja (con el aviso de la tarjeta). Un alelo que CPIC no gradúa (el \*1 de referencia de CYP2C9, CYP2B6, DPYD…) es neutral, decidido
  por el autor: manda el otro. Si no gradúa ninguno de los dos, el gen va sin nivel. Vuelto a medir GeT-RM (chip y completo) y las parejas del PGP: los
  diplotipos y fenotipos son los mismos (471 de 531 y 485 de 536, como por la tarde); cambian los niveles (2.1 y 2.2). Las
  recomendaciones de CPIC, DPWG, FDA y ClinPGx no cambian: siguen bajando con la lectura del gen, no con su nivel nuevo.
- **Rasgos**: el nivel de los ojos y del pelo se queda como lo da HIrisPlex-S y, aparte, cada tarjeta enseña los «Aciertos medidos»
  de este documento (apartado 3.1), con su nivel y con todos juntos (opción a de «Fallos encontrados», 5 y 6).

**Vuelto a medir el 28-nov sobre main 5876ce5**, con los arreglos del 26-nov por la noche (programa y banco): ficheros del banco
escritos otra vez (`prepare`), GIAB como de chip (`giab_chip.py`), genomas del PGP en las posiciones del chip sin las llamadas VQLOW
(`pgp_wgs_at_chip.py`), ficheros de GeT-RM (`getrm-files`) y, con todos ellos, Salud, Fármacos y Rasgos del PGP, de GIAB, de GeT-RM y
de los formatos. No se han repetido Rasgos frente a la encuesta (120 chips del PGP, que no cambian). Lo que cambia, en «Cambios frente a
la medida anterior»; dos cosas nuevas en «Fallos encontrados» (9 y 10), arregladas el mismo día.

**Arreglados el 28-nov los fallos 9 y 10** (rama `worktree-agent-a5a768447e990e281`: a2f64fd en el programa, ab12883 en el banco) y
vuelto a medir lo que cambia, **medido el 28-nov sobre ab12883**: Salud, Fármacos y Rasgos del PGP (chip y genoma), de GIAB como de
chip, de GeT-RM con chip y de los formatos. Ya no sale el GBA1 L444P falso, el chip del banco vuelve a tener todas sus posiciones (GeT-RM
con chip, GIAB y las pruebas clásicas, como el 26-nov) y el arreglo del fallo 9 quita además, del chip real del PGP, dos falsos que
venían del mismo error (VHL rs5030814 en las 15 personas y CYP21A2 rs9378252 en 4) y, del genoma del PGP, los 7 GBA1 L444P que se
habían tomado por el pseudogén mal alineado. Las cifras de abajo son ya las de ab12883; lo de antes, en «Cambios frente a la medida
anterior».

**Arreglos del 28-nov por la tarde** (rama `worktree-agent-a38e70977ed57610b`): la regla del fallo 9 llevada a las pruebas clásicas,
el ABO y Fármacos (4d79cb5), la mitocondria del 23andMe de build 36 pasada a la rCRS en el banco (3f25d12), `trio` y `pairs` con
`--fresh` sin borrar los casos de otras listas (aa1bf3f) y la lista de las filas de ClinVar con el rsid en otra posición de los chips
reales, de la que no se recupera ninguna (e7f5b52; «Fallos encontrados», 11). Vuelto a medir lo que cambia, **medido el 28-nov sobre
e7f5b52** (el programa es el de 4d79cb5: e7f5b52 solo añade `accuracy rsid-elsewhere` y un comentario): ficheros del banco escritos
otra vez (`prepare`), genomas del PGP en las posiciones del chip, Salud, Fármacos y Rasgos del PGP (chip y genoma), de GIAB como de chip,
de GeT-RM con chip y de los formatos, y Rasgos de los 120 chips del PGP. Todo igual salvo la mitocondria: 2 hallazgos más del genoma
del PGP que el chip también da (1.2), 40 genotipos distintos menos (1.4) y, en los formatos, un MT-RNR1 m.951G>A falso en los ficheros
del banco en GRCh37 (Formatos y «Fallos encontrados», 12, sin arreglar). Lo de antes, en `accuracy/antes-arreglo-rsid/`.

**Arreglado el 28-nov el fallo 12** (rama `worktree-agent-aeb1e2463a0038a0c`, fc6b9d4): la mitocondria ya no se lleva de un ensamblaje a
otro con las cadenas de UCSC, que en GRCh37 la numeran sobre la secuencia Yoruba del `chrM` de hg19; con un fichero en GRCh37 se lee en la
rCRS tal cual y con uno en build 36 se pasa de la Yoruba a la rCRS. Vuelto a medir lo que lee la mitocondria, **medido el 28-nov sobre
fc6b9d4**: los formatos, Salud, Fármacos y Rasgos del PGP (chip y genoma), GeT-RM con chip y Fármacos de los 120 chips reales del PGP
(nuevo, antes y después). Ya no sale el MT-RNR1 m.951G>A falso: los ficheros en GRCh37 dan lo mismo que el VCF GRCh38, con el m.663A>G
real de HG01565 y NA18939, y en los 64 chips reales de build 37 del PGP MT-RNR1 pasa de mal leído en los 64 (m.951G>A o m.988G>A falsos,
leídos dos bases más allá) a ninguno; con build 36 MT-RNR1 se lee ahora también por posición (de 2-3 posiciones de 22 a 8-10) y sale
m.951G>A y m.930G>A en dos de las 15 parejas, que su genoma confirma. Salud, Rasgos y GeT-RM, iguales. Lo de antes, en
`accuracy/antes-arreglo-mt/`.

**Arreglados el 28-nov los fallos 13 y 14** (rama `worktree-agent-a8ed27a4ca869b932`: b4a4aed en el programa, 81183e8 en el banco).
El 13, del programa: un fichero en GRCh37 con la mitocondria del `chrM` de hg19 (la secuencia Yoruba, 16.571 bases: BAM, CRAM y VCF
alineados con hg19) se leía como si fuera de la rCRS en todo salvo Haplogrupos; ahora la numeración de la mitocondria es de cada
fichero y se decide en un solo sitio (`dna_core::mt::decide`: las bases leídas, la longitud del contig en la cabecera y, si nada de eso
lo dice, la versión, con aviso y nivel bajado cuando queda dudosa). El 14, del banco: el genoma del PGP en las posiciones del chip
escribía `--` en la mitocondria donde da la referencia. Vuelto a medir, **medido el 28-nov sobre 81183e8**: los formatos (con 24
ficheros nuevos con el `chrM` de hg19, hechos a partir de los del banco, que no tenía ninguno), el genoma del PGP en las posiciones del
chip, Salud, Fármacos y Rasgos del PGP (chip y genoma), Fármacos de los 120 chips reales del PGP y Haplogrupos (formatos y 1000
Genomes). Con el `chrM` de hg19, antes **77 hallazgos falsos de la mitocondria** (40 Fiables) y MT-RNR1 leído en otras bases (6
posiciones de 22 en vez de 9) y sin el m.663A>G real de HG01565 y NA18939; ahora igual que con la rCRS en todo. El genoma del PGP lee ya MT-RNR1 (de 0-1 posiciones de 22 a 8-10) y da lo mismo que el
chip en 14 de las 15 personas (la otra, una posición que el genoma no lee). Lo demás, igual. Lo de antes, en
`accuracy/antes-arreglo-chrm-hg19/`.

**Arreglados el 29-nov los fallos 15 a 19** (rama `worktree-agent-a973169a9bd673350`: 183c8a6 en el programa, 7ed7921 en el banco y
a755161 en la interfaz), los cinco de la mitocondria que quedaban del 28-nov: Haplogrupos baja de nivel con la numeración dudosa
(`source_level` y aviso, como Fármacos y Salud), Salud lee por posición la mitocondria de un fichero de build 36, «Tu fichero» de un
BAM o CRAM toma la numeración de `dna_core::mt::decide`, el recuento chip frente a genoma tiene en cuenta la otra hebra del chip en la
mitocondria y el banco decide la numeración con `dna_core::mt::decide`. Vuelto a medir, **medido el 29-nov sobre a755161** con el
programa de antes (180bb6c) al lado: Salud del PGP, **9 hallazgos más, reales**: m.73A>G, que con el 23andMe de build 36 no se leía
(y 24 más en los 56 chips de build 36 de los 120); genotipos chip frente a genoma, 8.420 → 8.285 distintas (la mitocondria, 183 →
48); Haplogrupos, Fármacos y los formatos, iguales. Un fallo nuevo, sin arreglar: tres líneas de la mitocondria del 23andMe de build 36
que dan la base de la posición de al lado («Fallos encontrados», 20). Lo de antes, en `accuracy/antes/` del banco del worktree.

**Arreglado el 29-nov el fallo 20** (rama `worktree-agent-a3ac77c8d5a0b3e64`, 0d85c45): no era la numeración de build 36, sino tres
sondas de la mitocondria de 23andMe (i4001199, i4001351 e i4001352) que dan la base de la posición de antes también con build 37; el
programa ya no las lee. Vuelto a medir, **medido el 29-nov sobre 0d85c45** con el programa de antes (994477e) al lado: genotipos chip
frente a genoma, 8.285 → 8.240 distintas (la mitocondria, 48 → 3); Haplogrupos, el mismo haplogrupo en todos, sin el C16179T falso
entre las mutaciones sin explicar de 98 de los 120 chips; Salud, igual. Un fallo nuevo del banco, sin efecto y sin arreglar
(«Fallos encontrados», 21). Lo de antes, en `accuracy/antes/` del banco del worktree (`testdata/public/banco-f20`).

**Arreglado el 29-nov el fallo 21** (rama `worktree-agent-a6d5c4a95fe2a7c76`, 97ad3a6), del banco: el genoma del PGP en las posiciones
del chip escribe ya una sola letra en la mitocondria también donde el chip no leyó (antes, `AA`). Vuelto a medir, **medido el 29-nov
sobre 97ad3a6** con el script de antes (4452856) al lado: cambian solo esas líneas (1.225 de la mitocondria en las 15 parejas); la
concordancia chip frente a genoma (1.4) sale idéntica, byte a byte (8.240 distintas), y Salud y Haplogrupos del genoma en las
posiciones del chip, iguales campo a campo (1.284 hallazgos, el mismo haplogrupo). Un fallo nuevo del banco, sin arreglar: lo mismo en
el X y el Y de los hombres («Fallos encontrados», 22). Lo de antes, en `antes/` y `accuracy/antes/` del banco del worktree
(`testdata/public/banco-f21`).

**Arreglado el 29-nov el fallo 22** (rama `worktree-agent-a6d5c4a95fe2a7c76`, e55b720), del banco: el genoma del PGP en las posiciones
del chip escribe ya una sola letra en el X y el Y de los hombres donde el chip no leyó y el genoma da un solo alelo (antes, `AA`); en
las regiones pseudoautosómicas y en el X de las mujeres, dos, como antes. Vuelto a medir, **medido el 29-nov sobre e55b720** con el
script de antes (97ad3a6) al lado: cambian solo esas líneas (3.137 del X y 538 del Y en los 10 hombres); la concordancia chip frente a
genoma (1.4) sale idéntica, byte a byte (8.240 distintas), y Salud, Fármacos, Haplogrupos y Extras del genoma en las posiciones del
chip, iguales campo a campo (1.284 hallazgos, el mismo haplogrupo, el mismo sexo) salvo un recuento de Extras que no se enseña: las
posiciones del X de una letra (`x_haploid`) de los hombres, que suben justo esas líneas. Ningún fallo nuevo. Lo de antes, en `antes/`
y `accuracy/antes/` del banco del worktree (`testdata/public/banco-f22`).

## Resumen: cuando sale Fiable, acierta…

- **Salud** (15 personas del PGP con chip de 23andMe v3 y genoma completo; 1.270 hallazgos del chip, medido el 28-nov sobre ab12883;
  antes 1.289, ver «Fallos encontrados», 9; 1.279 el 29-nov sobre a755161, con 9 m.73A>G reales: fallo 16):
  - hallazgos de enfermedad (patogénicos y probablemente patogénicos) **Fiables: 4 de 4 reales**; Con dudas: 1 de 1; **Poco fiables:
    0 de 17** (una sonda del chip que falla en las 15 personas, ABCC6, más dos variantes raras sueltas; antes 0 de 32: la otra «sonda que
    falla», VHL, era el fallo 9). El nivel separa justo lo que debe;
  - todos los hallazgos: Fiables 10 de 10 reales; Con dudas 133 de 133 (antes 133 de 134); Poco fiables 1.103 de 1.120 (antes 1.103 de
    1.135; el 29-nov, 1.112 de 1.129; los factores de riesgo, protectores y «otros» salen Poco fiables por ClinVar, no por el chip:
    son reales casi siempre);
  - lo que el chip **no ve**: de los 9 hallazgos de enfermedad del genoma en las posiciones del chip, el chip da 5; los otros 4 son
    posiciones que el chip no leyó (1) o leyó como referencia (3) (antes 16 y 11: los 7 de más eran GBA1 L444P leído en la posición de
    GBAP1 que el chip da a rs421016, el fallo 9). Con un genoma GIAB, el chip del banco ve 1 de los 4 hallazgos de enfermedad (PLG; los
    otros 3 no están en sus posiciones) y **no da ninguno falso** (183 de 183 reales; en la primera medida del 28-nov, GBA1 L444P falso
    Fiable en HG001 y HG002, fallos 9 y 10);
  - genotipos chip frente a genoma: distintos en el **0,059 %** de 14 millones de posiciones leídas por los dos (sin las llamadas de
    calidad baja del genoma, VQLOW; con ellas, 0,064 %); 28-nov sobre e7f5b52, con la mitocondria en su sitio: 8.241 de 13.956.430;
    28-nov sobre 81183e8, con la mitocondria del genoma leída también donde es la referencia (fallo 14): 8.420 de 13.994.233 (0,060 %;
    las diferencias de más, casi todas la otra hebra del chip en unas pocas posiciones de la mitocondria, 1.4); 29-nov sobre a755161,
    con la otra hebra de la mitocondria contada como en los apartados (fallo 18): 8.285 (0,059 %);
  - pruebas clásicas (APOE, F5 Leiden, HFE, SERPINA1, G6PD, BCHE, lactasa, HLA-DQ, ABO): **iguales en el chip y en el genoma siempre**;
  - con el VCF entero de GIAB (solo trae variantes): se leen 13 de 15 pruebas (antes del 26-nov, 3) y salen como con el chip en las 11
    que lee también el chip del banco (en la primera medida del 28-nov, 9: faltaban F2 G20210A y SERPINA1 Z, fallo 10); las dos de G6PD
    no, porque ese VCF no trae el X.
- **Fármacos** (173 muestras de GeT-RM en 1000 Genomes, 669 casos gen-muestra), con el nivel de CPIC (fuerza de la evidencia de la
  función de los alelos, desde el 26-nov por la noche):
  - **Fiable: 38 de 38** con el fenotipo de consenso (solo NAT2 sale Fiable: en los demás genes al chip le falta alguna posición y la
    lectura baja el nivel);
  - Con dudas (28-nov sobre ab12883, igual que el 26-nov): **93 de cada 100 con el chip y 97 con todas las posiciones**; Poco fiable
    (alelos con evidencia «Limited» en CPIC): 75 y 76 de cada 100; **sin nivel** (CPIC no gradúa ninguno de los dos alelos: CYP2C9 y
    CYP2B6 \*1/\*1, DPYD sin variantes, todo UGT1A1 y CYP3A5): 81 y 82 de cada 100. En la primera medida del 28-nov el chip daba 91,
    69 y 80: le faltaban las posiciones de TPMT\*2, DPYD\*2A, CYP2C9\*5 y CYP2C19\*9 (fallo 10 del banco, ya arreglado). Con el nivel de antes (el que ponía el programa según lo leído, medida del 26-nov): Con dudas 93 y 96,
    Poco fiable 12 y 15;
  - por gen, con el chip (28-nov sobre ab12883, igual que el 26-nov): **CYP2C19 100** (el 26-nov por la mañana, 65), CYP2C9 97, TPMT
    88, CYP3A5 92, SLCO1B1 94, **CYP2B6 96**, DPYD 83, NAT2 95, UGT1A1 40; con todas las posiciones, **NUDT15 73**: los 3 que fallan son \*6 y \*9, que solo se
    definen por una repetición que no se lee (y el programa lo dice). CYP2D6 no se da (bien: el chip no lo puede leer); VKORC1 −1639: 60
    de 60;
  - CYP2C19\*2 ya sale (arreglado el 26-nov): los 24 portadores de GeT-RM, con chip y con todas las posiciones;
  - chip frente a genoma de la misma persona (PGP): el mismo fenotipo en **190 de 192** genes (Fiable 12 de 12 con el nivel de CPIC;
    38 de 38 con el de antes; los dos distintos van sin nivel), y ahora 6 de las 15 personas llevan CYP2C19\*2 en los dos;
  - con el VCF entero de GIAB: «sin posiciones leídas» queda en 1 gen de 20 en HG002 (antes 13; el que queda es MT-RNR1, de la
    mitocondria, que ese VCF no trae; CYP2D6, G6PD y HLA siguen sin darse, como con un chip) y los genes salen como con el chip en los 26
    que leen los dos; HG001 (NA12878) da el diplotipo de GeT-RM en CYP2B6, CYP2C9, CYP2C19, CYP3A5,
    NAT2, SLCO1B1 y TPMT.
- **Rasgos** (120 personas del PGP con chip de 23andMe y encuesta):
  - color de ojos Fiable: **49 de 49** cuando los ojos son azules o marrones; **0 de 25** cuando son verdes o avellana (el modelo no da casi
    nunca «intermedio», y los da Fiables como azules o marrones). En total, 66 de cada 100 Fiables. Los ojos grises no cuentan (ver 3.1);
  - color de pelo: 63 de cada 100, con poca diferencia entre niveles (Fiable 67, Con dudas 61, Poco fiable 62); lo más frecuente es dar
    rubio a quien dice castaño;
  - grupo ABO: **97 de 100** (uno de los 3 «fallos» lo contradice también su genoma: es la encuesta la que falla);
  - chip frente a genoma de la misma persona: los 17 rasgos iguales en las 15 personas;
  - desde el 26-nov por la noche, las tarjetas de ojos y pelo enseñan estas cifras aparte, como «Aciertos medidos» (sacadas de
    `traits_pgp.jsonl` con `tools/accuracy/aciertos_medidos.py`); el nivel sigue siendo el del modelo.
- **Formatos**: dan lo mismo (AncestryDNA, MyHeritage, LivingDNA, VCF GRCh37 y GRCh38, iguales al 100 %; FamilyTreeDNA pierde los hallazgos
  de la mitocondria y MT-RNR1, que no trae). En la medida de e7f5b52 Fármacos daba un MT-RNR1 m.951G>A falso, Poco fiable, en las 12
  personas con los ficheros en GRCh37; arreglado en fc6b9d4 («Fallos encontrados», 12).
- **MT-RNR1 en los 120 chips reales del PGP** (28-nov sobre fc6b9d4, sin genoma con que comparar salvo en las 15 parejas): en los 64 de
  build 37, antes 13 m.951G>A en dos copias, 50 «ambiguos» (m.951G>A y m.988G>A a la vez, leídas en 953 y 990, donde la referencia es la
  variante en la otra hebra) y 1 m.988G>A; ahora 56 Reference/Reference, 4 m.1189T>C, 3 m.930G>A y 1 m.961T>G, todos Poco fiables o sin
  nivel como los da CPIC.
- Encontrado: CYP2C19\*2 y otros alelos definidos con códigos IUPAC no se llamaban nunca; NUDT15\*3 tampoco; con un VCF que solo trae
  variantes, Fármacos y las pruebas clásicas casi no leían nada; Salud no avisaba de los genes con pseudogén; y un fallo de la herramienta
  de medida (tramos de tabix cortos). Todo eso, arreglado el 26-nov. El 28-nov: Salud tomaba la línea del rsid de ClinVar aunque estuviera
  en otra posición (GBA1 L444P falso y Fiable, y dos falsos más del chip real) y el banco había perdido posiciones del chip; arreglado el
  mismo día, y por la tarde la misma regla en las pruebas clásicas, el ABO y Fármacos. Con un fichero en GRCh37, Fármacos leía MT-RNR1 en
  la numeración Yoruba y no en la rCRS (fallo 12): arreglado el mismo día. Los niveles de los ojos y del pelo se quedan como los da el
  modelo, con los aciertos medidos aparte en cada tarjeta (ver «Fallos encontrados», 5 y 6).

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

**Acierto.** Lo que el apartado enseña, contado por el nivel de fiabilidad con el que lo enseña (Fiable, Con dudas, Poco fiable, o sin
nivel cuando la fuente no clasifica).

## 1. Salud

### 1.1 Lo que da el chip: ¿es real? (PGP, 15 personas)

Medido el 28-nov sobre ab12883, con el fallo 9 arreglado, y otra vez sobre e7f5b52: igual, hallazgo a hallazgo. Unos 85 hallazgos
por persona (Fiable 10 en total, Con dudas 137, Poco fiable 1.123). Frente al 26-nov (y a la primera medida del 28-nov, igual) se van 19 hallazgos, todos falsos o sin cubrir, que el chip
daba por el rsid de otra posición: VHL rs5030814 en las 15 personas y CYP21A2 rs9378252 en 4 (abajo y «Fallos encontrados», 9).
**Medido el 29-nov sobre a755161**, con los fallos 15 a 19 arreglados: 9 hallazgos más, todos reales, m.73A>G («otros», Poco fiable)
en las 9 personas que lo tienen, que con el 23andMe de build 36 ya se lee por posición (fallo 16); lo demás, igual hallazgo a hallazgo.

| Categoría | Fiable | Con dudas | Poco fiable | Todos |
|---|---|---|---|---|
| Patogénico | **4/4** | 1/1 | **0 % (0/16)** | 24 % (5/21) |
| Probablemente patogénico | — | — | **0/1** | 0/1 |
| Factor de riesgo | — | 4/4 | 100 % (453/453) | 100 % (457/457) |
| Clasificaciones en conflicto | — | 100 % (71/71) | 4/4 | 100 % (75/75) |
| Protector | — | — | 100 % (20/20) | 100 % (20/20) |
| Otros | 6/6 | 100 % (57/57) | 100 % (635/635; antes 626/626) | 100 % (698/698; antes 689/689) |
| **Todos** | **100 % (10/10)** | 100 % (133/133) | 98 % (1.112/1.129; antes 1.103/1.120) | 99 % (1.255/1.272; antes 1.246/1.263) |

Reales de los que el genoma lee (los «sin cubrir», 7, no cuentan). Todos los reales lo son con el mismo número de copias.

Los hallazgos de enfermedad, por frecuencia del alelo:

| Frecuencia | Nivel | Hallazgos | Reales | Falsos |
|---|---|---|---|---|
| 0,1-1 % | Fiable | 4 | 4 | 0 |
| 0,01-0,1 % | Con dudas | 1 | 1 | 0 |
| < 0,01 % | Poco fiable | 1 | 0 | 1 |
| sin frecuencia | Poco fiable | 16 | 0 | 16 |

Los 17 falsos son tres variantes, todas Poco fiables por «variante rara leída con chip» (`chip_rare`):

- **ABCC6 rs61731973** (G>C): el chip lee CC en las 15 personas; el genoma, referencia en las 15. Es un cambio G/C, que no se puede
  distinguir de la otra hebra: con probabilidad la sonda da la hebra contraria.
- SDHA rs1061517 (1 persona) y GUCY2D rs61749668 (1 persona): errores sueltos del chip en variantes raras.

Hasta la primera medida del 28-nov salía además **VHL rs5030814** (T>G), GG en las 15 personas, como otra «sonda que falla siempre».
No lo era: el chip (build 36) pone esa línea en 3:10.163.321, que en GRCh37 es 10.188.321, una base antes de la posición de ClinVar
(10.188.322); el «GG» es de la otra posición. Era el fallo 9, y ya no se toma.

Es lo que se esperaba (Weedon et al., BMJ 2021;372:n214, PMID 33589468, comprobada: ya vieron que las variantes muy raras de un chip son falsas casi siempre; con frecuencia de menos del 0,001 %, solo el 16 % se confirmaron al secuenciar) y el programa ya
las baja a Poco fiable: con chip, **lo Fiable de enfermedad era real y lo Poco fiable, falso**. Ya no hay ningún falso Con dudas: el
que había, una clasificación en conflicto de CYP21A2 (rs9378252, falso en una persona y sin cubrir en 3), lo pone el chip en
6:31.973.653 de GRCh37, 32.734 bases antes de la posición de ClinVar (32.006.387): la otra copia del tramo repetido donde está el
pseudogén CYP21A1P. También era el fallo 9.

### 1.2 Lo que da el genoma: ¿lo ve el chip?

**PGP** (hallazgos que da el genoma en las posiciones del chip de la persona; nivel del genoma; medido el 28-nov sobre e7f5b52, con
el genoma sin las llamadas VQLOW, el fallo 9 arreglado y la mitocondria en la rCRS):

| Categoría | Nivel | Del genoma | También en el chip | El chip no la lee | El chip lee la referencia |
|---|---|---|---|---|---|
| Enfermedad | Fiable | 5 | 4 | 1 | 0 |
| Enfermedad | Con dudas | 3 | 1 | 0 | 2 |
| Enfermedad | Poco fiable | 1 | 0 | 0 | 1 |
| Todos | Fiable | 11 | 10 | 1 | 0 |
| Todos | Con dudas | 139 | 133 | 4 | 2 |
| Todos | Poco fiable | 1.134 (28-nov, 1.125; antes, 1.123) | 1.112 (28-nov, 1.103; antes, 1.101) | 21 | 1 |

Los 9 de más del 29-nov (sobre a755161, fallo 16) son m.73A>G, «otros» Poco fiables, en las 9 personas que lo tienen: Salud lee ya
la mitocondria del 23andMe de build 36 por posición, y la línea del chip (rs3087742) no lleva el rsid de la fila de ClinVar
(rs869183622). El chip los da también, los 9.

Los 2 de más (28-nov sobre e7f5b52) son MT 16223 C>T, «otros» Poco fiables, en hu1F73AB y hu868880: el chip ya los daba; el genoma
leído en las líneas del chip no, porque el 23andMe de build 36 numera la mitocondria sobre la secuencia Yoruba y el banco la tomaba por
la rCRS (el genoma se leía en otra posición, a una o dos bases). Arreglado en el banco (3f25d12).

Los 4 hallazgos de enfermedad que el chip no da: MUTYH rs34612342 (el chip no lo lee), CBS rs5742905 en dos personas (el chip lee la
referencia; la región tiene la duplicación 844ins68, donde el genoma también puede fallar) y VWF rs2363337 (gen con pseudogén). Ninguno
se puede dar por un fallo del chip sin otra prueba.

Hasta la primera medida del 28-nov salían además 7 **GBA1 rs421016** (L444P) en dos copias «del genoma», en 7 de las 15 personas (6 en
el texto del 26-nov), y se tomaron por el pseudogén GBAP1 mal alineado en el genoma. Era el fallo 9: el genoma se lee aquí en las
líneas del chip, el 23andMe de build 36 pone rs421016 en 1:153.451.040, que está en GBAP1 (en GRCh37, 155.184.416; L444P está en
155.205.043), y allí la referencia es G, el alelo de L444P: el genoma da GG porque lee la referencia de GBAP1.

Desde el 26-nov, un hallazgo así en un fichero de secuenciación (VCF, BAM o CRAM) en GBA1 y en los otros genes con pseudogén de la lista
del programa sale **Poco fiable** con el motivo «pseudogén» y el aviso de la tarjeta (ClinVar lo clasifica Fiable y la lectura lo baja).
Esta tabla no lo muestra porque el genoma se lee aquí en las posiciones del chip, con el formato de 23andMe; lo comprueba una prueba del
programa con un VCF que trae L444P en dos copias.

**GIAB** (el chip del banco, sin errores, frente al VCF entero; medido el 28-nov sobre ab12883, con los fallos 9 y 10 arreglados): el
chip da 183 hallazgos, **los 183 también en el genoma** (mismas copias), ninguno falso. El genoma da 247; los 64 que faltan **no están
en las posiciones del chip**. De enfermedad, el chip ve 1 de los 4, PLG rs73015965 (HG001, Fiable, real); PAH rs5030860, TPP1
rs56144125 (HG001) y F11 rs121965063 (HG002) no están en sus posiciones. En la primera medida del 28-nov el chip del banco no tenía la
posición de PLG ni la buena de L444P (fallo 10) y daba **2 falsos Fiables**, GBA1 L444P en dos copias en HG001 y HG002 (fallo 9). El chip del banco es un
23andMe antiguo con las posiciones que conoce 1000 Genomes; los chips nuevos llevan sondas de variantes raras de ClinVar que verían más
(y fallarían más, como en 1.1).

### 1.3 Pruebas clásicas

Medido el 28-nov sobre main 5876ce5 (cambia solo HLA-DQ2.5: el genoma sin las llamadas VQLOW deja de leerla en una persona) y sobre
ab12883, con los fallos 9 y 10 arreglados: igual en el PGP; en GIAB, ver abajo. Otra vez sobre e7f5b52, con las pruebas clásicas y el
ABO buscando el rsid solo en su posición (como Salud): igual en el PGP y en GIAB, prueba a prueba.

| Prueba | PGP: leída en los dos | Igual | Nivel del chip |
|---|---|---|---|
| APOE | 11 de 15 | 11/11 | Con dudas |
| F5 Leiden, HFE C282Y, SERPINA1 Z y S, G6PD A− y mediterránea, BCHE atípica | 15 de 15 | 15/15 cada una | Fiable |
| HFE H63D, BCHE K | 15 de 15 | 15/15 | Con dudas |
| Lactasa | 15 de 15 | 15/15 | Poco fiable |
| HLA-DQ2.5 / DQ8 | 13 / 2 de 15 (antes 14 / 2) | 13/13 y 2/2 | sin nivel |
| ABO | 15 de 15 | 15/15 | sin nivel |
| F2 G20210A | 0 (no la lee ninguno de estos chips) | — | — |

Con GIAB, el VCF entero solo trae las variantes. Antes del 26-nov las pruebas que dependen de leer la referencia salían «sin probar» (12
de 15 en HG002); ahora el programa sabe que es un genoma entero y da por referencia lo que no trae (ver «Fallos encontrados», 3): se leen
13 de 15 en HG001 y en HG002, y coinciden con el chip en las 11 de cada persona que lee también el chip (28-nov sobre ab12883, como el
26-nov; en la primera medida del 28-nov, 9: faltaban F2 G20210A y SERPINA1 Z en el chip del banco, fallo 10). Quedan sin probar las dos de G6PD (ese VCF no trae el X).

### 1.4 Genotipos del chip frente al genoma

En las 15 parejas, 13.956.249 posiciones leídas por los dos: **8.281 distintas (0,059 %)**; de ellas, 2.235 son el chip dando un alelo
donde el genoma es referencia/referencia (de 7.056.775 posiciones así, el 0,03 %). El chip no leyó 112.783 posiciones y el genoma 485.073
(21.727 más que antes: las que el genoma leyó con calidad baja, VQLOW, que no cuentan como verdad desde el 26-nov por la noche; contándolas,
como antes, 13.977.976 posiciones y 8.885 distintas, el 0,064 %: 604 de esas diferencias estaban en llamadas VQLOW). El 28-nov se
volvieron a escribir con `pgp_wgs_at_chip.py` los ficheros `wgs_at_chip/*.txt` (ya sin las VQLOW) y salen las mismas cifras; lo que da
pasarlos por el programa está en 1.2, 1.3, 2.2 y 3.2.

28-nov sobre e7f5b52, con la mitocondria del 23andMe de build 36 pasada a la rCRS (`chip-sites` y `pgp_wgs_at_chip.py` otra vez):
**13.956.430 posiciones leídas por los dos y 8.241 distintas (0,059 %)**; 2.235 con el chip dando un alelo donde el genoma es
referencia/referencia (de 7.056.776); el genoma no leyó 484.892. Son 181 posiciones leídas más y 40 diferencias menos, todas de la
mitocondria: antes el genoma se miraba en otra posición, a una o dos bases.

**Medido el 28-nov sobre 81183e8**, con el genoma escribiendo la referencia de la mitocondria (fallo 14): **13.994.233 posiciones
leídas por los dos y 8.420 distintas (0,060 %)**; 2.414 con el chip dando un alelo donde el genoma es referencia/referencia (de
7.094.579); el genoma no leyó 447.089. Son 37.803 posiciones más, todas de la mitocondria (en las líneas de la mitocondria de los 15
ficheros, `--` en 350 de 39.616; antes, en casi todas), y 179 diferencias más, también de la mitocondria: de 183 posiciones
mitocondriales distintas, 136 son el chip dando la base complementaria de la del genoma (la otra hebra), y casi todas están en 12
posiciones que salen distintas en 13-15 de las 15 personas (208, 300, 469, 5820, 5877, 10388, 14290, 14422, 15072, 16179, 16180 y
16392; 16179 y 16180, en el tramo de C cerca de 16184). Este
recuento solo da la vuelta a la hebra donde no conoce la referencia, que hasta ahora era toda la mitocondria; los apartados del programa
sí la tienen en cuenta en un chip (Salud, `dosage`; Haplogrupos, `resolve_strand`). Lo que da pasarlos por el programa está en 1.2, 2.2 y
3.2.

**Medido el 29-nov sobre a755161**, con la otra hebra del chip contada como igual también en la mitocondria (fallo 18; la misma regla
que Haplogrupos, sin dar la vuelta donde la referencia y el genoma son una pareja complementaria): **13.994.233 posiciones leídas por los
dos y 8.285 distintas (0,059 %)**; 2.282 con el chip dando un alelo donde el genoma es referencia/referencia (de 7.094.579). Son 135
diferencias menos, todas de la mitocondria: de 183 (en 18 posiciones) a 48 (en 6). Se van las de 208, 469, 5820, 5877, 10388, 14290,
14422, 15072 y 16392 (13-15 personas cada una) y tres sueltas; quedan 300, 16179 y 16180 en las 15, que no son la otra hebra (fallo 20),
y 456, 14470 y 16181 en una persona cada una. Lo demás, igual (las posiciones del chip, `chip-sites`, salen idénticas: fallo 19).

**Medido el 29-nov sobre 0d85c45**, con las tres sondas del fallo 20 sin leer: **13.994.188 posiciones leídas por los dos y 8.240
distintas (0,059 %)**; 2.237 con el chip dando un alelo donde el genoma es referencia/referencia (de 7.094.534); el chip no leyó 112.828.
Son las 45 líneas de esas sondas (3 en cada una de las 15 personas), que eran 45 diferencias: la mitocondria pasa de 48 distintas a 3
(456, 14470 y 16181, una persona cada una). Lo demás, igual.

**Medido el 29-nov sobre 97ad3a6**, con el genoma escribiendo una sola letra en la mitocondria donde el chip no leyó (fallo 21): igual,
byte a byte (13.994.188 posiciones leídas por los dos y 8.240 distintas); este recuento solo mira donde leen los dos.

**Medido el 29-nov sobre e55b720**, con el genoma escribiendo una sola letra en el X y el Y de los hombres donde el chip no leyó
(fallo 22): igual, byte a byte, por lo mismo.

## 2. Fármacos

### 2.1 Frente al consenso de GeT-RM

Fenotipo igual al de consenso, por gen y nivel (muestras con fenotipo de consenso). **Con el nivel de CPIC** (26-nov por la noche: la
fuerza de la evidencia de la función de los alelos que CPIC gradúa, bajada por la lectura; un alelo sin grado es neutral; «sin nivel»
cuando no gradúa ninguno de los dos). Medido el 28-nov sobre ab12883, con los ficheros de GeT-RM escritos otra vez y todas las
posiciones del chip (fallo 10 arreglado): igual que el 26-nov por la noche, casilla a casilla. Con el chip, otra vez sobre e7f5b52
(CPIC, NAT2 y BCHE toman la línea del rsid solo en su posición): igual, caso a caso.

| Gen | Chip: Fiable | Chip: Con dudas | Chip: Poco fiable | Chip: sin nivel | Completo: Con dudas | Completo: Poco fiable | Completo: sin nivel |
|---|---|---|---|---|---|---|---|
| CYP2B6 | — | 97 % (32/33) | 1/2 | 100 % (18/18) | 97 % (32/33) | 1/3 | 100 % (17/17) |
| CYP2C19 | — | **100 % (62/62)** | 10/10 | — | 100 % (62/62) | 10/10 | — |
| CYP2C9 | — | 100 % (22/22) | — | 96 % (47/49) | 100 % (21/21) | 1/1 | 96 % (47/49) |
| CYP2D6 | — | — | — | sin diplotipo (91) | — | — | sin diplotipo (91) |
| CYP3A5 | — | — | — | 92 % (54/59) | — | — | 92 % (54/59) |
| DPYD | — | 81 % (34/42) | 0/1 | 91 % (20/22) | 97 % (34/35) | 7/7 | 100 % (18/18) |
| NAT2 | **100 % (38/38)** | 4/6 | — | — | 4/6 | — | — |
| NUDT15 | — | — | — | sin diplotipo (11) | 73 % (8/11) | — | — |
| SLCO1B1 | — | 100 % (47/47) | 3/6 | — | 95 % (42/44) | 2/8 | — |
| TPMT | — | 88 % (60/68) | 1/1 | — | 100 % (64/64) | 5/5 | — |
| UGT1A1 | — | — | — | 40 % (18/45) | — | — | 40 % (18/45) |
| **Todos** | **100 % (38/38)** | **93 % (261/280)** | 75 % (15/20) | 81 % (157/193) | 97 % (267/276) | 76 % (26/34) | 82 % (154/188) |

Con todas las posiciones y con el chip, todo igual que el 26-nov. En la primera medida del 28-nov al chip del banco le faltaban 152
posiciones de estos genes (fallo 10, ya arreglado: vuelven a ser 2.100) y salían 7 aciertos menos en neto (464 de 533): TPMT\*2 (rs1800462; HG00133 y HG01083, \*1/\*2 → \*1/\*1), DPYD\*2A (rs3918290; HG00185 y
NA20901, Intermedio → Normal), CYP2C9\*5 (rs28371686; NA18519 y NA19908, \*1/\*5 → \*1/\*1, sin nivel) y CYP2C19\*9 y \*39 (NA19466,
NA19143 y NA19213, que salían Poco fiables y pasaban a \*1/\*1 Con dudas). Con las posiciones de vuelta, esas muestras dan otra vez el
diplotipo de GeT-RM.

Con el alelo sin grado neutral, 148 casos gen-muestra de GeT-RM ganan nivel (74 con el chip y 74 con todas las posiciones: CYP2B6,
CYP2C9 y DPYD con un alelo graduado frente al de referencia; casi todos Con dudas) y ninguno cambia de nivel. Con la regla estricta de
antes (sin nivel si un alelo no tenía grado): chip Con dudas 94 % (198/211), Poco fiable 75 % (15/20), sin nivel 84 % (220/262);
completo 97 % (205/212), 77 % (23/30) y 86 % (219/256).

Con todas las posiciones, Fiable es también NAT2, 38 de 38. Los totales por gen no cambian con el nivel (completo 90 %, 485 de 536;
chip 89 %, 471 de 531, el 26-nov y el 28-nov sobre ab12883; 87 %, 464 de 533, en la primera medida del 28-nov, sin las posiciones del
fallo 10). El diplotipo exacto con el chip, 74 de cada 100 (353 de 479; 72 en la primera medida del 28-nov). Poco fiable es ahora lo que CPIC da con evidencia «Limited»: CYP2C19 \*35, \*39, \*4, \*9, \*13 y \*15; SLCO1B1 \*20, \*24,
\*32…; TPMT \*24, \*40, \*46; CYP2B6 \*22; CYP2C9 y DPYD raros. Lo que no se lee (UGT1A1 \*28, CYP2D6, NUDT15 con chip), que antes
llenaba Poco fiable, va ahora sin nivel o sin diplotipo. Por qué casi nada sale Fiable: CPIC da «Definitive» o «Strong» a los alelos
de siempre (CYP2C19 \*1, \*2, \*17; TPMT \*1, \*3; SLCO1B1 \*1, \*5, \*15, \*37), pero al chip le falta alguna posición del gen y la
lectura lo baja a Con dudas (con el aviso de la tarjeta).

Con el nivel de antes (el que ponía el programa según lo leído; medida de la tarde):

| Gen | Chip: Fiable | Chip: Con dudas | Chip: Poco fiable | Chip: todos | Completo: Con dudas | Completo: todos |
|---|---|---|---|---|---|---|
| CYP2B6 | — | 98 % (50/51) | 1/2 | 96 % (51/53) | 98 % (49/50) | 94 % (50/53) |
| CYP2C19 | — | **100 % (70/70)** | 2/2 | 100 % (72/72) | 100 % (70/70) | 100 % (72/72) |
| CYP2C9 | — | 97 % (69/71) | — | 97 % (69/71) | 97 % (69/71) | 97 % (69/71) |
| CYP2D6 | — | — | sin diplotipo (91) | — | — | — |
| CYP3A5 | — | 92 % (54/59) | — | 92 % (54/59) | 92 % (54/59) | 92 % (54/59) |
| DPYD | — | 83 % (54/65) | sin diplotipo (15) | 83 % (54/65) | 98 % (59/60) | 98 % (59/60) |
| NAT2 | **100 % (38/38)** | 4/6 | — | 95 % (42/44) | 4/6 | 95 % (42/44) |
| NUDT15 | — | — | sin diplotipo (11) | — | **73 % (8/11)** | 73 % (8/11) |
| SLCO1B1 | — | 98 % (50/51) | 0/2 | 94 % (50/53) | 92 % (44/48) | 85 % (44/52) |
| TPMT | — | 88 % (60/68) | 1/1 | 88 % (61/69) | 100 % (66/66) | 100 % (69/69) |
| UGT1A1 | — | 100 % (18/18) | 0 % (0/27) | 40 % (18/45) | 100 % (18/18) | 40 % (18/45) |
| **Todos** | **100 % (38/38)** | **93 % (429/459)** | 12 % (4/34) | 89 % (471/531) | 96 % (441/459) | 90 % (485/536) |

Cifras del 26-nov por la tarde, con CYP2C19\*2 y NUDT15\*3 ya arreglados (antes: CYP2C19 64 % Con dudas, CYP2B6 90 %, NUDT15 completo
27 %; todos los Con dudas, 87 % con chip y 89 % completo). Con todas las posiciones, NAT2 sigue siendo el único Fiable (38/38) y lo Poco
fiable acierta 6 de 39. El diplotipo exacto coincide menos (74 de cada 100 con el chip; antes 68) que el fenotipo, sobre todo por los
nombres: CYP2B6, SLCO1B1 y NAT2 dan otro alelo con la misma función
(CYP2B6 \*9 por \*6, porque ni el chip ni la fase 3 tienen rs2279343, la segunda variante de \*6; SLCO1B1 \*37 por \*1, que en la tabla de GeT-RM usa la
nomenclatura antigua; NAT2 \*16 por \*5…).

**VKORC1 −1639G>A** (rs9923231, warfarina): el genotipo que enseña el programa es el de GeT-RM en 60 de 60 muestras, con chip y completo.

**Por qué falla cada gen**:

- **CYP2C19** (arreglado el 26-nov): antes, los 24 portadores de \*2 de GeT-RM salían sin \*2 (\*1/\*2 como \*1/\*1, Normal en vez de
  Intermedio; \*2/\*2 como Normal en vez de Lento), con chip y con todas las posiciones. Ahora aciertan las 72 muestras.
- **NUDT15** con todas las posiciones (arreglado el 26-nov): antes \*3 (rs116855232) no salía y 8 de 11 portadores salían Normales. Ahora
  aciertan 8 de 11; los 3 que fallan llevan \*6 o \*9, que solo se definen por la repetición GAGTCG, que el programa no lee (la tarjeta lo
  dice). Con chip no sale diplotipo (Poco fiable): el chip del banco no tiene rs116855232.
- CYP3A5 \*7 (una inserción), TPMT \*16, \*21, \*40, \*46…, CYP2C9 \*6 (una deleción) y DPYD \*13 (c.1679T>G): el chip no tiene esas
  posiciones y el programa da el alelo normal **Con dudas**, avisando de las posiciones que faltan. Con todas las posiciones, TPMT y DPYD
  aciertan casi siempre.
- UGT1A1 \*28 es una repetición TA que un chip no lee: sale «Indeterminado» Poco fiable (bien).
- CYP2B6 \*18 no salía (mismo fallo que CYP2C19\*2; arreglado el 26-nov): CYP2B6 pasa de 89 a 96 de cada 100 con el chip.

### 2.2 Chip frente a genoma de la misma persona (PGP)

Medido el 28-nov sobre main 5876ce5, sobre ab12883 y sobre e7f5b52 (igual), con el genoma ya sin las llamadas VQLOW: igual que el 26-nov salvo un diplotipo Poco fiable
(hu448C4B, SLCO1B1 \*15/\*20 en el chip y \*15/\*37 en el genoma, con la misma función).

| Nivel del chip | Genes con fenotipo en el genoma | Diplotipo igual | Fenotipo igual | Con el nivel de antes |
|---|---|---|---|---|
| Fiable | 12 | 100 % (12/12) | **100 % (12/12)** | 38/38 |
| Con dudas | 65 | 98 % (64/65) | 100 % (65/65) | 99 % (143/145) |
| Poco fiable | 7 | 6/7 (antes 7/7) | 7/7 | 9/9 |
| sin nivel | 108 | 97 % (105/108) | 98 % (106/108) | — |

Con el nivel de CPIC y el alelo sin grado neutral (26-nov por la noche; la columna de la derecha, el nivel de antes): ganan nivel 18
genes de las 15 personas (CYP2B6 6, CYP2C9 5, DPYD 5, ABCG2 2). Los dos fenotipos distintos, los dos sin nivel:
CYP2C9 \*1/\*3 en el genoma y \*1/\*1 en el chip (hu3CAB43) y CFTR R75Q, que el chip no lee. Antes del
26-nov chip y genoma coincidían también en el fallo de CYP2C19\*2 (no lo daba ninguno), así que esta comparación no lo veía; ahora 6 de las
15 personas llevan \*2 en los dos (las mismas cifras de la tabla, medidas otra vez el 26-nov por la tarde).

**MT-RNR1** (28-nov sobre fc6b9d4): con el build 36 del chip se lee ya por posición, pasada a la numeración Yoruba (antes solo por
el rsid: 2-3 posiciones de 22; ahora 8-10). El chip da m.951G>A en huC92BC9 y m.930G>A en hu76CAA5, que el genoma de cada uno lleva
(`wgs_at_chip/<huid>.raw.tsv`, A en 951 y en 930); m.1189T>C de hu868880, como antes (el genoma no lee esa posición); los otros 12,
Reference/Reference. El fichero del genoma en las posiciones del chip no trae la referencia de la mitocondria (`--`, ver «Fallos
encontrados», 12), así que MT-RNR1 no entra en la tabla (sin fenotipo en el genoma); CPIC no da fenotipo a MT-RNR1 en ninguno.
**Medido el 28-nov sobre 81183e8**, con el genoma escribiendo ya la referencia (fallo 14): el genoma lee MT-RNR1 en 8-10 posiciones de
22 (antes 0-1) y da el mismo diplotipo que el chip en **14 de las 15 personas** (m.951G>A en huC92BC9, m.930G>A en hu76CAA5 y
Reference/Reference en 12); en hu868880 el chip da m.1189T>C y el genoma no lee esa posición (`?`) y da Reference/Reference con 8. La
tabla no cambia (CPIC sigue sin dar fenotipo a MT-RNR1).

**GIAB**, chip del banco frente al VCF entero (28-nov: igual): el mismo fenotipo en los 26 genes que leen los dos (antes del 26-nov,
9, porque el VCF casi no se leía); el VCF no lee CYP2D6, G6PD, HLA-A, HLA-B ni MT-RNR1, y el chip del banco no lee CACNA1S ni NUDT15.
HG001 (NA12878) tiene diplotipo en GeT-RM: el VCF entero da el mismo en CYP2B6 (\*1/\*1), CYP2C9 (\*1/\*2), CYP2C19 (\*1/\*2), CYP3A5
(\*3/\*3), NAT2 (\*4/\*5), SLCO1B1 (\*1/\*15) y TPMT (\*1/\*1), y el mismo fenotipo en DPYD (GeT-RM \*1/(\*4); el programa, \*4/\*5,
Normal).

## 3. Rasgos

### 3.1 Frente a lo que declaran (PGP, 120 personas)

| Rasgo | Fiable | Con dudas | Poco fiable | Todos |
|---|---|---|---|---|
| Ojos | 66 % (49/74) | 79 % (11/14) | 0 % (0/10) | 61 % (60/98) |
| Ojos azules o marrones | **100 % (49/49)** | 100 % (11/11) | — | 100 % (60/60) |
| Ojos verdes o avellana | **0 % (0/25)** | 0/3 | 0 % (0/10) | 0 % (0/38) |
| Pelo | 67 % (14/21) | 61 % (30/49) | 62 % (13/21) | 63 % (57/91) |
| Grupo ABO (sin nivel) | | | | 97 % (97/100) |

- **Gris** (26-nov por la noche): los ojos grises ya no cuentan. Los autores de IrisPlex (Rotterdam: tres clases, azul, intermedio
  y marrón, «según el color predominante»; Liu et al., PLoS Genet 2010) no dicen en qué clase va el gris, y los estudios que usan
  HIrisPlex-S no coinciden: unos lo ponen en azul (un estudio italiano de Sci Rep 2022, doi 10.1038/s41598-022-17208-w,
  leído: «blue (including blue-grey and sky-blue)») y otros en intermedio (un estudio español de Genes 2024, 15(10):1330, según un
  buscador; la web de la revista no dejó leerlo). El artículo de HIrisPlex-S (Chaitanya et al. 2018) y la web de HIrisPlex-S no se han
  podido leer el 26-nov (pago y sin respuesta). Antes se contaban como azules: 7 personas («blue-grey», «grayish-blue»,
  «grey»…), las 7 previstas azules Fiables. Sin ellas, ojos Fiables con ojos azules o marrones, 49 de 49 (antes 56 de 56). El texto de
  la tarjeta («intermedios: verdes o avellana») ya no nombra el gris.
- **Ojos**: el modelo no da nunca «intermedio»; a los 38 con ojos verdes o avellana les da azul (24) o marrón (14), y 25 de ellos Fiables.
  Los Poco fiables son todos ojos intermedios: el nivel bajo sí avisa en esos casos, pero no en la mayoría.
- **Pelo**: castaño leído como rubio 25 veces (5 Fiables), negro como castaño 5. El modelo de HIrisPlex-S tiene AUC de 0,80 para rubio y
  castaño; los niveles casi no separan aciertos de fallos. 7 personas sin resultado porque al chip le faltan rs2402130 y rs2378249.
- **ABO**: los 3 fallos dicen B o AB en la encuesta y el programa da A. Para huC92BC9, que es una de las parejas, el genoma completo es
  también referencia en las dos posiciones del alelo B (rs8176746 y rs8176747): falla la encuesta, no el programa. Las otras dos no
  tienen genoma.
- Los 120 ficheros dan los mismos aciertos en build 36 y 37.
- Vuelto a medir el 28-nov sobre e7f5b52 (el ABO de Rasgos toma la línea del rsid solo en su posición): igual, persona a persona.
- Los niveles de ojos y pelo no se han cambiado el 26-nov; desde la noche, las tarjetas enseñan esta tabla aparte como «Aciertos
  medidos» (ver «Fallos encontrados», 5 y 6).

### 3.2 Chip frente a genoma de la misma persona

En las 15 parejas del PGP y las 2 de GIAB, los 17 rasgos con resultado en los dos (ojos, pelo, cafeína, alcohol, oreja, sabor amargo,
lactasa, ACTN3, EDAR, pelo rizado, calvicie, pecas, piel SLC24A5 y SLC45A2) y los 14 grupos sanguíneos salen **iguales siempre**. Vuelto a
medir el 26-nov por la tarde y el 28-nov sobre main 5876ce5, sobre ab12883 y sobre e7f5b52 (443 resultados del PGP y 55 de GIAB con resultado en los dos): igual; con el VCF entero de HG001 el color de piel ya no sale (ver «Fallos encontrados», 3), y el chip del
banco tampoco lo da.

## Formatos de fichero

Los 12 ficheros del banco en cada formato frente a su 23andMe (medido el 28-nov sobre e7f5b52, con los ficheros escritos otra vez y la
mitocondria en la rCRS; Fármacos, medido el 28-nov sobre fc6b9d4, con el fallo 12 arreglado; todo otra vez, **medido el 28-nov sobre
81183e8**, con los fallos 13 y 14 arreglados: igual fichero a fichero, y dos formatos más, los de la mitocondria del `chrM` de hg19):

| Formato | Hallazgos de Salud iguales | De más | Con otro nivel | Genes de Fármacos iguales | Rasgos iguales |
|---|---|---|---|---|---|
| AncestryDNA | 100 % (1.003/1.003) | 0 | 0 | 100 % (240/240) | 100 % (216/216) |
| MyHeritage | 100 % | 0 | 0 | 100 % | 100 % |
| LivingDNA | 100 % | 0 | 0 | 100 % | 100 % |
| VCF GRCh37 | 100 % | 0 | 0 | 100 % | 100 % |
| VCF GRCh38 | 100 % | 0 | 0 | 100 % (sobre e7f5b52, 95 %: 228/240) | 100 % |
| FamilyTreeDNA | 99 % (995/1.003) | 0 | 0 | 95 % (228/240) | 100 % |
| VCF GRCh37 con el `chrM` de hg19 (nuevo) | 100 % (antes, 100 %) | 0 (antes, 77) | 0 | 100 % (antes, 99 %: 238/240) | 100 % |
| 23andMe de build 37 con la mitocondria de hg19 (nuevo) | 100 % (antes, 100 %) | 0 (antes, 77) | 0 | 100 % (antes, 99 %: 238/240) | 100 % |

Los dos formatos nuevos (fallo 13) los escribe `tools/accuracy/chrm_hg19.py` a partir de los del banco, que no tenía ningún fichero
así: el VCF GRCh37 de cada persona con la mitocondria como `chrM` de 16.571 bases en la cabecera y las posiciones en la numeración de
la secuencia Yoruba, y su 23andMe con la mitocondria en esa numeración y nada en la cabecera que lo diga (el programa solo lo puede saber
por las bases leídas). Con el programa de antes (9895bc8) salían en los dos, en las 12 personas, **77 hallazgos falsos de la
mitocondria** (40 Fiables, 25 Con dudas y 12 Poco fiables; MT 7445A>G, 7275T>C, 9191T>C, 13514A>G, 5513G>A y 11232T>C en las 12,
12706T>C en 4 y 3922G>T en 1: la base de la persona leída dos o una posición más allá) y MT-RNR1 en otras bases (6 posiciones de 22 en
vez de 9), Reference/Reference en las 12, sin el m.663A>G de HG01565 y NA18939. Con 81183e8, lo mismo que su 23andMe de la rCRS en todo,
también el haplogrupo mitocondrial (que ya salía igual antes). Lo dicen las bases leídas: en los dos, el programa decide la numeración
Yoruba sin duda. La comparación, con `python -I tools/accuracy/chrm_hg19.py %B% compare formats_hdt` (y `compare
antes-arreglo-chrm-hg19/formats_hg19` para lo de antes).

Con fc6b9d4 los cinco formatos en GRCh37 con mitocondria (23andMe, AncestryDNA, MyHeritage, LivingDNA y VCF GRCh37) dan MT-RNR1 como el
VCF GRCh38: Reference/Reference en 10 personas y m.663A>G, Poco fiable, en HG01565 y NA18939 (9 posiciones leídas de 22 en todos). Los 12
de FamilyTreeDNA son MT-RNR1, uno por persona: ese formato no trae la mitocondria («sin posiciones leídas»), como los 8 hallazgos de
Salud de abajo; sobre ab12883 salía 100 % porque MT-RNR1 no salía con ningún formato en GRCh37.

Antes del arreglo (28-nov sobre e7f5b52), los 12 genes de Fármacos que cambiaban con FamilyTreeDNA y el VCF GRCh38 eran MT-RNR1, uno por
persona, y el que falla es el 23andMe (con AncestryDNA, MyHeritage, LivingDNA y el VCF GRCh37, que dan lo mismo): **m.951G>A en las 12
personas**, Poco fiable, cuando la fase 3 de 1000 Genomes da la referencia en 951 en las 12. El VCF GRCh38 da Reference/Reference en 10 y
m.663A>G (el de los haplogrupos A) en HG01565 y NA18939; FamilyTreeDNA no trae la mitocondria. Era el fallo 12, del programa: antes de
3f25d12 los ficheros del banco tenían la mitocondria corrida una o dos bases, MT-RNR1 no salía con ningún formato en GRCh37 y no se veía.

Los 8 que faltan con FamilyTreeDNA son de la mitocondria, que ese formato no trae. Son 1.003 hallazgos, como el 26-nov; en la primera
medida del 28-nov salían 1.015: **GBA1 L444P en dos copias, falso**, en las 12 personas y los 7 formatos (fallo 9; Fiable en los chips
y Poco fiable por «pseudogén» en los dos VCF, los 12 «con otro nivel» de entonces). Igual que en la parte 1: el banco escribe en cada formato
las posiciones del mismo 23andMe, así que lo que se mide es la lectura del fichero, no otro chip. Los 120 chips reales del PGP son todos de
23andMe (v3, v4 y v5).

## Fallos encontrados

Lo encontrado en la medida de la mañana (sin cambiar el programa) y, debajo de cada uno, lo que se ha hecho el 26-nov por la tarde. Los
arreglos están en la rama `worktree-agent-ab4a2f5c435487850` (un commit por fallo).

1. **CYP2C19\*2 no se llama nunca** (error, grave). En `crates/dna-health/src/cpic.rs` (bucle de candidatos de `analyse_with`, la línea
   `let snv = !structural && … "ACGT".contains(va.as_str())`), un alelo solo es candidato si todas sus variantes son una base A, C, G o T.
   La tabla de CPIC define CYP2C19\*2 con códigos IUPAC («R» = A o G en rs12769205, rs58973490 y rs3758581: la posición puede tener
   cualquiera de las dos), así que \*2 se trata como «tipo de alelo que no se ve» y se salta. Pasa igual con CYP2C19\*4 y \*35, CYP2B6\*18,
   SLCO1B1\*45 y CYP2C9\*36 (y 15 alelos de CYP2D6, que no se lee). Efecto: los 24 portadores de \*2 de GeT-RM salen Normales (o Rápidos
   con \*17) Con dudas; CYP2C19 es el gen del clopidogrel.
   **Arreglado el 26-nov.** Las notas de las tablas de alelos de CPIC (CYP2C19 y NUDT15, files.cpicpgx.org, leídas el 26-nov) dicen qué es
   un código IUPAC ahí: un «cambio ambiguo», una variante que llevan algunos subalelos del alelo y otros no. Ahora una posición así, si
   incluye la referencia, no decide el alelo: no hace falta leerla y, si el fichero trae la variante, se la queda ese alelo (CYP2C19\*4
   con el −806T de \*17 en la misma copia, el \*4B, sale \*4 y no \*4 más \*17). CYP2C19 pasa de 65 a 100 de cada 100 en GeT-RM, con chip y
   con todas las posiciones; CYP2B6, de 89 a 96.
2. **NUDT15\*3 no se llama nunca** (error). Mismo sitio: \*3 lleva en la tabla, además de rs116855232, la repetición rs746071566 con el
   valor «GAGTCG(3) or GAGTCG(4)», que no es una base; y \*2 no tiene posiciones en la tabla. Con todas las posiciones, 8 de 11 portadores
   de GeT-RM salen Normales Con dudas (tiopurinas; \*3 es frecuente en Asia oriental).
   **Arreglado el 26-nov.** La repetición de \*3 es también un cambio ambiguo («(3)», la referencia, o «(4)»): ya no impide reconocer \*3
   por rs116855232, y la tarjeta del gen lo dice (nota «repeat_not_read»). \*2 no tiene posiciones porque CPIC lo ha pasado a subalelo de
   \*3 (registro de cambios de la tabla de NUDT15, enero de 2026): ya no se cuenta como alelo que no se ve. NUDT15 completo pasa de 3 a 8
   de 11; los 3 que fallan son \*6 y \*9, que solo se definen por la repetición, que un chip o un VCF leído posición a posición no da.
3. **Un VCF con solo las variantes casi no se lee en Fármacos ni en las pruebas clásicas** (comportamiento, no error de código). Los VCF de
   un genoma suelen traer solo las posiciones donde la persona difiere de la referencia (GIAB, y los de las empresas de secuenciación). El
   programa no da por referencia una posición que el VCF no trae: con HG002, 13 de 20 genes de Fármacos «sin posiciones leídas» y 12 de 15
   pruebas clásicas «sin probar»; con HG001, CYP2C19 sale de 2 posiciones de 43. Una opción «este VCF es un genoma entero: lo que no está
   es referencia» lo resolvería (con cuidado con las regiones no leídas).
   **Arreglado el 26-nov.** El programa decide qué quiere decir una posición que el VCF no trae (`Genome::listing` y
   `Genome::absent_is_reference`), y lo usan Fármacos (CPIC, NAT2 y BCHE), las pruebas clásicas, el ABO y Rasgos:
   - **gVCF** (con bloques de referencia): la referencia dentro de los bloques leídos como 0/0; fuera, o en un bloque `./.`, sin probar;
   - **genoma entero**: 2 millones de variantes o más en los autosomas y al menos 200 por millón de bases en cada uno de los 22 (un genoma
     tiene 3,5-5 millones y unas 1.000 por millón; un exoma, menos de 100.000 y menos de 50 por millón). Entonces una posición que no trae
     es la referencia si tiene variantes a menos de 50 kb a cada lado (un tramo sin ninguna es más fácil que no se haya leído) y ningún
     registro, como una deleción, la cubre. HG001 y HG002 de GIAB salen así;
   - **lo demás** (un exoma, un panel, un trozo de genoma): no se puede saber; nada se da por referencia y Fármacos, las pruebas clásicas
     y la ficha del fichero en Inicio avisan de que el fichero solo trae variantes y de que lo que no trae no se ha probado. El programa no
     tiene las regiones de captura de los exomas, así que en un exoma no se da nada por referencia.
   Cada gen de CPIC dice si se han tomado posiciones por la referencia (nota «absent_as_reference», y el gen queda Con dudas) o si el
   fichero solo trae variantes («variants_only»). En GRCh37 la base de referencia no es siempre la de CPIC (que es GRCh38): en rs3758581
   de CYP2C19 es G en GRCh37 y A en GRCh38, y en rs776746 (CYP3A5\*3), C y T. Con un fichero en GRCh37 la base se toma de 1000 Genomes,
   gnomAD exomes y ClinVar GRCh37 (sin las entradas que ClinVar movió de GRCh38, que guardan la base de GRCh38); si no la tiene ninguna, o
   no coinciden, esa posición no se da por referencia (por eso HG001 lee 63 de las 88 posiciones de CYP2C9, no las 88). NAT2 y BCHE tienen
   la misma base en los dos ensamblajes (comprobado en ClinVar y en la fase 3).
   Resultado: con HG002, 1 gen de 20 sin posiciones leídas (MT-RNR1: el VCF no trae la mitocondria) y 2 pruebas clásicas de 15 sin probar
   (las de G6PD: no trae el X); con HG001, CYP2C19 sale de 42 posiciones de 43, y los genes de Fármacos que GeT-RM tiene para NA12878 dan
   su diplotipo. Rasgos y el ABO daban ya por referencia lo que no venía en cualquier VCF de diferencias; ahora solo en un genoma entero
   o un gVCF. Con HG001, el color de piel deja de salir con el VCF entero: rs6119471 no tiene variantes a menos de 50 kb a un lado, así
   que no se da por referencia (antes sí).
4. **Sondas de 23andMe v3 que fallan siempre**: ABCC6 rs61731973 y VHL rs5030814 dan el alelo raro en las 15 personas. El programa ya los
   pone Poco fiables; una lista de sondas malas conocidas los podría quitar.
   **28-nov**: VHL no era una sonda que falla, sino el fallo 9 (el chip da esa línea una base antes de la posición de ClinVar); con el
   arreglo ya no sale. Queda ABCC6.
5. **Ojos intermedios dados como Fiables** (para revisar umbrales): 25 de las 81 predicciones Fiables de ojos son ojos verdes o avellana
   predichos azules o marrones. El nivel mira la probabilidad de la clase ganadora, pero el modelo casi nunca da «intermedio».
6. **Pelo**: el nivel no separa (Fiable 67 %, Poco fiable 62 %).
   **5 y 6, sin cambiar (26-nov): no hay forma de hacerlo con lo que dice la fuente.** El nivel de hoy sale de la probabilidad que da el
   propio modelo de HIrisPlex-S a la clase predicha (0,7 o más, Fiable; de 0,5 a 0,7, Con dudas; menos, Poco fiable), y 0,7 es el umbral
   con el que los autores dan una predicción por buena (Walsh et al. 2012, *Forensic Sci Int Genet* 6:330-340, PMID 21813346,
   comprobada en el resumen: «the empirically established probability threshold of 0.7»; los trabajos que lo usan lo atribuyen a
   Liu et al. 2009, *Curr Biol* 19:R192-R193, PMID 19278628, que no se ha podido leer: muro de pago). Es la verosimilitud del modelo,
   así que cumple la norma; lo que falla es el modelo: da azul o marrón con 0,7 o más a ojos que son verdes o avellana. Lo que publican los autores de cada clase es el AUC (ojos: azul 0,94, intermedio 0,74, marrón
   0,95; pelo: rubio 0,80, castaño 0,72, pelirrojo 0,92, negro 0,83), que dice lo bien que separan una clase de las demás, no que una
   predicción de «azul» falle a menudo con ojos intermedios; la fuente no da ningún umbral de AUC para «Fiable». Con los 120 del PGP:
   - si Fiable pidiera además AUC de 0,85 o más (la regla de antes del 25-nov): los ojos no cambian (azul y marrón pasan los dos); el pelo
     queda Fiable 1 de 1, Con dudas 62 % (43/69), Poco fiable 62 %: sigue sin separar;
   - con AUC de 0,80 o más: ojos igual; pelo Fiable 62 % (8/13), Con dudas 63 % (36/57), Poco fiable 62 %.
   Opciones para que decida el usuario: (a) dejar el nivel como está y enseñar aparte, con otro nombre («Aciertos medidos»), lo medido en
   el PGP (ojos azules o marrones, 56 de 56; verdes o avellana, 0 de 25 Fiables; pelo, 63 de 100); (b) sumar el AUC de los autores al
   nivel con un umbral que elija él (no arregla los ojos); (c) bajar todas las predicciones de ojos a Con dudas porque el modelo no
   distingue la clase intermedia (AUC 0,74), lo que es una inferencia del programa, no algo que diga la fuente; (d) quitar Fiable / Con
   dudas / Poco fiable a ojos y pelo y enseñar solo las probabilidades del modelo.
   **Hecho el 26-nov (noche): opción (a), decidida por el autor.** El nivel sigue siendo el del modelo; las tarjetas de ojos y pelo
   (también al imprimir) llevan aparte un recuadro «Aciertos medidos» con lo de 3.1 para su nivel y para todos juntos, con la fuente
   (PGP, 120 personas, chips de 23andMe) y la fecha; desde la noche, sin los ojos grises (ver 3.1). Las cifras salen de `traits_pgp.jsonl` con `tools/accuracy/aciertos_medidos.py`,
   que escribe `ui/src/assets/measured-accuracy.json`; los textos solo las rellenan. Nociones básicas explica la diferencia
   («Aciertos medidos»).
7. **Pseudogenes con un genoma completo**: GBA1 L444P en dos copias en 6 de 15 genomas de Complete Genomics. Quien suba un VCF así vería
   un hallazgo patogénico Fiable falso; Salud no avisa de los genes con pseudogén (GBA1, CYP21A2, VWF, PMS2…).
   **Arreglado el 26-nov.** En un fichero de secuenciación (VCF, BAM, CRAM; no en un chip), los hallazgos de ClinVar y las predicciones de
   AlphaMissense y CADD en GBA1, SMN1, SMN2, NCF1, CYP21A2, PMS2, HBA1, HBA2, STRC y CYP2D6 llevan el motivo «pseudogén», con un texto que
   explica que una variante de la otra copia puede aparecer como de este gen y que se confirme con una prueba hecha para él. Es un problema
   de lectura: el nivel baja a Poco fiable con el mecanismo de siempre (`source_level` y el aviso ámbar de la tarjeta, que dice el nivel
   de la base). Fuentes, en `PSEUDOGENE_GENES` (`crates/dna-health/src/findings.rs`): GBA1/GBAP1, Toffoli et al., Commun Biol 2022;5:670
   (comprobada); SMN1/SMN2 y NCF1, Wagner et al., Nat Biotechnol 2022;40:672-680 (comprobada en el preprint); CYP21A2, PMS2, HBA1/HBA2,
   STRC y CYP2D6, Mandelker et al., Genet Med 2016;18:1282-1289 (PMID 27228465; comprobado el resumen: un catálogo de las regiones del
   exoma con homología alta, que dan falsos positivos y negativos con lecturas cortas; su lista gen a gen no se ha podido leer, la
   revista pide suscripción). Comprobadas en el resumen, gen a gen: CYP21A2, HBA1/HBA2 y PMS2, Lee et al., Hum Genet 2021;140:477-492
   (PMID 32915251); PMS2 y su pseudogén PMS2CL, Vaughn et al., Hum Mutat 2010;31:588-593 (PMID 20205264); STRC, idéntico al 99,6 % a
   su pseudogén, Mandelker et al., J Mol Diagn 2014;16:639-647 (PMID 25157971); CYP2D6 y su pseudogén CYP2D7, Chen et al.,
   Pharmacogenomics J 2021;21:251-261 (PMID 33462347). Fuera de la lista, los genes con solo algunos
   exones parecidos (PKD1, VWF, CHEK2), donde el aviso caería sobre muchas variantes que se leen bien. Con GIAB no sale ningún hallazgo en
   esos genes; con el genoma del PGP no se ve porque se lee en el formato de 23andMe (ver 1.2).
   **28-nov**: los «6 de 15 genomas» con L444P eran el fallo 9 (el genoma leído en la posición de GBAP1 que el chip de build 36 da a
   rs421016), no un mal alineamiento del genoma. El aviso «pseudogén» sigue siendo para lo que dice la fuente de cada gen: una lectura
   corta de la otra copia puede caer en el gen (lo comprueba la prueba del programa con un VCF).
8. En la herramienta de medida (arreglado): `tabix::fetch_region` (`crates/dna-testbench/src/tabix.rs`) calculaba el final del tramo con el
   índice lineal, que en los VCF de 1000 Genomes queda corto (las variantes estructurales largas hacen que una ventana posterior apunte a un
   registro anterior). En el cromosoma 10 faltaban 2.654 de 8.563 registros, entre ellos CYP2C9\*2 y \*3; ahora pide el doble hasta pasar
   el final. `prepare` usa la misma función para los tramos del X de los ficheros del banco: puede que a esos ficheros les falten registros
   del X (no se ha rehecho `prepare`, para no cambiar los datos de la parte 1). También: `accuracy files` no admitía columnas detrás de la
   ruta y la descarga del PGP fallaba con nombres que ya traían escapes (`%5B`).

Encontrado en la medida del 28-nov y arreglado el mismo día (rama `worktree-agent-a5a768447e990e281`):

9. **GBA1 L444P en dos copias, Fiable, por el rsid de otra posición** (error grave del programa). Arreglado en a2f64fd: una línea cuyo
   rsid es el de ClinVar solo vale si está en la posición de ClinVar (en otro ensamblaje, movida con las cadenas de UCSC), salvo las I/D
   del chip, que solo se cuentan, y la mitocondria (2 bases como mucho); la misma regla en Salud, Fármacos, las novedades de ClinVar,
   los portadores y Familia (`findings::file_lines`). `liftover_grch36` no fallaba: es el 23andMe de build 36 el que pone rs421016 en
   GBAP1.
10. **El chip del banco había perdido posiciones con sonda** (en el banco). Arreglado en ab12883: `getrm-files`, `giab_chip.py` y
    `kgfam build` toman las posiciones del chip de `chip_sites_grch37.tsv` (`accuracy bench-chip-sites`: las 911.234 autosómicas del
    23andMe que tiene 1000 Genomes), no de `truth/`.

Encontrado al revisar el arreglo del fallo 9 y al volver a medir, 28-nov por la tarde (rama `worktree-agent-a38e70977ed57610b`):

11. **Filas de ClinVar con el rsid en otra posición de los chips reales** (revisión del fallo 9; no se recupera ninguna). Con
    a2f64fd la línea de un chip con el rsid de una fila de ClinVar en otra posición ya no vale. `dna-testbench accuracy rsid-elsewhere`
    hace la lista (cada fichero y fila, la línea, la distancia, el genotipo, si se toma ahora y la base de referencia de GRCh37 en las
    dos posiciones según 1000 Genomes, gnomAD, CADD y ClinVar) y `tools/accuracy/rsid_elsewhere.py` la junta por sonda y la mira en el
    genoma de las 15 parejas del PGP (`accuracy/rsid_elsewhere_pgp.tsv` y `rsid_elsewhere_pgp_sondas.tsv`). Con los 120 23andMe reales
    del PGP (56 de build 36, 64 de build 37), 67.821 filas fichero-fila:
    - 65.581 son I/D (3.291 filas de ClinVar, casi todas a 1-5 bases) y 297 de la mitocondria (14 filas, a 1-2 bases): **se siguen
      tomando** (las I/D solo se cuentan);
    - 171 son letras en una fila de ClinVar que es una I/D o un cambio de varias bases (19 filas, a 1-14 bases, solo en 9 chips v5): la
      misma variante escrita de otra manera, pero unas letras no dicen nada de ella; antes de a2f64fd daban «alelos que no cuadran» y
      tampoco contaban;
    - 1.772 de sondas de una base (26 sondas, 43 filas de ClinVar), y **ninguna se puede recuperar con seguridad**: en 15, a 80-32.734
      bases (HBA1 en el sitio de HBA2, MSH2 ×3, MLH1 rs63750603, OTC ×5, COL1A1, COL1A2, VWF, CYP21A2 en CYP21A1P), la otra posición
      tiene la misma base de referencia que la de ClinVar, casi siempre en el mismo gen y a veces con filas de ClinVar propias, todos los
      chips leen esa base y el genoma de las 15 parejas es referencia en las dos: no se puede saber cuál lee la sonda; en VHL rs5030814 y
      MLH1 rs63751664 el chip lee la base de la otra posición y el genoma dice otra cosa en la de ClinVar (15 de 15 y 7 de 7); en GLB1
      rs72555393 la otra posición tiene la base complementaria (leída en la otra hebra sería esa posición); y 8 sondas, de un solo
      chip cada una, tienen la línea en otro cromosoma.
    `findings::file_lines` se queda como está (lo dice su comentario). La misma regla llega en 4d79cb5 a las pruebas clásicas, el ABO
    (Salud, Rasgos y «Tu fichero») y Fármacos (CPIC, NAT2 y BCHE), con `findings::named_line_is_here`: no cambia ninguna cifra medida.
12. **MT-RNR1 falso con un fichero en GRCh37** (error del programa, en Fármacos; **arreglado el 28-nov**, fc6b9d4). `cpic::file_position`
    llevaba la posición de CPIC (GRCh38, la rCRS) a GRCh37 con la cadena de UCSC (`liftover_grch38`), y en hg19 la mitocondria es la
    secuencia Yoruba, corrida hasta dos bases; los ficheros en GRCh37 (23andMe de build 37, AncestryDNA, MyHeritage, LivingDNA, VCF) la
    numeran en la rCRS. Para m.951G>A lee la línea 953: la referencia, T, que en la otra hebra es la A de la variante. Resultado:
    **m.951G>A en dos copias, Poco fiable, en las 12 personas del banco** (con cinco formatos) y en los 23andMe reales de build 37 del PGP
    (probados 3 de 64; 63 de los 64 tienen esa línea con T); y m.663A>G, que tienen HG01565 y NA18939 (el VCF GRCh38 lo da), no sale con
    GRCh37. Comprobado cambiando solo la línea MT 953 del 23andMe de HG00096 a C: MT-RNR1 pasa a Reference/Reference. Ya pasaba en main
    (no viene de estos arreglos); no se veía porque los ficheros del banco tenían la mitocondria corrida (3f25d12). Con un 23andMe de
    build 36 MT-RNR1 no se lee por posición. El arreglo posible, que no se ha hecho: no pasar la mitocondria por la cadena con un fichero
    en GRCh37 (o pasarla con `dna_haplo::mt` si el fichero numera en la Yoruba, como hace el apartado de Haplogrupos).
    **Arreglado el 28-nov** (fc6b9d4). Regla nueva, `dna_core::mt`: una posición de la mitocondria pasa de un ensamblaje a otro con
    `mt::between`, nunca con una cadena: tal cual entre GRCh37 y GRCh38 (rCRS las dos) y con `yoruba_to_rcrs` o `rcrs_to_yoruba` con
    GRCh36 (`yoruba_to_rcrs` era de `dna_haplo::mt`; Haplogrupos lo usa igual). Puesta en todos los sitios que llevaban la mitocondria por
    una cadena: Fármacos (`cpic::file_position`; con build 36, MT-RNR1 se lee ya también por posición), las frecuencias de gnomAD y 1000
    Genomes de las filas de ClinVar de GRCh38 y de las predicciones, las posiciones de un fichero en GRCh37 de las predicciones
    (`extra::sites_on`), la imputación (`dna_impute::to_grch37`: el genoma imputado de un fichero en GRCh38 o en build 36 tenía la
    mitocondria en la Yoruba y se leía luego como GRCh37), el GWAS Catalog de Rasgos y las posiciones de GRCh38 de un BAM o CRAM en GRCh37
    (src-tauri). Salud y Familia no la llevaban por la cadena (en el mismo ensamblaje, en la posición; en otro, por el rsid) y la regla de
    las 2 bases de la mitocondria se queda: hay ficheros en GRCh37 con el `chrM` de hg19 (Yoruba), y esos se leen como si fueran de la
    rCRS en todo salvo en Haplogrupos, que decide la numeración con lo leído (sin cambiar). Antes → ahora (28-nov sobre fc6b9d4):
    formatos, MT-RNR1 de los cinco en GRCh37 igual que el VCF GRCh38 (Fármacos del VCF GRCh38, 228/240 → 240/240); 64 chips reales de
    build 37 del PGP, MT-RNR1 mal leído en 64 → 0; PGP con build 36, MT-RNR1 de 2-3 a 8-10 posiciones leídas, con m.951G>A y m.930G>A
    reales en dos de las 15 parejas; Salud, Rasgos y GeT-RM, iguales caso a caso. Pruebas: m.951G>A y m.663A>G de un 23andMe en GRCh37 con
    una cadena como la de UCSC, sin cadena y en build 36; `mt::between` y la ida y vuelta de las dos numeraciones; la imputación de la
    mitocondria.
    Visto al medir y sin arreglar (del banco, no del programa): `pgp_wgs_at_chip.py` escribe `--` en la mitocondria donde el genoma da la
    referencia (`=` en `raw.tsv`), así que el genoma del PGP en las posiciones del chip casi no lee MT-RNR1 (0 o 1 posición de 22).
    Lo de los ficheros en GRCh37 con el `chrM` de hg19 es el fallo 13 y lo del banco, el 14: **arreglados los dos el 28-nov**.
13. **Mitocondria del `chrM` de hg19 en un fichero en GRCh37** (error del programa, en todos los apartados que leen la mitocondria salvo
    Haplogrupos; **arreglado el 28-nov**, b4a4aed). Desde fc6b9d4 la mitocondria de un fichero se numeraba por su versión: GRCh37, la
    rCRS. Un BAM, CRAM o VCF alineado con hg19 de UCSC tiene `chrM` de 16.571 bases (la secuencia Yoruba), corrida hasta dos bases;
    Fármacos lo leía bien antes de fc6b9d4 por la cadena, y Haplogrupos lo decidía con lo leído. Con el programa de antes, los 24 ficheros
    de prueba (VCF GRCh37 con `chrM` de 16.571 en la cabecera, y 23andMe de build 37 con la mitocondria en la Yoruba sin decirlo; el banco
    no tenía ninguno) dan **77 hallazgos falsos de la mitocondria** (40 Fiables) y MT-RNR1 en otras bases, sin el m.663A>G real de dos
    personas («Formatos de fichero»). Regla nueva, en un solo sitio (`dna_core::mt::decide`, en `Genome::mt` al abrir el fichero): la
    numeración la dicen, por este orden, (1) las bases leídas, cuando lo dicen claro (la base de referencia de cada registro de un VCF o la
    llamada de un chip, en las posiciones donde las dos numeraciones esperan bases de distinta pareja, A/T o C/G, así vale también para la
    otra hebra de un chip: al menos 10, tres de cada cuatro con una y una de cada cinco o menos con la otra; es la idea con la que
    Haplogrupos lo decidía con el árbol, ahora sobre toda la rCRS y para todos los apartados), (2) la longitud del contig en la cabecera
    (VCF `##contig`, BAM o CRAM `@SQ`: 16.569 la rCRS, 16.571 la Yoruba) y (3) la versión (GRCh36 la Yoruba; GRCh37 y GRCh38 la rCRS), lo
    prudente. Queda **dudosa** si las bases leídas contradicen la cabecera, o si sin ninguna de las dos el nombre del contig (`chrM` en
    GRCh37, el de hg19) o las pocas bases leídas apuntan a la otra; entonces el programa no se inventa la numeración: lee en la de la
    versión y lo leído en una posición que cambia entre las dos (pasada la 302) solo **baja** de nivel, con aviso: Fármacos (nota
    `mt_numbering`, Poco fiable, con el nivel de CPIC en la tarjeta) y Salud (motivo `mt_numbering`, Poco fiable, con el nivel de ClinVar);
    donde no hay nivel que bajar (la línea sin rsid de ClinPGx, DPWG y FDA, las predicciones, el GWAS Catalog) no se lee por posición.
    Sitios: Fármacos (`cpic::file_position`), Salud (`findings::file_lines`), `rsid_sites`, `extra::sites_on`, Rasgos (GWAS Catalog),
    la imputación (`dna_impute::to37`, que ahora pasa a la rCRS también la mitocondria de un fichero en GRCh37), la secuenciación
    (`dna_seq::read_alignment`, con la longitud del `@SQ`) y Haplogrupos (toma la numeración de `Genome::mt`). Antes → ahora (28-nov sobre
    81183e8): los 24 ficheros con el `chrM` de hg19, 77 hallazgos de más → 0 y Fármacos 238/240 → 240/240 genes iguales que su 23andMe;
    los 84 de siempre, los 15 chips del PGP, los 120 de Fármacos y Haplogrupos, iguales. Pruebas: la decisión (bases, cabecera, versión,
    nombre y dudas); un VCF GRCh37 con `chrM` de 16.571 y m.663/m.951 en 665/953, uno con `MT` de 16.569 y uno sin longitud (dudoso); un
    chip sin cabecera en la Yoruba; MT-RNR1 de un VCF y de un BAM GRCh37 con el `chrM` de hg19; MT-RNR1 dudoso, Poco fiable con la nota;
    m.3243A>G de Salud con el `chrM` de hg19, con `MT` y dudoso; la imputación.
14. **El genoma del PGP en las posiciones del chip sin la referencia de la mitocondria** (error del banco; **arreglado el 28-nov**,
    81183e8). `pgp_wgs_at_chip.py` solo escribe el `=` del genoma (la referencia) cuando conoce la base de referencia, y la tabla de 1000
    Genomes de `pgp_sites` no la trae en la mitocondria: en las líneas de la mitocondria de los 15 ficheros, `--` en 2.437-2.902 de
    2.459-2.912 por persona. Ahora toma la de la rCRS en la posición de GRCh37 (ya en la rCRS), con el mismo criterio que en los autosomas:
    el `=` del genoma es una lectura de la referencia, no una posición que falta. El `chrM` de Complete Genomics en build 37 es la rCRS
    (las 29 filas `snp` del `chrM` de hu034DB1 traen su base). Antes → ahora: `--` en 350 de 39.616 líneas; MT-RNR1 del genoma, 0-1 → 8-10
    posiciones de 22 y el mismo diplotipo que el chip en 14 de 15 (2.2); genotipos chip frente a genoma, 37.803 posiciones más (1.4).
15. **Haplogrupos no baja de nivel con la numeración de la mitocondria dudosa** (programa; visto el 28-nov; **arreglado el 29-nov**,
    183c8a6 y a755161). No tiene `source_level`, así que el aviso `mt_numbering` de Fármacos y Salud no llega a Haplogrupos.
    **Arreglado el 29-nov.** Con la numeración dudosa (`Genome::mt`, `dna_core::mt::decide`), cada rama que se apoya en un marcador
    leído pasada la 302 (donde las dos numeraciones dan otra posición) y el haplogrupo bajan a Poco fiable, con el nivel que daban sus
    marcadores en `source_level` (campo nuevo, opcional) y el motivo `mt_numbering`, como Fármacos y Salud
    (`dna_haplo::lower_for_mt_numbering`); las ramas leídas solo en 1-302 se quedan como estaban. La página de Haplogrupos enseña el
    aviso ámbar de bajada en el resultado y en cada rama, con textos en castellano e inglés. Ningún fichero medido tiene la numeración
    dudosa (en los 24 con el `chrM` de hg19 la deciden sin duda las bases leídas), así que las medidas no cambian; lo comprueba la prueba
    `unsure_mt_numbering_lowers_the_haplogroup`.
16. **Salud con un fichero de build 36 lee la mitocondria solo por el rsid** (programa; **arreglado el 29-nov**, 183c8a6). A 2 bases
    como mucho, no por posición.
    **Arreglado el 29-nov.** `findings::file_lines` lee la mitocondria por posición con cualquier versión (`Genome::mt_from`, que pasa la
    posición de ClinVar, en la rCRS, a la numeración del fichero): la mitocondria es la misma secuencia en todas. Con un 23andMe de build
    36 (la Yoruba) lee ya las filas cuya línea del chip lleva otro rsid: **m.73A>G en 9 de las 15 parejas del PGP**, con el chip y con el
    genoma en sus posiciones, los 9 reales (el genoma da G en los 9 y son de haplogrupos fuera de HV: U, K, J, T, I; los 6 de H y V dan A
    en los dos). La línea del chip es rs3087742 y la fila de ClinVar, rs869183622; antes no se cruzaban. Es «otros» («Affects», sin
    criterios de revisión), Poco fiable por ClinVar. Prueba: `build_36_mitochondria_by_position`.
17. **`dna_seq` marca «yoruba» cualquier mitocondria de longitud distinta de 16.569** (programa, apartado BAM/CRAM; **arreglado el
    29-nov**, 183c8a6). Es un aviso que ya existía; no usa `dna_core::mt::decide`.
    **Arreglado el 29-nov.** La numeración de «Tu fichero» de un BAM o CRAM es la que decide `dna_core::mt::decide` con el `@SQ` de la
    cabecera, las bases leídas y la versión, la misma que leen los apartados: un `chrM` de 16.571 bases es la Yoruba (aviso `mt_yoruba`,
    que dice ya que todos los apartados la pasan a la rCRS) y uno de otra longitud ya no lo es por eso. Si queda dudosa, aviso nuevo
    `mt_doubtful`. El banco no tiene BAM ni CRAM con mitocondria; lo comprueba la prueba `mt_numbering_is_the_decided_one`.
18. **El recuento chip frente a genoma no corrige la otra hebra en la mitocondria** (banco, `pgp_wgs_at_chip.py`; **arreglado el
    29-nov**, 7ed7921). Solo la corrige donde no conoce la referencia: las 179 diferencias nuevas de la mitocondria (1.4) son casi todas el
    chip dando la otra hebra en unas 12 posiciones fijas. Los apartados del programa sí lo tienen en cuenta.
    **Arreglado el 29-nov.** En la mitocondria, el chip dando el complemento del genoma cuenta como igual (`other_strand_mt`), con la
    misma regla que Haplogrupos: salvo donde la referencia y el genoma son una pareja complementaria (A/T, C/G), donde no se distinguen y
    queda como distinto. El tipo (`hom_ref` u `otro`) sale del genoma, antes de darle la vuelta. Antes → ahora: diferencias de la
    mitocondria 183 (18 posiciones) → 48 (6); quedan 300, 16179 y 16180 en las 15 personas (fallo 20) y tres sueltas, de una persona
    cada una (456, 14470 y 16181). En todo el chip, 8.420 → 8.285 distintas (1.4).
19. **El banco decide la numeración de la mitocondria por su cuenta** (banco, `prepare::mt_yoruba`; **arreglado el 29-nov**, 7ed7921),
    aparte de `dna_core::mt::decide`.
    **Arreglado el 29-nov.** `prepare::mt_yoruba` decide con `dna_core::mt::decide` (la versión del chip y las bases leídas) y
    `chip-sites` y `accuracy haplo` toman la numeración que decidió el programa al abrir el fichero (`prepare::genome_mt_yoruba`). Las
    posiciones del chip de las 15 parejas (`chip-sites`) salen idénticas, byte a byte, con el banco de antes y con el de ahora.

Encontrado al medir el arreglo de los fallos 15 a 19 (29-nov), sin arreglar:

20. **Tres posiciones de la mitocondria del 23andMe de build 36 dan la base de la posición de al lado** (del chip, no de la numeración;
    **arreglado el 29-nov**, 0d85c45). Ya estaban entre las 12 posiciones de 1.4 que salen distintas en casi todas las personas, y no
    son la otra hebra: las líneas MT 300, 16180 y 16181 del chip (en la rCRS, 300, 16179 y 16180, donde la rCRS y el genoma de las 15
    personas tienen A, C y A) dan C, T y C en las 15, que son las bases de la rCRS en 299, 16178 y 16179. Están justo antes de los dos
    tramos de C (303-315 y 16184-16193), donde la Yoruba y la rCRS se corren y donde la longitud del tramo cambia de una persona a
    otra. Puede ser que esas tres sondas lean la base de al lado o que la numeración de 23andMe ahí no sea la de la Yoruba que usa
    `yoruba_to_rcrs` (de 1 a 302, la misma posición; de 3.109 a 16.183, una menos). No se ha mirado en los 23andMe de build 37 ni con
    otra fuente de la numeración de 23andMe. Ninguna de las tres está entre los marcadores de las ramas de la línea mitocondrial de las
    15 personas ni da un hallazgo de Salud en ellas.
    **Arreglado el 29-nov.** La causa es del chip, no de la numeración de build 36: son tres sondas concretas, i4001199 (línea 300 en
    build 36 y en build 37), i4001351 (16180 en build 36, 16179 en build 37) e i4001352 (16181 y 16180), y fallan igual en los 23andMe
    de build 37, que numeran en la rCRS sin pasar por `yoruba_to_rcrs`: en los 120 chips del PGP (56 de build 36 y 64 de build 37) dan
    siempre C, T y C (58, 98 y 58 llamadas; ninguna otra base), la base de la rCRS en 299, 16178 y 16179. 23andMe corre esas sondas de
    build 36 a build 37 lo mismo que sus vecinas, que aciertan (i4001198 en 298 y i4001350 en 16178 de build 36, 16177 de build 37). El
    genoma completo de las 15 personas tiene la base de la rCRS en 300, 16179 y 16180, y ninguna tiene otra base en 299, 16178 ni 16179
    (variantes del `chrM` de Complete Genomics en 285-320 y 16165-16200: en las 15, el tramo de C de 310; en alguna, 295, 16172, 16183,
    16189 y 16192). Si la sonda mira la base de al lado o 23andMe la apunta una posición más allá no se puede saber (nadie tiene otra
    base en ninguna de las dos); en los dos casos la línea no dice lo que hay en su posición. Ninguna otra sonda de la mitocondria de
    esos chips falla así: buscadas las que casi nunca (menos de 1 de cada 5) dan la base de la rCRS de su posición, solo salen estas
    tres (con ninguna llamada buena) y las de las seis variantes que casi todo el mundo tiene frente a la rCRS (263, 750, 1438, 4769,
    8860 y 15326), que el genoma confirma. Con las dos versiones, Haplogrupos leía un C16179T falso (i4001351), marcador de 13 ramas
    del árbol (A25, D1f1, U4c1, X2j…); no estaba en la rama de nadie del banco, así que solo salía entre las mutaciones que el
    haplogrupo no explica.
    Arreglo (`dna_core::mt::MISREAD_PROBES`): el lector lee esas tres líneas como sin llamada, solo en la mitocondria y con cualquier
    versión (`ReadReport::mt_misread` cuenta cuántas), así ningún apartado las usa; no se pasan a la posición de antes, porque no se
    sabe que lean esa. Los ficheros del banco hechos a partir de 1000 Genomes (23andMe, AncestryDNA, LivingDNA y MyHeritage de `files/`
    y el 23andMe de `files_chrm_hg19/`) llevan esas tres sondas con la base buena del genoma, y también dejan de leerse. Prueba:
    `misread_mitochondrial_probes_are_not_read` (build 36 y 37). Antes → ahora (29-nov, 994477e → 0d85c45): genotipos chip frente a
    genoma (1.4), 8.285 → 8.240 distintas, la mitocondria 48 → 3 (las 45 líneas de esas sondas en las 15 parejas); Haplogrupos, el
    mismo haplogrupo, nivel y ramas en los 120 chips, los 15 genomas, los 84 formatos y los 24 con el `chrM` de hg19, pero el C16179T
    falso deja de salir entre las mutaciones sin explicar en los 98 de los 120 chips que llevan i4001351 (las 15 parejas entre ellos);
    Salud, los mismos hallazgos en todos (1.279 del chip y 1.284 del genoma de las parejas, 9.991 de los 120, 7.013 de los formatos y
    2.006 con el `chrM` de hg19).

Encontrado al medir el arreglo del fallo 20 (29-nov), sin arreglar:

21. **El genoma del PGP en las posiciones del chip escribe dos letras en la mitocondria donde el chip no leyó** (banco,
    `pgp_wgs_at_chip.py`; sin efecto; **arreglado el 29-nov**, 97ad3a6). Copia el número de letras del chip, y la llamada sin leer del
    chip es `--`, de dos: en esas líneas de la mitocondria el genoma sale `AA` en vez de `A` (con el arreglo del fallo 20, también en
    las 45 líneas de las tres sondas; antes, en las 1.199 que el chip no leía). Haplogrupos lee `AA` como una sola base (`single_base`)
    y los informes del genoma de las 15 parejas salen idénticos antes y después, aunque esas 45 líneas pasaran de `A` a `AA`; no se ha
    mirado más.
    **Arreglado el 29-nov.** En la mitocondria, `pgp_wgs_at_chip.py` escribe siempre una letra, como en las demás líneas de la
    mitocondria (y como el chip), también donde el chip no leyó; fuera de la mitocondria, igual que antes. Ninguna posición de la
    mitocondria del genoma de las 15 personas tiene dos alelos distintos, así que no se pierde nada. Antes → ahora (29-nov, script de
    4452856 → 97ad3a6, con las posiciones del chip de 0d85c45): de las 1.235 líneas de la mitocondria que el chip no leyó en las 15
    parejas, 1.225 pasan de `AA` a `A` (en las otras 10 tampoco lee el genoma: `--`, como antes); las líneas de la mitocondria del
    genoma son ya todas de una letra o `--` (350). No cambia nada más: ni otra línea, ni los `raw.tsv`, ni la concordancia
    (`pgp_concordance.jsonl`, idéntica byte a byte: 13.994.188 posiciones leídas por los dos y 8.240 distintas), ni Salud ni
    Haplogrupos del genoma en las posiciones del chip (los 15 informes, iguales campo a campo salvo la ruta y los segundos: 1.284
    hallazgos y el mismo haplogrupo).

Encontrado al medir el arreglo del fallo 21 (29-nov), sin arreglar:

22. **El genoma del PGP en las posiciones del chip escribe dos letras en el X y el Y de los hombres donde el chip no leyó** (banco,
    `pgp_wgs_at_chip.py`; sin efecto en lo que se enseña; **arreglado el 29-nov**, e55b720). Es el fallo 21 fuera de la mitocondria: donde el genoma da un solo
    alelo (ploidía 1 de Complete Genomics: el X fuera de las regiones pseudoautosómicas y el Y de un hombre) y el chip trae `--`, de
    dos, la base del genoma sale doblada (`AA`), aunque donde el chip sí lee la línea del genoma es de una letra, como el chip. En los
    10 hombres de las 15 parejas, 3.137 líneas del X (82-925 por persona) y 538 del Y (18-84). Las 2-16 líneas del X por persona donde el
    chip no leyó y el genoma da dos alelos (las regiones pseudoautosómicas) están bien con dos letras. No se ha mirado si algún apartado lo lee distinto
    (el sexo, Haplogrupos del Y, Salud o Fármacos del X); la concordancia no cambia, porque solo cuenta donde lee el chip.
    **Arreglado el 29-nov.** En el X y el Y, donde el chip no leyó (`--`), `pgp_wgs_at_chip.py` escribe tantas letras como alelos da el
    genoma, como el chip donde lee: una en el X de un hombre fuera de las regiones pseudoautosómicas y en su Y (Complete Genomics da
    allí una sola copia, y el chip de los 10 hombres, una letra), y dos en esas regiones (dos copias en el genoma y dos letras en el
    chip) y en el X de las 5 mujeres, como antes; en los autosomas, en la mitocondria y donde el chip lee, igual que antes. Antes →
    ahora (29-nov, script de 97ad3a6 → e55b720, con las posiciones del chip de 0d85c45): pasan de `AA` a `A` 3.137 líneas del X
    (82-925 por hombre) y 538 del Y (18-84); las 62 de las regiones pseudoautosómicas de los hombres y las 344 del X de las mujeres que
    el chip no leyó siguen con dos letras. No cambia nada más: ni otra línea, ni los `raw.tsv`, ni la concordancia
    (`pgp_concordance.jsonl`, idéntica byte a byte: 13.994.188 posiciones leídas por los dos y 8.240 distintas). Salud, Fármacos,
    Haplogrupos y Extras del genoma en las posiciones del chip (los 15 informes), iguales campo a campo salvo la ruta y los segundos:
    1.284 hallazgos, el mismo haplogrupo, el mismo sexo y los mismos recuentos del X y el Y, menos uno: las posiciones del X de una
    letra (`x_haploid` del sexo, en Extras), que en cada hombre suben justo las líneas del X arregladas (22.327-23.897 → 23.197-23.979)
    y son ya todas las del X que lee (`x_called`), como en su chip. Ese recuento no decide el sexo (lo deciden los heterocigotos del
    X, y `AA` no lo es) ni se enseña en la aplicación. Haplogrupos del Y lee igual `AA` que `A`.

## Niveles normalizados (revisión de los crates, 26-nov por la noche)

Mismo criterio en todos los apartados: el nivel es la clasificación de la base; la lectura del fichero solo lo baja, con `source_level`
y el aviso ámbar. Lo que cambia frente a la tarde:

| Resultado | Etiqueta de la fuente | Nivel | La lectura lo baja con |
|---|---|---|---|
| Gen de CPIC | fuerza de evidencia del alelo (Definitive / Strong; Moderate; Limited, Inadequate, No evidence) | Fiable; Con dudas; Poco fiable | alguna posición del gen deducida por imputación (Poco fiable, aviso «imputed»); otra fase con otro fenotipo o variantes que ningún alelo explica (Con dudas) |
| Repetición (STRchive) | fuerza del vínculo gen-enfermedad (Definitive / Strong; Moderate; el resto) | Fiable; Con dudas; Poco fiable | profundidad, lecturas que no abarcan el alelo, parálogos… (los criterios de antes, ahora como bajada) |
| Enfermedad de un resultado (MedlinePlus, HPO) | estrellas de ClinVar del hallazgo que la nombra | las del hallazgo | la lectura del hallazgo (antes no: tomaba las estrellas solas) |
| Prueba clásica | estrellas de ClinVar | las de antes | alelos que no son los del marcador o X de un hombre con dos alelos distintos (Poco fiable, «no se puede leer»); solo encaja en la otra hebra (Con dudas) |
| Modelo antiguo de América | solo el ajuste (p) | el del ajuste | — (la fuente aproximada del Caribe ya no lo baja: solo la nota «Fuente aproximada») |
| Grupo antiguo | evaluación de la AADR, la más frecuente; en empate, la peor | | |

## Arreglado el 26-nov: antes y después

| Medida | Antes (mañana) | Después (tarde) |
|---|---|---|
| GeT-RM, CYP2C19, fenotipo igual (chip / completo) | 65 % / 65 % (47/72) | **100 % / 100 % (72/72)** |
| GeT-RM, CYP2B6 (chip / completo) | 89 % / 87 % | 96 % (51/53) / 94 % (50/53) |
| GeT-RM, NUDT15 completo | 27 % (3/11) | 73 % (8/11) |
| GeT-RM, todos los Con dudas (chip / completo) | 87 % / 89 % | 93 % (429/459) / 96 % (441/459) |
| GeT-RM, todos (chip / completo) | 83 % / 84 % | 89 % (471/531) / 90 % (485/536) |
| GeT-RM, Fiable (NAT2) | 38/38 | 38/38 |
| GeT-RM, diplotipo exacto con chip | 68 % | 74 % (353/479) |
| GIAB HG002, genes de Fármacos sin posiciones leídas | 13 de 20 | 1 de 20 (MT-RNR1) |
| GIAB HG002, pruebas clásicas sin probar | 12 de 15 | 2 de 15 (G6PD, del X) |
| GIAB, genes con el mismo fenotipo en chip y VCF entero | 9 de 9 leídos en los dos | 26 de 26 |
| GIAB, pruebas clásicas iguales en chip y VCF entero | 7 de 7 | 22 de 22 |
| PGP, chip frente a genoma, fenotipo igual | 190/192 | 190/192 (ahora con \*2 en 6 personas) |
| Salud con chip (PGP y GIAB) | — | sin cambios |
| Rasgos frente a la encuesta, formatos | — | no cambian con los arreglos; no se han vuelto a medir |

Niveles de Fármacos con la fuerza de evidencia de CPIC (26-nov por la noche; mismos diplotipos y fenotipos):

| GeT-RM, fenotipo igual (chip / completo) | Nivel de antes (programa) | Nivel de CPIC |
|---|---|---|
| Fiable | 38/38 / 38/38 | 38/38 / 38/38 (NAT2) |
| Con dudas | 93 % (429/459) / 96 % (441/459) | 93 % (261/280) / 97 % (267/276) |
| Poco fiable | 12 % (4/34) / 15 % (6/39) | 75 % (15/20) / 76 % (26/34) |
| sin nivel | — | 81 % (157/193) / 82 % (154/188) |

Los informes guardados no piden volver a analizar (el programa solo lo pide cuando cambian las bases): para ver los arreglos hay que
pulsar «Analizar» en Fármacos y, con un VCF o un BAM, también en Salud. Un informe de Fármacos guardado antes del 26-nov por la noche
conserva el nivel de gen de antes; la tarjeta no lo enseña como nivel de CPIC (no trae la evidencia de los alelos) y, al volver a
analizar, «Qué ha cambiado» saldrá con muchos genes reclasificados. Los «Aciertos medidos» de Rasgos salen también en los informes
guardados (son del modelo, no de la persona).

## Lo que no dice

- **La verdad no es perfecta**: los genomas de Complete Genomics fallan en pseudogenes y duplicaciones (1.2); la encuesta del PGP la
  rellena cada persona (el ABO de huC92BC9 está mal; «castaño» y «rubio oscuro» se solapan); GeT-RM da varios alelos «confirmados por un
  solo método» (entre paréntesis), que se han contado igual.
- Las parejas del PGP son 15 personas de un solo chip (23andMe v3), casi todas de origen europeo; con 4 hallazgos de enfermedad Fiables,
  el «4 de 4» es una señal, no una tasa. Con otros chips (v5, con más sondas de ClinVar) saldrían más hallazgos raros, y más falsos.
- Lo que el programa toma por «genoma entero» (fallo 3) se ha probado con dos VCF de GIAB, que son genomas de referencia con sus
  regiones fiables; no con VCF de empresas de secuenciación ni con gVCF reales (solo con las pruebas del programa). Los umbrales (2
  millones de variantes, 200 por millón de bases, 50 kb) son del programa, puestos lejos de lo que tiene un exoma.
- Los ficheros de GeT-RM se escriben desde la fase 3 de 1000 Genomes (sin errores de chip, pero con los de la fase 3, que no tiene todas las
  variantes raras ni las estructurales). La parte «completo» es la cota de arriba con estos datos, no un genoma real.
- **No se ha podido medir**: CYP2D6, G6PD y HLA en Fármacos (el programa no los da con chip ni con estos ficheros; GeT-RM tiene CYP2D6 de
  91 muestras); el color de piel (la encuesta no lo pregunta); los rasgos de la tabla (cafeína, oreja, lactasa, amargo…), que el PGP no
  pregunta de forma que sirva (la lactosa sale en otra encuesta solo como «intolerante», y no decirlo no quiere decir tolerante); chips
  reales de AncestryDNA, MyHeritage o FamilyTreeDNA con genoma de la misma persona (el PGP casi no tiene). La web del PGP
  (my.pgp-hms.org) daba un bucle de redirecciones el 26-nov: la lista de ficheros y las encuestas salen de la copia de untap y los
  ficheros, de Arvados y del almacén público de Google del PGP.

## Cambios frente a la medida anterior (28-nov, main 5876ce5)

Rehecho todo lo que estaba pendiente tras los arreglos de las herramientas del 26-nov por la noche (`prepare`, `getrm-files`,
`giab_chip.py`, `pgp_wgs_at_chip.py`) y pasado por el programa de main 5876ce5.

- **Salud con chip, PGP (1.1)**: igual, casilla a casilla (Fiable 10 de 10 reales; enfermedad Fiable 4 de 4; Poco fiable 0 de 32).
- **PGP, genoma en las posiciones del chip sin VQLOW (1.2, 1.3, 1.4, 2.2, 3.2)**: igual salvo HLA-DQ2.5, que el genoma deja de leer en
  una persona (14 → 13 de 15), y un diplotipo Poco fiable de SLCO1B1 con la misma función (\*15/\*20 frente a \*15/\*37).
- **GIAB como de chip (1.2, 1.3)**: **peor**. El chip da un hallazgo falso Fiable, GBA1 L444P en dos copias (HG001 y HG002), y ya no ve
  PLG (de 1 de 4 a 0 de 4 hallazgos de enfermedad); las pruebas clásicas que lee pasan de 11 a 9 por persona (sin F2 G20210A ni
  SERPINA1 Z). Lo primero es un fallo del programa que destapan los ficheros nuevos («Fallos encontrados», 9); lo segundo, del banco (10).
  Los dos, arreglados el mismo día (abajo).
  El VCF entero de GIAB, igual (13 de 15 pruebas, 26 de 26 genes de Fármacos como el chip).
- **GeT-RM (2.1)**: con todas las posiciones, igual en todo. Con el chip, **peor**: Con dudas 93 → 91, Poco fiable 75 → 69, sin nivel
  81 → 80, Fiable 38 de 38 igual; por gen, CYP2C19 100 → 96, CYP2C9 97 → 94, TPMT 88 → 86, DPYD 83 → 81. Todo por las posiciones que el
  chip del banco ha perdido (10), no por el programa. Las posiciones dentro de una deleción de la persona ya no se escriben (592 casos
  persona-posición en el cromosoma 22 y 5 en el 1): no cambian ningún resultado.
- **Formatos**: siguen dando lo mismo que el 23andMe; los ficheros nuevos traen el GBA1 falso en las 12 personas (1.015 hallazgos en vez
  de 1.003).
- «Rapid» de CYP2C19 y la función desconocida de NAT2 (arreglos del 26-nov por la noche) no cambian ninguna cifra de GeT-RM: con NAT2
  siguen 38 de 38 Fiables y 4 de 6 Con dudas, y los CYP2C19 \*1/\*17 de GeT-RM aciertan como antes.

### Tras arreglar los fallos 9 y 10 (28-nov, ab12883)

Vuelto a medir lo que cambia con los dos arreglos (lo de la primera medida del 28-nov, en `accuracy/antes-arreglo-gba1/`). Antes →
ahora:

- **PGP, chip real (1.1)**: 1.289 → 1.270 hallazgos. Patogénicos: Fiable 4/4 → 4/4, Con dudas 1/1 → 1/1, Poco fiable 0/16 → 0/16;
  probablemente patogénicos Poco fiables 0/16 → 0/1 (se va VHL rs5030814 de las 15 personas); en conflicto Con dudas 71/72 → 71/71
  (se va CYP21A2 rs9378252, falso en una y sin cubrir en 3); todos: Fiable 10/10 → 10/10, Con dudas 133/134 → 133/133, Poco fiable
  1.103/1.135 → 1.103/1.120. No se va ningún hallazgo real.
- **PGP, genoma en las posiciones del chip (1.2)**: los de enfermedad Fiables pasan de 12 a 5 (se van los 7 GBA1 L444P); Fármacos,
  pruebas clásicas y Rasgos, iguales.
- **GIAB como de chip (1.2, 1.3, 2)**: 183 hallazgos; reales 181 → 183 y falsos Fiables 2 → 0 (GBA1 L444P de HG001 y HG002); de
  enfermedad, 0 → 1 de 4 (vuelve PLG, Fiable, real); pruebas clásicas iguales que el VCF entero, 9 → 11 por persona (vuelven F2
  G20210A y SERPINA1 Z, Fiables); Fármacos, igual.
- **GeT-RM con chip (2.1)**: posiciones del chip en los genes, 1.948 → 2.100; Fiable 38/38 → 38/38; Con dudas 91 % (257/282) → 93 %
  (261/280); Poco fiable 69 % (11/16) → 75 % (15/20); sin nivel 80 % (158/197) → 81 % (157/193); todos 87 % (464/533) → 89 %
  (471/531); por gen, CYP2C19 96 → 100, CYP2C9 94 → 97, TPMT 86 → 88, DPYD 81 → 83. Igual que el 26-nov.
- **Formatos**: 1.015 → 1.003 hallazgos por formato (se va el GBA1 falso de las 12 personas); los «con otro nivel» de los VCF, 12 → 0;
  Fármacos y Rasgos, iguales.

### Tras los arreglos de la tarde del 28-nov (e7f5b52)

Vuelto a medir lo que cambia con 3f25d12 (mitocondria del build 36 en la rCRS, en el banco), aa1bf3f (`--fresh` de `trio` y `pairs`) y
4d79cb5 (pruebas clásicas, ABO y Fármacos con la regla del fallo 9); lo de antes, en `accuracy/antes-arreglo-rsid/`. Antes → ahora:

- **PGP, chip real (1.1)**: igual, hallazgo a hallazgo (1.270; Fiable 10/10, Con dudas 133/133, Poco fiable 1.103/1.120).
- **PGP, genoma en las posiciones del chip (1.2)**: Poco fiables 1.123 → 1.125, también en el chip 1.101 → 1.103 (MT 16223 C>T en dos
  personas, que el genoma leía en otra posición); enfermedad, igual.
- **Genotipos chip frente a genoma (1.4)**: leídas por los dos 13.956.249 → 13.956.430, distintas 8.281 → 8.241 (0,059 %), genoma sin
  lectura 485.073 → 484.892: todo en la mitocondria.
- **Pruebas clásicas y ABO (1.3, 3.1)**: iguales en el PGP (chip y genoma) y en GIAB; ABO frente a la encuesta, 97 de 100, igual
  persona a persona.
- **GIAB como de chip (1.2, 2.2, 3.2)**: igual.
- **Fármacos**: GeT-RM con chip, igual caso a caso; PGP chip frente a genoma, igual.
- **Formatos**: Salud y Rasgos, iguales; Fármacos con FamilyTreeDNA y el VCF GRCh38 frente al 23andMe, 240/240 → 228/240: con la
  mitocondria en la rCRS sale el MT-RNR1 m.951G>A falso de los ficheros en GRCh37 (fallo 12).

### Tras arreglar el fallo 12 (28-nov, fc6b9d4)

Vuelto a medir lo que lee la mitocondria con fc6b9d4; lo de antes, en `accuracy/antes-arreglo-mt/` y, para los 120 chips del PGP, en
`accuracy/pgp_drugs_mt_antes/` (medido con el programa de antes, 393554e); el registro, en `accuracy/arreglo-mt-28nov.log`. Antes →
ahora:

- **Formatos**: Fármacos, VCF GRCh38 228/240 → 240/240; FamilyTreeDNA 228/240 → 228/240, pero ahora los 12 son MT-RNR1 que el 23andMe
  lee y FamilyTreeDNA no trae (antes eran el m.951G>A falso del 23andMe). MT-RNR1 con los cinco formatos en GRCh37: m.951G>A falso en
  las 12 personas → Reference/Reference en 10 y m.663A>G en HG01565 y NA18939, como el VCF GRCh38. Salud y Rasgos, iguales.
- **Fármacos de los 120 chips reales del PGP** (cambia solo MT-RNR1; los demás genes y las otras fuentes, iguales): build 37 (64),
  m.951G>A 13, «ambiguo» (m.951G>A y m.988G>A) 50 y m.988G>A 1, todos de leer dos bases más allá → Reference/Reference 56, m.1189T>C 4,
  m.930G>A 3 y m.961T>G 1 (posiciones leídas, 3-5 → 9-11 de 22); build 36 (56), Reference/Reference 51, m.1189T>C 3, m.827A>G 1 y m.961T>G
  1 → Reference/Reference 45, m.930G>A 5, m.1189T>C 3, m.951G>A 1, m.827A>G 1 y m.961T>G 1 (2-3 → 8-10 de 22).
- **PGP, chip frente a genoma (2.2)**: igual en la tabla (MT-RNR1 no tiene fenotipo de CPIC ni lectura en el genoma); el chip da ahora
  m.951G>A (huC92BC9) y m.930G>A (hu76CAA5), que el genoma confirma.
- **Salud del PGP (chip y genoma), pruebas clásicas y Rasgos**: iguales, hallazgo a hallazgo (`health_findings.jsonl`,
  `health_classic.jsonl` y `traits_pairs.jsonl`, idénticos).
- **GeT-RM con chip (2.1)**: igual caso a caso (`getrm_compare.jsonl` idéntico; GeT-RM no tiene MT-RNR1).
- No se han repetido: GIAB (sus ficheros no traen la mitocondria), Haplogrupos (no cambia: decide la numeración con lo leído) ni la
  imputación (lo que se mide de ella no es la mitocondria).

### Tras arreglar los fallos 13 y 14 (28-nov, 81183e8)

Vuelto a medir lo que lee la mitocondria con b4a4aed (programa) y 81183e8 (banco); lo de antes, en `accuracy/antes-arreglo-chrm-hg19/`
(con los 24 ficheros con el `chrM` de hg19 pasados por el programa de antes, 9895bc8, en `formats_hg19/`); el registro, en
`accuracy/arreglo-chrm-hg19-28nov.log`. Antes → ahora:

- **Formatos con el `chrM` de hg19** (nuevos, 24 ficheros): hallazgos de Salud de más 77 → 0; Fármacos 238/240 → 240/240 (MT-RNR1 de
  HG01565 y NA18939, m.663A>G ahora como con la rCRS; MT-RNR1 de las 24, 6 → 9 posiciones de 22); Rasgos y haplogrupo mitocondrial,
  iguales a su 23andMe antes y ahora.
- **Formatos de siempre** (84): iguales fichero a fichero (Salud, Fármacos y Rasgos); Haplogrupos, iguales (mt, Y y lo leído).
- **Genotipos chip frente a genoma (1.4)**: leídas por los dos 13.956.430 → 13.994.233, distintas 8.241 → 8.420 (0,059 % → 0,060 %),
  genoma sin lectura 484.892 → 447.089: todo en la mitocondria, que el genoma lee ya (fallo 14); de las diferencias nuevas, la mayoría
  son la otra hebra del chip en unas pocas posiciones fijas.
- **PGP, genoma en las posiciones del chip**: Salud y Rasgos, iguales hallazgo a hallazgo (1.2 y 3.2 no cambian); Fármacos, MT-RNR1 0-1
  → 8-10 posiciones de 22 (Reference/Reference en 12, m.951G>A en huC92BC9 y m.930G>A en hu76CAA5, los dos ya antes con 1 posición), el
  resto de genes igual.
- **PGP, chip (1.1, 2.2, 3.2)**: igual hallazgo a hallazgo, gen a gen y rasgo a rasgo; MT-RNR1 del chip y del genoma, el mismo
  diplotipo en 14 de 15.
- **Fármacos de los 120 chips reales del PGP**: iguales, informe a informe (la numeración de la mitocondria la dicen ahora las bases
  leídas: la rCRS en los de build 37 y la Yoruba en los de build 36, como su versión).
- **Haplogrupos de 1000 Genomes** (`accuracy haplo kg`, la parte 1): ver `docs/aciertos-origen.md`.
- No se han repetido: GIAB (sus ficheros no traen la mitocondria), GeT-RM (no tiene MT-RNR1 ni ninguna posición de la mitocondria) y la
  imputación (lo que se mide de ella son los autosomas).

### Tras arreglar los fallos 15 a 19 (29-nov, a755161)

Vuelto a medir lo que lee la mitocondria, con el programa de antes (180bb6c) y el nuevo (a755161) a la vez, en un banco propio del
worktree; lo de antes, en `accuracy/antes/`; el registro, en `accuracy/arreglo-mt15-19-29nov.log` (y
`arreglo-mt15-19-29nov-farmacos.log`). Salud, Haplogrupos y Fármacos (las filas de respuesta a fármacos de ClinVar pasan también por
`findings::file_lines`); Rasgos no lo usa. Antes → ahora:

- **Salud del PGP, chip y genoma en las posiciones del chip (1.1 y 1.2)**: 1.270 → 1.279 hallazgos del chip y 1.275 → 1.284 del
  genoma; los 9 de más son m.73A>G en las mismas 9 personas, reales (el genoma da G; fallo 16). Lo demás, igual hallazgo a hallazgo.
- **Salud de los 120 chips reales del PGP**: build 36 (56), 4.514 → 4.538 hallazgos, los 24 de más m.73A>G (Poco fiable); build 37
  (64), 5.453, iguales (ya se leía por posición). En los 56 de build 36, m.73A>G sale en 23 de los 28 de fuera de HV y en uno de H
  (hu81BCA8, H2a2a1, cuyo chip lee G en esa línea; en los de build 37 pasa lo mismo con un H5a1); los otros 5 de fuera de HV traen la
  mitocondria, pero no la línea 73.
- **Haplogrupos**: iguales en los 15 chips y los 15 genomas del PGP, los 120 chips, los 84 formatos y los 24 con el `chrM` de hg19
  (haplogrupo, nivel, ramas y lo leído). Ninguno tiene la numeración dudosa, así que no baja nada (fallo 15).
- **Formatos** (84) y **con el `chrM` de hg19** (24): Salud igual fichero a fichero (7.013 y 2.006 hallazgos).
- **Fármacos** del PGP (15 chips, 15 genomas en las posiciones del chip y los 120 chips): idéntico campo a campo, informe a informe.
- **Genotipos chip frente a genoma (1.4)**: distintas 8.420 → 8.285 (0,060 % → 0,059 %), todo en la mitocondria (183 → 48; fallo 18).
- **Posiciones del chip de las 15 parejas** (`chip-sites`): idénticas con el banco de antes y con el de ahora, y con las del banco
  principal (fallo 19).
- **Haplogrupos de 1000 Genomes** (`accuracy haplo kg --per-pop 20 --full-per-pop 2`, la parte 1): iguales en las 520 personas, con chip
  y con la secuencia completa (y el de antes, igual que el del banco principal, 81183e8); ver `docs/aciertos-origen.md`.
- No se han repetido: Rasgos (no usa `file_lines`), Fármacos de los formatos, GIAB (sin mitocondria), GeT-RM (sin posiciones de la
  mitocondria), Familia (usa `file_lines` para las copias de los padres, pero los tríos del banco, `accuracy kgfam`, no llevan
  mitocondria) y la imputación. El apartado BAM/CRAM (fallo 17) no tiene ficheros en el banco; lo comprueban las pruebas.

### Tras arreglar el fallo 20 (29-nov, 0d85c45)

Vuelto a medir lo que lee la mitocondria de un chip, con el programa de antes (994477e) y el nuevo (0d85c45), en un banco propio del
worktree (`testdata/public/banco-f20`); lo de antes, en `accuracy/antes/`, y lo nuevo, en `accuracy/despues/`; los registros, en
`accuracy/arreglo-mt20-*.log`. Salud y Haplogrupos; Fármacos y Rasgos no leen esas posiciones (MT-RNR1 está en 648-1601) y
Haplogrupos de 1000 Genomes arma los chips sin pasar por el lector. Antes → ahora:

- **Genotipos chip frente a genoma (1.4)**: 13.994.233 → 13.994.188 posiciones leídas por los dos y 8.285 → 8.240 distintas (0,059 %
  las dos), todo en la mitocondria (48 → 3: se van 300, 16179 y 16180, las 15 personas; quedan 456, 14470 y 16181, una cada una).
  Antes es igual que lo medido sobre a755161.
- **Salud del PGP** (chip y genoma en las posiciones del chip, 1.1 y 1.2): 1.279 y 1.284 hallazgos, iguales hallazgo a hallazgo; en
  el chip solo cambia el número de posiciones leídas (3 menos).
- **Salud de los 120 chips reales del PGP**: 9.991 hallazgos, iguales (los 98 que llevan las sondas, 3 posiciones leídas menos).
- **Haplogrupos**: el mismo haplogrupo, nivel y ramas en las 15 parejas (chip y genoma), los 120 chips, los 84 formatos y los 24 con el
  `chrM` de hg19. En los 98 chips reales que llevan i4001351 (las 15 parejas entre ellos) se va el C16179T falso de las mutaciones sin
  explicar; en los 60 ficheros del banco que llevan las tres sondas (23andMe, AncestryDNA, LivingDNA y MyHeritage de 12 personas y los
  12 23andMe con el `chrM` de hg19), con la base buena del genoma, solo se lee una posición del árbol menos.
- **Formatos** (84) y **con el `chrM` de hg19** (24): Salud igual fichero a fichero (7.013 y 2.006 hallazgos).
- El genoma en las posiciones del chip (`wgs_at_chip/*.txt`) cambia solo en esas 45 líneas, de `A` a `AA` (fallo 21); sus informes,
  idénticos.

### Tras arreglar el fallo 21 (29-nov, 97ad3a6)

Vuelto a hacer el genoma del PGP en las posiciones del chip con el script de antes (4452856) y el nuevo (97ad3a6), sobre las mismas
posiciones del chip (`chip-sites` con el programa de 0d85c45), en un banco propio del worktree (`testdata/public/banco-f21`); lo de
antes, en `antes/pgp/` y `accuracy/antes/`, y lo nuevo, en `pgp/` y `accuracy/despues/`; los registros, en
`accuracy/arreglo-f21-*.log`. Es del banco: el programa no cambia. Antes → ahora:

- **El genoma en las posiciones del chip** (`wgs_at_chip/*.txt`): cambian solo 1.225 líneas de la mitocondria (16-148 por persona), de
  `AA` a `A`; ninguna otra línea. Los `raw.tsv`, idénticos.
- **Genotipos chip frente a genoma (1.4)**: idénticos, byte a byte: 13.994.188 posiciones leídas por los dos, 8.240 distintas (0,059 %),
  2.237 con el chip dando un alelo donde el genoma es referencia/referencia; el chip no leyó 112.828 y el genoma 447.089. Es lo medido
  sobre 0d85c45.
- **Salud y Haplogrupos del genoma en las posiciones del chip** (`--sections health,haplogroups`, 15 parejas): iguales campo a campo
  (solo cambian la ruta del fichero y los segundos): 1.284 hallazgos y el mismo haplogrupo, nivel y ramas en las 15.

### Tras arreglar el fallo 22 (29-nov, e55b720)

Vuelto a hacer el genoma del PGP en las posiciones del chip con el script de antes (97ad3a6) y el nuevo (e55b720), sobre las mismas
posiciones del chip (las de `banco-f21`, con el programa de 0d85c45), en otro banco propio del worktree (`testdata/public/banco-f22`);
lo de antes, en `antes/pgp/` y `accuracy/antes/`, y lo nuevo, en `pgp/` y `accuracy/despues/`; los registros, en
`accuracy/arreglo-f22-*.log`. Lo de antes sale idéntico, fichero a fichero, a lo nuevo del fallo 21. Es del banco: el programa no
cambia. Antes → ahora:

- **El genoma en las posiciones del chip** (`wgs_at_chip/*.txt`): cambian solo 3.137 líneas del X (82-925 por hombre) y 538 del Y
  (18-84) de los 10 hombres, de `AA` a `A`; ninguna otra línea, ninguna de las mujeres ni de las regiones pseudoautosómicas. Los
  `raw.tsv`, idénticos.
- **Genotipos chip frente a genoma (1.4)**: idénticos, byte a byte (13.994.188 posiciones leídas por los dos, 8.240 distintas). Es lo
  medido sobre 0d85c45 y 97ad3a6.
- **Salud, Fármacos, Haplogrupos y Extras del genoma en las posiciones del chip** (`--sections health,drugs,haplogroups,extras`, 15
  parejas): iguales campo a campo (salvo la ruta del fichero y los segundos): 1.284 hallazgos, los mismos fenotipos de Fármacos, el
  mismo haplogrupo, nivel y ramas, y el mismo sexo, con los mismos heterocigotos del X y las mismas posiciones leídas del X y el Y. Solo
  cambia, en los 10 hombres, cuántas posiciones del X son de una letra (`x_haploid`, que la aplicación no enseña): suben justo las
  líneas del X arregladas y son ya todas las que lee del X, como en el chip.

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
- **28-nov** (una medida tras otra, `CARGO_BUILD_JOBS=2`, sin descargas): 1 hora y 3 minutos. `giab_chip.py` de los cuatro de GIAB,
  1,5 min; Salud, Fármacos y Rasgos de GIAB, 1 min; `pgp_wgs_at_chip.py --jobs 2`, 13 min; las 30 del PGP, 6 min (12-13 s cada una);
  `getrm-files` y GeT-RM con chip y completo, 22 min (4 s por fichero); formatos, 18 min (12-13 s por fichero); `health_compare.py`,
  1 min.
- **28-nov, tras arreglar los fallos 9 y 10** (una tras otra, `CARGO_BUILD_JOBS=2`): 40 min. `bench-chip-sites`, 5 s;
  `giab_chip.py` de los cuatro, 1,5 min; GIAB, 1 min; las 30 del PGP, 6 min; `getrm-files` y GeT-RM con chip, 12 min; formatos, 18 min;
  las tablas, 1 min.
- **28-nov, tras los arreglos de la tarde** (una tras otra, con un apagado del equipo en medio): `prepare`, 1,5 min; formatos, 18 min;
  `chip-sites`, 20 s; `pgp_wgs_at_chip.py`, 14 min; las 30 del PGP, 6 min; GIAB, 1 min; GeT-RM con chip, 10 min; Rasgos de los 120
  chips, 2,5 min; las tablas, 1 min.
- **28-nov, tras arreglar el fallo 12** (una tras otra): Fármacos de los 120 chips del PGP, 8 min (antes y después); formatos, 18 min;
  las 30 del PGP, 6 min; GeT-RM con chip, 11 min; las tablas, 1 min.
- **28-nov, tras arreglar los fallos 13 y 14** (una tras otra, `CARGO_BUILD_JOBS=2`): el banco con el programa de antes (9895bc8),
  6 min de compilar; los 24 ficheros con el `chrM` de hg19, 5,5 min con cada programa (13-15 s cada uno); formatos, 18 min;
  `pgp_wgs_at_chip.py --jobs 2`, 13 min; las 30 del PGP, 6 min; Fármacos de los 120 chips, 9 min; Haplogrupos de los 84 ficheros,
  1,5 min, y de 1000 Genomes, 16 min; las tablas, 1 min.
- **29-nov, tras arreglar los fallos 15 a 19** (programa de antes y nuevo a la vez, `CARGO_BUILD_JOBS=2`, a prioridad baja y con un
  reinicio del equipo en medio, que obligó a repetir `pgp_wgs_at_chip.py`): `chip-sites`, 1 min los dos; `pgp_wgs_at_chip.py --jobs
  2`, 15 min; Salud y Haplogrupos de las 30 del PGP, 5 min; de los 24 con el `chrM` de hg19, 3,5 min; de los formatos, 12,5 min; de los
  120 chips, 28,5 min (10-19 s cada uno); Fármacos de las 30 y de los 120, 21 min; Haplogrupos de 1000 Genomes, 30 min con cada
  programa; las tablas, 1 min.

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
rem Las posiciones del chip en GRCh37 (para giab_chip.py; getrm-files y kgfam build las escriben si no están)
dna-testbench accuracy bench-chip-sites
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
rem Las cifras de las tarjetas de ojos y pelo (ui/src/assets/measured-accuracy.json)
python -I tools/accuracy/aciertos_medidos.py %B%
```

La medida de Fármacos del 26-nov por la noche, en otro banco propio del `target` del worktree con enlaces a `getrm`, `pgp`,
`accuracy/getrm` y `accuracy/pgp_sites` del banco principal y una copia de `cpic_tables.json`: `accuracy files --sections drugs` de
GeT-RM (chip y completo) y de las parejas del PGP (`pairs.tsv` y `wgs_at_chip.tsv`), y luego `getrm_compare.py`, `health_compare.py`
(solo sale la parte de Fármacos) y `resumen_salud.py`; para los ojos sin el gris, `traits_compare.py` (con `accuracy/pgp_traits`
enlazado) y `aciertos_medidos.py`. Unos 13 min las dos de GeT-RM a la vez y 2 min las del PGP.

La medida del 26-nov por la tarde se hizo con un banco propio en el `target` del worktree (`DNA_TESTBENCH_DIR` apuntando a él, con
enlaces a `pgp`, `giab`, `getrm`, `files`, `accuracy/getrm`, `accuracy/pgp_sites` y `accuracy/formats_hdt` del banco principal y copias de
`cpic_tables.json`, `pgp_concordance.jsonl` y `traits_pgp.jsonl`), para no pisar los resultados de la mañana; la lista de GIAB, con
`HG001.chip`, `HG002.chip`, `HG001.full` y `HG002.full`.

La medida del 28-nov, en el banco principal (los resultados de antes, en `accuracy/antes-28nov/`): `prepare`, `giab_chip.py` con
HG001 a HG004, `accuracy files` de GIAB con `giab/lista_giab_28nov.tsv` (`HG001.chip`, `HG002.chip`, `HG001.full`, `HG002.full`),
`pgp_wgs_at_chip.py --jobs 2`, `accuracy files` de `pairs.tsv` (`pgp_chip`) y `wgs_at_chip.tsv` (`pgp_wgs`), `cpic-export`,
`getrm-files`, `accuracy files` de GeT-RM y de los formatos, y luego `health_compare.py`, `getrm_compare.py` y `resumen_salud.py`.
Tras los arreglos de los fallos 9 y 10 (ab12883), en el mismo banco (lo de antes, en `accuracy/antes-arreglo-gba1/`; el registro, en
`accuracy/arreglo-gba1-28nov.log`): `bench-chip-sites`, `giab_chip.py` con HG001 a HG004 y, con `--fresh`, `accuracy files` de GIAB,
`pairs.tsv`, `wgs_at_chip.tsv`, `getrm_chip.tsv` (`--sections drugs`) y los formatos, `getrm-files` antes de GeT-RM y las tres tablas.
Tras los arreglos de la tarde (e7f5b52), en el mismo banco (lo de antes, en `accuracy/antes-arreglo-rsid/`; el registro, en
`accuracy/arreglo-rsid-28nov.log`): `prepare`, con `--fresh` los formatos, `chip-sites` de `pairs.tsv` (`pgp_sites`),
`pgp_wgs_at_chip.py`, `pairs.tsv`, `wgs_at_chip.tsv`, GIAB, `getrm_chip.tsv` (`--sections drugs`) y `traits.tsv` (`--sections
traits`), y luego `health_compare.py`, `getrm_compare.py`, `traits_compare.py` y `resumen_salud.py`. La lista del fallo 11:
`dna-testbench accuracy rsid-elsewhere --list %B%\pgp\traits.tsv --out rsid_elsewhere_pgp` (los 120 chips) y
`python -I tools/accuracy/rsid_elsewhere.py %B% rsid_elsewhere_pgp`.
Tras arreglar el fallo 12 (fc6b9d4), en el mismo banco (lo de antes, en `accuracy/antes-arreglo-mt/`; el registro, en
`accuracy/arreglo-mt-28nov.log`): con `--fresh`, `accuracy files` de `traits2.tsv` con `--sections drugs` (`pgp_drugs_mt`; con el
programa de antes, `pgp_drugs_mt_antes`), los formatos, `pairs.tsv`, `wgs_at_chip.tsv` y `getrm_chip.tsv` (`--sections drugs`), y luego
`health_compare.py`, `getrm_compare.py` y `resumen_salud.py`.
Tras arreglar los fallos 13 y 14 (81183e8), en el mismo banco (lo de antes, en `accuracy/antes-arreglo-chrm-hg19/`; el registro, en
`accuracy/arreglo-chrm-hg19-28nov.log`): los ficheros con el `chrM` de hg19 con `python -I tools/accuracy/chrm_hg19.py %B%` (en
`%B%\files_chrm_hg19`, con su lista); con `--fresh`, `accuracy files --list %B%\files_chrm_hg19\lista.tsv --sections
health,drugs,traits,haplogroups`, con el programa de antes (`--out antes-arreglo-chrm-hg19/formats_hg19`) y con el nuevo (`--out
formats_hdt`), los formatos (`accuracy/formats_list.tsv`), `pgp_wgs_at_chip.py --jobs 2`, `pairs.tsv`, `wgs_at_chip.tsv` y `traits2.tsv`
(`--sections drugs`, `pgp_drugs_mt`); `dna-testbench run --sections haplogroups` y `accuracy haplo kg --per-pop 20 --full-per-pop 2`; y
luego `health_compare.py`, `resumen_salud.py` y `chrm_hg19.py %B% compare formats_hdt` (y `compare
antes-arreglo-chrm-hg19/formats_hg19`; la orden `compare`, de c381202).
Tras arreglar los fallos 15 a 19 (a755161), en un banco propio del worktree (`target\banco`, con enlaces a `pgp/chips`, `pgp/cg`,
`files`, `files_chrm_hg19`, `kg` y lo demás del banco principal; el registro, en `accuracy/arreglo-mt15-19-29nov.log`): el programa de
antes (180bb6c, `dna-testbench-180bb6c.exe`) y el nuevo, cada uno con su `--out` (el de antes, en `accuracy/antes/`): `chip-sites` de
`pairs.tsv` con los dos (iguales), `pgp_wgs_at_chip.py --jobs 2` (el de la rama), y con `--fresh` y `--sections health,haplogroups`,
`accuracy files` de `pairs.tsv`, `wgs_at_chip.tsv`, `files_chrm_hg19\lista.tsv`, `accuracy\formats_list.tsv` y `traits2.tsv`, y
con `--sections drugs` los de `pairs.tsv`, `wgs_at_chip.tsv` y `traits2.tsv` (`--out pgp_chip_drugs`, `pgp_wgs_drugs` y
`pgp120_drugs`); luego `accuracy haplo kg --per-pop 20 --full-per-pop 2` con los dos y `health_compare.py`. La concordancia de antes es la
del banco principal (81183e8).
Tras arreglar el fallo 20 (0d85c45), en un banco propio del worktree (`testdata\public\banco-f20`, con enlaces a `pgp/chips`, `pgp/cg`,
`pgp/untap`, `files`, `files_chrm_hg19`, `kg`, `giab`, `getrm`, `truth` y `bases-propias` del banco principal, copias de `pairs.tsv`,
`traits2.tsv`, `people.json`, `prepare.json`, `chip_sites_grch37.tsv`, `cpic_tables.json` y `formats_list.tsv`, y su propia
`store-view`), con el programa de antes (994477e) y el nuevo, uno detrás de otro: `chip-sites` de `pairs.tsv` (`pgp_sites`),
`pgp_wgs_at_chip.py --jobs 2` y, con `--fresh` y `--sections health,haplogroups`, `accuracy files` de `pairs.tsv`, `wgs_at_chip.tsv`,
`traits2.tsv`, `accuracy\formats_list.tsv` y `files_chrm_hg19\lista.tsv`, cada uno con su `--out` (`antes/…` y `despues/…`); luego,
informe a informe, las dos carpetas comparadas campo a campo.
Tras arreglar el fallo 21 (97ad3a6), en otro banco propio del worktree (`testdata\public\banco-f21`, con enlaces y copias como el del
fallo 20): `chip-sites` de `pairs.tsv` (`pgp_sites`, con el programa de 0d85c45), `pgp_wgs_at_chip.py --jobs 2` con el script de antes
(4452856; su salida, pasada a `antes/pgp/` y `accuracy/antes/`) y con el nuevo, los `wgs_at_chip/*.txt` comparados línea a línea y, con
`--fresh` y `--sections health,haplogroups`, `accuracy files` de los dos `wgs_at_chip.tsv` (`--out antes/pgp_wgs` y `despues/pgp_wgs`),
comparados campo a campo.
Tras arreglar el fallo 22 (e55b720), en otro banco propio del worktree (`testdata\public\banco-f22`, con uniones y copias como el del
fallo 21 y las posiciones del chip de `banco-f21`): `pgp_wgs_at_chip.py --jobs 2` con el script de antes (97ad3a6; su salida, pasada a
`antes/pgp/` y `accuracy/antes/`) y con el nuevo, los `wgs_at_chip/*.txt` comparados línea a línea y, con `--fresh` y `--sections
health,drugs,haplogroups,extras`, `accuracy files` de los dos `wgs_at_chip.tsv` (`--out antes/pgp_wgs` y `despues/pgp_wgs`),
comparados campo a campo.

Cada `accuracy files` salta los ficheros ya hechos (`--fresh` los rehace); las descargas siguen donde se quedaron. El código está en
`crates/dna-testbench/src/accuracy/files.rs` y `getrm.rs` y en `tools/accuracy/`.
