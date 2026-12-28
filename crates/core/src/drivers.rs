//! Offline, trusted model/OS classification and official manual links.
//! A separate, explicit driver lookup can add verified NVIDIA details pages.
pub mod nvidia;
mod radeon;

use crate::hardware::{Feed, Inventory, Reading, Row, dxgi_gpus, graphics, video_gpus};
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

const NVIDIA: &str = "https://www.nvidia.com/ko-kr/drivers/";
const GEFORCE: &str = "https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm";
const AMD: &str = "https://www.amd.com/ko/support/download/drivers.html";
const INTEL: &str = "https://www.intel.co.kr/content/www/kr/ko/download-center/home.html";
const ARC: &str = "https://www.intel.co.kr/content/www/kr/ko/download/785597/intel-arc-iris-xe-graphics-windows.html";
const ARC_PRO: &str =
    "https://www.intel.co.kr/content/www/kr/ko/download/741626/intel-arc-pro-graphics-windows.html";
const GEN11: &str = "https://www.intel.co.kr/content/www/kr/ko/download/864990/intel-11th-14th-gen-processor-graphics-windows.html";
const GEN7: &str = "https://www.intel.co.kr/content/www/kr/ko/download/776137/intel-7th-10th-gen-processor-graphics-windows.html";
const INTEL_GRAPHICS: &str =
    "https://www.intel.co.kr/content/www/kr/ko/support/articles/000090440/graphics.html";

#[derive(Debug, Clone, Serialize)]
pub struct DriverLink {
    pub vendor: &'static str,
    pub manual: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release: Option<nvidia::Release>,
    url: String,
}

impl DriverLink {
    fn new(vendor: &'static str, url: impl Into<String>) -> Self {
        let url = url.into();
        let manual = matches!(url.as_str(), NVIDIA | GEFORCE | AMD | INTEL);
        Self {
            vendor,
            manual,
            release: None,
            url,
        }
    }
    pub fn url(&self) -> &str {
        &self.url
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DriverGuide {
    pub model: Option<String>,
    pub family: Option<String>,
    pub windows: Option<String>,
    /// Only confirmed GPU and OS pairs can trigger network lookups.
    #[serde(skip)]
    pub target: Option<nvidia::Target>,
    /// Offline selection hint, used for network requests only if the menu fails.
    #[serde(skip)]
    pub request: Option<nvidia::Request>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<nvidia::Failure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<String>,
    pub links: Vec<DriverLink>,
}

fn geforce(model: &str) -> Option<String> {
    if let Some(family) = nvidia::family_hint(model) {
        return Some(family);
    }
    // A less specific label can suggest a
    // manual search family, but can never authorize a driver request.
    static GEFORCE_MODEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:NVIDIA )?(?:GEFORCE )?(RTX|GTX)\s*(\d{2})([5-9]\d|30)(?:\s*TI)?(?:\s*SUPER)?(?: |$)",
        )
        .unwrap()
    });
    let captures = GEFORCE_MODEL.captures(model)?;
    let (class, number) = (&captures[1], &captures[2]);
    if &captures[3] == "30" && (class, number) != ("GTX", "16") {
        return None;
    }
    let series = match (class, number) {
        ("RTX", "20" | "30" | "40" | "50") => format!("GeForce RTX {number} Series"),
        ("GTX", "10" | "16") => format!("GeForce {number} Series"),
        _ => return None,
    };
    let notebook = ["LAPTOP", "NOTEBOOK", "MAX-Q", "MOBILE"]
        .iter()
        .any(|word| model.contains(word));
    Some(if notebook {
        format!("{series} (Notebooks) · 노트북")
    } else {
        series
    })
}

fn intel(model: &str) -> (Option<String>, &'static str) {
    if model.contains("ARC PRO") {
        (Some("Intel Arc Pro · Windows".into()), ARC_PRO)
    } else if model.contains("ARC ") || model.ends_with("ARC") {
        (Some("Intel Arc · Windows".into()), ARC)
    } else if model.contains("IRIS XE")
        || ["730", "750", "770", "710"]
            .iter()
            .any(|m| model.ends_with(&format!("UHD GRAPHICS {m}")))
    {
        (Some("Intel 11~14세대 프로세서 그래픽".into()), GEN11)
    } else if ["610", "620", "630"]
        .iter()
        .any(|m| model.ends_with(&format!("UHD GRAPHICS {m}")))
    {
        (Some("Intel 7~10세대 프로세서 그래픽".into()), GEN7)
    } else if model.contains("IRIS") || model.contains("UHD") || model.contains("HD GRAPHICS") {
        (
            Some("Intel 그래픽 · 프로세서 세대별 목록".into()),
            INTEL_GRAPHICS,
        )
    } else {
        (None, INTEL)
    }
}

fn normalized(model: &str) -> String {
    model
        .to_ascii_uppercase()
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace(['®', '™'], "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn guide(model: Option<&str>) -> DriverGuide {
    guide_for_device(model, true)
}

fn guide_for_device(model: Option<&str>, desktop_rx: bool) -> DriverGuide {
    let model = model.map(str::trim).filter(|name| !name.is_empty());
    let key = normalized(model.unwrap_or_default());
    let (family, links) = if let Some(series) = geforce(&key) {
        (Some(series), vec![DriverLink::new("NVIDIA", GEFORCE)])
    } else if key.contains("NVIDIA")
        || key.contains("GEFORCE")
        || key.starts_with("RTX ")
        || key.starts_with("GTX ")
        || key.contains("QUADRO")
    {
        (None, vec![DriverLink::new("NVIDIA", NVIDIA)])
    } else if desktop_rx && let Some((family, link)) = radeon::desktop_page(&key) {
        (Some(family), vec![DriverLink::new("AMD", link)])
    } else if radeon::is_amd(&key) {
        (None, vec![DriverLink::new("AMD", AMD)])
    } else if key.contains("INTEL")
        || key.starts_with("ARC ")
        || key.starts_with("IRIS ")
        || key == "UHD"
        || key.starts_with("UHD GRAPHICS")
    {
        let (family, url) = intel(&key);
        (family, vec![DriverLink::new("Intel", url)])
    } else {
        (
            None,
            vec![
                DriverLink::new("NVIDIA", NVIDIA),
                DriverLink::new("AMD", AMD),
                DriverLink::new("Intel", INTEL),
            ],
        )
    };
    DriverGuide {
        model: model.map(str::to_owned),
        family,
        windows: None,
        target: None,
        request: None,
        failure: None,
        selection: None,
        links,
    }
}

// Show the observed edition/build even when the evidence is insufficient
// to route a click. Never infer Windows 11 from the NT major version alone.
fn windows(reading: &Reading) -> (Option<String>, Option<nvidia::Windows>) {
    let Some(os) = reading.single().filter(|_| reading.issue.is_none()) else {
        return (None, None);
    };
    let caption = os.text("Caption");
    let build = os.num("BuildNumber");
    let mut label = caption
        .clone()
        .map(|s| s.trim_start_matches("Microsoft ").to_owned());
    if let Some(build) = build {
        label = Some(format!(
            "{} · 빌드 {build}",
            label.as_deref().unwrap_or("Windows 버전 미확인")
        ));
    }
    let Some(build) = build else {
        return (label, None);
    };
    let name = caption
        .as_deref()
        .unwrap_or("")
        .trim_start_matches("Microsoft ");
    let (release, platform) = match build {
        10240 | 10586 | 14393 | 15063 | 16299 | 17134 | 17763 | 18362 | 18363 | 19041..=19045 => {
            ("Windows 10", nvidia::Windows::Ten)
        }
        22000 | 22621 | 22631 | 26100 | 26200 | 26300 | 28000 => {
            ("Windows 11", nvidia::Windows::Eleven)
        }
        _ => return (label, None),
    };
    let confirmed = (name == release || name.starts_with(&format!("{release} ")))
        && os.num("ProductType") == Some(1)
        && os.text("Version") == Some(format!("10.0.{build}"))
        && os.num("NativeX64") == Some(1)
        && os
            .text("OSArchitecture")
            .is_some_and(|v| v.starts_with("64"));
    (label, confirmed.then_some(platform))
}

// A laptop can have an integrated GPU plus a GeForce. Require an
// unambiguous hardware match for this individual GPU in both sources.
fn confirmed_geforce<'a>(key: &str, dxgi: &'a Reading, video: &Reading) -> Option<&'a Row> {
    let matches = |row: &&Row| {
        row.text("Name")
            .is_some_and(|name| nvidia::same_model(key, &name))
    };
    let mut adapters = dxgi_gpus(dxgi).filter(matches);
    let mut controllers = video_gpus(video).filter(matches);
    let row = adapters.next()?;
    (!dxgi.incomplete()
        && !video.incomplete()
        && row.num("Flags") == Some(0)
        && row.num("VendorId") == Some(0x10de)
        && row.num("Integrated") != Some(1)
        && adapters.next().is_none()
        && controllers.next().is_some()
        && controllers.next().is_none())
    .then_some(row)
}

fn radeon_key(name: &str) -> Option<String> {
    let name = normalized(name);
    let name = name.strip_prefix("AMD ").unwrap_or(&name);
    let sku = name
        .strip_prefix("RADEON ")
        .or_else(|| name.starts_with("RX ").then_some(name))?;
    Some(sku.strip_suffix(" GRAPHICS").unwrap_or(sku).to_owned())
}

fn intel_key(name: &str) -> Option<String> {
    let name = normalized(name);
    let model = name.strip_prefix("INTEL ").unwrap_or(&name);
    ["UHD GRAPHICS", "IRIS XE", "ARC "]
        .iter()
        .any(|family| model.starts_with(family))
        .then(|| model.to_owned())
}

// Per-adapter spelling alias check for hardware inventory deduplication.
// Automatic driver lookup still requires confirmed_geforce()'s 1:1 system check.
pub(crate) fn alias_matches(native: &Row, wmi_name: &str) -> bool {
    let Some(dxgi_name) = native.text("Name") else {
        return false;
    };
    match native.num("VendorId") {
        Some(0x10de) => {
            native.num("Flags") == Some(0)
                && native.num("Integrated") != Some(1)
                && nvidia::same_model(&dxgi_name, wmi_name)
        }
        Some(0x1002) => radeon_key(&dxgi_name)
            .zip(radeon_key(wmi_name))
            .is_some_and(|(a, b)| a == b),
        Some(0x8086) => intel_key(&dxgi_name)
            .zip(intel_key(wmi_name))
            .is_some_and(|(a, b)| a == b),
        _ => false,
    }
}

// DXCore can be unavailable on older installations or when only WMI is
// readable. These labels are ordering hints, never proof for a GeForce lookup.
pub(crate) fn integrated_label(model: &str) -> bool {
    static INTEGRATED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"^(?:(?:INTEL )?(?:UHD|HD GRAPHICS|IRIS XE)(?: |$)",
            r"|(?:AMD )?RADEON (?:GRAPHICS|[0-9]{3}M)(?: |$)",
            r"|(?:AMD )?(?:RADEON )?(?:RX )?VEGA(?: (?:[0-9]|1[01]))?(?: GRAPHICS)?$)",
        ))
        .unwrap()
    });
    let key = normalized(model);
    INTEGRATED.is_match(&key) && !key.contains("IRIS XE MAX")
}

pub fn from_inventory(inv: &Inventory) -> Vec<DriverGuide> {
    let dxgi = inv.get(Feed::Dxgi);
    let video = inv.get(Feed::Video);
    let mut gpus = vec![];
    graphics(&mut gpus, dxgi, video, &mut Vec::new());
    let system = inv.get(Feed::OperatingSystem);
    let (os, platform) = windows(system);
    let pc_type = system.single().and_then(|row| row.num("PCSystemType"));
    let mut guides = Vec::with_capacity(gpus.len());
    for gpu in &gpus {
        let model = gpu.facts.first().and_then(|fact| fact.value.as_deref());
        let integrated = gpu.integrated == Some(true) || model.is_some_and(integrated_label);
        let mut result = guide_for_device(model, !integrated && pc_type != Some(2));
        result.windows = os.clone();
        let verified = gpu.integrated != Some(true)
            && matches!(result.links.as_slice(), [link] if link.url() == GEFORCE)
            && model.is_some_and(|name| confirmed_geforce(name, dxgi, video).is_some());
        if verified
            && let (Some(model), Some(os)) = (model, platform)
            && let Some(target) = nvidia::Target::for_model(model, pc_type, os)
        {
            result.family = Some(target.series.clone());
            result.request = target.fallback();
            result.selection = result.request.as_ref().map(nvidia::Request::selection);
            result.target = Some(target);
        }
        // Never issue a GeForce query or auto-launch a result for a
        // non-NVIDIA adapter. Keep the existing vendor shortcuts.
        if let [link] = result.links.as_slice()
            && !link.manual
        {
            let search = match link.vendor {
                "AMD" => AMD,
                "Intel" => INTEL,
                _ => NVIDIA,
            };
            result.links.push(DriverLink::new(link.vendor, search));
        }
        guides.push((verified, integrated, result));
    }
    // Only the driver panel is reordered. Preserve registration order within
    // each group, including multiple discrete adapters and multiple iGPUs.
    guides.sort_by_key(|(verified, integrated, guide)| {
        (guide.target.is_none(), !verified, *integrated)
    });
    guides.into_iter().map(|(_, _, guide)| guide).collect()
}
