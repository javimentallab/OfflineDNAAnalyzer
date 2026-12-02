import { beforeAll, describe, expect, it } from "vitest";
import i18next, { type TFunction } from "i18next";
import es from "@/i18n/locales/es.json";
import en from "@/i18n/locales/en.json";
import placesEs from "@/i18n/places/es.json";
import { aadrDate, aadrHaplogroup, aadrNoY, aadrPlace, aadrPublication, aadrQuality, aadrSex } from "@/lib/aadrText";

let t: TFunction;
let tEn: TFunction;
beforeAll(async () => {
  const i = i18next.createInstance();
  await i.init({ lng: "es", resources: { es: { translation: es }, en: { translation: en } }, interpolation: { escapeValue: false } });
  t = i.getFixedT("es");
  tEn = i.getFixedT("en");
});

describe("aadrQuality", () => {
  it("translates every value of v66, with its prefix", () => {
    expect(aadrQuality("Pass", t)).toBe("Buena");
    expect(aadrQuality("Questionable", t)).toBe("Dudosa");
    expect(aadrQuality("CRITICAL", t)).toBe("Grave");
    expect(aadrQuality("PROVISIONAL_PASS", t)).toBe("Buena (provisional)");
    expect(aadrQuality("PROVISIONAL_QUESTIONABLE", t)).toBe("Dudosa (provisional)");
    expect(aadrQuality("PROVISIONAL_CRITICAL", t)).toBe("Grave (provisional)");
    expect(aadrQuality("MERGE_PASS", t)).toBe("Buena (datos fusionados)");
    expect(aadrQuality("MERGE_QUESTIONABLE", tEn)).toBe("Questionable (merged data)");
    expect(aadrQuality("MERGE_CRITICAL", t)).toBe("Grave (datos fusionados)");
  });
  it("leaves what it does not know as it comes", () => {
    expect(aadrQuality("QUESTIONABLE_CRITICAL_X", t)).toBe("QUESTIONABLE_CRITICAL_X");
    expect(aadrQuality("Other", t)).toBe("Other");
  });
});

describe("aadrSex", () => {
  it("translates the molecular sex and keeps the karyotype", () => {
    expect(aadrSex("M", t)).toBe("Hombre");
    expect(aadrSex("F", t)).toBe("Mujer");
    expect(aadrSex("U", t)).toBe("Sin determinar");
    expect(aadrSex("U (XXY)", t)).toBe("Sin determinar (XXY)");
    expect(aadrSex("M (XYY)", t)).toBe("Hombre (XYY)");
    expect(aadrSex("", t)).toBeNull();
  });
});

describe("aadrNoY", () => {
  it("hides the Y haplogroup of women only", () => {
    expect(aadrNoY("n/a (female)")).toBe(true);
    expect(aadrNoY("n/a..(female)")).toBe(true);
    expect(aadrNoY("n/a (sex unknown)")).toBe(false);
    expect(aadrNoY("R1b1a1b")).toBe(false);
  });
});

describe("aadrHaplogroup", () => {
  it("translates the «n/a» of the AADR and keeps the haplogroups", () => {
    expect(aadrHaplogroup("n/a (female)", t)).toBe("No tiene (es mujer)");
    expect(aadrHaplogroup("n/a (sex unknown)", t)).toBe("Sin determinar (sexo desconocido)");
    expect(aadrHaplogroup("n/a..(sex.unknown)", t)).toBe("Sin determinar (sexo desconocido)");
    expect(aadrHaplogroup("n/a  (sex unknown)", t)).toBe("Sin determinar (sexo desconocido)");
    expect(aadrHaplogroup("n/a (<2x)", t)).toBe("Sin determinar (cobertura menor de 2×)");
    expect(aadrHaplogroup("na", t)).toBe("Sin determinar");
    expect(aadrHaplogroup("R1b1a1b1a1a2c1", t)).toBe("R1b1a1b1a1a2c1");
    expect(aadrHaplogroup("H2a2a ?", t)).toBe("H2a2a ?");
  });
});

describe("aadrDate", () => {
  // «a. C.» and «d. C.» carry a no-break space: the texts themselves.
  const bce = (y: string) => t("ancient.bce", { year: y });
  const ce = (y: string) => t("ancient.ce", { year: y });
  it("writes the ranges of the AADR as the rest of the program", () => {
    expect(aadrDate("650-800 CE", t, "es")).toEqual({ range: `${ce("650")} – ${ce("800")}`, how: "contexto arqueológico" });
    expect(aadrDate("2624-2350 calBCE (3990±40 BP, Ua-35016)", t, "es")).toEqual({ range: `${bce("2624")} – ${bce("2350")}`, how: "radiocarbono calibrado" });
    expect(aadrDate("100 BCE - 200 CE", t, "es")?.range).toBe(`${bce("100")} – ${ce("200")}`);
    expect(aadrDate("356calBCE - 22calCE", t, "es")?.range).toBe(`${bce("356")} – ${ce("22")}`);
    expect(aadrDate("1500–1300 BCE", t, "es")?.range).toBe(`${bce("1500")} – ${bce("1300")}`);
    expect(aadrDate("2500 BCE", t, "es")?.range).toBe(bce("2500"));
    expect(aadrDate("12500-12000 calBCE", tEn, "en")?.range).toBe(`${tEn("ancient.bce", { year: "12,500" })} – ${tEn("ancient.bce", { year: "12,000" })}`);
    expect(aadrDate("present", t, "es")).toEqual({ range: "Actualidad", how: "" });
  });
  it("gives nothing for a text in another form", () => {
    expect(aadrDate("4800 BP", t, "es")).toBeNull();
    expect(aadrDate("", t, "es")).toBeNull();
  });
});

describe("aadrPublication", () => {
  it("writes the key as a short citation", () => {
    expect(aadrPublication("WangHofmanováNature2025", t)).toBe("Wang, Hofmanová et al., Nature 2025");
    expect(aadrPublication("Agranat-TamirReichCell2020", t)).toBe("Agranat-Tamir, Reich et al., Cell 2020");
    expect(aadrPublication("O’SullivanMaixnerSciAdv2018", t)).toBe("O’Sullivan, Maixner et al., Sci Adv 2018");
    expect(aadrPublication("delaFuenteMoragaPNAS2018", t)).toBe("de la Fuente, Moraga et al., PNAS 2018");
    expect(aadrPublication("LindoDiRienzoSciAdv2018", t)).toBe("Lindo, Di Rienzo et al., Sci Adv 2018");
    expect(aadrPublication("WohnsMcVeanScience2022", t)).toBe("Wohns, McVean et al., Science 2022");
    expect(aadrPublication("McCollWillerslevScience2018", t)).toBe("McColl, Willerslev et al., Science 2018");
    expect(aadrPublication("VanDeLoosdrechtKrauseScience2018", t)).toBe("Van De Loosdrecht, Krause et al., Science 2018");
    expect(aadrPublication("vandenBrinkReichLevant2017", t)).toBe("van den Brink, Reich et al., Levant 2017");
    expect(aadrPublication("Seguin-OrlandoOrlandoiScience2021", t)).toBe("Seguin-Orlando, Orlando et al., iScience 2021");
    expect(aadrPublication("MaierReicheLife2023", t)).toBe("Maier, Reich et al., eLife 2023");
    expect(aadrPublication("WangKrauseCellGenom2023", t)).toBe("Wang, Krause et al., Cell Genom 2023");
    expect(aadrPublication("Nieves-ColonMolBioEvol2020", t)).toBe("Nieves-Colon et al., Mol Biol Evol 2020");
    expect(aadrPublication("StolarekFiglerowiczGenomeBiol", t)).toBe("Stolarek, Figlerowicz et al., Genome Biol");
    expect(aadrPublication("The1000GenomesProjectConsortiumNature2015", t)).toBe("The 1000 Genomes Project Consortium, Nature 2015");
  });
  it("translates «Unpublished» and leaves an unknown journal as it comes", () => {
    expect(aadrPublication("Unpublished", t)).toBe("Sin publicar");
    expect(aadrPublication("FernandesMegalithic_Unpublished", t)).toBe("FernandesMegalithic (sin publicar)");
    expect(aadrPublication("SmithJonesNewJournal2026", t)).toBe("SmithJonesNewJournal2026");
  });
});

describe("aadrPlace", () => {
  it("keeps the names and puts the brackets apart, without the country again", () => {
    expect(aadrPlace("Mödling-An der Goldenen Stiege (Lower Austria, Mödling District)", "Austria")).toEqual({ site: "Mödling-An der Goldenen Stiege", area: "Lower Austria, Mödling District" });
    expect(aadrPlace("Ḥou Amieva (Llanes, Spain)", "Spain")).toEqual({ site: "Ḥou Amieva", area: "Llanes" });
    expect(aadrPlace("Medellin", "Colombia")).toEqual({ site: "Medellin", area: "" });
    expect(aadrPlace("Leiria - Cova das Lapas (Largo das Catacumbas)", "Portugal")).toEqual({ site: "Leiria - Cova das Lapas", area: "Largo das Catacumbas" });
  });
  it("leaves out a bare «unknown»", () => {
    expect(aadrPlace("unknown, Alagirsky (North Ossetia - Alania Republic of, Alagirsky District)", "Russia").site).toBe("Alagirsky");
    expect(aadrPlace("Unknown", "Bahamas")).toEqual({ site: "", area: "" });
    expect(aadrPlace("Bac-Topole-unknown-site-2 (South Bačka District)", "Serbia").site).toBe("Bac-Topole-unknown-site-2");
  });
});

describe("aadrPlace in Spanish", () => {
  const place = (locality: string, country: string) => aadrPlace(locality, country, placesEs);
  it("translates the generic words and keeps the proper names", () => {
    expect(place("Buran-Kaya III (Belogorsk Region, middle basin of the Burulcha River)", "Ukraine")).toEqual({
      site: "Buran-Kaya III",
      area: "Región de Belogorsk, cuenca media del río Burulcha",
    });
    expect(place("Boz-Barmak (Issyk-Kul Lake, 4 km southeast of Balykchi town)", "Kyrgyzstan").area).toBe("Lago Issyk-Kul, a 4 km al sudeste de la ciudad de Balykchi");
    expect(place("West Heslerton (England, North Yorkshire, Vale of Pickering)", "United Kingdom")).toEqual({
      site: "West Heslerton",
      area: "Inglaterra, Yorkshire del Norte, valle de Pickering",
    });
    expect(place("Furta-Toulskes (Hajdú-Bihar County, Berettyóújfalu)", "Hungary").area).toBe("Condado de Hajdú-Bihar, Berettyóújfalu");
    expect(place("Mödling-An der Goldenen Stiege (Lower Austria, Mödling District)", "Austria").area).toBe("Baja Austria, distrito de Mödling");
    expect(place("Gough's Cave (England, Somerset, Cheddar)", "United Kingdom").site).toBe("Cueva de Gough");
  });
  it("leaves out the country and a bare «unknown» as in English", () => {
    expect(place("Ḥou Amieva (Llanes, Spain)", "Spain")).toEqual({ site: "Ḥou Amieva", area: "Llanes" });
    expect(place("unknown, Alagirsky (North Ossetia - Alania Republic of, Alagirsky District)", "Russia")).toEqual({
      site: "Alagirsky",
      area: "República de Osetia del Norte-Alania, distrito de Alagirsky",
    });
    expect(place("Bac-Topole-unknown-site-2 (South Bačka District, Bač Municipality, Topole)", "Serbia")).toEqual({
      site: "Bac-Topole-unknown-site-2",
      area: "Distrito de Bačka del Sur, municipio de Bač, Topole",
    });
  });
  it("shows in English what the table does not have, or would split otherwise", () => {
    expect(place("Somewhere Cave (Nowhere Region)", "Spain")).toEqual({ site: "Somewhere Cave", area: "Nowhere Region" });
    expect(aadrPlace("X Cave (A Region, B District)", "Spain", { "X Cave (A Region, B District)": "cueva de X (región de A)" })).toEqual({
      site: "X Cave",
      area: "A Region, B District",
    });
    expect(aadrPlace("Gough's Cave (England, Somerset, Cheddar)", "United Kingdom", null).site).toBe("Gough's Cave");
  });
  it("splits every translation as its English", () => {
    const parts = (s: string) => /^(.+?)\s*\(([^()]*)\)\s*$/.exec(s.trim())?.[2].split(",").filter((x) => x.trim()).length ?? null;
    for (const [en, es] of Object.entries(placesEs)) expect([en, parts(es)]).toEqual([en, parts(en)]);
  });
});
