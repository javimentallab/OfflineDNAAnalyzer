# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![A análise Ancestralidade do OfflineDNAAnalyzer: um globo com os países coloridos conforme o quanto o genoma se parece com cada população](web/static/app-ancestry.jpg)

O OfflineDNAAnalyzer lê o arquivo de DNA bruto que você baixa de um teste de DNA para o consumidor (23andMe, AncestryDNA, MyHeritage e outros) e o interpreta no seu próprio computador. Seu arquivo nunca é enviado para lugar nenhum: o programa só se conecta à internet para baixar as bases de dados científicas públicas que você escolher, das suas fontes originais, e para verificar se existem versões mais novas delas.

É um programa de desktop gratuito para Windows e Linux, escrito em Rust com [Tauri](https://tauri.app/). **Baixe-o em [offlinednaanalyzer.com](https://offlinednaanalyzer.com/pt/download/)** ou nas [versões publicadas](https://github.com/javimentallab/OfflineDNAAnalyzer/releases) deste repositório.

> [!IMPORTANT]
> **O OfflineDNAAnalyzer não é um dispositivo médico e seus resultados não são um diagnóstico.** Sua finalidade é apenas informativa. Os chips de DNA para o consumidor cometem erros, principalmente com variantes raras. Tudo o que possa ser importante para a sua saúde deve ser confirmado com um exame clínico e conversado com um médico ou conselheiro genético antes de você tomar qualquer atitude. O programa é fornecido como está, sem nenhuma garantia, e seus autores não assumem nenhuma responsabilidade por decisões tomadas com base nos resultados.

## O que ele analisa

O programa tem onze análises.

| Análise | O que mostra | Principais fontes |
|---|---|---|
| Saúde | Variantes relacionadas a doenças, ordenadas pela confiabilidade de cada resultado (Confiável, Alguma dúvida, Pouco confiável), e marcadores bem conhecidos como APOE, fator V de Leiden, HFE, alfa-1 antitripsina, lactase e o grupo sanguíneo ABO, além de variantes herdadas dos neandertais com efeito estudado na saúde (COVID-19 grave, diabetes tipo 2, dor…). Um relatório pode ser impresso ou salvo em PDF para levar a um médico. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, lista de genes ACMG SF v3.3 |
| Medicamentos | Como as suas variantes podem alterar a resposta aos medicamentos (eficácia, dose e efeitos colaterais), conforme descrito pelas diretrizes clínicas de farmacogenética. | CPIC, DPWG, ClinPGx, ClinVar |
| Risco poligênico | Como as suas variantes se somam em 32 doenças e características comuns, em comparação com as 2.504 pessoas do 1000 Genomes. | PGS Catalog, 1000 Genomes |
| Características | Cor do cabelo e da pele com os modelos HIrisPlex-S, e características que dependem de poucos genes (cafeína, álcool, sabor amargo, cera do ouvido e outras), cada uma com a força da sua evidência. | HIrisPlex-S, GWAS Catalog |
| Neandertal e denisovano | Aproximadamente quanto do seu DNA vem de neandertais e denisovanos, os trechos arcaicos que você tem e as variantes arcaicas estudadas com o seu efeito (as relacionadas à saúde estão em Saúde). | Resultados do Sprime, genomas de Vindija e Denisova |
| Ancestralidade | Quanto do seu genoma se parece com cada grupo de povos atuais do mundo, e os povos mais parecidos com você, em um globo. | 1000 Genomes, HGDP, SGDP |
| Populações antigas | Suas parcelas de caçadores-coletores ocidentais, agricultores da Anatólia e pastores das estepes, e os grupos e pessoas antigas cujo DNA é mais parecido com o seu, com sua data e local em um globo. Ser parecido não é descender deles. | Allen Ancient DNA Resource (AADR) |
| Suas características na história | Para variantes bem estudadas com efeito visível (olhos, pele, lactase, alimentação, imunidade), o que você tem, quando e com quais povos cada alelo chegou a cada região do mundo segundo os artigos, e quão comum era em cada período nos genomas antigos. | AADR, 1000 Genomes, estudos publicados |
| Haplogrupos | Linhagens materna (mitocondrial) e paterna (cromossomo Y), quando o arquivo tem esses marcadores, com o local onde surgiu cada ramo principal em um globo. | PhyloTree, YFull YTree, YBrowse |
| Família e parceiro(a) | Com os arquivos de outras pessoas que tenham dado permissão a você (seu parceiro ou parceira, pais, irmãos ou outros parentes): portadores das mesmas doenças recessivas, as suas duas cópias separadas, e o parentesco e o DNA que cada par compartilha. | ClinVar, ClinGen, GenCC |
| Extras | Consanguinidade (trechos de homozigose), cromossomos sexuais, o que a imputação acrescenta e o que mudou para você em uma nova versão do ClinVar. | As bases de dados das outras análises, mapa genético do HapMap |

A maioria das análises também pode ser executada com **imputação**, que deduz as posições que o seu chip não lê a partir dos genomas de referência do 1000 Genomes. É opcional e mais lenta, e tudo o que é deduzido é marcado como tal e contado como pouco confiável.

## Seu arquivo

O programa abre os arquivos de dados brutos da 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA e LivingDNA, arquivos VCF e tabelas simples de quatro ou cinco colunas: simples, compactados com gzip (`.gz`) ou dentro de um `.zip`, do jeito que você os baixou. Ele reconhece o genoma de referência do arquivo (GRCh36, GRCh37 ou GRCh38) e, com as tabelas de conversão da UCSC, move as posições para a GRCh37 quando uma análise precisa disso.

## Privacidade e conexão com a internet

- Seu arquivo de DNA é lido no seu computador e nunca é enviado a lugar nenhum. Não há contas de usuário, publicidade, análise de uso nem telemetria.
- O programa só se conecta à internet para baixar as bases de dados que você escolher e para verificar, quando você pedir, se elas têm novas versões. A própria janela do programa não tem acesso à rede.
- Se você quiser, o programa mantém o arquivo aberto e seus resultados entre as sessões, para que você não precise analisá-lo de novo. Eles ficam guardados criptografados com uma senha que você escolhe (Argon2id e XChaCha20-Poly1305), ou sem criptografia apenas se você pedir. Abrir outro arquivo, fechar este ou desativar a opção os apaga.

Os [termos de uso](ui/src/legal/pt/terms.md) e a [política de privacidade](ui/src/legal/pt/privacy.md) também estão no programa, em todos os idiomas.

## Bases de dados

Nenhuma base de dados vem com o programa. Na página **Bases de dados**, cada análise lista as bases de dados públicas que usa; você baixa cada uma, da sua fonte original, apenas quando quiser aquela análise, e o programa a processa no seu computador. Cada base de dados pode ser mantida em sua própria pasta, em qualquer disco.

Os tamanhos variam muito. As bases de dados de que a maioria das análises precisa são pequenas, de alguns megabytes a algumas centenas. O Risco poligênico e a imputação precisam dos genomas de referência do 1000 Genomes, cerca de 15 GB para baixar e 3 GB depois de processados. As maiores bases de dados opcionais (CADD, gnomAD e os genomas arcaicos) têm de 50 a 85 GB cada uma para baixar, e muito menos depois de processadas.

Algumas bases de dados permitem apenas uso não comercial (CADD) ou proíbem vender os seus dados (ClinPGx). O programa avisa isso antes de cada download. A licença de cada base de dados está listada em [NOTICE](NOTICE).

## Idiomas

A interface está disponível em 26 idiomas. Usa o idioma do sistema e pode ser alterada na primeira página. Alguns textos das bases de dados aparecem em inglês.

## Compilar a partir do código-fonte

Para compilar o programa você precisa de:

- No Windows: Windows 11 (que inclui o runtime Microsoft Edge WebView2) e as Microsoft C++ Build Tools (a carga de trabalho "Desenvolvimento para desktop com C++").
- No Linux: as bibliotecas de que o Tauri precisa. No Debian, Ubuntu ou Mint: `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`.
- [Rust](https://rustup.rs/) por meio do rustup: o repositório fixa a versão (1.99.0) em `rust-toolchain.toml`, e o rustup a instala na primeira vez.
- [Node.js](https://nodejs.org/) 22.12 ou posterior.

Foi testado no Windows 11 e no Linux Mint. Depois, a partir da raiz do repositório (no Windows, no PowerShell):

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

Para executar o programa em modo de desenvolvimento, também a partir da raiz do repositório:

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

No Linux, `ui/node_modules/.bin/tauri dev`. Para gerar os instaladores (`src-tauri/tauri.conf.json` lista os destinos), use `build` em vez de `dev`.

## Doações

O OfflineDNAAnalyzer é gratuito e não tem publicidade. Se ele for útil para você e você quiser ajudar a mantê-lo, pode fazer uma doação pelo [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) ou pelo [GitHub Sponsors](https://github.com/sponsors/javimentallab). A doação é voluntária e não é o preço do programa: não dá direito a funções, assistência, atualizações nem garantias adicionais.

## Contribuir e segurança

Erros, ideias e alterações: veja [CONTRIBUTING.md](CONTRIBUTING.md). Nunca anexe o seu arquivo de DNA nem os seus resultados a uma issue: as issues são públicas. Os problemas de segurança são comunicados em particular, por meio de [SECURITY.md](SECURITY.md).

## Licença

O código-fonte do OfflineDNAAnalyzer está disponível sob a [PolyForm Noncommercial License 1.0.0](LICENSE): você pode usá-lo, modificá-lo e compartilhá-lo para qualquer finalidade não comercial. As licenças das bibliotecas, dos dados e das bases de dados que ele usa estão listadas em [NOTICE](NOTICE), e os textos das licenças das bibliotecas incorporadas ao programa estão em [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), que acompanha os instaladores.
