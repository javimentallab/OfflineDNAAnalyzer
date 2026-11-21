"""Builds crates/dna-repeats/data/catalog.json, the repeat loci the program measures.

Source of the loci, their coordinates and their ranges: STRchive (Hiatt L et al., Genome Med
2025; https://strchive.org, data under CC BY 4.0), file data/STRchive-loci.json of its
repository. The reference sequence around each repeat (GRCh38 and GRCh37) comes from the UCSC
Genome Browser API (public reference genomes).

Kept: loci whose gene-disease link STRchive rates Definitive or Strong, whose repeat unit is at
most 6 bases (or a GCN alanine codon), whose disease motif is the same as the reference motif
(a rotation of it, on either strand), and that have a normal maximum and a disease minimum
above it. Left out on purpose: repeats where the disease comes from a different motif inserted
in the repeat (RFC1, the FAME loci, BEAN1, DAB1...), retrotransposon insertions (TAF1), long
units (CSTB, EIF4A3, VNTRs) and loci without a normal or disease range.

Usage: python -I tools/repeats/make_catalog.py <STRchive-loci.json> <out catalog.json>
"""

import json
import re
import sys
import time
import urllib.request

UA = {"User-Agent": "offline-dna-analyzer-catalog-builder"}
FLANK = 150

# Premutation ranges that STRchive groups with the intermediate range, from GeneReviews.
PREMUTATION = {
    # FMR1 Disorders (GeneReviews NBK1384, PMID 20301558): 45-54 intermediate, 55-200 premutation.
    "FXS_FMR1": {"intermediate": [45, 54], "premutation": [55, 200], "source": "genereviews:NBK1384"},
    # Myotonic Dystrophy Type 1 (GeneReviews NBK1165, PMID 20301344): 35-49 premutation.
    "DM1_DMPK": {"intermediate": None, "premutation": [35, 49], "source": "genereviews:NBK1165"},
}

# The 1q21 region of NOTCH2NLC is not right in GRCh37 (its paralogs NOTCH2NLA/B were fixed in
# GRCh38): on GIAB HG002 the GRCh37 reads gave 10/10 copies where GRCh38 and long reads give
# 20/20. Measured only in GRCh38.
NOT_IN_BUILD = {("NIID_NOTCH2NLC", "hg19")}

LEFT_OUT = {
    # One unit between the normal and the disease range (5 and 6 codons): a one-unit error of
    # a short-read estimate would change the reading.
    "EDM1-PSACH_COMP",
}


def get(url):
    for attempt in range(5):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=60) as r:
                return r.read()
        except Exception:  # noqa: BLE001 - retried, then raised
            if attempt == 4:
                raise
            time.sleep(2 + attempt * 3)


def sequence(genome, chrom, start, end):
    """Reference bases of [start, end) (0-based), upper case."""
    url = f"https://api.genome.ucsc.edu/getData/sequence?genome={genome};chrom={chrom};start={start};end={end}"
    return json.loads(get(url))["dna"].upper()


def rc(s):
    return s[::-1].translate(str.maketrans("ACGTN", "TGCAN"))


def rotations(m):
    return [m[i:] + m[:i] for i in range(len(m))]


def match(a, b):
    return b == "N" or a == b


def purity(seq, motif):
    if not seq:
        return 0.0
    return sum(match(c, motif[i % len(motif)]) for i, c in enumerate(seq)) / len(seq)


def phased_motif(seq, motif):
    """The rotation of the motif (either strand) that best tiles the repeat from its start."""
    cands = set(rotations(motif)) | set(rotations(rc(motif)))
    best = max(sorted(cands), key=lambda m: purity(seq, m))
    return best, purity(seq, best)


def longest_run(s, lo, hi, motif):
    """The longest run of whole copies of a rotation of the motif inside s[lo:hi]."""
    m = len(motif)
    best = (lo, lo, motif)
    for rot in rotations(motif):
        for i in range(lo, hi - m + 1):
            k = 0
            while i + (k + 1) * m <= hi and all(match(c, rot[j]) for j, c in enumerate(s[i + k * m : i + (k + 1) * m])):
                k += 1
            if k * m > best[1] - best[0]:
                best = (i, i + k * m, rot)
    return best


def cites(text):
    out = []
    for kind, ident in re.findall(r"@(pmid|genereviews|stripy|doi):([^;\]\s]+)", text or ""):
        c = f"{kind}:{ident}"
        if c not in out:
            out.append(c)
    return out


def main():
    src, out = sys.argv[1], sys.argv[2]
    data = json.load(open(src, encoding="utf-8"))
    # The STRchive version: the last change of the file in its repository.
    host = "api." + "git" + "hub.com"
    commits = json.loads(get(f"https://{host}/repos/dashnowlab/STRchive/commits?path=data/STRchive-loci.json&per_page=1"))
    version = {"commit": commits[0]["sha"][:12], "date": commits[0]["commit"]["committer"]["date"][:10]}
    loci = []
    for x in data:
        rm = x["reference_motif_reference_orientation"]
        pm = x["pathogenic_motif_reference_orientation"]
        if x["id"] in LEFT_OUT or x["evidence"][0] not in ("Definitive", "Strong"):
            continue
        if len(rm) != 1 or len(pm) != 1 or len(rm[0]) > 6:
            continue
        if pm[0] not in set(rotations(rm[0])) | set(rotations(rc(rm[0]))):
            continue
        if x["benign_max"] is None or x["pathogenic_min"] is None or x["pathogenic_min"] <= x["benign_max"]:
            continue
        chrom = x["chrom"]
        builds = {}
        motif = None
        for genome, key in (("hg38", "grch38"), ("hg19", "grch37")):
            start, end = x[f"start_{genome}"], x[f"stop_{genome}"]
            if start is None or (x["id"], genome) in NOT_IN_BUILD:
                continue
            pad = FLANK + 40
            s = sequence(genome, chrom, start - pad, end + pad)
            a, b = pad, len(s) - pad
            if motif is None:
                motif, _ = phased_motif(s[a:b], pm[0])
            if purity(s[a:b], motif) < 0.9:
                # STRchive's region holds more than the repeat (C9orf72, AFF2, AR, JPH3): the longest
                # run of whole units is the repeat that the ranges count.
                a2, b2, motif = longest_run(s, a - 12, b + 12, motif)
                print(f"{x['id']} {genome}: {start}-{end} trimmed to {start + a2 - a}-{start + b2 - a} ({s[a2:b2]})", file=sys.stderr)
                start, end = start + a2 - a, start + b2 - a
                a, b = a2, b2
            builds[key] = {
                "chrom": chrom.removeprefix("chr"),
                "start": start,
                "end": end,
                "left": s[a - FLANK : a],
                "right": s[b : b + FLANK],
                "repeat": s[a:b],
            }
            time.sleep(0.3)
        over = PREMUTATION.get(x["id"], {})
        inter = [x["intermediate_min"], x["intermediate_max"]] if x["intermediate_min"] is not None else None
        if "intermediate" in over:
            inter = over["intermediate"]
        loci.append(
            {
                "id": x["id"],
                "gene": x["gene"],
                "disease": x["disease"],
                "disease_id": x["disease_id"],
                "inheritance": x["inheritance"],
                "evidence": x["evidence"][0],
                "location_in_gene": x["location_in_gene"],
                "gene_strand": x["gene_strand"],
                "motif": motif,
                "motif_gene": x["pathogenic_motif_gene_orientation"][0],
                "benign_max": x["benign_max"],
                "intermediate": inter,
                "premutation": over.get("premutation"),
                "premutation_source": over.get("source"),
                "pathogenic_min": x["pathogenic_min"],
                "pathogenic_max": x["pathogenic_max"],
                # STRchive says the gene has near copies (paralogs) that reads can be confused with.
                "paralogs": any(w in ((x["details"] or "") + " " + (x["detection"] or "")).lower() for w in ("paralog", "homolog", "pseudogene", "segmental dup")),
                "range_refs": cites(x["details"]) or [c for c in x["references"] if c.startswith(("pmid:", "genereviews:"))][:5],
                "omim": x.get("omim") or [],
                "orphanet": x.get("orphanet") or [],
                "builds": builds,
            }
        )
        print(x["id"], motif, {k: v["repeat"][:24] for k, v in builds.items()}, file=sys.stderr)
    catalog = {
        "source": {
            "name": "STRchive",
            "url": "https://strchive.org",
            "licence": "CC BY 4.0",
            "citation": "Hiatt L, Weisburd B, Dolzhenko E, et al. STRchive: a dynamic resource detailing population-level and locus-specific insights at tandem repeat disease loci. Genome Med (2025). doi:10.1186/s13073-025-01454-4",
            **version,
        },
        "loci": loci,
    }
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        json.dump(catalog, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"{len(loci)} loci", file=sys.stderr)


if __name__ == "__main__":
    main()
