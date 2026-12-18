use dahagorae_core::{
    drivers::{from_inventory, guide},
    hardware::{Feed, Inventory, Reading, Row},
};

fn url(s: &str) -> String {
    let g = guide(Some(s));
    assert_eq!(g.links.len(), 1, "{s}");
    g.links[0].url().to_owned()
}

#[test]
fn geforce_manual_search_distinguishes_notebooks_and_workstations() {
    for (model, series) in [
        ("NVIDIA GeForce RTX 4080", "GeForce RTX 40 Series"),
        ("RTX 4080 SUPER", "GeForce RTX 40 Series"),
        ("NVIDIA  GeForce rtx3060 Ti", "GeForce RTX 30 Series"),
        ("GeForce GTX 1650", "GeForce 16 Series"),
        ("NVIDIA GeForce GTX 1080", "GeForce 10 Series"),
        ("GeForce RTX 2080 Ti", "GeForce RTX 20 Series"),
        (
            "RTX 5070 Ti Laptop GPU",
            "GeForce RTX 50 Series (Notebooks) · 노트북",
        ),
    ] {
        let g = guide(Some(model));
        assert_eq!(g.model.as_deref(), Some(model));
        assert_eq!(g.family.as_deref(), Some(series), "{model}");
        assert_eq!(
            url(model),
            "https://www.nvidia.com/ko-kr/geforce/drivers/#manualSearchForm"
        );
    }
    for fallback in [
        "NVIDIA RTX A4000",
        "NVIDIA RTX 4000 Ada",
        "Quadro P2200",
        "NVIDIA GPU",
        "RTX 9999",
    ] {
        assert_eq!(url(fallback), "https://www.nvidia.com/ko-kr/drivers/");
    }
}

const AMD_AUTO: &str = "https://www.amd.com/ko/support/download/drivers.html";
const AMD_RX: &str = "https://www.amd.com/ko/support/downloads/drivers.html/graphics/radeon-rx";

#[test]
fn radeon_desktop_links_match_the_korean_product_pages_exactly() {
    // Model names and paths from the Korean AMD support pages. Keep the
    // expected slugs independent of the production allowlist and parser.
    for (model, series, slug) in [
        ("RX 9070 XT", 9000, "9070-xt"),
        ("RX 9070", 9000, "9070"),
        ("RX 9070 GRE", 9000, "9070-gre"),
        ("RX 9060 XT LP", 9000, "9060-xt-lp"),
        ("RX 9060 XT", 9000, "9060-xt"),
        ("RX 9060", 9000, "9060"),
        ("RX 7900 XTX", 7000, "7900-xtx"),
        ("RX 7900 XT", 7000, "7900-xt"),
        ("RX 7900 GRE", 7000, "7900-gre"),
        ("RX 7800 XT", 7000, "7800-xt"),
        ("RX 7700 XT", 7000, "7700-xt"),
        ("RX 7700", 7000, "7700"),
        ("RX 7650 GRE", 7000, "7650-gre"),
        ("RX 7600 XT", 7000, "7600-xt"),
        ("RX 7600", 7000, "7600"),
        ("RX 7400", 7000, "7400"),
        ("RX 6950 XT", 6000, "6950-xt"),
        ("RX 6900 XT", 6000, "6900-xt"),
        ("RX 6800 XT", 6000, "6800-xt"),
        ("RX 6800", 6000, "6800"),
        ("RX 6750 XT", 6000, "6750-xt"),
        ("RX 6750 GRE 10GB", 6000, "6750-gre-10gb"),
        ("RX 6750 GRE 12GB", 6000, "6750-gre-12gb"),
        ("RX 6700 XT", 6000, "6700-xt"),
        ("RX 6700", 6000, "6700"),
        ("RX 6650 XT", 6000, "6650-xt"),
        ("RX 6600 XT", 6000, "6600-xt"),
        ("RX 6600", 6000, "6600"),
        ("RX 6500 XT", 6000, "6500-xt"),
        ("RX 6400", 6000, "6400"),
        (
            "RX 5700 XT 50th Anniversary",
            5000,
            "5700-xt-50th-anniversary",
        ),
        ("RX 5700 XT", 5000, "5700-xt"),
        ("RX 5700", 5000, "5700"),
        ("RX 5600 XT", 5000, "5600-xt"),
        ("RX 5600", 5000, "5600"),
        ("RX 5500 XT", 5000, "5500-xt"),
        ("RX 5500", 5000, "5500"),
        ("RX 5300", 5000, "5300"),
        ("AMD Radeon RX 9070XT", 9000, "9070-xt"),
        ("Radeon™ RX9070 GRE", 9000, "9070-gre"),
        ("AMD Radeon RX 7900 XTX", 7000, "7900-xtx"),
        ("rx7900gre", 7000, "7900-gre"),
        ("Radeon(TM) RX 7800 XT", 7000, "7800-xt"),
        ("AMD  Radeon(TM) RX 7800XT Graphics", 7000, "7800-xt"),
        ("AMD Radeon RX 6600", 6000, "6600"),
    ] {
        let product = format!("{AMD_RX}/radeon-rx-{series}-series/amd-radeon-rx-{slug}.html");
        assert_eq!(url(model), product, "{model}");
        let inv = platform(model, 0x1002, workstation("11", 26100));
        let rows = from_inventory(&inv);
        let [g] = &rows[..] else {
            panic!("unexpected rows for {model}")
        };
        assert_eq!(g.model.as_deref(), Some(model));
        assert!(g.target.is_none() && g.request.is_none() && g.selection.is_none());
        assert!(
            g.links
                .iter()
                .all(|l| l.vendor == "AMD" && l.release.is_none())
        );
        assert_eq!(g.links.len(), 2);
        assert_eq!(g.links[0].url(), product);
        assert!(!g.links[0].manual);
        assert_eq!(g.links[1].url(), AMD_AUTO);
        assert!(g.links[1].manual);
    }
}

#[test]
fn radeon_unlisted_desktop_skus_never_borrow_another_models_page() {
    for (model, series) in [
        ("Radeon RX 9999", 9000),
        ("RX 9070 XTX", 9000),
        ("RX 7900", 7000),
        ("RX 7900 XTX PRO", 7000),
        ("RX 7900 X T", 7000),
        ("RX 7000 Series", 7000),
        ("Radeon RX 6750 GRE", 6000),
        ("AMD Radeon RX 5890 XT", 5000),
    ] {
        let series_url = format!("{AMD_RX}/radeon-rx-{series}-series.html");
        assert_eq!(url(model), series_url, "{model}");
        let inv = platform(model, 0x1002, Row::default());
        let rows = from_inventory(&inv);
        let links = &rows[0].links;
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].url(), series_url);
        assert_eq!(links[1].url(), AMD_AUTO);
        assert!(!links[0].manual && links[1].manual);
    }
}

#[test]
fn radeon_mobile_apus_pro_and_ambiguous_labels_have_just_auto_detect() {
    for name in [
        "AMD Radeon 780M Graphics",
        "AMD Radeon(TM) Graphics",
        "Radeon 680M",
        "AMD Radeon™ 890M Graphics",
        "AMD Radeon(TM) Vega 8 Graphics",
        "Radeon RX Vega 11 Graphics",
        "AMD Radeon PRO W7800",
        "AMD Radeon RX 7900M",
        "Radeon RX 7600S",
        "RX7600M XT",
        "RX 6600 M",
        "RX 7700 S",
        "RX 6700S Graphics",
        "RX 5500 XT Notebook",
        "RX 7600 Laptop GPU",
        "RX 7800 XT Mobile",
        "Radeon RX 6600 XT Mobile",
        "RX 6600 XT (Laptop)",
        "RX 9070 XT M",
        "RX 8000",
        "RX 580",
        "AMD Radeon RX 7900 XT/../../example.invalid",
        "RX 7900 XT?data=untrusted",
        "RX 79000",
        "RX 7 900 XT",
    ] {
        let inv = platform(name, 0x1002, workstation("11", 26100));
        let rows = from_inventory(&inv);
        assert_eq!(rows.len(), 1);
        let g = &rows[0];
        assert_eq!(g.model.as_deref(), Some(name));
        assert_eq!(g.links.len(), 1, "{name}");
        assert_eq!(g.links[0].url(), AMD_AUTO, "{name}");
        assert!(g.links[0].manual && g.links[0].release.is_none());
        assert!(g.target.is_none() && g.request.is_none() && g.failure.is_none());
    }

    // A chassis or DXCore indication is stronger than a bare desktop-looking SKU.
    for (chassis, integrated) in [(2, 0), (1, 1)] {
        let os = workstation("10", 19045).with("PCSystemType", chassis);
        let mut inv = platform("AMD Radeon RX 7600", 0x1002, os);
        let mut dxgi = inv.get(Feed::Dxgi).clone();
        dxgi.rows[0].set("Integrated", integrated);
        inv.set(Feed::Dxgi, dxgi);
        let rows = from_inventory(&inv);
        assert_eq!(rows[0].links.len(), 1);
        assert_eq!(rows[0].links[0].url(), AMD_AUTO);
    }
}

#[test]
fn radeon_aliases_collapse_only_when_two_sources_agree_on_one_device() {
    let inventory = |native: &str, wmi: &str| {
        let mut inv = platform(native, 0x1002, workstation("11", 26100));
        inv.set(Feed::Video, Reading::one(Row::default().with("Name", wmi)));
        inv
    };
    for (dxgi, wmi) in [
        ("AMD Radeon RX 7800 XT", "Radeon(TM) RX 7800 XT"),
        ("AMD Radeon(TM) Graphics", "AMD Radeon Graphics"),
        ("AMD Radeon 780M Graphics", "Radeon 780M"),
    ] {
        let rows = from_inventory(&inventory(dxgi, wmi));
        assert_eq!(rows.len(), 1, "{dxgi} / {wmi}");
        assert_eq!(rows[0].model.as_deref(), Some(dxgi));
    }
    // Matching a shared Auto-Detect or series URL is not a device match.
    for (dxgi, wmi) in [
        ("AMD Radeon 780M Graphics", "Radeon 890M Graphics"),
        ("AMD Radeon RX 7900 XT", "Radeon RX 7900 XTX"),
        ("AMD Radeon RX 7600", "Radeon RX 7600M"),
        ("AMD Radeon RX 7990", "Radeon RX 7990 XT"),
    ] {
        assert_eq!(from_inventory(&inventory(dxgi, wmi)).len(), 2);
    }
    let mut two = inventory("AMD Radeon RX 9070", "AMD Radeon RX 9070");
    for feed in [Feed::Dxgi, Feed::Video] {
        let mut reading = two.get(feed).clone();
        reading.rows.push(reading.rows[0].clone());
        two.set(feed, reading);
    }
    assert_eq!(from_inventory(&two).len(), 2);
}

#[test]
fn hybrid_driver_order_keeps_discrete_cards_first_even_without_dxcore() {
    for (igpu, dgpu, vendor) in [
        ("AMD Radeon(TM) Graphics", "RTX 5080", "NVIDIA"),
        ("Intel UHD", "RX 9070 XT", "AMD"),
        ("AMD Radeon(TM) Graphics", "AMD Radeon RX 7800 XT", "AMD"),
        ("AMD Radeon 680M", "Radeon PRO W7800", "AMD"),
        ("Radeon 780M Graphics", "NVIDIA Quadro P2200", "NVIDIA"),
        (
            "AMD Radeon 890M Graphics",
            "NVIDIA GeForce GTX 1660 Ti",
            "NVIDIA",
        ),
        (
            "AMD Radeon(TM) Vega 8 Graphics",
            "AMD Radeon RX 6800 XT",
            "AMD",
        ),
        ("Intel(R) Iris(R) Xe Graphics", "Radeon RX 7600S", "AMD"),
        ("Intel(R) UHD Graphics 770", "AMD Radeon PRO W7600", "AMD"),
    ] {
        let row = |name: &str| Row::default().with("Name", name);
        let reading = |rows| Reading { rows, issue: None };
        let mut inv = Inventory::default();
        inv.set(Feed::Video, reading(vec![row(igpu), row(dgpu)]));
        inv.set(
            Feed::OperatingSystem,
            Reading::one(workstation("11", 26100).with("PCSystemType", 1)),
        );
        // First WMI alone, then a complete inventory in both enumeration orders.
        for reverse in [None, Some(false), Some(true)] {
            if let Some(reverse) = reverse {
                let mut native = vec![
                    row(igpu).with("Integrated", 1).with("Flags", 0),
                    row(dgpu)
                        .with("Integrated", 0)
                        .with("Flags", 0)
                        .with("VendorId", if vendor == "NVIDIA" { 0x10de } else { 0x1002 }),
                ];
                if reverse {
                    native.reverse();
                }
                inv.set(Feed::Dxgi, reading(native));
            }
            let rows = from_inventory(&inv);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].model.as_deref(), Some(dgpu), "{igpu} + {dgpu}");
            assert_eq!(rows[1].model.as_deref(), Some(igpu));
            assert!(rows[0].links.iter().all(|link| link.vendor == vendor));
            if vendor == "AMD" {
                assert_eq!(rows[0].links[0].url(), url(dgpu));
                assert_eq!(rows[0].links.last().unwrap().url(), AMD_AUTO);
            }
            if igpu.contains("Radeon") {
                assert_eq!(rows[1].links.len(), 1);
                assert_eq!(rows[1].links[0].url(), AMD_AUTO);
            }
            assert!(rows[1].target.is_none());
            if vendor == "AMD" || reverse.is_none() || dgpu.contains("Quadro") {
                assert!(rows[0].target.is_none() && rows[0].request.is_none());
            } else if dgpu == "RTX 5080" {
                let request = rows[0].request.unwrap();
                assert_eq!(
                    (request.psid, request.pfid, request.os.id()),
                    (131, 1065, 135)
                );
            }
            assert_eq!(
                inv.get(Feed::Video).rows[0].text("Name").as_deref(),
                Some(igpu)
            );
        }
    }
}

#[test]
fn intel_graphics_and_fallback_are_distinct() {
    assert!(url("Intel(R) Arc(TM) A770 Graphics").contains("/785597/"));
    assert!(url("Intel® Arc™ B580 Graphics").contains("/785597/"));
    assert!(url("Intel Arc Pro A60").contains("/741626/"));
    assert!(url("Intel Iris Xe Graphics").contains("/864990/"));
    assert!(url("Intel(R) UHD Graphics 770").contains("/864990/"));
    assert!(url("Intel UHD Graphics 630").contains("/776137/"));
    assert!(url("Intel HD Graphics").contains("/support/articles/"));
    assert!(url("Intel Device").ends_with("/download-center/home.html"));
}

#[test]
fn unknown_and_absent_models_only_offer_official_pages() {
    for input in [
        None,
        Some(""),
        Some("알 수 없는 GPU"),
        Some("https://untrusted.invalid/?model=arbitrary"),
    ] {
        let g = guide(input);
        assert!(g.family.is_none());
        assert_eq!(g.model.as_deref(), input.filter(|s| !s.is_empty()));
        assert_eq!(
            g.links.iter().map(|l| l.vendor).collect::<Vec<_>>(),
            ["NVIDIA", "AMD", "Intel"]
        );
        for l in &g.links {
            assert!(l.url().starts_with("https://www."));
            assert!(!l.url().contains("untrusted"));
        }
    }
    let hostile = url("AMD Radeon RX 7600/../../untrusted.invalid");
    assert!(!hostile.contains("untrusted"));
}

#[test]
fn one_guide_per_detected_gpu_preserves_order_and_fallback() {
    let mut inventory = Inventory::default();
    let empty = from_inventory(&inventory);
    assert_eq!(empty.len(), 1);
    assert!(empty[0].model.is_none());
    inventory.set(
        Feed::Dxgi,
        Reading {
            rows: ["Intel Arc A750", "RTX 4080", "Custom GPU"]
                .map(|n| Row::default().with("Name", n))
                .to_vec(),
            issue: None,
        },
    );
    let result = from_inventory(&inventory);
    assert_eq!(result.len(), 3);
    assert_eq!(result[0].links[0].vendor, "Intel");
    assert_eq!(result[1].links[0].vendor, "NVIDIA");
    assert_eq!(result[2].links.len(), 3);
}

fn platform(name: &str, vendor: u32, os: Row) -> Inventory {
    let mut data = Inventory::default();
    let gpu = Row::default().with("Name", name);
    data.set(Feed::Video, Reading::one(gpu.clone()));
    data.set(
        Feed::Dxgi,
        Reading::one(
            gpu.with("VendorId", vendor)
                .with("Integrated", 0)
                .with("Flags", 0),
        ),
    );
    data.set(Feed::OperatingSystem, Reading::one(os));
    data
}

fn workstation(edition: &str, build: u32) -> Row {
    Row::default()
        .with("Caption", format!("Microsoft Windows {edition} Pro"))
        .with("Version", format!("10.0.{build}"))
        .with("BuildNumber", build)
        .with("ProductType", 1)
        .with("NativeX64", 1)
        .with("OSArchitecture", "64비트")
}

#[test]
fn rtx_3060_keeps_distinct_lookups_and_manual_backup() {
    for (model, psid, pfid) in [
        ("NVIDIA GeForce RTX 3060", 120, 942),
        ("NVIDIA GeForce RTX 3060 Ti", 120, 934),
        ("NVIDIA GeForce RTX 3060 Laptop GPU", 123, 940),
    ] {
        let data = platform(model, 0x10de, workstation("11", 26100));
        let drivers = from_inventory(&data);
        assert_eq!(drivers.len(), 1);
        let result = &drivers[0];
        let request = result.request.unwrap();
        assert_eq!(
            (request.psid, request.pfid, request.os.id()),
            (psid, pfid, 135)
        );
        assert_eq!(result.model.as_deref(), Some(model));
        assert_eq!(result.family.as_deref(), Some(request.series));
        assert_eq!(
            result.windows.as_deref(),
            Some("Windows 11 Pro · 빌드 26100")
        );
        assert_eq!(result.selection, Some(request.selection()));
        assert_eq!(result.links.len(), 1);
        assert!(result.links[0].manual);
        assert!(
            result.links[0]
                .url()
                .ends_with("/geforce/drivers/#manualSearchForm")
        );
        let ipc = serde_json::to_value(result).unwrap();
        assert!(ipc.get("request").is_none());
        assert!(ipc["links"][0].get("release").is_none());
    }
}

#[test]
fn notebook_identity_is_checked_per_gpu_even_with_an_integrated_adapter() {
    let mut data = platform(
        "NVIDIA GeForce RTX 4060 Laptop GPU",
        0x10de,
        workstation("10", 19045).with("PCSystemType", 2),
    );
    let mut dxgi = data.get(Feed::Dxgi).clone();
    let mut video = data.get(Feed::Video).clone();
    let igpu = Row::default().with("Name", "Intel UHD Graphics 770");
    dxgi.rows.insert(
        0,
        igpu.clone()
            .with("VendorId", 0x8086)
            .with("Integrated", 1)
            .with("Flags", 0),
    );
    video.rows.insert(0, igpu);
    data.set(Feed::Dxgi, dxgi);
    data.set(Feed::Video, video);
    let rows = from_inventory(&data);
    assert_eq!(rows.len(), 2);
    let requests: Vec<_> = rows.iter().filter_map(|row| row.request).collect();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        (requests[0].psid, requests[0].pfid, requests[0].os.id()),
        (129, 1007, 57)
    );
}

#[test]
fn older_notebook_names_require_a_reliable_chassis_when_names_collide() {
    for (name, desktop, laptop) in [
        ("GTX 1080", (101, 815), (102, 819)),
        ("GeForce GTX 1070", (101, 816), (102, 820)),
        ("NVIDIA GeForce GTX 1060 3GB", (101, 817), (102, 821)),
        ("NVIDIA GeForce GTX 1060 6 GB", (101, 817), (102, 821)),
        ("GTX 1050 Ti", (101, 825), (102, 836)),
        ("GTX 1050", (101, 826), (102, 837)),
        ("GeForce GTX 1660 Ti", (112, 892), (115, 899)),
        ("NVIDIA GeForce RTX 2070 SUPER", (107, 903), (111, 920)),
    ] {
        for (kind, ids) in [
            (0, None),
            (1, Some(desktop)),
            (2, Some(laptop)),
            (3, Some(desktop)),
        ] {
            let data = platform(
                name,
                0x10de,
                workstation("11", 22631).with("PCSystemType", kind),
            );
            assert_eq!(
                from_inventory(&data)[0]
                    .request
                    .map(|req| (req.psid, req.pfid)),
                ids
            );
        }
    }
    let model = platform("GeForce GTX 1630", 0x10de, workstation("10", 19045));
    assert_eq!(from_inventory(&model)[0].request.unwrap().pfid, 993);
}

#[test]
fn virtual_and_display_only_devices_do_not_obscure_the_verified_search_choice() {
    let name = "NVIDIA GeForce RTX 3060";
    let mut data = platform(name, 0x10de, workstation("11", 26300));
    let mut dxgi = data.get(Feed::Dxgi).clone();
    dxgi.rows[0].set("AdapterType", 8987);
    dxgi.rows
        .push(dxgi.rows[0].clone().with("AdapterType", 834));
    dxgi.rows.push(
        Row::default()
            .with("Name", "Microsoft Basic Render Driver")
            .with("Flags", 2),
    );
    data.set(Feed::Dxgi, dxgi);
    let mut video = data.get(Feed::Video).clone();
    video.rows.insert(
        0,
        Row::default().with("Name", "Parsec Virtual Display Adapter"),
    );
    data.set(Feed::Video, video);
    let drivers = from_inventory(&data);
    assert_eq!(drivers.len(), 1);
    assert_eq!(
        drivers[0].selection.as_deref(),
        Some("GeForce RTX 30 Series | GeForce RTX 3060 | Windows 11")
    );
    assert_eq!(drivers[0].request.unwrap().os.id(), 135);
    data.set(
        Feed::OperatingSystem,
        Reading::one(workstation("10", 19045)),
    );
    let ten = from_inventory(&data);
    assert_eq!(ten[0].request.unwrap().os.id(), 57);
    assert_eq!(
        ten[0].selection.as_deref(),
        Some("GeForce RTX 30 Series | GeForce RTX 3060 | Windows 10 64-bit")
    );
    data.set(Feed::OperatingSystem, Reading::failed("OS 조회 실패"));
    assert!(from_inventory(&data)[0].selection.is_none());
}

#[test]
fn unverified_family_shortcuts_keep_the_official_manual_search_beside_them() {
    for (name, vendor, search) in [
        (
            "Intel Arc A770 Graphics",
            0x8086,
            "https://www.intel.co.kr/content/www/kr/ko/download-center/home.html",
        ),
        (
            "AMD Radeon RX 7800 XT",
            0x1002,
            "https://www.amd.com/ko/support/download/drivers.html",
        ),
    ] {
        let data = platform(name, vendor, Row::default());
        let drivers = from_inventory(&data);
        let driver = &drivers[0];
        assert!(driver.request.is_none());
        assert_eq!(driver.links.len(), 2);
        assert!(!driver.links[0].manual);
        assert_eq!(driver.links[0].url(), url(name));
        assert!(driver.links[1].manual);
        assert_eq!(driver.links[1].url(), search);
    }
}

#[test]
fn arc_keeps_both_official_choices_without_automatic_lookup() {
    for sku in ["A310", "A380", "A580", "A750", "A770", "B570", "B580"] {
        for os in [
            workstation("10", 19045),
            workstation("11", 22000),
            workstation("11", 26200),
        ] {
            let data = platform(&format!("Intel(R) Arc(TM) {sku} Graphics"), 0x8086, os);
            let drivers = from_inventory(&data);
            assert_eq!(drivers.len(), 1);
            assert!(drivers[0].request.is_none());
            assert_eq!(drivers[0].links.len(), 2);
            assert!(drivers[0].links[1].manual);
            assert!(drivers[0].links[0].url().contains("/785597/"));
        }
    }
}

#[test]
fn conflicting_or_incomplete_devices_and_windows_always_require_confirmation() {
    let name = "NVIDIA GeForce RTX 3060";
    let good = workstation("11", 26100);
    let base = platform(name, 0x10de, good.clone());
    for row in [
        Row::default(),
        workstation("11", 19045),
        workstation("10", 26100),
        workstation("11", 99999),
        workstation("10", 19040),
        workstation("10", 18000),
        good.clone().with("Version", "10.0.22631"),
        good.clone().with("ProductType", 3),
        good.clone().with("OSArchitecture", "32-bit"),
        good.clone().with("NativeX64", 0),
    ] {
        assert!(
            from_inventory(&platform(name, 0x10de, row))[0]
                .request
                .is_none()
        );
    }
    for feed in [Feed::OperatingSystem, Feed::Video, Feed::Dxgi] {
        let mut inv = base.clone();
        for reading in [
            Reading::failed("실패"),
            Reading {
                rows: base.get(feed).rows.clone(),
                issue: Some("일부 실패"),
            },
            Reading {
                rows: vec![base.get(feed).single().unwrap().clone(); 2],
                issue: None,
            },
        ] {
            inv.set(feed, reading);
            assert!(from_inventory(&inv).iter().all(|g| g.request.is_none()));
        }
    }
    for model in [
        "NVIDIA GeForce RTX 3060 Ti SUPER",
        "NVIDIA GeForce RTX 3060 Laptop GPU (unverified)",
        "NVIDIA GeForce RTX 4090 SUPER",
        "NVIDIA GeForce RTX 3060 12GB",
        "NVIDIA RTX 4000 Ada",
        "GTX 1080 Ti SUPER",
        "Intel Arc A770M Graphics",
        "Intel Arc A770 Graphics Pro",
        "Intel Arc Pro A60",
        "Intel Arc Graphics",
        "Intel Arc A999 Graphics",
        "AMD Radeon RX 7800 XT",
        "",
    ] {
        assert!(
            from_inventory(&platform(model, 0x10de, good.clone()))[0]
                .request
                .is_none()
        );
    }
    assert!(
        from_inventory(&platform(name, 0x8086, good))[0]
            .request
            .is_none()
    );
    let mut inv = base.clone();
    inv.set(
        Feed::Video,
        Reading::one(Row::default().with("Name", "NVIDIA GeForce RTX 3060 Ti")),
    );
    assert!(from_inventory(&inv).iter().all(|g| g.request.is_none()));
    inv = base.clone();
    inv.set(
        Feed::Dxgi,
        Reading::one(
            base.get(Feed::Dxgi)
                .single()
                .unwrap()
                .clone()
                .with("Integrated", 1),
        ),
    );
    assert!(from_inventory(&inv)[0].request.is_none());
    let mut inv = Inventory::default();
    inv.set(
        Feed::OperatingSystem,
        base.get(Feed::OperatingSystem).clone(),
    );
    let fallback = from_inventory(&inv);
    assert_eq!(fallback.len(), 1);
    assert!(fallback[0].request.is_none());
    assert_eq!(fallback[0].links.len(), 3);
    assert!(fallback[0].windows.is_some());
}

#[test]
fn hybrid_driver_guides_prioritize_geforce_without_discarding_integrated_gpus() {
    for (name, vendor, shortcut) in [
        ("AMD Radeon(TM) Graphics", 0x1002, "AMD"),
        ("Intel(R) UHD Graphics", 0x8086, "Intel"),
    ] {
        for (win, build, id) in [("10", 19045, 57), ("11", 26100, 135)] {
            let gpu = "NVIDIA GeForce RTX 5080 Laptop GPU";
            let os = workstation(win, build).with("PCSystemType", 2);
            let mut inv = platform(gpu, 0x10de, os.clone());
            let igpu = Row::default().with("Name", name);
            for feed in [Feed::Video, Feed::Dxgi] {
                let mut reading = inv.get(feed).clone();
                reading.rows.insert(
                    0,
                    igpu.clone()
                        .with("VendorId", vendor)
                        .with("Flags", 0)
                        .with("Integrated", 1),
                );
                inv.set(feed, reading);
            }
            let rows = from_inventory(&inv);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].model.as_deref(), Some(gpu));
            let query = rows[0].request.unwrap();
            assert_eq!((query.psid, query.pfid, query.os.id()), (133, 1074, id));
            assert_eq!(rows[0].target.as_ref().unwrap().os.id(), id);
            assert_eq!(rows[1].model.as_deref(), Some(name));
            assert!(rows[1].target.is_none());
            assert!(rows[1].links.iter().all(|link| link.vendor == shortcut));
            let alone = from_inventory(&platform(name, vendor, os));
            assert!(alone[0].target.is_none() && alone[0].request.is_none());
            assert!(
                alone[0]
                    .links
                    .iter()
                    .any(|l| l.manual && l.vendor == shortcut)
            );

            // Incomplete inventory can still order manual links, never look up IDs.
            inv.set(Feed::Video, Reading::failed("WMI unavailable"));
            let manual = from_inventory(&inv);
            assert_eq!(manual[0].model.as_deref(), Some(gpu));
            assert!(
                manual
                    .iter()
                    .all(|g| g.target.is_none() && g.request.is_none())
            );
        }
    }
}

#[test]
fn device_aliases_agree_only_on_the_same_form_factor_and_complete_model() {
    let name = "NVIDIA GeForce RTX 5070 Ti Laptop GPU";
    let mut inv = platform(name, 0x10de, workstation("11", 26100));
    let alias = "GeForce RTX5070Ti with Max-Q Design";
    inv.set(
        Feed::Video,
        Reading::one(Row::default().with("Name", alias)),
    );
    let guides = from_inventory(&inv);
    assert_eq!(guides.len(), 1);
    assert_eq!(guides[0].request.unwrap().pfid, 1075);
    assert!(guides[0].target.is_some());
    assert!(
        serde_json::to_value(&guides[0])
            .unwrap()
            .get("target")
            .is_none()
    );

    for conflicting in [
        "RTX 5070 Laptop GPU",
        "RTX 5070 Ti",
        "RTX 5070 Ti SUPER Laptop GPU",
    ] {
        inv.set(
            Feed::Video,
            Reading::one(Row::default().with("Name", conflicting)),
        );
        assert!(from_inventory(&inv).iter().all(|g| g.target.is_none()));
    }
    let mut duplicate = platform(name, 0x10de, workstation("11", 22631));
    for feed in [Feed::Dxgi, Feed::Video] {
        let mut two = duplicate.get(feed).clone();
        two.rows.push(two.rows[0].clone());
        duplicate.set(feed, two);
    }
    let guides = from_inventory(&duplicate);
    assert_eq!(guides.len(), 2);
    assert!(guides.iter().all(|g| g.target.is_none()));
}

#[test]
fn hybrid_priority_prefers_a_confirmed_geforce_over_manual_only_devices() {
    let card = "NVIDIA GeForce RTX 4070 Ti SUPER";
    let other = "NVIDIA RTX A4000";
    for (integrated, vendor) in [
        ("AMD Radeon(TM) Graphics", 0x1002),
        ("Intel UHD Graphics", 0x8086),
    ] {
        let mut inv = platform(card, 0x10de, workstation("11", 26100));
        let adapter = |name, vendor, integrated| {
            Row::default()
                .with("Name", name)
                .with("VendorId", vendor)
                .with("Flags", 0)
                .with("Integrated", integrated)
        };
        let igpu = adapter(integrated, vendor, 1);
        let manual = adapter(other, 0x10de, 0);
        let mut dxgi = inv.get(Feed::Dxgi).clone();
        dxgi.rows.splice(0..0, [igpu.clone(), manual.clone()]);
        inv.set(Feed::Dxgi, dxgi);
        let mut video = inv.get(Feed::Video).clone();
        video.rows.extend([manual, igpu]); // WMI order differs from DXGI.
        inv.set(Feed::Video, video);

        let rows = from_inventory(&inv);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].model.as_deref(), Some(card));
        assert_eq!(rows[0].request.unwrap().pfid, 1040);
        assert_eq!(rows[1].model.as_deref(), Some(other));
        assert_eq!(rows[2].model.as_deref(), Some(integrated));
        assert!(
            rows[1..]
                .iter()
                .all(|row| row.target.is_none() && row.request.is_none())
        );
        assert_eq!(
            inv.get(Feed::Dxgi).rows[0].text("Name").as_deref(),
            Some(integrated)
        );
    }
}

#[test]
fn compact_notebook_labels_keep_the_manual_family_and_match_across_sources() {
    for (dxgi, wmi, series, product) in [
        (
            "RTX5080(Max-Q)",
            "NVIDIA GeForce RTX 5080 Laptop GPU",
            133,
            1074,
        ),
        (
            "GeForce RTX 5070 Ti Max-Q Laptop GPU",
            "RTX5070Ti Laptop GPU",
            133,
            1075,
        ),
        (
            "RTX 4060 (Max − Q Design)",
            "RTX 4060 Laptop GPU",
            129,
            1007,
        ),
    ] {
        let mut inv = platform(
            dxgi,
            0x10de,
            workstation("10", 19045).with("PCSystemType", 2),
        );
        inv.set(Feed::Video, Reading::one(Row::default().with("Name", wmi)));
        let rows = from_inventory(&inv);
        assert_eq!(rows.len(), 1, "{dxgi}");
        let mapped = rows[0].request.unwrap();
        assert_eq!(
            (mapped.psid, mapped.pfid, mapped.os.id()),
            (series, product, 57)
        );
        inv.set(Feed::OperatingSystem, Reading::failed("unknown"));
        let manual = from_inventory(&inv);
        assert_eq!(manual.len(), 1);
        assert!(manual[0].family.as_ref().unwrap().contains("(Notebooks)"));
        assert!(manual[0].target.is_none() && manual[0].links[0].manual);
    }
}

#[test]
fn a_dynamic_target_needs_confirmed_windows_hardware_but_not_a_snapshot_entry() {
    let model = "NVIDIA GeForce RTX 5070 SUPER";
    let good = workstation("11", 26100);
    let new_sku = &from_inventory(&platform(model, 0x10de, good.clone()))[0];
    assert!(new_sku.request.is_none() && new_sku.selection.is_none());
    assert_eq!(
        new_sku.target.as_ref().unwrap().series,
        "GeForce RTX 50 Series"
    );
    assert!(new_sku.links[0].manual);
    for inv in [
        platform(model, 0x10de, workstation("10", 26100)),
        platform(model, 0x10de, workstation("10", 19045).with("NativeX64", 0)),
        platform(model, 0x10de, good.clone().with("OSArchitecture", "32-bit")),
        platform(model, 0x10de, good.clone().with("ProductType", 3)),
        platform(model, 0x8086, good.clone()),
        platform("RTX 5070 Titanium", 0x10de, good.clone()),
        platform("RTX 9999", 0x10de, good),
    ] {
        let rows = from_inventory(&inv);
        assert!(rows[0].target.is_none());
        assert!(
            rows[0]
                .links
                .iter()
                .all(|link| link.manual && link.vendor == "NVIDIA")
        );
    }
}
