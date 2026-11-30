# Cuántas veces acierta cada apartado de origen

Medida del 26-nov-2026 (AADR v66.p1, bases instaladas el 25-nov) de **Ascendencia**, **Poblaciones antiguas**, **Neandertal y
denisovano** y **Haplogrupos**, con personas públicas cuyo origen se conoce: 1000 Genomes (fase 3, consentimiento abierto) y la AADR.
Es la parte 1 de 3; Salud, Fármacos y Rasgos, y Extras, Familia, Poligénicos e Historia van aparte.

**Vuelto a medir el 28-nov sobre main 5876ce5**, con los arreglos del 26-nov por la noche (programa y banco): los ficheros del banco
escritos otra vez con `prepare` y todos los formatos (Ascendencia, Haplogrupos, Neandertal y Poblaciones antiguas), y Poblaciones
antiguas entera (grupos cercanos, pueblos de cada época y personas de 1000 Genomes). Lo demás (Ascendencia de las 78 personas,
Neandertal de 1000 Genomes, Haplogrupos de 1000 Genomes y de la AADR) no usa los ficheros del banco y no se ha repetido. Lo que cambia,
en «Cambios frente a la medida anterior».

**Arreglo del banco del 28-nov por la tarde** (rama `worktree-agent-a38e70977ed57610b`, 3f25d12): el 23andMe de build 36 del que salen
las posiciones del chip numera la mitocondria sobre la secuencia Yoruba, no sobre la rCRS, y el banco la tomaba por la rCRS: cada
posición mitocondrial del chip se leía en otra, a una o dos bases. Vuelto a medir lo que lee la mitocondria, **medido el 28-nov sobre
e7f5b52**: Haplogrupos de 1000 Genomes y de los 84 ficheros del banco. El mt con chip mejora mucho (exacto 38 → 79 de cada 100 Fiables,
otra rama 6 → 1); el Y, igual. Lo de antes, en `accuracy/antes-arreglo-rsid/`.

El arreglo del fallo 12 de `docs/aciertos-salud.md` (rama `worktree-agent-aeb1e2463a0038a0c`, fc6b9d4: la mitocondria ya no se lleva
de un ensamblaje a otro con las cadenas de UCSC) no cambia nada de esta página: Haplogrupos ya decidía la numeración de la mitocondria
con lo leído (la función que pasa de la Yoruba a la rCRS solo cambia de crate, a `dna_core::mt`) y Ascendencia, Poblaciones antiguas y
Neandertal no leen la mitocondria. No se ha repetido.

Con el arreglo del fallo 13 de `docs/aciertos-salud.md` (rama `worktree-agent-a8ed27a4ca869b932`, b4a4aed) Haplogrupos ya no decide
él la numeración de la mitocondria con el árbol (`MtTree::renumber`, quitado): la toma de `Genome::mt`, que la decide una vez para todos
los apartados con la misma idea (las bases leídas, ahora frente a toda la rCRS), y si no, con la longitud del contig en la cabecera y la
versión. Vuelto a medir lo que lo usa, **medido el 28-nov sobre 81183e8**: Haplogrupos de los 84 ficheros del banco (mt, Y y lo leído)
y de 1000 Genomes (`accuracy haplo kg --per-pop 20 --full-per-pop 2`, 520 personas), **iguales caso a caso**; los 24 ficheros nuevos
con el `chrM` de hg19 dan el mismo haplogrupo mitocondrial que su 23andMe, con el programa de antes y con el de ahora. Lo de antes, en
`accuracy/antes-arreglo-chrm-hg19/` (`out/` y `haplo_kg.jsonl`).

Con el arreglo de los fallos 15 a 19 de `docs/aciertos-salud.md` (rama `worktree-agent-a973169a9bd673350`, a755161) Haplogrupos baja a
Poco fiable, con `source_level` y aviso, las ramas leídas pasada la 302 y el haplogrupo cuando la numeración de la mitocondria queda
dudosa, y el banco decide la numeración con `dna_core::mt::decide`. Vuelto a medir, **medido el 29-nov sobre a755161** con el programa
de antes (180bb6c) al lado, en un banco propio del worktree: Haplogrupos de 1000 Genomes (`accuracy haplo kg --per-pop 20
--full-per-pop 2`, 520 personas), de los 84 ficheros del banco, de los 24 con el `chrM` de hg19 y de las 15 parejas y los 120 chips del
PGP, **iguales caso a caso** (ninguno tiene la numeración dudosa). Esta página no cambia.

Se mide, no se cambia nada del análisis. Cada persona se aparta de todas las referencias en las que está (si no, el resultado sale
inflado: la persona se parece a sí misma). Las tablas completas, con los recuentos, se rehacen con el resumen del final («Cómo repetirlo»);
los resultados crudos (una línea JSON por caso) están en `testdata/public/testbench/accuracy/` (fuera del git).

## Resumen: cuando sale Fiable, acierta…

- **Ascendencia** (78 personas de las 26 poblaciones de 1000 Genomes, apartadas de todas las referencias, con un chip de 23andMe):
  - el país más grande de la AADR Human Origins (la pestaña que se abre primero): **100 de cada 100** Fiables (38/38); Con dudas, 67;
  - el del Estonian Biocentre: **87 de cada 100** (falla con Bangladés, Pakistán y Sri Lanka, que salen India);
  - el componente de 1000 Genomes: **98 de cada 100**; en HGDP y SGDP el componente es siempre de su continente;
  - la región del mundo o el continente que suma más: **siempre** (60 de 60);
  - la población más parecida es la suya 98 de cada 100 en 1000 Genomes y 85-88 en las bases por países (si no, una vecina).
- **Poblaciones antiguas**:
  - grupo antiguo más cercano (481 personas antiguas apartadas, sin parientes en la AADR): el suyo **1 de cada 4**; de su misma región **7 de cada 10**; el nivel
    Fiable dice la calidad del genoma del grupo, no la cercanía;
  - modelo de Europa en 1000 Genomes: el orden y los valores de la estepa son los de Haak et al. 2015 y Mathieson et al. 2015 (CEU 50 %,
    GBR 51 %, IBS 33 %, TSI 37 %, FIN 55 %);
  - pueblos de la historia (119 personas antiguas de 119 pueblos y épocas, apartadas, sin parientes en la AADR): con la mezcla de su
    época Fiable, el pueblo con más parte es el suyo **75 de cada 100** en su zona y **60** en el mundo; con la de todas las épocas, 63 y
    60 (desde el 26-nov, con la zona de origen de cada pueblo; antes, 68 y 58 en su zona). Para la gente de hoy, el
    pueblo principal cambia entre el chip y el genoma entero 1 de cada 4 veces.
- **Neandertal y denisovano**: valores del orden de lo publicado (neandertal 1,6-2,0 % fuera de África con todas las posiciones, dentro de
  Prüfer et al. 2017; África casi cero) y el orden Asia oriental > Europa con el genoma entero; **con un chip ese orden se pierde**
  (en las mismas personas, Europa sube un 14 % de media y Asia oriental baja un 4 %).
- **Haplogrupos**: Y Fiable con chip **en la línea verdadera siempre** (0 de 252 en otra rama; exacto el 50 %, más general el 37 %); mt
  Fiable con chip en la línea verdadera **99 de cada 100** (exacto 79, rama vecina equivocada 1: 3 de 515; medido el 28-nov sobre
  e7f5b52, con la mitocondria del chip en la rCRS; antes, 94, 38 y 6); Y antiguo, 95-97 de cada 100.
- **Formatos** (28-nov, con los ficheros del banco escritos otra vez): dan lo mismo (VCF GRCh38: diferencias de centésimas en el
  neandertal y de un punto en la estepa; FamilyTreeDNA: sin Y ni mt).
- Encontrado y arreglado el 26-nov: Chukotka salía en «Europa del Este» por la tabla de regiones; `analyse_excluding` no apartaba a la
  persona de la lista de cercanos; la zona de los pueblos era la del lugar del hallazgo y no la de su origen (ver «Cosas encontradas»).

## Cómo se ha medido

**Personas.** De 1000 Genomes, solo las que no tienen ningún pariente en 1000 Genomes (lista publicada
`20140625_related_individuals.txt`, las dos columnas: desde el 26-nov por la noche también los parientes que están entre las 2.504),
elegidas al azar con una semilla fija dentro de cada una de las 26 poblaciones (siempre las mismas). De la AADR, personas antiguas de
calidad «Pass» sin parientes anotados en la AADR (desde el 26-nov por la noche), elegidas al azar por periodo y región del mundo, o por
pueblo y época.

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

**Quién.** 78 personas de 1000 Genomes, 3 de cada una de las 26 poblaciones, sin parientes (ni entre las 2.504 ni entre las 31 que
quedaron fuera de la fase 3, que están en la AADR). Con todas las posiciones, la primera de cada población (26). Con los formatos, las 12
del banco.

**Cómo se aparta a la persona** (`dna_ancestry::leave_out`, el análisis del programa sin tocar):

- 1000 Genomes: fuera de los recuentos de su población y, si es latinoamericana (MXL, PUR, CLM, PEL), también de la gente de la que se
  deduce el componente nativo americano.
- AADR Human Origins: fuera por su identificador. Este conjunto tiene unas 2.500 personas de 1000 Genomes (las mismas que se prueban, con
  la etiqueta de su población): sin apartarlas, cada persona se encontraría a sí misma.
- Estonian Biocentre: el programa lo analiza junto con la AADR Human Origins; la persona sale de las dos.
- HGDP y SGDP no tienen personas de 1000 Genomes.

Es la misma forma de apartar de la calibración del 21 y el 25-nov (`docs/ancestry-calibration.md`), salvo que allí 1000 Genomes no probaba a los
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
  parte. La página no da nivel a esta suma, y aquí tampoco se le pone: se cuenta con cualquier suma (en `resumen.md`, también por
  tramos de la suma: desde el 50 %, del 30 al 50 % y menos del 30 %).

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
| 1000 Genomes | 98 % (59/60) | 67 % (12/18) | 20/20 | 4/6 |
| AADR Human Origins | 85 % (51/60) | 67 % (12/18) | 17/20 | 4/6 |
| Estonian Biocentre | 88 % (53/60) | 61 % (11/18) | 19/20 | 4/6 |

Todas estas tarjetas salen Fiables (las poblaciones de 1000 Genomes y de la AADR tienen gente de sobra).

Cambio del 26-nov por la noche: una de las 78, NA19664 (MXL), tiene un pariente de segundo grado (NA19660) en la AADR Human Origins; el
banco no apartaba a los parientes de la lista de 1000 Genomes que están entre las 2.504 (solo leía la primera columna). Ahora sale
NA19651, la siguiente de su población, y la población más parecida de las mezcladas con el chip baja de 13 a 12 de 18 (1000 Genomes y
AADR HO) y de 12 a 11 (Estonian Biocentre): NA19664 salía MXL y NA19651 no. Nada más cambia.

### Región del mundo o continente

Acierta en **todos** los casos (60 de 60 con el chip y 20 de 20 completo, en las cinco referencias), con cualquier suma.

### Posiciones y formatos

Posiciones que usa cada referencia (mediana; el análisis toma una cada 20.000 bases): 1000 Genomes 108.401 con el chip y 129.286
completo; HGDP 107.544 y 128.315; SGDP 103.239 y 121.049; AADR Human Origins 64.650 y 88.197; Estonian Biocentre 37.059 y 37.802.
Con todas las posiciones se usan un 20-35 % más (en el Estonian Biocentre, casi las mismas: su límite son sus propios sitios), y los
aciertos no cambian de forma apreciable: lo que decide es la parte del componente, como ya decía la calibración.

Formatos (medido el 28-nov sobre main 5876ce5, con los 84 ficheros del banco escritos otra vez): los cinco formatos de chip y el VCF
GRCh37 dan exactamente las mismas posiciones y genotipos que el 23andMe (902.307 posiciones autosómicas leídas, ninguna distinta) y, por
tanto, el mismo resultado. El VCF GRCh38 pierde 1.017 posiciones al volver a GRCh37 (0,1 %) y gana 4; en las 12 personas y las 5
referencias, el país o componente más grande y la población más parecida son los mismos que con el 23andMe (60 de 60) y las partes
cambian como mucho 0,6 puntos (antes, 1,1). Son 8.927 posiciones menos que el 26-nov: las que `prepare` ya no escribe porque no se sabe
su genotipo (ver «Cambios frente a la medida anterior»).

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

**Quién.** 481 personas antiguas de la AADR de calidad «Pass», con 100.000 posiciones leídas o más, de grupos con al menos otras tres
personas y sin parientes anotados en la AADR: hasta 4 de cada combinación de periodo y región del mundo (126 combinaciones), de grupos
distintos cuando se puede. (Rehecho el 26-nov con los arreglos 1 y 2 de «Cosas encontradas», y otra vez por la noche sin las personas con
parientes, arreglo 7; ver «Qué cambió el 26-nov» al final de este apartado.)

**Cómo.** Como el apartado: la persona se sitúa entre los componentes principales de la AADR con sus propias posiciones (todas, o solo las
del chip: mediana de 670.936 y 348.483 posiciones; de ellas, 570.704 y 324.789 con peso en los componentes), y se ordenan los
grupos por la distancia al centro de cada uno (pesado por la raíz de las posiciones de su gente). La persona se quita de la lista de personas y del centro de su grupo,
con la misma función del apartado (`dna_ancient::leave_out::nearest_excluding`, la que usa `analyse_excluding` desde el arreglo 2 del
26-nov; antes el banco lo calculaba aparte con las mismas fórmulas). Los componentes principales se calcularon al instalar la AADR con
todas las personas: eso no se puede rehacer sin ella.

**Acierto**: el primer grupo de la lista es el suyo, uno del mismo periodo y región, uno de la misma región o uno de su cultura. Nivel: el
del grupo (en este apartado, la calidad de la AADR de la mayoría de su gente, no la cercanía).

Medido el 28-nov sobre main 5876ce5 (las mismas 481 personas):

| Acierto del primer grupo | Chip: Fiable | Chip: Con dudas | Chip: todos | Completo: todos |
|---|---|---|---|---|
| Su propio grupo | 24 % (104/426) | 4 % (2/55) | 22 % | 25 % |
| Su grupo entre los 5 primeros | 50 % (214/426) | 29 % (16/55) | 48 % | 50 % |
| Mismo periodo y región | 42 % (177/426) | 18 % (10/55) | 39 % | 41 % |
| Misma región, cualquier periodo | **69 % (293/426)** | 58 % (32/55) | 68 % | 69 % |
| Misma cultura | 29 % (124/426) | 7 % (4/55) | 27 % | 30 % |
| Persona más cercana de su grupo | 26 % (110/426) | 11 % (6/55) | 24 % | 25 % |
| Persona más cercana del mismo periodo y región | 42 % (180/426) | 25 % (14/55) | 40 % | 39 % |

(El 26-nov: Fiable 430 y Con dudas 51; los aciertos de Fiable, 105, 217, 179, 296, 125, 112 y 182. Los grupos son los mismos; solo
cambia el nivel de 9 de las 962 pruebas, ver «Cambios frente a la medida anterior».)

Su propio grupo está, entre 3.536, en el puesto 6 de mediana (el 75 % en el 22 o antes). Por periodo, el mismo periodo y región acierta
más en el Neolítico (48 %), el Holoceno africano (75-90 %) y el Paleolítico superior (65 %) que en las épocas históricas: Edad del Hierro
28 %, época romana 12 % (3 de 24), Antigüedad tardía 22 %, Edad Media 27 %, Edad Moderna 33 %.

**Errores.** De los 481 (completo), el primer grupo es del mismo periodo y región en 197, de la misma región y otro periodo en 135, del
mismo periodo y otra región en 55 y de ambos distintos en 94. Lo más común es un grupo del mismo sitio de la época de antes o de después
(continuidad: Yamnaya del Don temprano frente a Yamnaya del Don medio, Irlanda megalítica frente al Neolítico de Escocia) o, en épocas con
mucha gente que se movía (romanos, medievales), uno de lejos (conquistadores húngaros cerca de la Edad del Hierro de Bulgaria). El chip
casi no cambia nada (0-3 puntos).

**Qué quiere decir.** El grupo más cercano no es «tu» grupo: con estas personas de origen conocido, el primero es el suyo 1 de cada 4
veces y es de su misma región 7 de cada 10. El nivel Fiable no habla de la cercanía sino de la calidad de los genomas del grupo.

**Qué cambió el 26-nov.** Con los arreglos 1 y 2 de «Cosas encontradas», la lista de cercanos sale de la función del apartado y la gente
del Antiguo Mar de Bering cuenta en Siberia. Las 380 personas que salen en las dos medidas dan el mismo primer grupo, el mismo puesto de su
grupo y la misma persona más cercana que con el cálculo aparte del banco (756 de 760 pruebas con los diez primeros grupos idénticos; las
otras 4, del Antiguo Mar de Bering, solo cambian de región). Las cifras se mueven 1-3 puntos porque cambian 105 de las personas elegidas
al azar: el sorteo es por combinación de periodo y región, y la gente de Chukotka ha pasado de Europa del Este a Siberia. Las de antes
están en `ancient_near.antes-26nov.jsonl`.

**Y por la noche (arreglo 7).** 75 de las 485 tenían parientes anotados en la AADR, que el apartado no aparta: acertaban su grupo bastante
más que las demás (con el chip, el suyo 31 % frente a 21 %; mismo periodo y región 55 % frente a 38 %). Fuera ellas, entran 71 de las
mismas casillas (en 4 no quedan bastantes) y las cifras bajan 0-5 puntos (su grupo, con el chip y Fiable, 25 → 24 %; mismo periodo y
región 44 → 42 %; persona más cercana de su grupo 31 → 26 %). Las 410 que siguen dan el mismo primer grupo que antes en las 820 pruebas. Las de antes de
este cambio están en `ancient_near.antes-parientes.jsonl`.

### 2.2 Modelos publicados (personas de 1000 Genomes)

**Quién.** 41 personas de 1000 Genomes sin parientes: 4 de CEU, GBR, IBS, TSI y FIN y 1 de cada una de las otras 21 poblaciones. Las
2.548 personas de 1000 Genomes están en la AADR con su genoma entero (unas 1.087.000 posiciones), así que se prueban con sus propios
genotipos de la AADR (completo) y solo con las del chip (unas 597.500), y se apartan de todos los grupos con `analyse_excluding` (importa:
el modelo de América usa a CEU y YRI como fuentes).

**Modelo de Europa** (Haak et al. 2015: cazadores-recolectores occidentales, agricultores de Anatolia y estepa), media de las cuatro
personas de cada población, frente a lo publicado (medido el 28-nov sobre main 5876ce5: igual que el 26-nov):

| Población | WHG | Agricultores | Estepa | Fiables (de 4) | Mathieson et al. 2015 (HG / EF / estepa) | Haak et al. 2015, fig. S9.25c (WHG / EN / Yamnaya) |
|---|---|---|---|---|---|---|
| CEU | 11 % | 39 % | 50 % | 4 | 20 / 26 / 55 % | — |
| GBR | 10 % | 39 % | 51 % | 4 | 36 / 23 / 41 % | ingleses: 14 / 45 / 42 % |
| IBS | 9 % | 58 % | 33 % | 2 | 0 / 69 / 31 % | españoles: 0 / 78 / 22 % |
| TSI | 2 % | 62 % | 37 % | 0 | 0 / 64 / 36 % | toscanos: 0 / 73 / 27 % |
| FIN | 13 % | 32 % | 55 % | 1 | no encaja (no lo dan) | fineses: 32 / 0 / 68 % (encaja mal; con nganasan, 8 / 32 / 50 %) |

Con todas las posiciones; con el chip, las medias cambian como mucho un punto (y Fiables: los mismos, salvo un TSI más). Fuentes: Mathieson
et al. 2015 (*Nature* 528:499, Métodos: las proporciones de CEU, GBR, IBS y TSI que usan para su búsqueda de selección; sin FIN porque «no
encaja bien en este modelo»); Haak et al. 2015 (*Nature* 522:207, información suplementaria 9, figuras S9.25c y S9.26c, valores impresos en
la figura, sin error típico).

- **Estepa**: el orden es el publicado (fineses y noroeste de Europa por encima del 50 %, Iberia e Italia hacia un tercio) y los valores
  caen entre los de los dos artículos, o cerca: CEU 50 % (Mathieson 55 %), IBS 33 % (31 y 22 %), TSI 37 % (36 y 27 %). Los británicos
  salen algo más esteparios (51 % frente a 41-42 %).
- **Cazadores y agricultores**: los artículos no se ponen de acuerdo entre ellos (el reparto entre WHG y agricultores depende de qué grupos
  antiguos se usen); el programa da menos WHG que los dos en el noroeste de Europa (10-11 % frente a 14-36 %).
- **Encaje**: Fiable en los 8 del noroeste de Europa, en 2 de 4 españoles, en ninguno de los toscanos y en 1 de 4 fineses (que tampoco
  encajan en los artículos sin una cuarta fuente siberiana).

**El modelo publicado de su región** (medido el 28-nov sobre main 5876ce5), en las 37 personas que tienen uno (las 4 de África
occidental no tienen): Fiable en 24 y Con dudas en 4 con todas las posiciones (24 y 5 con el chip; el 26-nov, 21 y 7, y 21 y 8). Los 3
que suben son los del modelo de América (CLM, PEL y PUR, con las mismas partes): la fuente aproximada del Caribe ya no baja el nivel,
que sale solo del ajuste (arreglo del 26-nov por la noche; la nota «Fuente aproximada» sigue). El de América no es para ASW ni ACB (el
propio apartado lo dice). Ejemplos: CHB, Yellow River 91 % + Liangdao 9 % (Fiable); GIH, AASI 34 % + Indus Periphery 49 % + estepa 16 %
(Con dudas); PEL, Caribe 79 % + CEU 21 % (Fiable; antes Con dudas). El modelo mundial de fuentes antiguas encaja (Fiable) en 21 de 41 con
todas las posiciones y en 26 con el chip, como el 26-nov; la segunda tanda (fuentes de la Edad del Hierro y época romana) hizo falta en
13 y 10.

### 2.3 Pueblos de la historia, de todas las épocas y por épocas

**Quién.** De cada pueblo de cada época con al menos 6 personas útiles (para que, apartada una, queden las 5 que pide el programa), una
persona al azar sin parientes anotados en la AADR: 119 personas antiguas de 119 pueblos-época. Cada una con todas sus posiciones de la AADR (mediana 574.164, de 5.850 a 1.134.853) y solo con las del chip (mediana 305.473, de 3.138 a 603.496: casi todos los genomas
antiguos leen menos posiciones que un chip, y el chip solo lee la mitad de las suyas).

**Cómo.** `dna_ancient::leave_out::peoples_excluding`: el recuento y los ajustes del apartado (`count`, `fit_peoples`, la parte de pueblos
de `fit_world` y `fit_by_era`) con la persona fuera de todos los grupos y pueblos. Se miran cuatro mezclas: la de su época (mundial y de su
zona del mundo) y la de todas las épocas (mundial y de su zona); en la de todas las épocas solo las personas de las etiquetas de siempre
de su pueblo (no las que solo usan las épocas). Las personas con muy pocas posiciones (4-6 casos según la mezcla) no tienen resultado y
no cuentan. «Su zona» es, desde el 26-nov, la de origen de su pueblo (arreglo 3 de «Cosas encontradas»; antes, la del lugar donde se
halló la persona); si esa región no tiene mezcla propia (el Cáucaso, el norte de África), la de su lugar. Rehecho el 26-nov con las mismas
119 personas; lo de antes está en `ancient_peoples.antes-26nov.jsonl`.

**Acierto**: su pueblo es la parte más grande. (Ser el 50 % o más da casi lo mismo, porque las mezclas son de dos pueblos.) Nivel: el
del ajuste, que sale del valor p (si el modelo encaja), no de si el pueblo es el bueno.

Medido el 28-nov sobre main 5876ce5: las 238 pruebas (119 personas, chip y completo) dan exactamente lo mismo que el 26-nov por la noche.

| Mezcla | Chip: Fiable | Chip: Con dudas | Chip: Poco fiable | Chip: todos | Completo: todos | Su pueblo tiene algo (chip) | Antes del 26-nov (chip: Fiable / todos) |
|---|---|---|---|---|---|---|---|
| Su época, su zona | **75 % (68/91)** | 71 % (5/7) | 77 % (10/13) | 75 % (83/111) | 74 % (83/112) | 84 % | 68 % / 67 % |
| Su época, mundial | **60 % (61/101)** | 70 % (7/10) | 2/2 | 62 % (70/113) | 65 % (73/113) | 70 % | 63 % / 64 % |
| Todas las épocas, su zona | 63 % (41/65) | 3/5 | 58 % (7/12) | 62 % (51/82) | 63 % (52/83) | 71 % | 58 % / 54 % |
| Todas las épocas, mundial | 60 % (43/72) | 62 % (5/8) | 1/3 | 59 % (49/83) | 54 % (45/84) | 65 % | 62 % / 61 % |

Por época (chip, su zona): Edad del Hierro 77 % (20/26), época romana 73 % (22/30), Antigüedad tardía 67 % (12/18), Edad Media 78 %
(29/37); antes del 26-nov, 72, 67, 56 y 70 %.

**Sin parientes (26-nov por la noche, arreglo 7).** 17 de las 119 tenían parientes anotados en la AADR; se cambian por la siguiente de
su pueblo y época (las demás 102 no cambian). Con ellas, tras el cambio de zona de la mañana, el chip Fiable daba 74 % (67/91) en su época
y su zona, 63 % (64/101) en su época en el mundo, 60 % (38/63) y 62 % (46/74) con todas las épocas: sin ellas, 75, 60, 63 y 60 %. Aquí los
parientes no inflaban nada que se vea (cambian 1-3 puntos en los dos sentidos). Las de antes de este cambio están en
`ancient_peoples.antes-parientes.jsonl`.

**Su pueblo es siempre candidato** en su zona desde el 26-nov. Antes no lo era en el 6-8 % de los casos: personas cuyo lugar cae en una
zona que no lista su pueblo (ávaros, hunos, sármatas y húngaros hallados en Hungría, que es «Europa central y occidental»; sakas de
Xinjiang, que es «Asia oriental»; los del Antiguo Mar de Bering, por el error de la región de Chukotka). Con la zona de origen, 11 de las
111 pruebas de su época (chip) cambian de zona (húngaros a Europa del Este, anglosajones a Europa central, lapita y Nepal a Asia oriental,
sármatas a Europa del Este, sakas a Irán y Asia central, tarand al norte de Europa, griegos a los Balcanes, persas a Irán), y en 7 de
ellas sale su pueblo (antes, en 2). Aun midiendo con la zona del lugar, como antes, el acierto sube (71 % con el chip en su época, 72 % las Fiables),
porque los ávaros y los hunos son ahora candidatos de Europa central y occidental. Las mezclas mundiales no usan las zonas y no cambian.
En la mezcla mundial su pueblo siempre está, y la preselección de 16 lo deja dentro el 89-100 % de las veces.

**Errores más frecuentes** (pueblo verdadero → mayor parte): pueblos vecinos y emparentados que los propios artículos separan con
dificultad: tibetanos ↔ Nepal, germanos ↔ nórdicos antes de los vikingos, romanos de los Balcanes → bizantinos y romanos, francos →
galos, ávaros → romanos, escitas → sármatas, sakas → hunos, galos y celtas de Europa central → britanos, etruscos, griegos y púnicos entre
sí (y con tracios), anatolios → fenicios de Levante. Cuando falla, su pueblo sigue en la mezcla con alguna parte en 10 de 28 casos (chip,
su época y zona; con los parientes, 12 de 29; antes del cambio de zona, 14 de 36).

**Qué quiere decir.** Cuando la mezcla de tu época sale Fiable, el pueblo con más parte es el de una persona de ese pueblo unas 3 de cada
4 veces en su zona (75 de cada 100) y 3 de cada 5 en el mundo (60); Fiable quiere decir que el modelo encaja, no que el nombre del pueblo
sea seguro. La mezcla de todas las épocas acierta menos (60-63 de cada 100), porque compiten pueblos de épocas distintas del mismo sitio. Con el chip
sale lo mismo que con todas las posiciones.

**Gente de hoy (las 41 de 1000 Genomes de 2.2).** No hay verdad para ella; lo que se mide es si el resultado se mantiene al leer solo las
posiciones del chip.

Medido el 28-nov sobre main 5876ce5 (igual que el 26-nov):

| Mezcla mundial | Misma mayor parte, chip y completo | Mismo nivel | Diferencia media de las partes |
|---|---|---|---|
| Todas las épocas | 76 % (31/41) | 88 % | 27 puntos |
| Edad del Hierro | 71 % | 78 % | 29 puntos |
| Época romana | 78 % | 90 % | 21 puntos |
| Antigüedad tardía | 66 % | 95 % | 34 puntos |
| Edad Media | 85 % | 90 % | 19 puntos |

(Diferencia de las partes: la mitad de la suma de las diferencias de todos los pueblos; 100 sería una mezcla sin ningún pueblo en común.)
Una de cada cuatro veces cambia el pueblo principal y las partes se mueven 20-35 puntos: son pueblos muy parecidos que se reparten la parte.
De las cuatro personas de cada población europea, el pueblo principal tampoco coincide entre ellas: con todas las posiciones, los GBR salen
en la Edad Media vikingos (2), anglosajones o francos, y en época romana galos (2), britanos o frisones; los IBS, hispanorromanos en la Edad
Media (3 de 4) pero galos en la Edad del Hierro (3 de 4); los TSI, romanos en época romana y en la Antigüedad tardía; los FIN, Tarand en la
Antigüedad tardía (4 de 4). Niveles de las mezclas por época: Fiable 58 % (95 de 164), Con dudas 12 %, Poco fiable 30 %.

## 3. Neandertal y denisovano

**Quién.** Las mismas 78 personas de Ascendencia (3 por población) con las posiciones del chip, y la primera de cada población (26) con
todas las posiciones de Sprime que tiene el panel. Pasadas por el apartado tal cual (`dna_archaic::analyse`).

**No se puede apartar a la persona**: Sprime (Browning et al. 2018, *Cell* 173:53) se calculó con estos mismos genomas de 1000 Genomes, y
la corrección del apartado por las posiciones leídas sale de la gente no africana del panel (una persona entre unas 1.500: no cambia nada
apreciable). Por eso aquí no hay «acierto» persona a persona, sino promedios por población frente a lo publicado.

**Posiciones de Sprime leídas** (neandertal): 7.601 con el chip, 375.832 con todas.

Con el chip, las 78 (3 por población); completo, la primera de cada población (26) y, entre paréntesis, lo que da el chip en esas mismas
personas (desde el 26-nov por la noche: antes se comparaba el completo con la media del chip de las tres, que son otras personas).

| Población | n | Neandertal chip | Neandertal completo (chip, mismas personas) | Sankararaman 2014 | Denisovano chip | Denisovano completo (chip, mismas personas) |
|---|---|---|---|---|---|---|
| Europa (media) | 15 / 5 | 1,92 % | 1,63 % (1,86 %) | 1,07-1,20 % | 0,18 % | 0,11 % (0,19 %) |
| Asia oriental (media) | 15 / 5 | 1,91 % | 1,99 % (1,92 %) | 1,37-1,40 % | 0,26 % | 0,31 % (0,23 %) |
| Asia del Sur (media) | 15 / 5 | 1,56 % | 1,74 % (1,58 %) | — | 0,14 % | 0,21 % (0,13 %) |
| América (media) | 12 / 4 | 1,79 % | 1,69 % (1,88 %) | 1,05-1,22 % | 0,20 % | 0,20 % (0,24 %) |
| África (media, con ACB y ASW) | 21 / 7 | 0,12 % | 0,11 % (0,11 %) | LWK 0,08 %, ASW 0,34 % | 0,01 % | 0,02 % (0,02 %) |
| IBS / TSI / CEU / GBR / FIN | 3 / 1 c. u. | 1,84 / 1,85 / 2,02 / 1,98 / 1,93 % | 1,69 / 1,61 / 1,66 / 1,65 / 1,56 % (1,93 / 1,81 / 1,96 / 1,93 / 1,69 %) | 1,07 / 1,11 / 1,17 / 1,15 / 1,20 % | | |
| CHB / CHS / JPT | 3 / 1 c. u. | 1,94 / 1,99 / 1,90 % | 1,98 / 2,25 / 1,91 % (1,85 / 2,18 / 1,84 %) | 1,40 / 1,37 / 1,38 % | | |
| YRI / LWK / ESN / GWD / MSL | 3 / 1 c. u. | 0,01-0,09 % | 0,02-0,10 % (0,01-0,09 %) | LWK 0,08 % | | |

(Tabla con todas las poblaciones en `accuracy/resumen.md`. El 26-nov por la noche, NA19664 (MXL), que tiene un pariente en la AADR, se
cambió por NA19651: la media del chip de América pasa de 1,78 a 1,79 %.)

Lo publicado:

- Sankararaman et al. 2014 (*Nature* 507:354, tabla 1): neandertal 1,07-1,20 % en las cinco europeas, 1,37-1,40 % en CHB, CHS y JPT,
  1,05-1,22 % en las americanas, 0,08 % en LWK y 0,34 % en ASW; Asia oriental 1,38 % y Europa 1,15 % de media.
- Prüfer et al. 2017 (*Science* 358:655), con el genoma de Vindija: 1,8-2,6 % fuera de África y Oceanía (Asia oriental 2,3-2,6 %, oeste de
  Eurasia 1,8-2,4 %).
- Sankararaman et al. 2016 (*Curr. Biol.* 26:1241, tabla 1): denisovano 0,02 % en el oeste de Eurasia, 0,06 % en Asia del Sur y oriental,
  0,05 % en América, 0,85 % en Oceanía (papúes 1,12 %).
- Vernot et al. 2016 (*Science* 352:235): secuencia arcaica por persona de 65 Mb en Asia oriental, 55 Mb en Asia del Sur y 51 Mb en
  Europa; casi nada en África.

**Comparación.**

- **Valores**: los del programa (1,6-2,0 % fuera de África con todas las posiciones) quedan por encima de Sankararaman 2014 y dentro del
  intervalo de Prüfer 2017, que es la estimación más reciente. África sale casi a cero (0,01-0,10 %), como en lo publicado, y los
  afroamericanos y afrocaribeños, con su parte europea, en 0,2-0,3 % (Sankararaman 2014: ASW 0,34 %).
- **Orden** con todas las posiciones: Asia oriental (1,99 %) > Asia del Sur (1,74 %) ≈ América (1,69 %) > Europa (1,63 %) > África,
  como en lo publicado (Asia oriental un 20 % por encima de Europa; Sankararaman 2014, un 20 %).
- **Con el chip el orden se pierde**: Europa 1,92 % ≈ Asia oriental 1,91 % > Asia del Sur 1,56 %. El chip solo lee unas 7.600 posiciones
  de Sprime y la corrección por las posiciones leídas es un solo factor para todos (×0,49, de toda la gente no africana del panel). En las
  mismas personas, sube a los europeos un 8-18 % sobre su valor completo (un 14 % de media) y a los americanos un 11 %, y baja a los del
  sur de Asia un 4-17 % (un 9 % de media); para Asia oriental el chip da casi lo mismo (un 4 % menos). (Antes del 26-nov por la noche esto
  se medía con la media del chip de las tres personas de cada población frente al completo de una: «un 15-20 %» y «un 5-17 %».)
- **Denisovano**: el orden (Asia oriental y del Sur por encima de Europa, África a cero) es el publicado, pero los valores son de 2 a 5
  veces los de Sankararaman 2016 (0,11-0,31 % frente a 0,02-0,06 %), y con el chip el orden entre Asia del Sur y Europa se invierte. 1000
  Genomes no tiene oceánicos: la ascendencia denisovana alta de Oceanía no se ha podido medir.

**Niveles** (chip): neandertal Fiable en las 57 personas no africanas y en 1 africana, Con dudas en 14 africanas y Poco fiable en 6; con
todas las posiciones, Fiable en las 19 no africanas y Con dudas en las 7 africanas. Denisovano: nunca Fiable (Con dudas 26 y Poco fiable
52 con el chip).

**Qué quiere decir.** El porcentaje de neandertal Fiable es del orden correcto (1,4-2,2 % fuera de África) y separa bien África del resto,
pero con un chip no sirve para comparar regiones: un europeo y un asiático oriental salen igual, y un europeo sale algo más alto de lo que
daría su genoma entero. El denisovano es solo orientativo (el propio apartado lo deja en Con dudas o Poco fiable).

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

El apartado no usa esas personas para decidir tu haplogrupo (desde el 30-nov ni siquiera las enseña: se quitaron sus pestañas AADR y
1000 Genomes; el banco sigue leyendo las dos bases, `kg_haplogroups` y `aadr_haplogroups`, solo como verdad): no hace falta apartar a nadie.

**Posiciones.** Y de 1000 Genomes: las del Y del 23andMe que tiene el VCF del Y de la fase 3 (como `prepare`; mediana de 804
marcadores del árbol leídos) o todo el VCF (mediana de 36.839). mt: las del chip pasadas a la rCRS (desde el 28-nov por la tarde; 1.875
del árbol; antes, sin pasarlas, 782). Y antiguo: sus posiciones del Y
de la AADR (todas, mediana de 11.951) o solo las del chip (mediana de 397).

**Acierto**, en el árbol: **exacto**; **más concreto** (una rama por debajo de la verdad: el programa baja más que la llamada publicada,
que con YFull suele ser lo esperable, pero no se puede comprobar); **antepasado** (correcto pero menos concreto); **otra rama** (error).

| Haplogrupo | Nivel | n | Exacto | Más concreto | Antepasado | Otra rama |
|---|---|---|---|---|---|---|
| Y 1000 Genomes, chip | Fiable (todos) | 254 | 50 % | 12 % | 37 % | **0 %** |
| Y 1000 Genomes, todo el VCF | Fiable (todos) | 52 | 4 % | 96 % | 0 % | **0 %** |
| mt 1000 Genomes, chip (28-nov sobre e7f5b52) | Fiable | 515 | **79 %** | 1 % | 19 % | **1 %** (3) |
| mt 1000 Genomes, chip (28-nov sobre e7f5b52) | Con dudas | 5 | 1 de 5 | 0 | 4 de 5 | 0 |
| mt 1000 Genomes, chip, antes (mitocondria sin pasar a la rCRS) | Fiable | 482 | 38 % | 2 % | 54 % | 6 % |
| mt 1000 Genomes, chip, antes (mitocondria sin pasar a la rCRS) | Con dudas | 38 | 11 % | 5 % | 84 % | 0 % |
| Y antiguo AADR, chip | Fiable | 158 | 16 % | 6 % | 75 % | **3 %** |
| Y antiguo AADR, chip | Con dudas / Poco fiable | 12 / 5 | 1 de 17 | 0 | 16 de 17 | 0 |
| Y antiguo AADR, todas sus posiciones | Fiable | 174 | 33 % | 29 % | 33 % | **5 %** |

(En el Y de 1000 Genomes, 2 hombres sin rama de YFull para comparar. De los 200 antiguos, 25 tienen un haplogrupo de la AADR que no se
encuentra en YFull y no cuentan, y 5 no tienen resultado con el chip por leer demasiado pocas posiciones.)

Antepasado correcto, niveles por encima de la verdad: Y chip, 30 de los 95 a 6 o más niveles (por ejemplo, R-L657 y R-Y7 que se quedan en R-M417, 11 hombres); mt chip, 83 de 102 a 1-2 niveles y ninguno a más de 4 (antes, 150 de 291, y 43 a 5 o más).

**Errores del mt.** Con la mitocondria del chip en la rCRS (28-nov sobre e7f5b52) quedan 3 de 515 Fiables en una rama hermana, con 31-36
marcadores a favor y 0-1 en contra: N9b3 → N9b1 (NA19079, JPT), A2r1 → A2p2 (NA19722, MXL) y R6a2 → R6a1 (HG03491, PJL). Antes eran 30
(6 %: D1 → D4j3, M35 → C1d1c1, T2b → T2e1a1a, U3a1a → U4a2a, HV15 → HV4a2a, C7a1 → C7b, C1c3 → C1d1a…) y se dijo que no venían de la
corrección de hebra ni de la numeración Yoruba porque `dna-testbench accuracy haplo mt-check` daba lo mismo sin darles la vuelta. Esa
comprobación usaba las mismas posiciones del chip, y eran las que estaban mal: el 23andMe de build 36 de donde salen numera la
mitocondria sobre la secuencia Yoruba y el banco las tomaba por la rCRS (arreglado en 3f25d12: `accuracy haplo` las pasa a la rCRS con
`prepare::mt_yoruba`). Los 30 errores eran casi todos de eso: con las posiciones bien, 24 salen exactos (T2b4 y C7a1, por ejemplo),
5 en un antepasado y 1 sigue en otra rama (HG03491); los otros 2 errores de ahora antes salían en un antepasado.

**Errores del Y antiguo.** Con el chip (unas 400 posiciones del Y) casi todo se queda en un antepasado (68 de 134 a 6 o más niveles: la
letra y poco más). Los 5 de otra rama con el chip y los 8 con todas las posiciones son casi todos Fiables con muchos marcadores a favor
(un sajón de Inglaterra R-S16185 sale I-Z58 con 555 a favor y 4 en contra; un vikingo I-Y14999 sale I-A6625 con 41 a favor y ninguno en
contra; un Yamnaya de Moldavia J-L283 sale I-M423 con solo 120 posiciones del chip). Con tantos marcadores a favor puede que el error sea
de la llamada de la AADR y no del apartado; con estos datos no se puede saber.

**Qué quiere decir.**

- **Y**: con un chip, el haplogrupo Fiable está en tu línea verdadera en todos los hombres medidos (0 de 252 en otra rama); la mitad de las
  veces es exactamente el publicado y un tercio se queda más arriba. Con el Y entero (secuenciación) baja más que el estudio.
- **mt**: con un chip, el Fiable está en tu línea 99 de cada 100 veces y 79 de cada 100 es la rama exacta (casi todo lo demás se queda
  1-2 niveles por encima); 1 de cada 100 es una rama vecina equivocada (28-nov sobre e7f5b52; antes de pasar la mitocondria del chip a la
  rCRS, 94, 38 y 6).
- **Y antiguo** (datos con daño y lecturas sueltas): en la línea verdadera 97 de cada 100 con el chip y 95 con todas las posiciones; con el
  chip, casi siempre solo la parte alta del árbol.

## Formatos de fichero (Haplogrupos, Neandertal, Poblaciones antiguas)

Las 12 personas del banco, con cada fichero pasado por el apartado (`dna-testbench run`); Poblaciones antiguas, solo con 23andMe,
AncestryDNA y VCF GRCh38 (es el más lento y los demás formatos dan las mismas posiciones). Personas con el mismo resultado que con el
23andMe (medido el 28-nov sobre main 5876ce5, con los ficheros escritos otra vez):

| Formato | Y | mt | Neandertal | Denisovano | Estepa (modelo de Europa) | Pueblo principal (todas las épocas y cada época) |
|---|---|---|---|---|---|---|
| AncestryDNA | 12/12 | 12/12 | 12/12 | 12/12 | 12/12 | 12/12 en las cinco |
| MyHeritage, LivingDNA, VCF GRCh37 | 12/12 | 12/12 | 12/12 | 12/12 | — | — |
| FamilyTreeDNA | sin datos (no trae Y) | sin datos (no trae mt) | 12/12 | 12/12 | — | — |
| VCF GRCh38 | 12/12 | 12/12 | 9/12 (±0,01 puntos) | 12/12 | 10/12 (±1 punto; antes 7/12) | 12/12 en las cinco |

Frente a los ficheros del 26-nov, en el mismo formato: Y, mt, neandertal y denisovano, iguales en los 84; en Poblaciones antiguas,
el grupo más cercano cambia en 1 de las 12 personas (HG01500, IBS: Daunios de la Edad del Hierro de Apulia → romanos imperiales de
Portugal en la Antigüedad tardía, en los tres formatos) y el pueblo principal en 1 de 12 en cada mezcla (NA12878, CEU, en la Edad del
Hierro: galos → tarand; HG01500, todas las épocas: celtas de Europa central → visigodos; HG01565, PEL, Antigüedad tardía: maya → Andes;
NA19648, MXL, época romana: sármatas → romanos de los Balcanes; NA18488, YRI, Edad Media: cazadores-recolectores del sur → bantúes). Con
el mismo pueblo, cambia el nivel en 4 mezclas (HG01565, Andes en todas las épocas, Con dudas → Fiable; en la Edad del Hierro, HG03007
Poco fiable → Con dudas, NA19648 Con dudas → Fiable y NA18530 Fiable → Con dudas). La estepa se mueve como mucho 1,4 puntos. Son
pueblos vecinos que se reparten la parte (lo de 2.3, «Gente de hoy»): con 10.000 posiciones del chip con otro genotipo basta para que
cambie el primero.

28-nov sobre e7f5b52, con la mitocondria de los ficheros del banco en la rCRS (`prepare` otra vez; Haplogrupos de los 84): el mt
sigue siendo el mismo en los seis formatos que la traen (12/12 cada uno) y el Y no cambia. Lo que cambia es el haplogrupo mt de cada
persona, igual en todos sus formatos, porque ahora se leen 1.799 marcadores del árbol en vez de 722: más concreto en 8 de las 12
(HG00096 H → H16, HG01500 H → H3c, HG01565 A → A2, HG02923 L3 Con dudas → L3f1b1a Fiable, HG03007 L3'4 → M2b1, NA12878 H13 →
H13a1a1, NA18488 L3'4 → L3e2b8, NA18939 A5a → A5a4), menos concreto en NA18530 (D5a2a1 → D5a) e igual en NA19020, NA19648 y NA20845.

El formato no cambia nada que se note: el VCF GRCh38 solo mueve en una centésima el neandertal y en un punto la estepa por las posiciones
que se pierden al volver a GRCh37. FamilyTreeDNA (Family Finder) no tiene Y ni mitocondria, y el apartado lo dice («sin datos»).

## Cosas encontradas

La medida no cambió nada del análisis. Lo encontrado (los tres primeros, arreglados el 26-nov):

1. **Chukotka sale en «Europa del Este»** (error; **arreglado el 26-nov**). En `crates/dna-core/data/world_regions.tsv`, la regla `country Russia east_europe
   lon<=60` también la cumplen las longitudes negativas del este de Chukotka (más allá del meridiano 180). Caso: la gente del Antiguo Mar de
   Bering (`Russia_Chukotka_OldBeringSea`, `Russia_IA_OldBeringSea`…, lat. 66,1, lon. −170,5) queda en la región `east_europe` en vez de
   `siberia_mongolia`: `dna_core::world::world_region_of("Russia", Some(66.12), Some(-170.46))` da `east_europe`. Afecta a la región de esos
   grupos en Poblaciones antiguas (y a su zona en los pueblos de la historia: su pueblo no es candidato de «Europa del Este») y a quien use
   la misma tabla. Arreglo posible: `lon>=19 lon<=60` en esa línea. **Arreglo**: esa línea es ahora `lon>=19 lon<=60` (Kaliningrado está
   en lon. 19,6), con una prueba en `world.rs`. Rusia es el único país de la tabla con condiciones de longitud: los demás que cruzan el
   meridiano 180 (EE. UU. con Alaska y las Aleutianas) van enteros a una región. Cambia la región de los grupos del Antiguo Mar de Bering en
   la lista de cercanos (2.1) y su zona en los pueblos (2.3).
2. **`analyse_excluding` no aparta del todo** (solo herramientas de desarrollo; no afecta a quien usa el programa; **arreglado el
   26-nov**). Saca a la persona de los
   modelos, el modelo mundial y los pueblos, pero no de la lista de personas más cercanas (sale la primera, a distancia cero de sí misma) ni
   del centro de su grupo (`lib.rs`, bucle sobre `aadr.samples` sin mirar `exclude`). Por eso esta medida calcula los grupos cercanos
   aparte. Las pruebas de `tests_world.rs` que miran la lista de cercanos con personas de la AADR la verían inflada. **Arreglo**: la lista
   de cercanos sale ahora de una función (`nearest`, en `lib.rs`) que deja fuera a la persona apartada, de la lista y del centro de su
   grupo; la usan `analyse_excluding` y el banco (`leave_out::nearest_excluding`), que ya no la calcula aparte. Da lo mismo que el cálculo
   aparte (2.1, «Qué cambió el 26-nov»). Ninguna prueba de `tests_world.rs` mira la lista de cercanos (solo modelos y pueblos); quien la veía
   inflada era el ejemplo `dump_ancient validate`, que ya sale bien.
3. **La zona de los pueblos es la del lugar del hallazgo** (no es un error de código, pero da fallos seguros; **cambiado el 26-nov**): ávaros, hunos, sármatas y
   húngaros hallados en Hungría caen en «Europa central y occidental», que no los tiene de candidatos; los sakas de Xinjiang, en «Asia
   oriental». En la mezcla de su zona su pueblo no puede salir (6-8 % de los casos). **Cambio** (decidido por el autor): cada pueblo tiene
   una zona de origen, la de donde viene su ADN según sus propias personas y sus artículos, y es siempre candidato y se pinta allí; si no
   está claro, la del hallazgo. Los ávaros y los hunos se quedan en Europa central y occidental (su ADN en la referencia es sobre todo de
   allí) y pasan a ser candidatos de esa zona; los húngaros de la conquista van a Europa del Este; los sakas, a Irán y Asia central. La lista
   completa de cambios, con las razones, está en docs/pueblos-por-epocas.md («Zona de origen de cada pueblo»), y el efecto en 2.3.
4. **Neandertal con chip**: la corrección por las posiciones leídas es un solo factor para todas las poblaciones y borra la diferencia entre
   Europa y Asia oriental (sección 3).
5. **Fiable que falla**, para revisar los umbrales: país del Estonian Biocentre en el sur de Asia (5 de 39 Fiables fallan, India al 50-56
   %); mt con chip (6 % de los Fiables en una rama vecina, con 8-11 marcadores a favor y 0-1 en contra); Y antiguo (3-5 %, sección 4).
6. En la propia herramienta: `ancient peoples --two-from` no hace nada con 30, porque cada pueblo usa como mucho 20 personas
   (`MAX_PER_PEOPLE`); se dejó una persona por pueblo y época.
7. **Parientes en la referencia** (en el banco; **arreglado el 26-nov por la noche**). El apartado aparta a la persona, no a sus
   parientes, y el banco no los evitaba: de 1000 Genomes solo leía la primera columna de la lista de parientes (las 31 que quedaron fuera
   de la fase 3, que están en la AADR; sus parientes entre las 2.504 se podían elegir: NA19664, en Ascendencia y Neandertal), y de la AADR
   no miraba sus «family relations» (75 de las 485 de 2.1 y 17 de las 119 de 2.3 los tenían). Ahora se eligen sin parientes, barajando
   igual que antes y saltando a los que los tienen, así que el resto de las personas no cambia. Efecto en 1 (población más parecida de
   las mezcladas), 2.1 (0-5 puntos menos) y 2.3; en 3, casi nada. Además, en la tabla de 3 el completo se comparaba con el chip de otras
   personas, y la región de 1 llevaba niveles Fiable / Con dudas puestos por el resumen, que el programa no da: ahora, el chip de las
   mismas personas y la suma sin nivel.

## Lo que no dice

- Son personas de poblaciones que las referencias tienen. Alguien de un país sin referencia, o muy mezclado, saldrá peor.
- Las de 1000 Genomes en Ascendencia se leen del panel en las posiciones del chip; las del chip que el panel no tiene (variantes raras,
  que un chip lee casi siempre como la referencia) no se dan. Las 12 del banco, leídas de sus ficheros, dan lo mismo.
- No hay un segundo chip con otras posiciones (AncestryDNA, MyHeritage…): el banco las escribe todas con las del 23andMe.
- Los componentes principales de la AADR y Sprime se calcularon con la gente que aquí se prueba: no se pueden apartar.

## Cambios frente a la medida anterior (28-nov, main 5876ce5)

**Los ficheros del banco.** `prepare`, con el arreglo del 26-nov por la noche, escribe de otra forma las posiciones del chip que el panel
no tiene: antes iban como referencia/referencia 10.298; ahora, 1.144 como referencia (raras en las cinco superpoblaciones), 227 como el
alternativo (casi fijo en todas) y 8.927 no se escriben (no se sabe el genotipo: varios alternativos, o frecuente en alguna
superpoblación). Cada persona tiene 9.620 filas menos (las 8.927, más 693 de la misma posición). El tramo del X se ha vuelto a bajar con
el `tabix` ya arreglado: 117.405 registros en vez de 116.949 (faltaban 456) y 1.117 posiciones del X del chip en vez de 1.116.

- **Ascendencia, formatos**: lo mismo de antes (60 de 60 en país o componente y población); 902.307 posiciones leídas en vez de 911.234.
  Con el 23andMe de cada persona, las partes se mueven hasta 3,8 puntos frente a los ficheros del 26-nov, sin cambiar nunca el primero
  ni la población más parecida.
- **Haplogrupos, Neandertal y denisovano, formatos**: iguales que el 26-nov en los 84 ficheros (con tres decimales).
- **Poblaciones antiguas, formatos**: los formatos siguen dando lo mismo que el 23andMe (estepa en VCF GRCh38, 10 de 12 a menos de un
  punto en vez de 7 de 12); los ficheros nuevos cambian el grupo más cercano de una persona y el pueblo principal de una persona en cada
  mezcla (ver «Formatos de fichero»): son los pueblos vecinos que se reparten la parte.
- **Grupos cercanos (2.1)**: las 481 personas y los 10 primeros grupos de las 962 pruebas, iguales. Cambia el nivel del primer grupo en
  9 pruebas, de Fiable a Con dudas (Romania_N, China_Tibet_Sila, Morocco_Iberomaurusian, Latvia_LBA_FlatGraves,
  Italy_Lombardy_RemedellodiSotto_North_C): un grupo con tantos «Pass» como «Questionable» toma ahora el peor (arreglo del 26-nov). Por
  eso Fiable pasa de 430 a 426 pruebas con chip y Con dudas de 51 a 55; los porcentajes se mueven un punto o menos.
- **Pueblos de la historia (2.3)**: las 238 pruebas, idénticas.
- **Personas de 1000 Genomes (2.2)**: modelo de Europa, modelo mundial y mezclas mundiales, iguales; el modelo de América de CLM, PEL y
  PUR pasa de Con dudas a Fiable (la fuente aproximada ya no baja el nivel), y un grupo cercano con empate de calidad baja a Con dudas
  (Russia_Roman_TarandGraves, en las 4 personas FIN; en 2 es el primero de la lista). Las mezclas de zona cambian de candidatos en Europa central y occidental y en Asia oriental:
  el fichero anterior (`ancient_kg.jsonl`) era de antes de la zona de origen de los pueblos del 26-nov por la mañana; esta página no usaba
  esas mezclas.
- No se ha encontrado ningún fallo nuevo del programa en esta parte.

### Tras pasar la mitocondria del chip a la rCRS (28-nov, e7f5b52)

Fallo del banco, no del programa (3f25d12): `prepare`, `accuracy chip-sites` y `accuracy haplo` tomaban la mitocondria del 23andMe de
build 36 por la rCRS, y la numera sobre la secuencia Yoruba. Vuelto a medir lo que la lee (lo de antes, en `accuracy/antes-arreglo-rsid/`;
el registro, en `accuracy/arreglo-rsid-28nov.log`); antes → ahora:

- **mt de 1000 Genomes con chip (4)**: Fiables 482 → 515; exacto 38 % → 79 %, más concreto 2 % → 1 %, antepasado 54 % → 19 %, otra
  rama 6 % (30) → 1 % (3); Con dudas 38 → 5. Marcadores del árbol leídos, 782 → 1.875. El Y, igual hombre a hombre.
- **Formatos, Haplogrupos**: el mt sigue igual en los seis formatos con mitocondria; cambia el haplogrupo de 9 de las 12 personas (más
  concreto en 8), con 1.799 marcadores leídos en vez de 722. Los ficheros del banco tienen 2.562 posiciones mitocondriales (antes
  2.578: las de los tramos de C sin pareja base a base entre las dos secuencias ya no se escriben).
- Ascendencia, Poblaciones antiguas y Neandertal no leen la mitocondria: no se han repetido.

## Tiempo y descargas

Unas 3 horas y 45 minutos de cálculo en total, repartidas en varias medidas a la vez (unas 2 horas y media de reloj en el mismo equipo; lo
que más pesa es leer las bases del disco): Ascendencia 51 min (unos 25 s por persona y juego de posiciones) más 10 min de formatos;
pueblos de la historia 49 min (unos 12 s por prueba; repetida el 26-nov, 40 min y unos 9 s con el equipo menos cargado); 1000 Genomes en Poblaciones antiguas 31 min (unos 22 s por análisis entero);
Haplogrupos de 1000 Genomes 29 min (28 s cada Y completo: el apartado busca en YBrowse cada una de sus posiciones) y antiguos 17 min;
Neandertal 16 min; grupos cercanos, unos 5 min (3 min al repetirla el 26-nov); los 12 ficheros del banco por formato, 22 min. Cada medida por separado cabe en menos de
una hora.

**Tiempo de Poblaciones antiguas con la zona de origen (26-nov).** Igual que antes: las mismas 6 personas de los pueblos, una tras otra con
el programa de antes y el de ahora, 100 y 99 s; el análisis entero de dos personas de 1000 Genomes (CEU y YRI, completo y chip), 83-84 s
antes y 84-94 s ahora (de 9 a 33 s por análisis; la diferencia es del ruido del equipo). Las dos zonas con candidatos nuevos (Europa
central y occidental, 11; Asia oriental, 12, dos sin bastantes personas en la AADR v66) prueban algunas combinaciones más.

**28-nov** (una medida tras otra, `CARGO_BUILD_JOBS=2`): 1 hora y 38 minutos. `prepare` 6 min (con el tramo del X bajado otra vez,
70 MB); Ascendencia por formatos 8 min; Haplogrupos y Neandertal de los 84 ficheros 8 min (5-6 s cada uno); Poblaciones antiguas de 36
ficheros 10,5 min (15-25 s); grupos cercanos y zonas de origen 1 min; pueblos de la historia 38 min (unos 10 s por prueba); 1000 Genomes
en Poblaciones antiguas 26 min.

**28-nov, tras pasar la mitocondria a la rCRS**: `prepare` 1,5 min; Haplogrupos de los 84 ficheros 1,5 min; Haplogrupos de 1000 Genomes
16 min.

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
dna-testbench accuracy ancient origins                  # zona de origen: ancient_origins.tsv
dna-testbench accuracy ancient kg --per-pop 4 --others 1
dna-testbench accuracy archaic --per-pop 3 --full-per-pop 1
dna-testbench accuracy haplo kg --per-pop 20 --full-per-pop 2
dna-testbench accuracy haplo aadr --n 200
dna-testbench run --sections haplogroups,archaic        # formatos: 12 personas x 7 formatos
dna-testbench run --formats 23andme,ancestrydna,vcf38 --sections ancient
python -I tools/accuracy/resumen.py %DNA_TESTBENCH_DIR%  # tablas: accuracy/resumen.md y resumen_*.tsv
```

`prepare` reutiliza el tramo del X guardado (`kg/chrX.subset.vcf`) si los tramos y las personas no cambian; para bajarlo otra vez (como
el 28-nov, tras el arreglo de `tabix`), se quita ese fichero. Los resultados del 26-nov, antes de la medida del 28-nov, están en
`accuracy/antes-28nov/` y `out.antes-28nov/`.

Cada orden sigue donde se quedó si se corta (salvo `ancient near` y `haplo`, que son rápidas y empiezan de cero); `--fresh` empieza de
nuevo (hace falta tras cambiar el análisis: si no, se saltan los casos ya hechos con el de antes). El código está en `crates/dna-testbench/src/accuracy/` y, para apartar a la persona dentro del análisis sin tocarlo, en
`crates/dna-ancestry/src/leave_out.rs` y `crates/dna-ancient/src/leave_out.rs` (solo herramientas de desarrollo: usan las funciones del
apartado tal cual).
