import { describe, expect, it } from "vitest";
import type { BaseView } from "@/lib/api";
import { ALL_SECTIONS, sectionNeeds } from "./sectionNeeds";

const base = (id: string, current: boolean) => ({ source: { id }, current, installed: current ? { version: "1" } : null }) as unknown as BaseView;

describe("sectionNeeds", () => {
  it("keeps the menu order, Ancestry before the sections that use it", () => {
    expect(ALL_SECTIONS).toHaveLength(10);
    expect(ALL_SECTIONS.indexOf("ancestry")).toBeLessThan(ALL_SECTIONS.indexOf("history"));
    expect(ALL_SECTIONS.indexOf("ancestry")).toBeLessThan(ALL_SECTIONS.indexOf("ancient"));
  });

  it("names the missing required databases", () => {
    const bases = [base("clinvar_grch37", true), base("clingen_validity", false), base("cpic", true), base("phylotree", false), base("aadr", true)];
    expect(sectionNeeds("health", bases, "GRCh37", "es")).toEqual({ missing: ["clingen_validity"], anyOf: false });
    expect(sectionNeeds("drugs", bases, "GRCh37", "es")).toBeNull();
    expect(sectionNeeds("haplogroups", bases, "GRCh37", "es")).toEqual({ missing: ["phylotree"], anyOf: false });
    expect(sectionNeeds("history", bases, "GRCh37", "es")).toBeNull();
    // Files on another build also need the position equivalences.
    expect(sectionNeeds("ancient", bases, "GRCh38", "es")).toEqual({ missing: ["liftover_grch38"], anyOf: false });
    expect(sectionNeeds("traits", [], "GRCh37", "es")).toBeNull();
    expect(sectionNeeds("extras", [], "GRCh37", "es")).toBeNull();
  });

  it("accepts any ClinVar and any one Ancestry reference", () => {
    const bases = [base("clinvar_grch37", true), base("clinvar_grch38", false), base("cpic", true), base("hgdp", true), base("sgdp", false)];
    expect(sectionNeeds("drugs", bases, "GRCh38", "en")).toBeNull();
    expect(sectionNeeds("ancestry", bases, "GRCh37", "en")).toBeNull();
    expect(sectionNeeds("ancestry", [base("hgdp", false), base("sgdp", false)], "GRCh37", "en")).toEqual({ missing: ["hgdp", "sgdp"], anyOf: true });
  });
});
