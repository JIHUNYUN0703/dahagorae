//! AMD's Korean support pages. Resolve locally, without fetching driver
//! versions or constructing a URL from an adapter's untrusted display name.
use regex::Regex;
use std::sync::LazyLock;

const BASE: &str = "https://www.amd.com/ko/support/downloads/drivers.html/graphics/radeon-rx";

// Checked against the model headings on amd.com on 2026-12-18. Some
// products, notably the 6750 GRE, have separate pages for each memory size.
const PRODUCTS: &[&str] = &[
    "9070-xt",
    "9070",
    "9070-gre",
    "9060-xt-lp",
    "9060-xt",
    "9060",
    "7900-xtx",
    "7900-xt",
    "7900-gre",
    "7800-xt",
    "7700-xt",
    "7700",
    "7650-gre",
    "7600-xt",
    "7600",
    "7400",
    "6950-xt",
    "6900-xt",
    "6800-xt",
    "6800",
    "6750-xt",
    "6750-gre-10gb",
    "6750-gre-12gb",
    "6700-xt",
    "6700",
    "6650-xt",
    "6600-xt",
    "6600",
    "6500-xt",
    "6400",
    "5700-xt-50th-anniversary",
    "5700-xt",
    "5700",
    "5600-xt",
    "5600",
    "5500-xt",
    "5500",
    "5300",
];

pub(super) fn is_amd(name: &str) -> bool {
    name.contains("RADEON")
        || name == "AMD"
        || name.starts_with("AMD ")
        || name.starts_with("VEGA ")
        || name.strip_prefix("RX").is_some_and(|rest| {
            rest.starts_with(' ') || rest.as_bytes().first().is_some_and(u8::is_ascii_digit)
        })
}

/// None means the single AMD Auto-Detect / product selector is the safe route.
pub(super) fn desktop_page(name: &str) -> Option<(String, String)> {
    static RX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:AMD )?(?:RADEON )?RX ?([5679][0-9]{3})(?:[ -]?([A-Z][A-Z0-9]*(?:[ -][A-Z0-9]+)*))?$",
        )
        .unwrap()
    });
    let parts = RX.captures(name.strip_suffix(" GRAPHICS").unwrap_or(name))?;
    let number = &parts[1];
    let suffix = parts.get(2).map_or("", |m| m.as_str());
    // Mobile RX cards are discrete too, but the desktop family page is wrong
    // for them. Check entire tokens, including the M in e.g. "7600M XT".
    if suffix
        .split([' ', '-'])
        .any(|s| matches!(s, "M" | "S" | "MXT" | "MOBILE" | "LAPTOP" | "NOTEBOOK"))
    {
        return None;
    }

    let series = match number.as_bytes()[0] {
        b'9' => "9000",
        b'7' => "7000",
        b'6' => "6000",
        b'5' => "5000",
        _ => return None,
    };
    let family = format!("Radeon RX {series} 시리즈");
    let path = format!("{BASE}/radeon-rx-{series}-series");
    let sku = if suffix.is_empty() {
        number.to_owned()
    } else {
        format!("{number}-{}", suffix.to_ascii_lowercase().replace(' ', "-"))
    };
    // Full equality only. A new suffix must never resolve to its base SKU.
    Some(match PRODUCTS.iter().find(|&&product| product == sku) {
        Some(product) => (
            format!("{family} · 모델별 다운로드"),
            format!("{path}/amd-radeon-rx-{product}.html"),
        ),
        None => (format!("{family} · 모델 선택"), format!("{path}.html")),
    })
}
