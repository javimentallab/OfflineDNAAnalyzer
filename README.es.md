# OfflineDNAAnalyzer

[English](README.md) · **Español** · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![El apartado Ascendencia de OfflineDNAAnalyzer: un globo con los países coloreados según cuánto se parece el genoma a cada población](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer lee el fichero de datos en bruto que descargas de un test de ADN comercial (23andMe, AncestryDNA, MyHeritage y otros) y lo interpreta en tu propio ordenador. Tu fichero no se sube a ningún sitio: el programa solo se conecta a internet para descargar las bases de datos científicas públicas que elijas, desde sus fuentes originales, y para comprobar si hay versiones nuevas de ellas.

Es un programa de escritorio gratuito para Windows y Linux, escrito en Rust con [Tauri](https://tauri.app/). **Descárgalo de [offlinednaanalyzer.com](https://offlinednaanalyzer.com/es/download/)** o de las [versiones publicadas](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) de este repositorio.

> [!IMPORTANT]
> **OfflineDNAAnalyzer no es un producto sanitario y sus resultados no son un diagnóstico.** Su finalidad es solo informativa. Los chips de ADN comerciales se equivocan, sobre todo con las variantes raras. Cualquier resultado que pueda afectar a tu salud debe confirmarse con una prueba clínica y comentarse con un médico o un asesor genético antes de actuar. El programa se ofrece tal cual, sin ninguna garantía, y sus autores no se hacen responsables de las decisiones que se tomen a partir de sus resultados.

## Qué analiza

El programa tiene once apartados.

| Apartado | Qué muestra | Fuentes principales |
|---|---|---|
| Salud | Variantes relacionadas con enfermedades, ordenadas según lo fiable que es cada resultado (Fiable, Con dudas, Poco fiable), y marcadores clásicos como APOE, factor V Leiden, HFE, alfa-1 antitripsina, lactasa y el grupo sanguíneo ABO, y variantes heredadas de los neandertales con un efecto estudiado en la salud (COVID-19 grave, diabetes de tipo 2, dolor…). El informe se puede imprimir o guardar en PDF para llevárselo al médico. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, lista de genes ACMG SF v3.3 |
| Fármacos | Cómo pueden cambiar tus variantes la respuesta a los medicamentos (eficacia, dosis y efectos secundarios), según las guías clínicas de farmacogenética. | CPIC, DPWG, ClinPGx, ClinVar |
| Riesgo poligénico | Cómo se suman tus variantes en 32 enfermedades y rasgos comunes, comparadas con las 2504 personas de 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Rasgos | Color de pelo y piel con los modelos HIrisPlex-S, y rasgos que dependen de pocos genes (cafeína, alcohol, sabor amargo, cerumen y otros), cada uno con la solidez de sus pruebas. | HIrisPlex-S, GWAS Catalog |
| Neandertal y denisovano | Qué parte aproximada de tu ADN viene de neandertales y denisovanos, los tramos arcaicos que llevas y variantes arcaicas estudiadas con su efecto (las de la salud, en Salud). | Resultados de Sprime, genomas de Vindija y Denisova |
| Ascendencia | Qué parte de tu genoma se parece a cada grupo de pueblos actuales del mundo y a qué pueblos te pareces más, en un globo. | 1000 Genomes, HGDP, SGDP |
| Poblaciones antiguas | Tu parte de cazadores-recolectores occidentales, agricultores de Anatolia y pastores de la estepa, y los grupos y las personas antiguas que más se parecen a ti, con su época y su lugar en un globo. Parecerse no es descender. | Allen Ancient DNA Resource (AADR) |
| Tus rasgos en la historia | En variantes muy estudiadas con un efecto visible (ojos, piel, lactasa, dieta, defensas), qué llevas, cuándo y con qué pueblo llegó cada alelo a cada región del mundo según los artículos y lo común que era en cada época en los genomas antiguos. | AADR, 1000 Genomes, artículos publicados |
| Haplogrupos | Linajes materno (mitocondrial) y paterno (cromosoma Y), si el fichero trae esos marcadores, con dónde surgió cada rama principal en un globo. | PhyloTree, YFull YTree, YBrowse |
| Familia y pareja | Con los ficheros de otras personas que te hayan dado su permiso (tu pareja, tus padres, hermanos u otros familiares): portadores de las mismas enfermedades recesivas, tus dos copias separadas, y el parentesco y el ADN que comparte cada pareja de ficheros. | ClinVar, ClinGen, GenCC |
| Extras | Consanguinidad (tramos de homocigosis), cromosomas sexuales, qué aporta la imputación y qué ha cambiado para ti en una versión nueva de ClinVar. | Las bases de los demás apartados, mapa genético de HapMap |

Casi todos los apartados pueden analizarse también **con imputación**, que deduce las posiciones que tu chip no lee a partir de los genomas de referencia de 1000 Genomes. Es opcional y más lenta, y todo lo deducido se marca como tal y cuenta como poco fiable.

## Tu fichero

El programa abre los ficheros de datos en bruto de 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA y LivingDNA, los ficheros VCF y las tablas sencillas de cuatro o cinco columnas: sin comprimir, comprimidos con gzip (`.gz`) o dentro de un `.zip`, tal como los descargaste. Reconoce el genoma de referencia del fichero (GRCh36, GRCh37 o GRCh38) y, con las tablas de conversión de UCSC, lleva las posiciones a GRCh37 cuando un análisis lo necesita.

## Privacidad y conexión a internet

- Tu fichero de ADN se lee en tu ordenador y no se envía a ningún sitio. No hay cuentas de usuario, publicidad, analítica ni telemetría.
- El programa solo se conecta a internet para descargar las bases que elijas y para comprobar, cuando se lo pides, si tienen versiones nuevas. La ventana del programa no tiene acceso a la red.
- Si quieres, el programa guarda el fichero abierto y sus resultados de una sesión a otra, para que no tengas que analizarlo de nuevo. Se guardan cifrados con una contraseña que eliges tú (Argon2id y XChaCha20-Poly1305), o sin cifrar solo si lo pides. Al abrir otro fichero, cerrar este o desactivar la opción, se borran.

Las [condiciones de uso](ui/src/legal/es/terms.md) y la [política de privacidad](ui/src/legal/es/privacy.md) están también dentro del programa, en todos los idiomas.

## Bases de datos

El programa no trae ninguna base. En la página **Bases de datos**, cada apartado muestra las bases públicas que usa; descargas cada una, desde su fuente original, solo cuando quieres ese análisis, y el programa la procesa en tu ordenador. Cada base puede guardarse en su propia carpeta, en cualquier disco.

Los tamaños varían mucho. Las bases que necesitan casi todos los apartados son pequeñas, de unos pocos megabytes a unos cientos. El riesgo poligénico y la imputación necesitan los genomas de referencia de 1000 Genomes: unos 15 GB de descarga y 3 GB una vez procesados. Las bases opcionales más grandes (CADD, gnomAD y los genomas arcaicos) ocupan de 50 a 85 GB de descarga cada una, y mucho menos una vez procesadas.

Algunas bases solo permiten el uso no comercial (CADD) o prohíben vender sus datos (ClinPGx). El programa lo avisa antes de cada descarga. La licencia de cada base figura en [NOTICE](NOTICE), en inglés.

## Idiomas

La interfaz está en 26 idiomas. Usa el idioma del sistema y se puede cambiar en la primera página. Algunos textos de las bases de datos salen en inglés.

## Compilar desde el código fuente

Para compilar el programa hace falta:

- En Windows: Windows 11 (que ya trae Microsoft Edge WebView2) y las Microsoft C++ Build Tools (la carga de trabajo «Desarrollo para el escritorio con C++»).
- En Linux: las bibliotecas que necesita Tauri. En Debian, Ubuntu o Mint: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) mediante rustup: el repositorio fija la versión (1.99.0) en `rust-toolchain.toml`, y rustup la instala la primera vez.
- [Node.js](https://nodejs.org/) 22.12 o posterior.

Se ha probado en Windows 11 y en Linux Mint. Después, desde la raíz del repositorio (en Windows, en PowerShell):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Para abrir el programa en modo de desarrollo, también desde la raíz del repositorio:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

En Linux, `ui/node_modules/.bin/tauri dev`. Para generar los instaladores (los formatos están en `src-tauri/tauri.conf.json`), `build` en lugar de `dev`.

## Donativos

OfflineDNAAnalyzer es gratuito y no lleva publicidad. Si te resulta útil y quieres ayudar a mantenerlo, puedes hacer un donativo por [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) o por [GitHub Sponsors](https://github.com/sponsors/javimentallab). El donativo es voluntario y no es el precio del programa: no da derecho a funciones, asistencia, actualizaciones ni garantías adicionales.

## Contribuir y seguridad

Fallos, ideas y cambios: ver [CONTRIBUTING.md](CONTRIBUTING.md) (en inglés). No adjuntes nunca tu fichero de ADN ni tus resultados en una incidencia: las incidencias son públicas. Los problemas de seguridad se comunican en privado, como explica [SECURITY.md](SECURITY.md).

## Licencia

El código fuente de OfflineDNAAnalyzer está disponible bajo la [PolyForm Noncommercial License 1.0.0](LICENSE): puedes usarlo, modificarlo y compartirlo para cualquier fin no comercial. Las licencias de las bibliotecas, los datos y las bases que usa figuran en [NOTICE](NOTICE), y los textos de las licencias de las bibliotecas que van dentro del programa, en [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), que acompaña a los instaladores.
