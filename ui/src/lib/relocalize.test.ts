import { describe, expect, it } from "vitest";
import type { ConditionName, DrugsReport, HealthReport, HistoryReport, LocalText } from "./api";
import { drugsLangStuck, medlineTexts, needsRelocalize, relocalize, type LocalizeApi } from "./relocalize";

// The program's tables in two languages, as the Rust side gives them.
const TABLES: Record<string, Record<string, Record<string, string[]>>> = {
  defences: {
    en: { ccr5: ["CCR5 deletion", "what", "none", "one", "two", "trade", "pop", "inf", ""] },
    es: { ccr5: ["Deleción de CCR5", "qué", "ninguna", "una", "dos", "a cambio", "pob", "inf", ""] },
  },
  archaic_effects: { en: { bnc2: ["BNC2 skin haplotype", "e", "d", "n"] }, es: { bnc2: ["Haplotipo de la piel de BNC2", "e", "d", "n"] } },
  history: { en: { irf4: ["Pigmentation (IRF4)", "t", "h", "n"] }, es: { irf4: ["Pigmentación (IRF4)", "t", "h", "n"] } },
  cpic: { es: { Warfarin: ["Warfarina"], "Typical myopathy risk": ["Riesgo de miopatía habitual"], "Use it.": ["Úsalo."], "Normal function.": ["Función normal."] } },
  clinpgx: { es: { "Patients may respond.": ["Los pacientes pueden responder."] } },
  clinpgx_name: { es: { Asthma: ["Asma"], salbutamol: ["salbutamol"] } },
  // DPWG: the program's summaries, in English too.
  dpwg: {
    en: { "NO action is needed.": ["No action is needed."] },
    es: { "NO action is needed.": ["NO es necesario actuar."], "Controlled studies": ["Estudios controlados"], Zolpidem: ["Zolpidem"], Atorvastatin: ["Atorvastatina"] },
  },
  fda: { es: { Abacavir: ["Abacavir"], Codeine: ["Codeína"], "poor metabolizers": ["metabolizadores lentos"] } },
  fda_text: { es: { "Increases systemic concentrations.": ["Aumenta las concentraciones sistémicas."] } },
};

const fake: LocalizeApi = {
  localizedTexts: async (lang: string, table: string, keys: string[]) =>
    keys.map((k): LocalText | null => {
      const t = TABLES[table]?.[lang]?.[k];
      if (t) return { texts: t, untranslated: false };
      // Medicines: no translation gives the original back; the id tables have every id.
      return ["defences", "archaic_effects", "history"].includes(table) ? null : { texts: [k], untranslated: false };
    }),
  conditionNames: async (lang, items) => ({
    names: items.map((n): ConditionName => ({
      en: n.en,
      local: lang === "es" ? `ES ${n.en}` : null,
      origin: lang === "es" ? "official" : null,
      orpha_code: lang === "es" ? "586" : null,
      ids: n.ids,
    })),
    orphanet_available: null,
  }),
  hpoNames: async (lang, ids) => ({ translation: lang === "es" ? "hpo_es" : null, names: lang === "es" ? Object.fromEntries(ids.map((id) => [id, `ES ${id}`])) : {} }),
  // Only the beginning of the CFTR gene is translated; the Rust side cuts the text.
  medlineLeads: async (lang, items) =>
    items.map((i) => (lang === "es" && i.url.endsWith("/gene/cftr") ? { lead: "El gen CFTR da instrucciones.", rest: i.text.split(". ").slice(1).join(". ") } : null)),
};

const cf = { en: "Cystic fibrosis", local: "Fibrosis quística", origin: "official" as const, orpha_code: "586", ids: ["Orphanet:586"] };

function health(): HealthReport {
  return {
    lang: "es",
    findings: [{ genes: ["CFTR"], conditions: [{ ...cf }] }],
    genes: [{ symbol: "CFTR", clingen: [], orphanet: [{ code: "586", name: "Fibrosis quística" }], variants: [], location: null }],
    orphanet_available: null,
    defences: { variants: [{ id: "ccr5", title: "Deleción de CCR5", untranslated: false }] },
    archaic: { missing_base: null, variants: [{ id: "bnc2", title: "Haplotipo de la piel de BNC2", untranslated: false }] },
    hpo: {
      release: null,
      translation: "hpo_es",
      terms: { "HP:0040281": { name: "Muy frecuente", en: "Very frequent", system: null }, "HP:1": { name: "Untranslated sign", en: null, system: null } },
      genes: [],
    },
  } as unknown as HealthReport;
}

describe("relocalize", () => {
  it("knows when the texts are in another language", () => {
    expect(needsRelocalize({ lang: "es" }, "en")).toBe(true);
    expect(needsRelocalize({ lang: "es" }, "es")).toBe(false);
    expect(needsRelocalize({ lang: "es", text_lang: "en" }, "en")).toBe(false);
    expect(needsRelocalize({ lang: "es-ES" }, "es")).toBe(false);
    // Unknown language (Ancestry, Ancient populations): nothing to do.
    expect(needsRelocalize({}, "en")).toBe(false);
  });

  it("puts Health in English and back without analysing", async () => {
    const en = await relocalize("health", health(), "en", fake);
    expect(en.text_lang).toBe("en");
    expect(en.lang).toBe("es");
    expect(en.defences!.variants[0].title).toBe("CCR5 deletion");
    expect(en.archaic!.variants[0].title).toBe("BNC2 skin haplotype");
    const c = en.findings[0].conditions[0];
    // In English the original name, and the Orphanet code stays.
    expect([c.local, c.origin, c.orpha_code]).toEqual([null, null, "586"]);
    expect(en.genes[0].orphanet).toEqual([{ code: "586", name: "Cystic fibrosis" }]);
    expect(en.hpo!.terms["HP:0040281"]).toMatchObject({ name: "Very frequent", en: null });
    expect(en.hpo!.terms["HP:1"]).toMatchObject({ name: "Untranslated sign", en: null });
    expect(en.hpo!.translation).toBeNull();

    const es = await relocalize("health", en, "es", fake);
    expect(es.defences!.variants[0].title).toBe("Deleción de CCR5");
    expect(es.findings[0].conditions[0].local).toBe("ES Cystic fibrosis");
    expect(es.genes[0].orphanet).toEqual([{ code: "586", name: "ES Cystic fibrosis" }]);
    expect(es.hpo!.terms["HP:0040281"]).toMatchObject({ name: "ES HP:0040281", en: "Very frequent" });
    expect(es.hpo!.translation).toBe("hpo_es");
  });

  it("leaves the result it was given as it was", async () => {
    const h = health();
    await relocalize("health", h, "en", fake);
    expect(h.defences!.variants[0].title).toBe("Deleción de CCR5");
    expect(h.text_lang).toBeUndefined();
  });

  function drugs(extra: Partial<DrugsReport> = {}): DrugsReport {
    return {
      lang: "es",
      findings: [],
      genes: [],
      cpic: {
        calls: [{ gene: "CYP2C9", consultation: "Función normal." }],
        consultation_en: { CYP2C9: "Normal function." },
        recommendations: [
          {
            drug: "Warfarina",
            population: "general",
            implications: { SLCO1B1: "Riesgo de miopatía habitual" },
            recommendation: "Úsalo.",
            comments: null,
            en: { drug: "Warfarin", implications: { SLCO1B1: "Typical myopathy risk" }, recommendation: "Use it.", comments: null },
          },
        ],
      },
      clinpgx: {
        installed: true,
        total: 1,
        findings: [
          {
            drugs: ["salbutamol"],
            phenotypes: ["Asma"],
            phenotypes_en: ["Asthma"],
            texts: [{ allele: "AA", text: "Los pacientes pueden responder.", text_en: "Patients may respond.", function: null }],
          },
        ],
      },
      dpwg: {
        installed: true,
        findings: [
          {
            drug: "Zolpidem",
            action: false,
            description: "x",
            recommendation: "NO es necesario actuar.",
            alt: null,
            evidence: "Estudios controlados",
            relevance: null,
            en: { drugs: ["Zolpidem"], description: "x", recommendation: "NO action is needed.", alt: null, evidence: "Controlled studies", relevance: null },
          },
        ],
        no_change: ["Atorvastatina"],
        no_change_en: ["Atorvastatin"],
        unreadable: [],
      },
      fda: {
        installed: true,
        total: 1,
        url: "",
        unreadable: [],
        no_change: ["Abacavir", "Codeína"],
        no_change_en: ["Abacavir", "Codeine"],
        findings: [
          {
            section: 3,
            drug: "Codeína",
            subgroup: "metabolizadores lentos",
            description: "Aumenta las concentraciones sistémicas.",
            translated: true,
            en: { drug: "Codeine", subgroup: "poor metabolizers", description: "Increases systemic concentrations." },
          },
        ],
      },
      ...extra,
    } as unknown as DrugsReport;
  }

  it("puts Medicines in English from the originals it keeps, and back", async () => {
    const en = await relocalize("drugs", drugs(), "en", fake);
    const rec = en.cpic.recommendations[0];
    expect([rec.drug, rec.implications.SLCO1B1, rec.recommendation]).toEqual(["Warfarin", "Typical myopathy risk", "Use it."]);
    expect(en.cpic.calls[0].consultation).toBe("Normal function.");
    const pgx = en.clinpgx.findings[0];
    expect([pgx.phenotypes[0], pgx.texts[0].text]).toEqual(["Asthma", "Patients may respond."]);
    const d = en.dpwg.findings[0];
    expect([d.recommendation, d.evidence]).toEqual(["No action is needed.", "Controlled studies"]);
    expect(d.en?.recommendation).toBe("NO action is needed.");
    expect(en.dpwg.no_change).toEqual(["Atorvastatin"]);
    const f = en.fda!.findings[0];
    expect([f.drug, f.subgroup, f.description, f.translated]).toEqual(["Codeine", "poor metabolizers", "Increases systemic concentrations.", false]);
    expect(en.fda!.no_change).toEqual(["Abacavir", "Codeine"]);

    const es = await relocalize("drugs", en, "es", fake);
    expect(es.cpic.recommendations[0].recommendation).toBe("Úsalo.");
    expect(es.cpic.calls[0].consultation).toBe("Función normal.");
    expect(es.clinpgx.findings[0].texts[0].text).toBe("Los pacientes pueden responder.");
    expect(es.dpwg.findings[0].evidence).toBe("Estudios controlados");
    expect(es.fda!.findings[0].translated).toBe(true);
    expect(es.fda!.no_change).toEqual(["Abacavir", "Codeína"]);
  });

  it("an English analysis in another language, without originals kept", async () => {
    const r = drugs();
    r.lang = "en";
    const rec = r.cpic.recommendations[0];
    Object.assign(rec, { drug: "Warfarin", implications: { SLCO1B1: "Typical myopathy risk" }, recommendation: "Use it.", en: undefined });
    const es = await relocalize("drugs", r, "es", fake);
    expect(es.cpic.recommendations[0].drug).toBe("Warfarina");
    expect(es.cpic.recommendations[0].en?.drug).toBe("Warfarin");
  });

  it("Medicines saved before 2-dic in Spanish keep their texts, and say so", async () => {
    const old = drugs({ legacy: true });
    const en = await relocalize("drugs", old, "en", fake);
    expect(en.cpic.recommendations[0].drug).toBe("Warfarina");
    expect(drugsLangStuck(en, "en")).toBe("es");
    expect(drugsLangStuck(en, "es")).toBeNull();
    expect(drugsLangStuck(drugs(), "en")).toBeNull();
    expect(drugsLangStuck({ ...old, lang: "en" }, "es")).toBeNull();
  });

  it("Medicines saved before 2-dic in English, with the saved analysis in Spanish", async () => {
    const r = drugs({ legacy: true, text_lang: "" });
    const rec = r.cpic.recommendations[0];
    Object.assign(rec, { drug: "Warfarin", implications: { SLCO1B1: "Typical myopathy risk" }, recommendation: "Use it.", en: undefined });
    expect(needsRelocalize(r, "es")).toBe(true);
    const es = await relocalize("drugs", r, "es", fake);
    expect(es.lang).toBe("en");
    expect(es.cpic.recommendations[0].drug).toBe("Warfarina");
    expect(drugsLangStuck(es, "es")).toBeNull();
  });

  it("Medicines saved before the DPWG summaries (21-dic) get them once, in the same language", async () => {
    // In Spanish, with a text translated from DPWG's wording.
    const old = drugs();
    old.dpwg.findings[0].recommendation = "No es necesaria ninguna acción.";
    expect(needsRelocalize(old, "es")).toBe(true);
    const es = await relocalize("drugs", old, "es", fake);
    expect(es.dpwg.own_words).toBe(true);
    expect(es.dpwg.findings[0].recommendation).toBe("NO es necesario actuar.");
    expect(needsRelocalize(es, "es")).toBe(false);
    // In English, as DPWG wrote it and with no originals: the summary, with the original kept.
    const r = drugs({ lang: "en" });
    Object.assign(r.dpwg.findings[0], { recommendation: "NO action is needed.", evidence: "Controlled studies", en: undefined });
    const en = await relocalize("drugs", r, "en", fake);
    expect(en.dpwg.findings[0].recommendation).toBe("No action is needed.");
    expect(en.dpwg.findings[0].en?.recommendation).toBe("NO action is needed.");
    // Saved before 2-dic in Spanish: no originals, its texts stay, and it is not asked again.
    const stuck = await relocalize("drugs", drugs({ legacy: true }), "es", fake);
    expect(stuck.dpwg.findings[0].recommendation).toBe("NO es necesario actuar.");
    expect(needsRelocalize(stuck, "es")).toBe(false);
    // Results of today: nothing to do.
    expect(needsRelocalize(drugs({ dpwg: { ...drugs().dpwg, own_words: true } }), "es")).toBe(false);
  });

  it("History: the titles of the variants not read too", async () => {
    const r = { lang: "es", variants: [], unread: ["irf4"], unread_titles: ["Pigmentación (IRF4)"] } as unknown as HistoryReport;
    const en = await relocalize("history", r, "en", fake);
    expect(en.unread_titles).toEqual(["Pigmentation (IRF4)"]);
  });
  it("MedlinePlus: the beginning follows the language, and saved results get it once", async () => {
    const text = (url: string, t: string, lead?: null) => ({ name: url, url, text: t, reviewed: null, ...(lead === null ? { lead } : {}) });
    // Saved before the beginnings were translated: no `lead` at all.
    const old = {
      ...health(),
      text_lang: "es",
      medlineplus: [
        {
          symbol: "CFTR",
          summary: text("https://medlineplus.gov/genetics/gene/cftr", "The CFTR gene gives instructions. It makes a channel."),
          conditions: [{ summary: text("https://medlineplus.gov/genetics/condition/cf", "Cystic fibrosis. More.") }],
        },
        { symbol: "X", summary: null, conditions: [{ summary: text("https://medlineplus.gov/genetics/condition/cf", "Cystic fibrosis. More.") }] },
      ],
    } as unknown as HealthReport;
    expect(needsRelocalize(old, "es")).toBe(true);
    // In English they are shown as they are: nothing to ask.
    expect(needsRelocalize(old, "en")).toBe(true);
    expect(needsRelocalize({ ...old, text_lang: "en" }, "en")).toBe(false);

    const es = await relocalize("health", old, "es", fake);
    expect(es.medlineplus![0].summary!.lead).toEqual({ lead: "El gen CFTR da instrucciones.", rest: "It makes a channel." });
    expect(medlineTexts(es).filter((t) => t.url.endsWith("/cf")).map((t) => t.lead)).toEqual([null, null]);
    // The English text stays as MedlinePlus wrote it.
    expect(es.medlineplus![0].summary!.text).toBe("The CFTR gene gives instructions. It makes a channel.");
    expect(needsRelocalize(es, "es")).toBe(false);

    const en = await relocalize("health", es, "en", fake);
    expect(medlineTexts(en).map((t) => t.lead)).toEqual([null, null, null]);
    expect(needsRelocalize(en, "en")).toBe(false);
    // Results with no MedlinePlus texts: nothing.
    expect(medlineTexts({ medlineplus: null })).toEqual([]);
    expect(medlineTexts({ findings: [] })).toEqual([]);
  });
});
