//! GeForce matching and validation, with no network or OS access. The UI
//! never supplies a product ID, a Windows ID or a target URL.
use super::{DriverLink, normalized};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

mod lookup;
pub use lookup::{Lookup, LookupValue};

struct Series {
    id: u16,
    name: &'static str,
    notebook: bool,
    products: &'static [(u16, &'static str)],
}

// Offline fallback. All 80 names and ID pairs checked against NVIDIA
// lookupValueSearch.aspx (TypeID=2 and 3) on 2026-12-18.
// Keep the manufacturer's full spelling. Older notebook SKUs share their
// desktop names, but never share the same series/product ID pair.
const SERIES: &[Series] = &[
    Series {
        id: 133,
        name: "GeForce RTX 50 Series (Notebooks)",
        notebook: true,
        products: &[
            (1073, "NVIDIA GeForce RTX 5090 Laptop GPU"),
            (1074, "NVIDIA GeForce RTX 5080 Laptop GPU"),
            (1075, "NVIDIA GeForce RTX 5070 Ti Laptop GPU"),
            (1077, "NVIDIA GeForce RTX 5070 Laptop GPU"),
            (1079, "NVIDIA GeForce RTX 5060 Laptop GPU"),
            (1091, "NVIDIA GeForce RTX 5050 Laptop GPU"),
        ],
    },
    Series {
        id: 131,
        name: "GeForce RTX 50 Series",
        notebook: false,
        products: &[
            (1092, "NVIDIA GeForce RTX 5090 D v2"),
            (1067, "NVIDIA GeForce RTX 5090 D"),
            (1066, "NVIDIA GeForce RTX 5090"),
            (1065, "NVIDIA GeForce RTX 5080"),
            (1068, "NVIDIA GeForce RTX 5070 Ti"),
            (1070, "NVIDIA GeForce RTX 5070"),
            (1076, "NVIDIA GeForce RTX 5060 Ti"),
            (1078, "NVIDIA GeForce RTX 5060"),
            (1090, "NVIDIA GeForce RTX 5050"),
        ],
    },
    Series {
        id: 129,
        name: "GeForce RTX 40 Series (Notebooks)",
        notebook: true,
        products: &[
            (1004, "GeForce RTX 4090 Laptop GPU"),
            (1005, "GeForce RTX 4080 Laptop GPU"),
            (1006, "GeForce RTX 4070 Laptop GPU"),
            (1007, "GeForce RTX 4060 Laptop GPU"),
            (1008, "GeForce RTX 4050 Laptop GPU"),
        ],
    },
    Series {
        id: 127,
        name: "GeForce RTX 40 Series",
        notebook: false,
        products: &[
            (1036, "NVIDIA GeForce RTX 4090 D"),
            (995, "NVIDIA GeForce RTX 4090"),
            (1041, "NVIDIA GeForce RTX 4080 SUPER"),
            (999, "NVIDIA GeForce RTX 4080"),
            (1040, "NVIDIA GeForce RTX 4070 Ti SUPER"),
            (1001, "NVIDIA GeForce RTX 4070 Ti"),
            (1039, "NVIDIA GeForce RTX 4070 SUPER"),
            (1015, "NVIDIA GeForce RTX 4070"),
            (1022, "NVIDIA GeForce RTX 4060 Ti"),
            (1023, "NVIDIA GeForce RTX 4060"),
        ],
    },
    Series {
        id: 123,
        name: "GeForce RTX 30 Series (Notebooks)",
        notebook: true,
        products: &[
            (976, "GeForce RTX 3080 Ti Laptop GPU"),
            (938, "GeForce RTX 3080 Laptop GPU"),
            (979, "GeForce RTX 3070 Ti Laptop GPU"),
            (939, "GeForce RTX 3070 Laptop GPU"),
            (940, "GeForce RTX 3060 Laptop GPU"),
            (962, "GeForce RTX 3050 Ti Laptop GPU"),
            (963, "GeForce RTX 3050 Laptop GPU"),
        ],
    },
    Series {
        id: 120,
        name: "GeForce RTX 30 Series",
        notebook: false,
        products: &[
            (985, "GeForce RTX 3090 Ti"),
            (930, "GeForce RTX 3090"),
            (964, "GeForce RTX 3080 Ti"),
            (929, "GeForce RTX 3080"),
            (965, "GeForce RTX 3070 Ti"),
            (933, "GeForce RTX 3070"),
            (934, "GeForce RTX 3060 Ti"),
            (942, "GeForce RTX 3060"),
            (975, "GeForce RTX 3050"),
        ],
    },
    Series {
        id: 111,
        name: "GeForce RTX 20 Series (Notebooks)",
        notebook: true,
        products: &[
            (919, "GeForce RTX 2080 SUPER"),
            (890, "GeForce RTX 2080"),
            (920, "GeForce RTX 2070 SUPER"),
            (889, "GeForce RTX 2070"),
            (888, "GeForce RTX 2060"),
            (978, "GeForce RTX 2050"),
        ],
    },
    Series {
        id: 107,
        name: "GeForce RTX 20 Series",
        notebook: false,
        products: &[
            (877, "GeForce RTX 2080 Ti"),
            (904, "GeForce RTX 2080 SUPER"),
            (879, "GeForce RTX 2080"),
            (903, "GeForce RTX 2070 SUPER"),
            (880, "GeForce RTX 2070"),
            (902, "GeForce RTX 2060 SUPER"),
            (887, "GeForce RTX 2060"),
        ],
    },
    Series {
        id: 115,
        name: "GeForce GTX 16 Series (Notebooks)",
        notebook: true,
        products: &[
            (899, "GeForce GTX 1660 Ti"),
            (921, "GeForce GTX 1650 Ti"),
            (898, "GeForce GTX 1650"),
        ],
    },
    Series {
        id: 112,
        name: "GeForce 16 Series",
        notebook: false,
        products: &[
            (910, "GeForce GTX 1660 SUPER"),
            (911, "GeForce GTX 1650 SUPER"),
            (892, "GeForce GTX 1660 Ti"),
            (895, "GeForce GTX 1660"),
            (897, "GeForce GTX 1650"),
            (993, "GeForce GTX 1630"),
        ],
    },
    Series {
        id: 102,
        name: "GeForce 10 Series (Notebooks)",
        notebook: true,
        products: &[
            (819, "GeForce GTX 1080"),
            (820, "GeForce GTX 1070"),
            (821, "GeForce GTX 1060"),
            (836, "GeForce GTX 1050 Ti"),
            (837, "GeForce GTX 1050"),
        ],
    },
    Series {
        id: 101,
        name: "GeForce 10 Series",
        notebook: false,
        products: &[
            (845, "GeForce GTX 1080 Ti"),
            (815, "GeForce GTX 1080"),
            (859, "GeForce GTX 1070 Ti"),
            (816, "GeForce GTX 1070"),
            (817, "GeForce GTX 1060"),
            (825, "GeForce GTX 1050 Ti"),
            (826, "GeForce GTX 1050"),
        ],
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Windows {
    Ten,
    Eleven,
}
impl Windows {
    pub fn id(self) -> u16 {
        match self {
            Self::Ten => 57,
            Self::Eleven => 135,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Ten => "Windows 10 64-bit",
            Self::Eleven => "Windows 11",
        }
    }
}

/// A request borrows the exact spelling from either the verified live menu
/// or the offline snapshot. No network strings need a leaked static lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mapping<'a> {
    pub psid: u16,
    pub pfid: u16,
    pub os: Windows,
    pub series: &'a str,
    pub product: &'a str,
}

pub type Request = Mapping<'static>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Sku {
    number: u16,
    variant: String,
    notebook: bool,
}

impl Sku {
    fn parse(model: &str) -> Option<Self> {
        // Token boundaries are mandatory except for familiar joined forms
        // (RTX4070TiSUPER). Match the longest suffix first and consume the
        // entire string, including any notebook designator.
        static MODEL: LazyLock<Regex> = LazyLock::new(|| {
            // Qualifiers may appear in either order. Parentheses must wrap
            // a whole qualifier, never a model number or variant.
            let qualifier = |word: &str| format!(r"(?: {word}| ?\({word}\))");
            let mobile = qualifier(r"(?:(?:LAPTOP|NOTEBOOK)(?: GPU)?|MOBILE)");
            let max_q = qualifier(r"(?:WITH )?(?:NVIDIA )?MAX(?: ?- ?| )?Q(?: DESIGN)?");
            let sku = concat!(
                r"^(?:NVIDIA )?(?:GEFORCE )?(RTX|GTX) ?([0-9]{4})",
                r"(?: ?(TI ?SUPER|SUPER|TI|D ?V2|D))?",
                r"(?P<memory> [36] ?GB)?",
            );
            Regex::new(&format!(
                r"{sku}(?P<mobile>{mobile}{max_q}?|{max_q}{mobile}?)?$"
            ))
            .unwrap()
        });
        let name = normalized(model).replace(['‐', '‑', '‒', '–', '—', '−'], "-");
        let caps = MODEL.captures(&name)?;
        let number: u16 = caps[2].parse().ok()?;
        // Windows names both 1060 memory sizes, but the menu has one
        // product per chassis. Never strip arbitrary text or VRAM suffixes.
        if caps.name("memory").is_some() && (number != 1060 || caps.get(3).is_some()) {
            return None;
        }
        match (&caps[1], number / 100, number % 100) {
            ("RTX", 20 | 30 | 40 | 50, 50..=99)
            | ("GTX", 16, 30 | 50..=99)
            | ("GTX", 10, 50 | 60 | 70 | 80) => {}
            _ => return None,
        }
        Some(Self {
            number,
            variant: caps.get(3).map_or("", |m| m.as_str()).replace(' ', ""),
            notebook: caps.name("mobile").is_some(),
        })
    }

    fn series(&self) -> String {
        let mut series = match (self.number / 100, self.notebook) {
            (10, _) => "GeForce 10 Series".to_owned(),
            (16, true) => "GeForce GTX 16 Series".to_owned(),
            (16, false) => "GeForce 16 Series".to_owned(),
            (n, _) => format!("GeForce RTX {n} Series"),
        };
        if self.notebook {
            series.push_str(" (Notebooks)");
        }
        series
    }

    fn matches(&self, product: &str) -> bool {
        Self::parse(product).is_some_and(|other| {
            self.number == other.number
                && self.variant == other.variant
                && (self.notebook == other.notebook || (self.notebook && self.number < 3000))
        })
    }
}

pub(super) fn family_hint(model: &str) -> Option<String> {
    let sku = Sku::parse(model)?;
    let mut family = sku.series();
    if sku.notebook {
        family.push_str(" · 노트북");
    }
    Some(family)
}

pub(super) fn same_model(left: &str, right: &str) -> bool {
    normalized(left) == normalized(right)
        || matches!((Sku::parse(left), Sku::parse(right)), (Some(a), Some(b)) if a == b)
}

/// Trusted hardware identity, independent of the product IDs in the snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub series: String,
    pub os: Windows,
    sku: Sku,
}

impl Target {
    pub fn for_model(model: &str, pc_type: Option<u64>, os: Windows) -> Option<Self> {
        let mut sku = Sku::parse(model)?;
        if !sku.notebook {
            match pc_type {
                // Older notebook models have the same label as desktop cards.
                Some(2) if sku.number < 3000 => sku.notebook = true,
                // Do not reinterpret a desktop-only label on a modern laptop.
                Some(2) => return None,
                Some(1 | 3) => {}
                _ if sku.number < 3000 => {
                    let mut families = SERIES
                        .iter()
                        .filter(|family| family.products.iter().any(|(_, name)| sku.matches(name)));
                    let notebook = families.next()?.notebook;
                    if families.next().is_some() {
                        return None;
                    }
                    sku.notebook = notebook;
                }
                _ => {}
            }
        }
        Some(Self {
            series: sku.series(),
            os,
            sku,
        })
    }

    pub fn fallback(&self) -> Option<Request> {
        let family = SERIES.iter().find(|family| family.name == self.series)?;
        let mut matches = family
            .products
            .iter()
            .filter(|(_, name)| self.sku.matches(name));
        let &(pfid, product) = matches.next()?;
        matches.next().is_none().then_some(Mapping {
            psid: family.id,
            pfid,
            os: self.os,
            series: family.name,
            product,
        })
    }
}

impl Request {
    pub fn for_model(model: &str, pc_type: Option<u64>, os: Windows) -> Option<Self> {
        Target::for_model(model, pc_type, os)?.fallback()
    }
}

impl Mapping<'_> {
    // Pascal uses upCRD=0 for security updates. upCRD=1 can still return
    // an old Studio release, so never present it as a current alternative.
    pub fn security_only(&self) -> bool {
        matches!(
            normalized(self.series).as_str(),
            "GEFORCE 10 SERIES" | "GEFORCE 10 SERIES (NOTEBOOKS)"
        )
    }

    pub fn selection(&self) -> String {
        format!("{} | {} | {}", self.series, self.product, self.os.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Channel {
    GameReady,
    Studio,
    Security,
}

impl Channel {
    pub fn crd(self) -> &'static str {
        match self {
            Self::GameReady | Self::Security => "0",
            Self::Studio => "1",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Release {
    pub channel: Channel,
    pub version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Failure {
    Timeout,
    Unavailable,
    InvalidResult,
}

// Only deserialize the fields used to validate a public details page.
// DownloadURL, HTML, release notes, and other service data are never used.
#[derive(Deserialize)]
struct Response {
    #[serde(rename = "Success")]
    success: String,
    #[serde(rename = "Request")]
    request: [Echo; 1],
    #[serde(rename = "IDS")]
    results: [Entry; 1],
}
#[derive(Deserialize)]
struct Echo {
    psid: String,
    pfid: String,
    #[serde(rename = "osID")]
    os_id: String,
    #[serde(rename = "languageCode")]
    language: String,
    #[serde(rename = "theUserRequestedCRD")]
    crd: String,
}
#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "downloadInfo")]
    info: DownloadInfo,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct DownloadInfo {
    success: String,
    #[serde(rename = "ID")]
    id: String,
    #[serde(rename = "IsCRD")]
    crd: String,
    name: String,
    version: String,
    is_beta: String,
    is_active: String,
    #[serde(rename = "IsDC")]
    dch: String,
    #[serde(rename = "Is64Bit")]
    x64: String,
    #[serde(rename = "DetailsURL")]
    details: String,
    #[serde(rename = "OSList")]
    systems: Vec<OsRow>,
    #[serde(rename = "series")]
    series: Vec<ProductSeries>,
}
#[derive(Deserialize)]
struct OsRow {
    #[serde(rename = "OSName")]
    name: String,
}
#[derive(Deserialize)]
struct ProductSeries {
    seriesname: String,
    products: Vec<Product>,
}
#[derive(Deserialize)]
struct Product {
    #[serde(rename = "productName")]
    name: String,
}

fn text(value: &str) -> String {
    value
        .replace("%20", " ")
        .replace("%28", "(")
        .replace("%29", ")")
}

impl Mapping<'_> {
    /// DriverManualLookup returns one current non-beta entry per channel.
    /// OSName may say Windows 11 even for a Windows 10 package. Check the
    /// request echo and full supported OS list, and the exact product group.
    pub fn parse(self, channel: Channel, body: &[u8]) -> Result<DriverLink, Failure> {
        use Failure::InvalidResult;
        let response: Response = serde_json::from_slice(body).map_err(|_| InvalidResult)?;
        let [echo] = response.request;
        let [Entry { info }] = response.results;
        if response.success != "1"
            || info.success != "1"
            || echo.psid != self.psid.to_string()
            || echo.pfid != self.pfid.to_string()
            || echo.os_id != self.os.id().to_string()
            || echo.language != "1042"
            || echo.crd != channel.crd()
            || info.crd != channel.crd()
            || info.is_active != "1"
            || info.is_beta != "0"
            || info.dch != "1"
            || info.x64 != "1"
        {
            return Err(InvalidResult);
        }
        let name = text(&info.name);
        let valid_channel = match (self.security_only(), channel) {
            (true, Channel::Security) => name == "GeForce Security Update Driver",
            (false, Channel::GameReady) => name.starts_with("GeForce Game Ready "),
            (false, Channel::Studio) => name.starts_with("NVIDIA Studio "),
            _ => false,
        };
        if !valid_channel
            || !info
                .systems
                .iter()
                .any(|row| text(&row.name) == self.os.label())
            || !info.series.iter().any(|s| {
                normalized(&text(&s.seriesname)) == normalized(self.series)
                    && s.products
                        .iter()
                        .any(|p| same_model(&text(&p.name), self.product))
            })
        {
            return Err(InvalidResult);
        }
        let (major, minor) = info.version.split_once('.').ok_or(InvalidResult)?;
        if !(2..=4).contains(&major.len())
            || !(1..=3).contains(&minor.len())
            || !major
                .bytes()
                .chain(minor.bytes())
                .all(|v| v.is_ascii_digit())
        {
            return Err(InvalidResult);
        }
        let id = info
            .id
            .parse::<std::num::NonZeroU32>()
            .map_err(|_| InvalidResult)?;
        let url = format!("https://www.nvidia.com/ko-kr/drivers/details/{id}/");
        if id.to_string() != info.id || info.details != url {
            return Err(InvalidResult);
        }
        Ok(DriverLink {
            vendor: "NVIDIA",
            url,
            manual: false,
            release: Some(Release {
                channel,
                version: info.version,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_official_product_round_trips_for_both_systems() {
        let mut ids = HashSet::new();
        let mut mobile = 0;
        for family in SERIES {
            for &(id, name) in family.products {
                assert!(ids.insert((family.id, id)), "duplicate: {name}");
                mobile += usize::from(family.notebook);
                let chassis = if family.notebook { 2 } else { 1 };
                for (os, code) in [(Windows::Ten, 57), (Windows::Eleven, 135)] {
                    let request = Request::for_model(name, Some(chassis), os).unwrap();
                    assert_eq!(
                        (request.psid, request.pfid, request.os.id()),
                        (family.id, id, code)
                    );
                    assert_eq!((request.series, request.product), (family.name, name));
                }
            }
        }
        assert_eq!((ids.len() - mobile, mobile), (48, 32));
    }

    #[test]
    fn complete_skus_only_and_never_fall_back_to_the_base_name() {
        for (name, pair) in [
            ("NVIDIA(R) GeForce® RTX 3060ti", (120, 934)),
            ("geforce RTX 4070 Ti SUPER", (127, 1040)),
            ("RTX4070Ti", (127, 1001)),
            ("RTX 4070 super", (127, 1039)),
            ("NVIDIA GeForce RTX 4090 D", (127, 1036)),
            ("RTX 5090 D v2", (131, 1092)),
            ("RTX 5070 Ti Laptop GPU", (133, 1075)),
            ("NVIDIA GeForce RTX 3080 Ti Laptop GPU", (123, 976)),
            ("GTX 1650 with Max-Q Design", (115, 898)),
            ("GeForce GTX 1080Ti", (101, 845)),
            ("GTX1050Ti (Notebook)", (102, 836)),
            ("GTX 1060 6GB Laptop GPU", (102, 821)),
            ("GTX 1070 Max-Q", (102, 820)),
            ("GTX 1660 SUPER", (112, 910)),
            ("GTX1660Ti Notebook GPU", (115, 899)),
            ("RTX 2080 Ti", (107, 877)),
            ("NVIDIA GeForce RTX 2080 SUPER Mobile", (111, 919)),
        ] {
            let request = Request::for_model(name, None, Windows::Eleven).unwrap();
            assert_eq!((request.psid, request.pfid), pair, "{name}");
        }
        for name in [
            "GTX 1060",
            "GTX 1070 Ti Notebook",
            "GTX 1080 Ti Laptop GPU",
            "GTX 1050 Ti SUPER",
            "GTX 1060 Ti 6GB",
            "GTX 1660 SUPER Laptop GPU",
            "RTX 2080 Ti Notebook",
            "RTX 2060 SUPER Max-Q",
            "RTX 2060 6GB",
            "GT 1030",
            "GTX 1030",
            "GTX 1650",
            "RTX 2080",
            "RTX 5090 Ti",
            "RTX 3060 8GB",
            "RTX 4050",
            "GeForce RTX 3050 Ti",
            "RTX 3060 Ti Laptop GPU",
            "RTX 4080 SUPER Laptop GPU",
            "GeForce RTX 4060 Laptop GPU (unverified)",
            "RTX 4080&pfid=999",
            "NVIDIA RTX 4000 Ada",
        ] {
            assert!(
                Request::for_model(name, None, Windows::Eleven).is_none(),
                "{name}"
            );
        }
        assert!(Request::for_model("RTX 3060", Some(2), Windows::Eleven).is_none());
    }
}
