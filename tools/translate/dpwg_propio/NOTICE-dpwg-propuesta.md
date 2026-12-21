# NOTICE: propuesta para los textos de la DPWG (aplicada el 21-dic)

La frase de la huella SHA-256 se añadió después, el mismo día; falta pasarla al anexo 3 del
jurista.

Para cuando los resúmenes propios de dpwg/<language>.tsv sustituyeran a las traducciones de la
redacción de la KNMP. El texto inglés ya está en el NOTICE. Al aplicarlo:

- En el apartado 1, la entrada «crates/dna-health/data/clinpgx/<language>.tsv and
  dpwg/<language>.tsv» se parte en dos, porque los dos grupos de ficheros tendrán licencias
  distintas: clinpgx/ sigue con CC BY-SA 4.0; dpwg/ pasa a ser texto propio del proyecto,
  con la licencia del programa.
- En el apartado 2 se sustituye la entrada «DPWG guidelines - Royal Dutch Pharmacists
  Association (KNMP), via ClinPGx».
- La frase «some of the ClinPGx texts quote them word for word» desaparece: se refería a
  los textos de las guías de la DPWG tal como los publica ClinPGx, que dejan de ir en los
  ficheros del programa.

La versión en español ya va en el anexo 3 de la tercera versión de los textos jurídicos
(notice-es.txt de la carpeta del jurista).

## English (NOTICE)

### Section 1 (replaces the clinpgx/ and dpwg/ entry)

```
crates/dna-health/data/clinpgx/<language>.tsv
  Texts of the ClinPGx clinical annotations, with their machine translation. ClinPGx
  publishes its data under CC BY-SA 4.0 and states that its data may not be sold. The
  translations are adaptations of that material and are shared under the same licence,
  CC BY-SA 4.0, with attribution to ClinPGx (https://www.clinpgx.org/). Changes: the
  texts were translated by machine for this project. These files are NOT covered by the
  PolyForm Noncommercial License of the program: anyone may reuse them, on their own,
  under CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/), which comes with
  no warranty.

crates/dna-health/data/dpwg/<language>.tsv
  Summaries of the recommendations of the DPWG (Dutch Pharmacogenetics Working Group)
  guidelines, written for this project in its own words and translated by machine into
  the program's languages. Each summary states the same recommendation as the original
  guideline, without reproducing its wording, and the program shows a link to that
  guideline next to it. The DPWG guidelines are written by the Royal Dutch Pharmacists
  Association (KNMP), which publishes no licence for them; their wording belongs to the
  KNMP and is not reproduced or translated in these files: each summary is found by a
  hash (SHA-256) of the original text, which the program computes from the user's own
  download. The English original that the program shows next to the summary is read
  from the user's own ClinPGx download (see DPWG guidelines in section 2), not from these
  files. Like the rest of the program, these files are under the PolyForm Noncommercial
  License.
```

### Section 2 (replaces the DPWG entry)

```
DPWG guidelines - Royal Dutch Pharmacists Association (KNMP), via ClinPGx
  https://www.knmp.nl/ (file: the ClinPGx guideline annotations)
  CC BY-SA 4.0 as published by ClinPGx; ClinPGx also states that its data may not be
  sold. The KNMP publishes no licence of its own for the text of its guidelines. The
  program shows the English text of this download as it is, on the user's computer,
  next to its own summary of each recommendation (see dpwg/<language>.tsv in section 1).
```

## Español (anexo 3, notice-es.txt)

### Apartado 1 (sustituye a la entrada de clinpgx/ y dpwg/)

crates/dna-health/data/clinpgx/<idioma>.tsv: textos de las anotaciones clínicas de ClinPGx,
con su traducción automática. ClinPGx publica sus datos con licencia CC BY-SA 4.0 y declara
que no se pueden vender. Las traducciones son adaptaciones de ese material y se comparten
con la misma licencia, CC BY-SA 4.0, con atribución a ClinPGx (https://www.clinpgx.org/).
Cambios: los textos se han traducido automáticamente para este proyecto. Estos ficheros NO
están cubiertos por la licencia PolyForm Noncommercial del programa: cualquiera puede
reutilizarlos, por separado, con la licencia CC BY-SA 4.0
(https://creativecommons.org/licenses/by-sa/4.0/), que se ofrece sin garantía.

crates/dna-health/data/dpwg/<idioma>.tsv: resúmenes de las recomendaciones de las guías de
la DPWG (Dutch Pharmacogenetics Working Group), redactados con palabras propias para este
proyecto y traducidos automáticamente a los idiomas del programa. Cada resumen dice la misma
recomendación que la guía original, sin reproducir su redacción, y el programa muestra junto
a él un enlace a esa guía. Las guías de la DPWG las redacta la Real Asociación Neerlandesa de
Farmacéuticos (KNMP), que no publica ninguna licencia para ellas; su redacción pertenece a la
KNMP y no se reproduce ni se traduce en estos ficheros: cada resumen se busca por una huella
(SHA-256) del texto original, que el programa calcula a partir de la descarga del propio
usuario. El original inglés que el programa muestra junto al resumen se lee de la descarga
de ClinPGx que hace el propio usuario (ver Guías de la DPWG en el apartado 2), no de estos
ficheros. Como el resto del programa, estos ficheros se rigen por la licencia PolyForm
Noncommercial.

### Apartado 2 (sustituye a la entrada de la DPWG)

Guías de la DPWG. Real Asociación Neerlandesa de Farmacéuticos (KNMP), a través de ClinPGx
(https://www.knmp.nl/; fichero de anotaciones de guías de ClinPGx). CC BY-SA 4.0 tal como las
publica ClinPGx; ClinPGx declara además que sus datos no se pueden vender. La KNMP no publica
una licencia propia para el texto de sus guías. El programa muestra el texto inglés de esta
descarga, tal cual y en el ordenador del usuario, junto al resumen propio de cada
recomendación (ver dpwg/<idioma>.tsv en el apartado 1).

## Al aplicarlo, revisar también

- ui/src/pages/Credits.tsx: la fila «ClinPGx, DPWG (KNMP)» con «CC BY-SA 4.0» habría que
  separarla igual (ClinPGx: CC BY-SA 4.0; resúmenes de la DPWG: propios, con enlace a cada
  guía).
- ui/src/i18n/locales/*.json, clave dpwg_intro: no dice que el texto sea un resumen propio;
  puede hacer falta una frase que lo diga, con el enlace a la guía original.
