# OfflineDNAAnalyzer

[English](README.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · **한국어** · [ไทย](README.th.md) · [हिन्दी](README.hi.md) · [Norsk bokmål](README.nb.md) · [Svenska](README.sv.md) · [Dansk](README.da.md) · [Suomi](README.fi.md) · [Čeština](README.cs.md) · [Magyar](README.hu.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [العربية](README.ar.md) · [עברית](README.he.md)

![OfflineDNAAnalyzer의 조상 분석: 게놈이 각 집단과 얼마나 비슷한지에 따라 나라별로 색을 칠한 지구본](web/static/app-ancestry.jpg)

OfflineDNAAnalyzer는 개인용 DNA 검사(23andMe, AncestryDNA, MyHeritage 등)에서 내려받은 원시 DNA 파일을 읽어 사용자의 컴퓨터에서 해석합니다. 파일은 어디에도 업로드되지 않습니다. 프로그램은 사용자가 선택한 공개 과학 데이터베이스를 원래 출처에서 내려받을 때와 그 데이터베이스의 새 버전이 있는지 확인할 때만 인터넷에 연결합니다.

Windows와 Linux용 무료 데스크톱 프로그램이며 Rust와 [Tauri](https://tauri.app/)로 만들었습니다. **[offlinednaanalyzer.com](https://offlinednaanalyzer.com/ko/download/)에서 내려받거나**, 이 저장소의 [릴리스](https://github.com/javimentallab/OfflineDNAAnalyzer/releases)에서 내려받을 수 있습니다.

> [!IMPORTANT]
> **OfflineDNAAnalyzer는 의료기기가 아니며 그 결과는 진단이 아닙니다.** 오로지 정보 제공만을 목적으로 합니다. 개인용 DNA 칩은 특히 드문 변이에서 오류가 있습니다. 건강에 영향을 줄 수 있는 모든 결과는 조치를 취하기 전에 임상 검사로 확인하고 의사나 유전상담사와 상의해야 합니다. 이 프로그램은 어떠한 보증도 없이 있는 그대로 제공되며, 개발자는 그 결과를 근거로 내린 결정에 대해 책임을 지지 않습니다.

## 분석 항목

프로그램에는 열한 가지 분석이 있습니다.

| 분석 | 보여 주는 내용 | 주요 출처 |
|---|---|---|
| 건강 | 질병과 관련된 변이를 각 결과의 신뢰도(신뢰할 수 있음, 의심스러움, 신뢰할 수 없음)별로 정리하여 보여 줍니다. APOE, 제5 인자 라이덴, HFE, 알파-1 항트립신, 락타아제, ABO 혈액형 같은 잘 알려진 표지와, 건강에 미치는 영향이 연구된 네안데르탈인에게서 물려받은 변이(중증 코로나19, 제2형 당뇨병, 통증 등)도 포함됩니다. 보고서는 인쇄하거나 PDF로 저장하여 의사에게 가져갈 수 있습니다. | ClinVar, ClinGen, Orphanet, AlphaMissense, CADD, gnomAD, 1000 Genomes, ACMG SF v3.3 유전자 목록 |
| 약물 | 임상 약물유전학 지침에 설명된 대로, 변이가 약물에 대한 반응(효능, 용량, 부작용)을 어떻게 바꿀 수 있는지 보여 줍니다. | CPIC, DPWG, ClinPGx, ClinVar |
| 다유전자 위험 | 흔한 질병과 형질 32가지에 대해 변이가 어떻게 합쳐지는지를 1000 Genomes의 2,504명과 비교하여 보여 줍니다. | PGS Catalog, 1000 Genomes |
| 형질 | HIrisPlex-S 모델로 머리카락과 피부 색을 보여 주고, 몇 개의 유전자에 좌우되는 형질(카페인, 알코올, 쓴맛, 귀지 등)을 각각의 근거 강도와 함께 보여 줍니다. | HIrisPlex-S, GWAS Catalog |
| 네안데르탈인과 데니소바인 | DNA의 대략 얼마가 네안데르탈인과 데니소바인에게서 왔는지, 지니고 있는 고인류 구간, 효과가 연구된 고인류 변이를 보여 줍니다(건강에 관한 것은 건강 항목에 있습니다). | Sprime 결과, Vindija와 Denisova 게놈 |
| 조상 | 게놈이 오늘날 세계 각 민족 집단과 얼마나 비슷한지, 그리고 가장 비슷한 민족을 지구본 위에 보여 줍니다. | 1000 Genomes, HGDP, SGDP |
| 고대 집단 | 서유럽 수렵채집인, 아나톨리아 농부, 초원 목축민의 비율과, DNA가 가장 비슷한 고대 집단과 사람을 그 연대와 장소와 함께 지구본 위에 보여 줍니다. 비슷하다는 것이 그들의 후손이라는 뜻은 아닙니다. | Allen Ancient DNA Resource(AADR) |
| 역사 속의 내 형질 | 눈, 피부, 락타아제, 식단, 면역처럼 눈에 보이는 효과가 잘 연구된 변이에 대해, 무엇을 가지고 있는지, 논문에 따라 각 대립유전자가 언제 어떤 민족과 함께 세계 각 지역에 도달했는지, 고대 게놈에서 각 시대에 얼마나 흔했는지를 보여 줍니다. | AADR, 1000 Genomes, 발표된 연구 |
| 하플로그룹 | 파일에 해당 표지가 있을 때 모계(미토콘드리아)와 부계(Y 염색체) 계통을 보여 주며, 주요 가지가 어디에서 생겼는지를 지구본 위에 보여 줍니다. | PhyloTree, YFull YTree, YBrowse |
| 가족과 파트너 | 허락을 받은 다른 사람(파트너, 부모, 형제자매 또는 다른 친척)의 파일로, 같은 열성 질환의 보인자 여부, 사용자의 두 사본을 분리한 결과, 각 쌍의 친족 관계와 공유하는 DNA를 보여 줍니다. | ClinVar, ClinGen, GenCC |
| 추가 분석 | 근친성(동형접합 연속 구간), 성염색체, 보간이 더하는 것, 새 ClinVar 릴리스에서 사용자에게 달라진 점을 보여 줍니다. | 다른 분석의 데이터베이스, HapMap 유전 지도 |

대부분의 분석은 **보간(imputation)**으로도 실행할 수 있습니다. 보간은 칩이 읽지 않는 위치를 1000 Genomes 참조 게놈으로부터 추론합니다. 선택 사항이며 더 느리고, 추론된 모든 것은 그렇다고 표시되어 신뢰할 수 없는 것으로 계산됩니다.

## 파일

프로그램은 23andMe, AncestryDNA, MyHeritage, FamilyTreeDNA, LivingDNA의 원시 데이터 파일, VCF 파일, 4열 또는 5열의 단순한 표를 열 수 있습니다. 내려받은 그대로의 일반 파일, gzip(`.gz`)으로 압축한 파일, `.zip` 안에 든 파일 모두 가능합니다. 파일의 참조 게놈(GRCh36, GRCh37, GRCh38)을 인식하며, 분석에 필요한 경우 UCSC 변환 표를 이용해 위치를 GRCh37로 옮깁니다.

## 개인정보 보호와 인터넷 연결

- DNA 파일은 사용자의 컴퓨터에서 읽으며 어디에도 전송되지 않습니다. 사용자 계정, 광고, 분석 도구, 원격 측정이 없습니다.
- 프로그램은 사용자가 선택한 데이터베이스를 내려받을 때와, 사용자가 요청할 때 새 버전이 있는지 확인할 때만 인터넷에 연결합니다. 프로그램 창 자체에는 네트워크 접근 권한이 없습니다.
- 원하면 프로그램이 열어 둔 파일과 그 결과를 세션 사이에 보관하여 다시 분석하지 않아도 되게 합니다. 이 자료는 사용자가 정한 비밀번호로 암호화되며(Argon2id와 XChaCha20-Poly1305), 사용자가 원할 때만 암호화하지 않고 보관됩니다. 다른 파일을 열거나, 이 파일을 닫거나, 이 옵션을 끄면 삭제됩니다.

[이용약관](ui/src/legal/ko/terms.md)과 [개인정보 처리방침](ui/src/legal/ko/privacy.md)은 프로그램 안에도 모든 언어로 들어 있습니다.

## 데이터베이스

프로그램에는 데이터베이스가 들어 있지 않습니다. **데이터베이스** 페이지에는 각 분석이 사용하는 공개 데이터베이스가 나열되어 있으며, 해당 분석을 원할 때에만 각각의 원래 출처에서 내려받고 프로그램이 사용자의 컴퓨터에서 처리합니다. 각 데이터베이스는 어떤 디스크든 자기만의 폴더에 보관할 수 있습니다.

크기는 매우 다양합니다. 대부분의 분석에 필요한 데이터베이스는 몇 메가바이트에서 몇백 메가바이트로 작습니다. 다유전자 위험과 보간에는 1000 Genomes 참조 게놈이 필요하며, 내려받는 크기는 약 15 GB이고 처리 후에는 3 GB입니다. 선택 사항 중 가장 큰 데이터베이스(CADD, gnomAD, 고인류 게놈)는 내려받는 크기가 각각 50~85 GB이고 처리 후에는 훨씬 작아집니다.

일부 데이터베이스는 비상업적 사용만 허용하거나(CADD) 데이터 판매를 금지합니다(ClinPGx). 프로그램은 각 내려받기 전에 이를 알려 줍니다. 모든 데이터베이스의 라이선스는 [NOTICE](NOTICE)에 나열되어 있습니다.

## 언어

인터페이스는 26개 언어로 제공됩니다. 시스템 언어를 따르며 첫 페이지에서 바꿀 수 있습니다. 데이터베이스의 일부 텍스트는 영어로 표시됩니다.

## 소스에서 빌드하기

프로그램을 빌드하려면 다음이 필요합니다.

- Windows: Windows 11(Microsoft Edge WebView2 런타임 포함)과 Microsoft C++ Build Tools("C++를 사용한 데스크톱 개발" 워크로드)
- Linux: Tauri에 필요한 라이브러리. Debian, Ubuntu, Mint에서는 `sudo apt install libwebkit2gtk-4.1-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev`
- rustup을 통한 [Rust](https://rustup.rs/): 저장소가 `rust-toolchain.toml`에서 버전(1.99.0)을 고정하며, rustup이 처음 사용할 때 설치합니다.
- [Node.js](https://nodejs.org/) 22.12 이상

Windows 11과 Linux Mint에서 테스트했습니다. 그런 다음 저장소의 루트에서(Windows에서는 PowerShell로) 다음을 실행합니다.

```powershell
npm --prefix ui ci
npm --prefix ui run build
cargo test --workspace
npm --prefix ui run check-i18n
```

개발 모드로 프로그램을 실행하려면 마찬가지로 저장소의 루트에서 실행합니다.

```powershell
ui\node_modules\.bin\tauri.cmd dev
```

Linux에서는 `ui/node_modules/.bin/tauri dev`입니다. 설치 프로그램을 빌드하려면(`src-tauri/tauri.conf.json`에 대상이 나열되어 있습니다) `dev` 대신 `build`를 사용합니다.

## 기부

OfflineDNAAnalyzer는 무료이며 광고가 없습니다. 유용했고 프로그램 유지에 도움을 주고 싶다면 [PayPal](https://www.paypal.com/donate/?hosted_button_id=UT4SG666W3UKU) 또는 [GitHub Sponsors](https://github.com/sponsors/javimentallab)로 기부할 수 있습니다. 기부는 자발적인 것이며 프로그램의 대가가 아닙니다. 추가 기능, 지원, 업데이트, 보증에 대한 권리를 주지 않습니다.

## 기여와 보안

버그, 아이디어, 변경 사항은 [CONTRIBUTING.md](CONTRIBUTING.md)를 참고하세요. 이슈에는 DNA 파일이나 결과를 절대 첨부하지 마세요. 이슈는 공개됩니다. 보안 문제는 [SECURITY.md](SECURITY.md)를 통해 비공개로 알려 주세요.

## 라이선스

OfflineDNAAnalyzer는 [PolyForm Noncommercial License 1.0.0](LICENSE)에 따라 소스 코드가 공개되어 있습니다. 비상업적 목적이라면 누구나 사용, 수정, 공유할 수 있습니다. 사용하는 라이브러리, 데이터, 데이터베이스의 라이선스는 [NOTICE](NOTICE)에 나열되어 있으며, 프로그램에 포함된 라이브러리의 라이선스 전문은 설치 프로그램에도 들어 있는 [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt)에 있습니다.
