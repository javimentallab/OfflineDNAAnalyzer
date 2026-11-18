"""Small AADR subset for developing "Your traits in history" without the 7 GB genotype file.

Reads the AADR annotation (.anno), individuals (.ind) and SNPs (.snp) already downloaded, picks
every ancient individual of one region (FULL_REGION, iberia by default) that passed the AADR
assessment plus a capped sample of every other region and period (the world regions of
`crates/dna-core/data/world_regions.tsv` and the periods of `crates/dna-history/src/ancient.rs`),
downloads ONLY their rows of the transposed genotype file (TGENO: one row per person) with HTTP
range requests, and writes a subset in the same AADR formats with just the wanted SNPs:
  subset.anno, subset.ind, subset.snp, subset.geno (TGENO, same packing).
(With the whole AADR installed, `dump_history` can connect it instead.)

Usage: python -I tools/history/aadr_subset.py <anno> <ind> <snp> <out dir> <geno url> rsid...
"""
import concurrent.futures
import hashlib
import os
import sys
import urllib.request

anno_path, ind_path, snp_path, out, url, *rsids = sys.argv[1:]
here = os.path.dirname(os.path.abspath(__file__))
regions_tsv = os.path.join(here, "..", "..", "crates", "dna-core", "data", "world_regions.tsv")
CAP = 12
FULL = os.environ.get("FULL_REGION", "iberia")

# Country -> [(region, conditions)], tried in order (see world_regions.tsv).
countries = {}
for line in open(regions_tsv, encoding="utf8"):
    if line.startswith("#") or not line.strip():
        continue
    c = line.rstrip("\n").split("\t")
    if c[0] == "country":
        countries.setdefault(c[1], []).append((c[2], [x for r in c[3:] for x in r.split()]))

# Calendar years where the periods change (the same for the whole world).
CUTS = [-8000, -5000, -3000, -2000, -1000, 1, 1000, 1500, 1950]


def holds(cond, lat, lon):
    x = lat if cond.startswith("lat") else lon
    rest = cond[3:]
    for op in ("<=", ">=", "<", ">"):
        if rest.startswith(op):
            v = float(rest[len(op):])
            return {"<=": x <= v, ">=": x >= v, "<": x < v, ">": x > v}[op]
    raise ValueError(cond)


def region_of(country, lat, lon):
    for region, conds in countries.get(country, []):
        if all(holds(c, lat, lon) for c in conds):
            return region
    return None


lines = open(anno_path, encoding="utf8", errors="replace").read().split("\n")
header, rows = lines[0], [l for l in lines[1:] if l]
inds = [l for l in open(ind_path, encoding="utf8").read().split("\n") if l.strip()]
assert len(inds) == len(rows)
chosen = []
cells = {}
for i, l in enumerate(rows):
    c = l.split("\t")
    assess = c[47].upper()
    if "PASS" not in assess:
        continue
    try:
        bp, lat, lon = float(c[10]), float(c[17]), float(c[18])
    except ValueError:
        continue
    if bp <= 0:
        continue
    reg = region_of(c[16], lat, lon)
    # Older than 50,000 years: Neanderthals and Denisovans (see crates/dna-history/src/aadr.rs).
    if reg is None or bp > 50000:
        continue
    year = 1950 - bp
    ep = next(k for k, cut in enumerate(CUTS) if year < cut)
    if reg == FULL:
        chosen.append(i)
    else:
        key = hashlib.md5(c[0].encode()).hexdigest()
        cells.setdefault((reg, ep), []).append((key, i))
for k, v in cells.items():
    v.sort()
    chosen.extend(i for _, i in v[:CAP])
chosen.sort()
print("individuals", len(chosen), "of which", FULL, sum(1 for i in chosen if region_of(rows[i].split("\t")[16], float(rows[i].split("\t")[17]), float(rows[i].split("\t")[18])) == FULL))

snps = []
wanted = set(rsids)
for j, l in enumerate(open(snp_path, encoding="utf8")):
    f = l.split()
    if f and f[0] in wanted:
        snps.append((j, l))
nsnp_total = sum(1 for _ in open(snp_path, encoding="utf8"))
print("snps", len(snps), "of", len(wanted), "missing", wanted - {l.split()[0] for _, l in snps})
rlen = (nsnp_total + 3) // 4
HEAD = 48
# Some servers refuse the default Python agent.
UA = "OfflineDNAAnalyzer-dev"

req = urllib.request.Request(url, method="GET", headers={"Range": "bytes=0-47", "User-Agent": UA})
final = urllib.request.urlopen(req, timeout=30)
first = final.read()
real = final.geturl()
fields = first.split(b"\0")[0].split()
assert fields[0] == b"TGENO" and int(fields[1]) == len(rows) and int(fields[2]) == nsnp_total, fields


def fetch(i):
    start = HEAD + i * rlen
    for attempt in range(5):
        try:
            r = urllib.request.Request(real, headers={"Range": f"bytes={start}-{start + rlen - 1}", "User-Agent": UA})
            data = urllib.request.urlopen(r, timeout=60).read()
            if len(data) == rlen:
                break
        except Exception as e:  # noqa: BLE001
            print("retry", i, e)
    else:
        raise SystemExit(f"row {i} failed")
    return i, [(data[j >> 2] >> (6 - 2 * (j & 3))) & 3 for j, _ in snps]


calls = {}
with concurrent.futures.ThreadPoolExecutor(8) as ex:
    for n, (i, g) in enumerate(ex.map(fetch, chosen)):
        calls[i] = g
        if n % 100 == 0:
            print("rows", n, flush=True)

os.makedirs(out, exist_ok=True)
with open(os.path.join(out, "subset.anno"), "w", encoding="utf8", newline="\n") as f:
    f.write(header + "\n")
    for i in chosen:
        f.write(rows[i] + "\n")
with open(os.path.join(out, "subset.ind"), "w", encoding="utf8", newline="\n") as f:
    for i in chosen:
        f.write(inds[i] + "\n")
with open(os.path.join(out, "subset.snp"), "w", encoding="utf8", newline="\n") as f:
    for _, l in snps:
        f.write(l if l.endswith("\n") else l + "\n")
sub_rlen = (len(snps) + 3) // 4
with open(os.path.join(out, "subset.geno"), "wb") as f:
    f.write(f"TGENO {len(chosen)} {len(snps)} 0 0".encode().ljust(HEAD, b"\0"))
    # As in the AADR file: a 48-byte header, then one row per person.
    for i in chosen:
        row = bytearray(sub_rlen)
        for j, v in enumerate(calls[i]):
            row[j >> 2] |= v << (6 - 2 * (j & 3))
        # Unused positions are "missing" (3), as in the AADR files.
        for j in range(len(snps), sub_rlen * 4):
            row[j >> 2] |= 3 << (6 - 2 * (j & 3))
        f.write(bytes(row))
print("written", out)
