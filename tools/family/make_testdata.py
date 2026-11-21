"""Public test data for "Family and partner": trios of 1000 Genomes genotyped with the Illumina
Omni 2.5 chip (GRCh37), written as chip files (rsid, chromosome, position, genotype), one per
person. Only some chromosomes are downloaded, with HTTP ranges and the tabix index (the whole
file is 1.2 GB).

python -I make_testdata.py <testdata/public/family> [chromosomes, e.g. 18-22,X]

Expects in the folder `omni.tbi` (the tabix index) and `head.bin` (the first 2 MB of the VCF),
both downloaded beforehand.

Trios: CEU NA12878 (daughter) with NA12891 (father) and NA12892 (mother); YRI NA19240
(daughter) with NA19239 (father) and NA19238 (mother).
"""
import gzip
import os
import struct
import sys
import urllib.request
import zlib

URL = "https://ftp.1000genomes.ebi.ac.uk/vol1/ftp/release/20130502/supporting/hd_genotype_chip/ALL.chip.omni_broad_sanger_combined.20140818.snps.genotypes.vcf.gz"
UA = {"User-Agent": "Mozilla/5.0"}
SAMPLES = ["NA12878", "NA12891", "NA12892", "NA19240", "NA19239", "NA19238"]
MALE = {"NA12891", "NA19239"}


def get(start, end):
    h = dict(UA, Range=f"bytes={start}-{end}")
    with urllib.request.urlopen(urllib.request.Request(URL, headers=h), timeout=900) as r:
        return r.read()


def bgzf_blocks(data):
    """Decompress the complete BGZF blocks; stops at a truncated one."""
    out = []
    pos = 0
    while pos + 18 <= len(data):
        if data[pos : pos + 4] != b"\x1f\x8b\x08\x04":
            break
        xlen = struct.unpack("<H", data[pos + 10 : pos + 12])[0]
        bsize = None
        x = pos + 12
        while x < pos + 12 + xlen:
            si1, si2, slen = data[x], data[x + 1], struct.unpack("<H", data[x + 2 : x + 4])[0]
            if si1 == 66 and si2 == 67:
                bsize = struct.unpack("<H", data[x + 4 : x + 6])[0] + 1
            x += 4 + slen
        if bsize is None or pos + bsize > len(data):
            break
        out.append(zlib.decompress(data[pos + 12 + xlen : pos + bsize - 8], -15))
        pos += bsize
    return b"".join(out)


def tbi_ranges(path):
    """For each sequence of the index: (first virtual offset, last chunk end)."""
    raw = gzip.decompress(open(path, "rb").read())
    assert raw[:4] == b"TBI\x01"
    n_ref, _fmt, _cs, _cb, _ce, _meta, _skip, l_nm = struct.unpack("<8i", raw[4:36])
    names = raw[36 : 36 + l_nm].split(b"\x00")[:n_ref]
    p = 36 + l_nm
    out = {}
    for r in range(n_ref):
        (n_bin,) = struct.unpack("<i", raw[p : p + 4])
        p += 4
        lo, hi = None, 0
        for _ in range(n_bin):
            _bin, n_chunk = struct.unpack("<Ii", raw[p : p + 8])
            p += 8
            for c in range(n_chunk):
                beg, end = struct.unpack("<QQ", raw[p + 16 * c : p + 16 * c + 16])
                lo = beg if lo is None else min(lo, beg)
                hi = max(hi, end)
            p += 16 * n_chunk
        (n_intv,) = struct.unpack("<i", raw[p : p + 4])
        p += 4 + 8 * n_intv
        out[names[r].decode()] = (lo, hi)
    return out


def chroms(spec):
    out = []
    for part in spec.split(","):
        if "-" in part:
            a, b = part.split("-")
            out += [str(i) for i in range(int(a), int(b) + 1)]
        else:
            out.append(part)
    return out


def main():
    root = sys.argv[1]
    wanted = chroms(sys.argv[2] if len(sys.argv) > 2 else "18-22,X")
    header = bgzf_blocks(open(os.path.join(root, "head.bin"), "rb").read())
    cols = next(l for l in header.split(b"\n") if l.startswith(b"#CHROM")).decode().split("\t")
    idx = {s: cols.index(s) for s in SAMPLES}
    ranges = tbi_ranges(os.path.join(root, "omni.tbi"))
    rows = {s: [] for s in SAMPLES}
    for c in wanted:
        lo, hi = ranges[c]
        # Whole blocks: from the block of the first record to past the block of the last one.
        data = get(lo >> 16, (hi >> 16) + 70_000)
        text = bgzf_blocks(data)[lo & 0xFFFF :]
        n = 0
        for line in text.split(b"\n"):
            f = line.split(b"\t")
            if len(f) < 10 or f[0].decode() != c:
                continue
            ref, alt = f[3].decode(), f[4].decode()
            if len(ref) != 1 or len(alt) != 1:
                continue
            alleles = [ref, alt]
            rsid = f[2].decode()
            if not rsid.startswith("rs"):
                # Chip-style internal id for the markers without an rsid.
                rsid = f"i{c if c.isdigit() else 23}{int(f[1]):09d}"
            for s in SAMPLES:
                gt = f[idx[s]].decode().split(":")[0].replace("|", "/").split("/")
                if "." in gt:
                    g = "--"
                else:
                    g = "".join(alleles[int(x)] for x in gt)
                    if c == "X" and s in MALE and len(g) == 2 and g[0] == g[1]:
                        g = g[0]
                rows[s].append(f"{rsid}\t{c}\t{f[1].decode()}\t{g}")
            n += 1
        print(c, n, "SNPs")
    for s in SAMPLES:
        path = os.path.join(root, f"{s}.txt")
        with open(path + ".tmp", "w", newline="\n") as out:
            out.write(f"# 1000 Genomes {s}, Illumina Omni 2.5 genotypes (public), chromosomes {','.join(wanted)}.\n")
            out.write("# We are using reference human assembly build 37.\n")
            out.write("# rsid\tchromosome\tposition\tgenotype\n")
            out.write("\n".join(rows[s]) + "\n")
        os.replace(path + ".tmp", path)
        print(s, len(rows[s]))


if __name__ == "__main__":
    main()
