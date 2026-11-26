//! Regions of the world shared by the sections that compare you with places (Your traits in
//! history, Ancient populations): their ids and centres, and the region of each place the AADR
//! names ("Political Entity", with its coordinates for the countries that span two regions).
//! The table is `data/world_regions.tsv`; the interface keeps the same ids and centres.

use std::sync::OnceLock;

const TSV: &str = include_str!("../data/world_regions.tsv");

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldRegion {
    pub id: &'static str,
    /// Centre, in degrees.
    pub lon: f64,
    pub lat: f64,
}

#[derive(Clone, Copy, Debug)]
enum Cmp {
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Copy, Debug)]
struct Cond {
    lat: bool,
    cmp: Cmp,
    value: f64,
}

impl Cond {
    fn parse(s: &str) -> Option<Cond> {
        let (lat, rest) = if let Some(r) = s.strip_prefix("lat") {
            (true, r)
        } else {
            (false, s.strip_prefix("lon")?)
        };
        let (cmp, num) = if let Some(n) = rest.strip_prefix("<=") {
            (Cmp::Le, n)
        } else if let Some(n) = rest.strip_prefix(">=") {
            (Cmp::Ge, n)
        } else if let Some(n) = rest.strip_prefix('<') {
            (Cmp::Lt, n)
        } else {
            (Cmp::Gt, rest.strip_prefix('>')?)
        };
        Some(Cond { lat, cmp, value: num.parse().ok()? })
    }

    fn holds(&self, lat: Option<f64>, lon: Option<f64>) -> bool {
        let Some(x) = (if self.lat { lat } else { lon }) else { return false };
        match self.cmp {
            Cmp::Lt => x < self.value,
            Cmp::Le => x <= self.value,
            Cmp::Gt => x > self.value,
            Cmp::Ge => x >= self.value,
        }
    }
}

struct Table {
    regions: Vec<WorldRegion>,
    countries: Vec<(&'static str, &'static str, Vec<Cond>)>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut regions = Vec::new();
        let mut countries = Vec::new();
        for line in TSV.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let c: Vec<&'static str> = line.split('\t').collect();
            match c.as_slice() {
                ["region", id, lon, lat] => regions.push(WorldRegion {
                    id,
                    lon: lon.parse().expect("world_regions.tsv: longitude"),
                    lat: lat.parse().expect("world_regions.tsv: latitude"),
                }),
                ["country", name, region, rest @ ..] => {
                    let conds = rest
                        .iter()
                        .flat_map(|r| r.split_whitespace())
                        .map(|s| Cond::parse(s).unwrap_or_else(|| panic!("world_regions.tsv: condition {s}")))
                        .collect();
                    countries.push((*name, *region, conds));
                }
                _ => panic!("world_regions.tsv: bad line {line}"),
            }
        }
        Table { regions, countries }
    })
}

/// The regions, in the order they are listed.
pub fn world_regions() -> &'static [WorldRegion] {
    &table().regions
}

/// The mean of some longitudes on the circle: places on both sides of the 180th meridian
/// (179 and -179) are next to each other, not on the other side of the world (0). None for
/// none, or for places spread all round.
pub fn mean_longitude(lons: impl Iterator<Item = f64>) -> Option<f64> {
    let (mut s, mut c, mut n) = (0.0, 0.0, 0usize);
    for l in lons {
        s += l.to_radians().sin();
        c += l.to_radians().cos();
        n += 1;
    }
    (n > 0 && (s * s + c * c).sqrt() > 1e-9 * n as f64).then(|| s.atan2(c).to_degrees())
}

pub fn world_region(id: &str) -> Option<&'static WorldRegion> {
    table().regions.iter().find(|r| r.id == id)
}

/// Region of a place named as the AADR does ("Spain", "Russia"…); the coordinates decide for
/// the countries split between regions (without them, the country's last line).
pub fn world_region_of(country: &str, lat: Option<f64>, lon: Option<f64>) -> Option<&'static str> {
    let rows = table().countries.iter().filter(|(c, _, _)| *c == country);
    let mut last = None;
    for (_, region, conds) in rows {
        if conds.iter().all(|c| c.holds(lat, lon)) {
            return Some(region);
        }
        last = Some(*region);
    }
    // Conditions that cannot be checked (no coordinates): the line without conditions is last.
    last.filter(|_| lat.is_none() && lon.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longitudes_across_the_180th_meridian() {
        let m = mean_longitude([179.0, -179.0].into_iter()).unwrap();
        assert!((m.abs() - 180.0).abs() < 1e-6, "{m}");
        assert!((mean_longitude([10.0, 20.0].into_iter()).unwrap() - 15.0).abs() < 1e-9);
        assert_eq!(mean_longitude(std::iter::empty()), None);
    }

    #[test]
    fn every_country_has_a_known_region() {
        let ids: Vec<&str> = world_regions().iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), 21);
        for (c, r, _) in &table().countries {
            assert!(ids.contains(r), "{c} -> unknown region {r}");
        }
    }

    #[test]
    fn countries_split_by_place() {
        assert_eq!(world_region_of("Spain", None, None), Some("iberia"));
        // Dagestan, Samara, Yakutia.
        assert_eq!(world_region_of("Russia", Some(42.9), Some(47.5)), Some("caucasus"));
        assert_eq!(world_region_of("Russia", Some(53.2), Some(50.1)), Some("east_europe"));
        assert_eq!(world_region_of("Russia", Some(62.0), Some(129.7)), Some("siberia_mongolia"));
        assert_eq!(world_region_of("Russia", None, None), Some("siberia_mongolia"));
        assert_eq!(world_region_of("Atlantis", Some(0.0), Some(0.0)), None);
    }

    #[test]
    fn russia_across_the_180th_meridian() {
        // El Antiguo Mar de Bering (Chukotka oriental, longitud negativa) es Siberia, no Europa
        // del Este; Kaliningrado, la punta occidental, sigue en Europa del Este.
        assert_eq!(world_region_of("Russia", Some(66.12), Some(-170.46)), Some("siberia_mongolia"));
        assert_eq!(world_region_of("Russia", Some(64.7), Some(177.5)), Some("siberia_mongolia"));
        assert_eq!(world_region_of("Russia", Some(54.7), Some(20.5)), Some("east_europe"));
        assert_eq!(world_region_of("Russia", Some(55.75), Some(37.6)), Some("east_europe"));
    }
}
