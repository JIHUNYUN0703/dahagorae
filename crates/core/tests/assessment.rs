mod common;
use common::*;
use dahagorae_core::{
    assessment::IssueCode::{self, *},
    hardware::{Feed::*, Inventory, Reading, Report, Row},
    quality::Level::*,
    shipping::Card,
};

fn codes(i: &Inventory) -> Vec<IssueCode> {
    Report::build(i)
        .assessment
        .components
        .into_iter()
        .map(|f| f.code)
        .collect()
}

fn installed(gib: u64) -> Reading {
    Reading::one(Row::default().with("Bytes", gib << 30))
}

#[test]
fn documentation_uses_the_real_export_and_shared_assessment() {
    let report = sample_report();
    let card = Card::at(&report, SAMPLE_MEMO, SAMPLE_TIME).unwrap();
    assert_eq!(card.version, concat!(env!("CARGO_PKG_VERSION"), " HF4"));
    assert_eq!(card.assessment, report.assessment);
    let sample: serde_json::Value = serde_json::from_str(include_str!(
        "../../../verification/shipping-card-sample.json"
    ))
    .unwrap();
    assert_eq!(serde_json::to_value(&card).unwrap(), sample);
    assert_eq!(
        card.text().replace("\r\n", "\n"),
        include_str!("../../../verification/shipping-card-sample.txt")
            .replace("\r\n", "\n")
            .trim_end()
    );
    assert!(card.text().contains("5600 MHz (WMI)"));
    assert!(card.text().contains("1000.2 GB · 931.51 GiB · SSD"));
    assert!(!card.text().contains("NVMe"));
}

#[test]
fn external_review() {
    for (scenario, good, level, needed) in [
        ("normal", 7, Good, "부품 정보 확인  특이사항 없음"),
        (
            "ram64",
            7,
            Warning,
            "설치 RAM 64 GiB / 모듈 합계 32 GiB — 용량 정보 불일치",
        ),
        ("unknown_gpu", 7, Unknown, "GPU 모델명 미확인"),
        ("three", 6, Review, "구성 및 채널 모드를 확인하세요"),
        ("refresh60", 6, Review, "모니터 주사율"),
    ] {
        let mut i = desktop();
        match scenario {
            "ram64" => i.set(Installed, installed(64)),
            "unknown_gpu" => i.set(Dxgi, Reading::one(Row::default())),
            "three" => {
                i.set(Modules, modules(3));
                i.set(Installed, installed(48));
            }
            "refresh60" => i.set(Displays, display(60)),
            _ => {}
        }
        let r = Report::build(&i);
        let card = Card::at(&r, "", "20261221_090102").unwrap();
        let text = card.text();
        println!("===== {scenario} =====\n{text}");
        assert_eq!(r.checks.len(), 7);
        assert_eq!(r.checks.iter().filter(|c| c.level == Good).count(), good);
        assert_eq!(r.assessment.level, level);
        assert_eq!(r.assessment, card.assessment);
        assert_eq!(text.matches(needed).count(), 1);
        assert_eq!(text.contains("출고 전 확인 필요"), level != Good);
        assert!(text.contains("감지 일시  2026-12-21 09:01:02"));
        assert!(
            text.lines()
                .any(|line| line.ends_with(" · 다하고래 v0.3.1 HF4"))
        );
        if scenario == "ram64" {
            assert_eq!(codes(&i), [RamCapacityMismatch]);
            assert_eq!(r.assessment.component_summary, "경고 1건");
        }
    }
}

#[test]
fn shareable_settings_explain_each_alert_without_provider_names_or_paths() {
    let mut i = desktop();
    let mut modules = modules(2);
    for row in &mut modules.rows {
        row.set("ConfiguredClockSpeed", 4800);
    }
    i.set(Modules, modules);
    let mut devices = Reading::one(
        Row::default()
            .with("Name", "공유 금지 장치")
            .with("ConfigManagerErrorCode", 43),
    );
    devices
        .rows
        .push(Row::default().with("ConfigManagerErrorCode", 28));
    devices.rows.push(Row::default());
    i.set(Devices, devices);
    i.set(Displays, display(60));
    i.set(
        Layout,
        Reading::one(
            Row::default()
                .with("PartitionStyle", 0)
                .with("Number", 942)
                .with("LargestFreeExtent", 12_000_000_000u64),
        ),
    );
    i.set(
        Space,
        Reading::one(Row::default().with("Size", 100).with("FreeSpace", 12)),
    );
    let r = Report::build(&i);
    assert!(r.checks[2].detail.contains("공유 금지 장치"));
    assert_eq!(r.assessment.level, Warning);
    assert_eq!(r.assessment.attention.len(), 5);
    let card = Card::create(&r, "").unwrap();
    assert_eq!(card.assessment, r.assessment);
    let text = card.text();
    for evidence in [
        "DDR5 4800 MHz",
        "장치 오류 (코드 43)",
        "드라이버 미설치 (코드 28)",
        "일부 정보 미확인",
        "현재 60 Hz / 최대 144 Hz",
        "RAW 미초기화",
        "연속 미할당 공간 10 GB 이상",
        "남은 공간 20% 미만",
    ] {
        assert_eq!(text.matches(evidence).count(), 1, "{evidence}");
    }
    for secret in ["공유 금지 장치", "디스크 942", "C:", "Win32_", "ROOT\\"] {
        assert!(!serde_json::to_string(&card).unwrap().contains(secret));
        assert!(!text.contains(secret));
    }
}

#[test]
fn incomplete_or_unreadable_modules_cannot_prove_a_mismatch() {
    let mut i = desktop();
    i.set(Installed, installed(64));
    let mut partial = modules(1);
    partial.issue = Some("시간 초과");
    let mut missing = modules(2);
    missing.rows[1].set("Capacity", 0);
    let mut overflow = modules(2);
    overflow.rows[0].set("Capacity", u64::MAX - 1);
    for (reading, code) in [
        (Reading::failed("실패"), RamModulesUnavailable),
        (partial, RamModulesPartial),
        (missing, RamModulesPartial),
        (overflow, RamModulesPartial),
    ] {
        i.set(Modules, reading);
        let r = Report::build(&i);
        assert_eq!(codes(&i), [code]);
        assert_eq!(r.assessment.level, Unknown);
        let text = Card::create(&r, "").unwrap().text();
        assert!(text.contains("합계 미확인"));
        assert!(!text.contains("용량 정보 불일치"));
    }
}

#[test]
fn module_checks_compare_capacity_and_speed_but_do_not_certify_channel_modes() {
    for (n, level) in [(1, Review), (2, Good), (3, Review), (4, Good)] {
        let mut i = desktop();
        i.set(Modules, modules(n));
        i.set(Installed, installed(16 * n as u64));
        let r = Report::build(&i);
        assert_eq!(r.checks[1].title, "메모리 모듈 구성");
        assert_eq!(r.checks[1].level, level);
        assert_eq!(r.assessment.level, level);
        assert!(!r.checks[1].detail.contains("듀얼"));
        assert_eq!(
            r.checks[1].detail.contains("모듈 구성 일치"),
            n == 2 || n == 4
        );
        if n == 3 {
            assert!(r.checks[1].detail.contains("용량·설정 속도 일치"));
        }
        assert_eq!(r.checks[1].detail.contains("채널 모드"), n == 3);
    }
    for (field, value, level) in [
        ("ConfiguredClockSpeed", 6000, Review),
        ("Capacity", 8u64 << 30, Review),
        ("ConfiguredClockSpeed", 0, Unknown),
        ("Capacity", 0, Unknown),
    ] {
        let mut i = desktop();
        let mut m = modules(2);
        m.rows[0].set(field, value);
        i.set(Modules, m);
        let r = Report::build(&i);
        assert_eq!(r.checks[1].level, level);
        assert_eq!(r.checks[1].detail.contains("불일치"), level == Review);
    }
}

#[test]
fn partial_modules_retain_verified_differences_in_the_shared_diagnosis() {
    for (capacity, speed, known, missing) in [
        (32u64 << 30, 0, "용량 불일치", "일부 설정 속도 미확인"),
        (0, 6000, "설정 속도 불일치", "일부 용량 미확인"),
    ] {
        let mut i = desktop();
        i.set(Installed, installed(48));
        let mut memory = modules(2);
        memory.rows[1].set("Capacity", capacity);
        memory.rows[1].set("ConfiguredClockSpeed", speed);
        i.set(Modules, memory);
        let report = Report::build(&i);
        let check = &report.checks[1];
        assert_eq!(check.level, Unknown);
        assert!(check.detail.contains(known) && check.detail.contains(missing));
        let text = Card::create(&report, "").unwrap().text();
        assert!(text.contains(known) && text.contains(missing));
        assert!(!text.contains("용량 정보 불일치"));
    }
}

#[test]
fn aliases_consume_one_native_adapter_and_never_hide_an_unknown_second_gpu() {
    for (vendor, model, alias) in [
        (0x1002, "AMD Radeon RX 9070 XT", "RX 9070 XT"),
        (0x10de, "NVIDIA GeForce RTX 3060", "GeForce RTX 3060"),
    ] {
        let mut i = desktop();
        let dx = Reading::one(
            Row::default()
                .with("Name", model)
                .with("VendorId", vendor)
                .with("Flags", 0)
                .with("DedicatedVideoMemory", 12u64 << 30),
        );
        let wmi = Reading::one(Row::default().with("Name", alias));
        i.set(Dxgi, dx.clone());
        i.set(Video, wmi.clone());
        assert!(codes(&i).is_empty(), "{model}");
        for (feed, mut data) in [(Video, wmi.clone()), (Dxgi, dx.clone())] {
            i.set(Dxgi, dx.clone());
            i.set(Video, wmi.clone());
            data.rows.push(Row::default());
            i.set(feed, data);
            let report = Report::build(&i);
            assert_eq!(codes(&i), [GpuModel], "{model} {feed:?}");
            assert_eq!(report.assessment.level, Unknown);
            let card = Card::create(&report, "").unwrap();
            assert!(card.text().contains("GPU 2 모델명 미확인"));
            assert!(card.text().contains("출고 전 확인 필요"));
        }
    }
}

#[test]
fn a_shared_driver_sku_does_not_imply_matching_memory_labels() {
    let mut i = desktop();
    i.set(
        Dxgi,
        Reading::one(
            Row::default()
                .with("Name", "NVIDIA GeForce GTX 1060 6GB")
                .with("VendorId", 0x10de)
                .with("Flags", 0)
                .with("DedicatedVideoMemory", 6u64 << 30),
        ),
    );
    for name in ["GTX 1060", "GeForce GTX 1060 6 GB"] {
        i.set(Video, Reading::one(Row::default().with("Name", name)));
        assert!(codes(&i).is_empty());
    }
    i.set(
        Video,
        Reading::one(Row::default().with("Name", "GTX 1060 3GB")),
    );
    assert_eq!(codes(&i), [GpuMemoryLabelMismatch]);
    let report = Report::build(&i);
    let text = Card::create(&report, "").unwrap().text();
    assert_eq!(report.assessment.level, Warning);
    assert!(text.contains("DXGI 6 GB / WMI 3 GB"));
    assert!(!text.contains("GPU 2"));
}

#[test]
fn mixed_gtx_1060_memory_labels_are_independent_of_both_feed_orders() {
    use dahagorae_core::{drivers::from_inventory, hardware::PartKind};

    let mut i = desktop();
    i.set(
        OperatingSystem,
        Reading::one(
            Row::default()
                .with("Caption", "Microsoft Windows 11 Pro")
                .with("Version", "10.0.26100")
                .with("BuildNumber", 26100)
                .with("ProductType", 1)
                .with("NativeX64", 1)
                .with("OSArchitecture", "64비트"),
        ),
    );
    let labels = ["GTX 1060", "GTX 1060 6GB", "GTX 1060 3GB"];
    let mut failures = Vec::new();
    let mut cases = 0;
    for sizes in [[6u64, 3], [3, 6]] {
        let rows = sizes.map(|gb| {
            Row::default()
                .with("Name", format!("NVIDIA GeForce GTX 1060 {gb}GB"))
                .with("VendorId", 0x10de)
                .with("Flags", 0)
                .with("Integrated", 0)
                .with("DedicatedVideoMemory", gb << 30)
        });
        i.set(
            Dxgi,
            Reading {
                rows: rows.into(),
                issue: None,
            },
        );
        for a in labels {
            for b in labels.into_iter().filter(|&b| b != a) {
                cases += 1;
                let rows = [a, b].map(|name| Row::default().with("Name", name));
                i.set(
                    Video,
                    Reading {
                        rows: rows.into(),
                        issue: None,
                    },
                );
                let r = Report::build(&i);
                let card = Card::at(&r, "", SAMPLE_TIME).unwrap();
                assert_eq!(
                    r.parts.iter().filter(|p| p.kind == PartKind::Gpu).count(),
                    2
                );
                let gpu = card
                    .lines
                    .iter()
                    .filter(|p| p.kind == PartKind::Gpu)
                    .collect::<Vec<_>>();
                assert_eq!(gpu.len(), 2);
                for (line, gb) in gpu.iter().zip(sizes) {
                    assert_eq!(line.value, format!("NVIDIA GeForce GTX 1060 {gb}GB"));
                    assert!(line.detail.as_ref().unwrap().contains(&format!("{gb} GiB")));
                }
                assert_eq!(card.assessment, r.assessment);
                let guides = from_inventory(&i);
                assert_eq!(guides.len(), 2);
                assert!(
                    guides
                        .iter()
                        .all(|g| g.target.is_none() && g.request.is_none())
                );
                if r.assessment.level != Good
                    || !r.assessment.components.is_empty()
                    || r.assessment.verdict != "점검 범위 내 특이사항 없음"
                    || card.text().contains("불일치")
                {
                    failures.push((sizes, [a, b], r.assessment.level, r.assessment.components));
                }
            }
        }
    }
    assert_eq!(cases, 12);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn unnamed_native_gpu_uses_remaining_model_without_guessing_dedicated_memory() {
    let mut i = desktop();
    let mut dx = i.get(Dxgi).clone();
    let primary = dx.rows[0].clone();
    dx.rows
        .push(Row::default().with("DedicatedVideoMemory", 8u64 << 30));
    i.set(Dxgi, dx);
    let mut secondary = Reading::one(Row::default().with("Name", "Intel UHD Graphics"));
    secondary.rows.push(primary);
    i.set(Video, secondary);
    assert_eq!(codes(&i), [GpuSharedMemory]);
    let text = Card::create(&Report::build(&i), "").unwrap().text();
    assert!(text.contains("GPU 2  Intel UHD Graphics"));
    assert!(!text.contains("8 GiB"));
    assert!(!text.contains("GPU 3"));
    i.set(
        Dxgi,
        Reading::one(Row::default().with("Name", "Microsoft Basic Display Adapter")),
    );
    i.set(
        Video,
        Reading::one(Row::default().with("Name", "Microsoft 기본 디스플레이 어댑터")),
    );
    assert_eq!(codes(&i), [GpuBasicAdapter]);
}

#[test]
fn identifiers_with_korean_particles_are_filtered_from_memo_and_hardware() {
    let mut inventory = desktop();
    for sensitive in [
        "주소AA:BB:CC:DD:EE:FF입니다",
        "DESKTOP-123ABCD에서 작업",
        "전화010-1234-5678입니다",
        r"연결된PCI\VEN_1234",
        r"%APPDATA%\Documents",
        r"%TEMP%\압축",
        "주소aabb.ccdd.eeff가",
        "시스템abcdef123456에서",
    ] {
        inventory.set(
            Board,
            Reading::one(Row::default().with("Product", sensitive)),
        );
        let r = Report::build(&inventory);
        assert!(Card::create(&r, sensitive).is_err(), "{sensitive}");
        assert_eq!(codes(&inventory), [BoardModel]);
        assert!(!Card::create(&r, "").unwrap().text().contains(sensitive));
    }
    assert!(Card::create(&Report::build(&desktop()), "램 DDR5 5600 MHz로 설정").is_ok());
}

#[test]
fn gpu_failure_model_basic_adapter_and_vram_are_distinct() {
    let mut i = desktop();
    i.set(Video, Reading::failed("WMI 실패"));
    assert!(codes(&i).is_empty());
    for (read, code) in [
        (Reading::failed("DXGI 실패"), GpuUnavailable),
        (Reading::one(Row::default()), GpuModel),
        (
            Reading::one(Row::default().with("Name", "Microsoft Basic Display Adapter")),
            GpuBasicAdapter,
        ),
        (
            Reading::one(Row::default().with("Name", "Microsoft 기본 디스플레이 어댑터")),
            GpuBasicAdapter,
        ),
        (
            Reading::one(
                Row::default()
                    .with("Name", "NVIDIA RTX 3060")
                    .with("Integrated", 0),
            ),
            GpuMemory,
        ),
    ] {
        i.set(Dxgi, read);
        assert_eq!(codes(&i), [code]);
        assert_eq!(Report::build(&i).assessment.level, Unknown);
    }
}

#[test]
fn mixed_adapters_keep_the_specific_unknown_device_and_exclude_shared_memory() {
    let mut i = desktop();
    let mut dx = i.get(Dxgi).clone();
    dx.rows.insert(
        0,
        Row::default()
            .with("Name", "Intel UHD Graphics")
            .with("Integrated", 1)
            .with("SharedSystemMemory", 8u64 << 30),
    );
    i.set(Dxgi, dx.clone());
    assert!(codes(&i).is_empty());
    let text = Card::create(&Report::build(&i), "").unwrap().text();
    assert!(text.contains("공유 메모리 제외"));
    assert!(!text.contains("8 GiB"));
    dx.rows[1].set("DedicatedVideoMemory", 0);
    i.set(Dxgi, dx.clone());
    assert_eq!(codes(&i), [GpuMemory]);
    assert_eq!(Report::build(&i).assessment.components[0].target, "GPU 2");
    dx.rows[0].set("Name", "N/A");
    i.set(Dxgi, dx);
    assert_eq!(codes(&i), [GpuModel, GpuMemory]);
    i.set(Dxgi, Reading::failed("오류"));
    i.set(
        Video,
        Reading::one(Row::default().with("Name", "AMD Radeon(TM) Graphics")),
    );
    assert_eq!(codes(&i), [GpuSharedMemory]);
    assert_eq!(Report::build(&i).assessment.level, Info);
}

#[test]
fn close_capacity_values_keep_their_exact_evidence() {
    let mut i = desktop();
    i.set(
        Installed,
        Reading::one(Row::default().with("Bytes", (32u64 << 30) + 1024)),
    );
    let text = Card::create(&Report::build(&i), "").unwrap().text();
    assert!(text.contains("34359739392 B / 모듈 합계 34359738368 B"));
}

#[test]
fn one_device_reported_twice_is_one_finding_and_partial_enumeration_survives() {
    let mut i = desktop();
    let blank = Row::default().with("Name", "Microsoft Basic Display Adapter");
    i.set(Dxgi, Reading::one(blank.clone()));
    i.set(Video, Reading::one(blank));
    assert_eq!(codes(&i), [GpuBasicAdapter]);
    let mut partial = desktop().get(Dxgi).clone();
    partial.issue = Some("열거 중단");
    i.set(Dxgi, partial);
    i.set(Video, Reading::failed("시간 초과"));
    assert_eq!(codes(&i), [GpuPartial]);
    i.set(
        Video,
        Reading::one(Row::default().with("Name", "NVIDIA GeForce RTX 4070 Ti SUPER")),
    );
    assert!(codes(&i).is_empty());
    i.set(
        Video,
        Reading {
            rows: vec![
                Row::default().with("Name", "NVIDIA GeForce RTX 4070 Ti SUPER"),
                Row::default(),
            ],
            issue: None,
        },
    );
    assert_eq!(codes(&i), [GpuModel]);
}

#[test]
fn missing_hardware_is_not_masked_by_seven_passing_settings_or_raw_errors() {
    let mut i = desktop();
    for feed in [Cpu, Board, Bios, Storage, Drives] {
        i.set(
            feed,
            Reading::failed(r"오류 C:\Private\상세정보 00:11:22:33:44:55"),
        );
    }
    let r = Report::build(&i);
    assert_eq!(
        codes(&i),
        [CpuDetails, DiskDetails, BoardModel, BiosVersion]
    );
    assert_eq!(r.assessment.component_summary, "미확인 4건");
    assert_eq!(r.assessment.level, Unknown);
    assert!(r.checks.iter().all(|c| c.level == Good));
    let card = Card::at(&r, "", r"C:\Private").unwrap();
    assert_eq!(card.detected_at, "미확인");
    let json = serde_json::to_string(&card).unwrap();
    for f in &r.assessment.components {
        assert!(card.text().contains(&f.message));
        assert!(!f.advice.is_empty());
    }
    for sensitive in ["Private", "상세정보", "00:11", "실패 원문"] {
        assert!(!json.contains(sensitive));
        assert!(!card.text().contains(sensitive));
    }
}

#[test]
fn recovered_alternate_sources_and_secure_boot_info_are_not_warnings() {
    let mut i = desktop();
    i.set(Installed, Reading::failed("설치량 조회 실패"));
    i.set(Video, Reading::failed("WMI 실패"));
    for (feed, row) in [
        (
            Cpu,
            Row::default()
                .with("ProcessorNameString", "CPU A")
                .with("ActiveCores", 6)
                .with("ActiveThreads", 12),
        ),
        (Board, Row::default().with("BaseBoardProduct", "B650")),
        (Bios, Row::default().with("BIOSVersion", "FA")),
    ] {
        i.set(
            feed,
            Reading {
                rows: vec![row],
                issue: Some("WMI 실패"),
            },
        );
    }
    let r = Report::build(&i);
    assert!(!r.issues.is_empty());
    assert_eq!(r.assessment.level, Good);
    assert!(r.assessment.components.is_empty());
    assert!(
        Card::create(&r, "")
            .unwrap()
            .text()
            .contains("32 GiB (모듈 합계)")
    );
    i.set(
        SecureBoot,
        Reading::one(Row::default().with("UEFISecureBootEnabled", 0)),
    );
    assert_eq!(Report::build(&i).assessment.level, Info);
    i.set(Displays, display(60));
    assert_eq!(Report::build(&i).assessment.level, Review);
    i.set(Bios, Reading::failed("미확인"));
    assert_eq!(Report::build(&i).assessment.level, Unknown);
    i.set(Installed, installed(64));
    assert_eq!(Report::build(&i).assessment.level, Warning);
}

#[test]
fn dual_identical_gpus_match_aliases_by_occurrence_without_fabricating_extra_cards() {
    for (vendor, dxgi_name, wmi_name) in [
        (0x10de, "NVIDIA GeForce RTX 3060", "GeForce RTX 3060"),
        (0x1002, "AMD Radeon RX 9070 XT", "Radeon RX 9070 XT"),
    ] {
        let mut i = desktop();
        let dx = Row::default()
            .with("Name", dxgi_name)
            .with("VendorId", vendor)
            .with("Flags", 0)
            .with("Integrated", 0)
            .with("DedicatedVideoMemory", 12u64 << 30);
        let wmi = Row::default().with("Name", wmi_name);
        i.set(
            Dxgi,
            Reading {
                rows: vec![dx.clone(); 2],
                issue: None,
            },
        );
        i.set(
            Video,
            Reading {
                rows: vec![wmi.clone(); 2],
                issue: None,
            },
        );
        let r = Report::build(&i);
        let gpus = r
            .parts
            .iter()
            .filter(|p| p.kind == dahagorae_core::hardware::PartKind::Gpu)
            .count();
        assert_eq!(gpus, 2, "{dxgi_name} / {wmi_name}");
        assert_eq!(r.assessment.level, Good, "{dxgi_name}");
        assert!(codes(&i).is_empty(), "{dxgi_name}");
        let guides = dahagorae_core::drivers::from_inventory(&i);
        assert_eq!(guides.len(), 2);
        assert!(guides.iter().all(|g| g.target.is_none()));

        // Extra WMI GPU must not collapse into a single DXGI adapter.
        i.set(Dxgi, Reading::one(dx.clone()));
        let uneven = Report::build(&i);
        assert_eq!(
            uneven
                .parts
                .iter()
                .filter(|p| p.kind == dahagorae_core::hardware::PartKind::Gpu)
                .count(),
            2
        );
        assert_eq!(codes(&i), [GpuMemory]);

        // Two DXGI cards with one WMI alias row must keep both DXGI cards.
        i.set(
            Dxgi,
            Reading {
                rows: vec![dx.clone(); 2],
                issue: None,
            },
        );
        i.set(Video, Reading::one(wmi));
        let two_dxgi = Report::build(&i);
        assert_eq!(
            two_dxgi
                .parts
                .iter()
                .filter(|p| p.kind == dahagorae_core::hardware::PartKind::Gpu)
                .count(),
            2
        );
        assert_eq!(two_dxgi.assessment.level, Good);
    }

    // Mismatched vendor IDs must never alias-merge across vendors.
    let mut wrong_vendor = desktop();
    wrong_vendor.set(
        Dxgi,
        Reading::one(
            Row::default()
                .with("Name", "NVIDIA GeForce RTX 3060")
                .with("VendorId", 0x8086)
                .with("Flags", 0)
                .with("Integrated", 0)
                .with("DedicatedVideoMemory", 12u64 << 30),
        ),
    );
    wrong_vendor.set(
        Video,
        Reading::one(Row::default().with("Name", "GeForce RTX 3060")),
    );
    assert_eq!(
        Report::build(&wrong_vendor)
            .parts
            .iter()
            .filter(|p| p.kind == dahagorae_core::hardware::PartKind::Gpu)
            .count(),
        2
    );

    // Swapped memory-labeled dual GTX 1060 cards must pair by matching memory label.
    let mut i = desktop();
    i.set(
        Dxgi,
        Reading {
            rows: vec![
                Row::default()
                    .with("Name", "NVIDIA GeForce GTX 1060 6GB")
                    .with("VendorId", 0x10de)
                    .with("Flags", 0)
                    .with("Integrated", 0)
                    .with("DedicatedVideoMemory", 6u64 << 30),
                Row::default()
                    .with("Name", "NVIDIA GeForce GTX 1060 3GB")
                    .with("VendorId", 0x10de)
                    .with("Flags", 0)
                    .with("Integrated", 0)
                    .with("DedicatedVideoMemory", 3u64 << 30),
            ],
            issue: None,
        },
    );
    i.set(
        Video,
        Reading {
            rows: vec![
                Row::default().with("Name", "GTX 1060 3GB"),
                Row::default().with("Name", "GTX 1060 6GB"),
            ],
            issue: None,
        },
    );
    let r = Report::build(&i);
    assert_eq!(
        r.parts
            .iter()
            .filter(|p| p.kind == dahagorae_core::hardware::PartKind::Gpu)
            .count(),
        2
    );
    assert_eq!(r.assessment.level, Good);
    assert!(codes(&i).is_empty());
}

#[test]
fn gpu_trademark_symbols_do_not_duplicate_identical_adapters() {
    let mut i = desktop();
    i.set(
        Dxgi,
        Reading::one(
            Row::default()
                .with("Name", "Intel(R) Arc(TM) A770 Graphics")
                .with("VendorId", 0x8086)
                .with("Flags", 0)
                .with("Integrated", 0)
                .with("DedicatedVideoMemory", 16u64 << 30),
        ),
    );
    i.set(
        Video,
        Reading::one(Row::default().with("Name", "Intel Arc A770 Graphics")),
    );
    let r = Report::build(&i);
    assert_eq!(
        r.parts
            .iter()
            .filter(|p| p.kind == dahagorae_core::hardware::PartKind::Gpu)
            .count(),
        1
    );
    assert_eq!(r.assessment.level, Good);
    assert!(codes(&i).is_empty());
}

#[test]
fn disk_provider_count_difference_reports_info_without_merging_or_claiming_failure() {
    let mut i = desktop();
    let primary = i.get(Storage).rows[0].clone();
    i.set(
        Drives,
        Reading {
            rows: vec![
                primary.clone(),
                Row::default()
                    .with("Model", "Second SSD")
                    .with("Size", 2_000_000_000_000u64),
            ],
            issue: None,
        },
    );
    let r = Report::build(&i);
    assert_eq!(
        r.parts
            .iter()
            .filter(|p| p.kind == dahagorae_core::hardware::PartKind::Disk)
            .count(),
        1
    );
    assert_eq!(r.assessment.level, Info);
    assert_eq!(r.assessment.verdict, "안내 사항 있음");
    let text = Card::at(&r, "", SAMPLE_TIME).unwrap().text();
    assert!(text.contains("물리 디스크 1개 / 디스크 드라이브 2개"));
    for secret in ["Win32_", "MSFT_", "Second SSD"] {
        assert!(!text.contains(secret), "{secret}");
    }

    // Equal counts across both providers remain Good.
    i.set(Drives, Reading::one(primary.clone()));
    assert_eq!(Report::build(&i).assessment.level, Good);

    // Failed secondary feed does not trigger DiskCountDifference.
    i.set(Drives, Reading::failed("시간 초과"));
    assert_eq!(Report::build(&i).assessment.level, Good);
    i.set(Drives, Reading::one(primary.clone()));

    // Reverse difference (e.g. Storage Spaces: Storage=2, Drives=1) also reports Info.
    i.set(
        Storage,
        Reading {
            rows: vec![primary.clone(), primary],
            issue: None,
        },
    );
    let r = Report::build(&i);
    assert_eq!(
        r.parts
            .iter()
            .filter(|p| p.kind == dahagorae_core::hardware::PartKind::Disk)
            .count(),
        2
    );
    assert_eq!(r.assessment.level, Info);
}

#[test]
fn dual_gpu_names_can_omit_capacity_in_both_feeds() {
    use dahagorae_core::hardware::PartKind;

    // Each feed can omit the size of either card. Model names must not
    // invent a conflict when all explicit labels describe the same hardware.
    let labels = [[true, true], [true, false], [false, true], [false, false]];
    let sizes = [6u64, 3];
    let name = |prefix: &str, show: bool, gb: u64| {
        let mut model = format!("{prefix}GTX 1060");
        if show {
            model.push_str(&format!(" {gb}GB"));
        }
        model
    };
    let orders = [[0usize, 1], [1, 0]];
    let mut i = desktop();
    let mut failures = Vec::new();
    let mut cases = 0;
    for dx in labels {
        for order in orders {
            let rows = order.map(|index| {
                let gb = sizes[index];
                Row::default()
                    .with("Name", name("NVIDIA GeForce ", dx[index], gb))
                    .with("VendorId", 0x10de)
                    .with("Flags", 0)
                    .with("Integrated", 0)
                    .with("DedicatedVideoMemory", gb << 30)
            });
            i.set(
                Dxgi,
                Reading {
                    rows: rows.into(),
                    issue: None,
                },
            );
            for wmi in labels {
                for prefix in ["", "NVIDIA GeForce "] {
                    for wmi_order in orders {
                        let rows = wmi_order.map(|index| {
                            Row::default().with("Name", name(prefix, wmi[index], sizes[index]))
                        });
                        i.set(
                            Video,
                            Reading {
                                rows: rows.into(),
                                issue: None,
                            },
                        );
                        let report = Report::build(&i);
                        let card = Card::at(&report, "", SAMPLE_TIME).unwrap();
                        assert_eq!(card.assessment, report.assessment);
                        assert_eq!(
                            card.lines
                                .iter()
                                .filter(|p| p.kind == PartKind::Gpu)
                                .count(),
                            2
                        );
                        cases += 1;
                        if report.assessment.level != Good || card.text().contains("불일치") {
                            failures.push((dx, order, wmi, prefix, wmi_order));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(cases, 128);
    assert!(failures.is_empty(), "{failures:?}");
}

fn native_gpu(name: &str, vendor: u32, integrated: bool, bytes: u64) -> Row {
    Row::default()
        .with("Name", name)
        .with("VendorId", vendor)
        .with("Flags", 0)
        .with("Integrated", u8::from(integrated))
        .with("DedicatedVideoMemory", bytes)
}

#[test]
fn audit_mixed_vendors_ignore_intel_prefix_and_trademark_only_for_the_same_model() {
    use dahagorae_core::{drivers::from_inventory, hardware::PartKind};
    for (full, short, integrated) in [
        ("Intel(R) UHD Graphics 770", "UHD Graphics 770", true),
        ("Intel® Iris® Xe Graphics", "Iris(R) Xe Graphics", true),
        (
            "Intel(R) Arc(TM) A770 Graphics",
            "Arc™ A770 Graphics",
            false,
        ),
    ] {
        let mut i = desktop();
        i.set(
            Dxgi,
            Reading {
                rows: vec![
                    native_gpu(
                        full,
                        0x8086,
                        integrated,
                        if integrated { 0 } else { 16 << 30 },
                    ),
                    native_gpu("AMD Radeon(TM) RX 7800 XT", 0x1002, false, 16 << 30),
                    native_gpu("NVIDIA® GeForce® RTX 3060", 0x10de, false, 12 << 30),
                ],
                issue: None,
            },
        );
        let mut rows = ["GeForce RTX 3060", short, "Radeon RX 7800 XT"]
            .map(|name| Row::default().with("Name", name));
        for _ in 0..3 {
            rows.rotate_left(1);
            i.set(
                Video,
                Reading {
                    rows: rows.to_vec(),
                    issue: None,
                },
            );
            let report = Report::build(&i);
            assert_eq!(
                report
                    .parts
                    .iter()
                    .filter(|p| p.kind == PartKind::Gpu)
                    .count(),
                3,
                "{full}"
            );
            assert_eq!(from_inventory(&i).len(), 3);
            assert!(codes(&i).is_empty());
        }
        i.set(
            Video,
            Reading::one(Row::default().with("Name", "UHD Graphics 730")),
        );
        assert_eq!(from_inventory(&i).len(), 4);
        i.set(Dxgi, Reading::one(native_gpu(full, 0x1002, false, 8 << 30)));
        i.set(Video, Reading::one(Row::default().with("Name", short)));
        assert_eq!(from_inventory(&i).len(), 2);
    }
}

#[test]
fn second_audit_dxgi_capacity_conflict_survives_an_unlabelled_or_absent_wmi_row() {
    let mut failures = Vec::new();
    for (label, measured) in [(3, 6u64), (6, 3u64)] {
        let name = format!("GTX 1060 {label}GB");
        let mut i = desktop();
        i.set(
            Dxgi,
            Reading::one(native_gpu(&name, 0x10de, false, measured << 30)),
        );
        for video in [
            Reading::one(Row::default().with("Name", "GTX 1060")),
            Reading::failed("WMI offline"),
        ] {
            let absent = video.rows.is_empty();
            i.set(Video, video);
            let report = Report::build(&i);
            let card = Card::at(&report, "", SAMPLE_TIME).unwrap();
            assert_eq!(card.assessment, report.assessment);
            let evidence = format!("DXGI {measured} GiB / DXGI 모델명 {label} GB");
            if codes(&i) != [GpuMemoryLabelMismatch]
                || report.assessment.level != Warning
                || card.text().matches(&evidence).count() != 1
            {
                failures.push((name.clone(), measured, absent, codes(&i)));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "(model, GiB, no WMI, issues): {failures:?}"
    );
}

#[test]
fn second_audit_dxgi_conflict_is_not_duplicated_or_inferred_from_weak_evidence() {
    let mut i = desktop();
    let name = "NVIDIA GeForce GTX 1060 3 GB";
    i.set(Dxgi, Reading::one(native_gpu(name, 0x10de, false, 6 << 30)));
    for wmi in ["GTX 1060 3GB", "GTX 1060 6GB"] {
        i.set(Video, Reading::one(Row::default().with("Name", wmi)));
        assert_eq!(codes(&i), [GpuMemoryLabelMismatch]);
    }
    i.set(Video, Reading::failed("no secondary data"));
    for row in [
        native_gpu(name, 0x10de, false, 3 << 30),
        native_gpu(name, 0x10de, false, (6 << 30) - 1),
        native_gpu(name, 0x10de, true, 6 << 30),
        native_gpu(name, 0x1002, false, 6 << 30),
        native_gpu("GTX 1070 3GB", 0x10de, false, 6 << 30),
        Row::default()
            .with("Name", name)
            .with("VendorId", 0x10de)
            .with("Flags", 0)
            .with("DedicatedVideoMemory", 6u64 << 30),
    ] {
        i.set(Dxgi, Reading::one(row));
        assert!(!codes(&i).contains(&GpuMemoryLabelMismatch));
    }
}

#[test]
fn audit_gtx_1060_measured_dedicated_memory_conflicts_with_wmi_label() {
    for (measured, label) in [(6u64, 3), (3, 6)] {
        let mut i = desktop();
        for suffix in [String::new(), format!(" {label}GB")] {
            i.set(
                Dxgi,
                Reading::one(native_gpu(
                    &format!("NVIDIA GeForce GTX 1060{suffix}"),
                    0x10de,
                    false,
                    measured << 30,
                )),
            );
            i.set(
                Video,
                Reading::one(Row::default().with("Name", format!("GTX 1060 {label} GB"))),
            );
            let report = Report::build(&i);
            assert_eq!(codes(&i), [GpuMemoryLabelMismatch]);
            assert_eq!(report.assessment.level, Warning);
            let card = Card::at(&report, "", SAMPLE_TIME).unwrap();
            assert_eq!(card.assessment, report.assessment);
            assert!(
                card.text()
                    .contains(&format!("DXGI {measured} GiB / WMI {label} GB"))
            );
        }
    }
}

#[test]
fn audit_gtx_1060_measurement_does_not_invent_capacity_or_merge_duplicate_boards() {
    use dahagorae_core::drivers::from_inventory;
    let mut i = desktop();
    i.set(
        OperatingSystem,
        Reading::one(
            Row::default()
                .with("Caption", "Microsoft Windows 11 Pro")
                .with("Version", "10.0.26100")
                .with("BuildNumber", 26100)
                .with("ProductType", 1)
                .with("PCSystemType", 1)
                .with("NativeX64", 1)
                .with("OSArchitecture", "64비트"),
        ),
    );
    let name = "NVIDIA GeForce GTX 1060";
    let controller = Row::default().with("Name", "GTX 1060 3GB");
    i.set(Video, Reading::one(controller.clone()));
    for (bytes, shared) in [
        (0, false),
        (u32::MAX as u64, false),
        (3 << 30, false),
        (5 << 30, false),
        (6 << 30, true),
    ] {
        i.set(Dxgi, Reading::one(native_gpu(name, 0x10de, shared, bytes)));
        assert!(!codes(&i).contains(&GpuMemoryLabelMismatch));
    }
    let six = native_gpu(name, 0x10de, false, 6 << 30);
    i.set(Dxgi, Reading::one(native_gpu(name, 0x10de, false, 3 << 30)));
    assert!(from_inventory(&i)[0].target.is_some());
    i.set(
        Dxgi,
        Reading {
            rows: vec![six; 2],
            issue: None,
        },
    );
    i.set(
        Video,
        Reading {
            rows: vec![controller, Row::default().with("Name", "GTX 1060 6GB")],
            issue: None,
        },
    );
    let guides = from_inventory(&i);
    assert_eq!(guides.len(), 2);
    assert!(guides.iter().all(|g| g.target.is_none()));
    assert_eq!(codes(&i), [GpuMemoryLabelMismatch]);
}

#[test]
fn audit_disk_inventory_is_independent_of_drive_letters_and_unknown_bus_media() {
    use dahagorae_core::hardware::PartKind;
    let mut i = desktop();
    // SATA HDD, NVMe SSD, removable USB disk. Only the projected fields exist in the app.
    let disks = [("Drive A", 3), ("Drive B", 4), ("Drive C", 0)].map(|(model, media)| {
        Row::default()
            .with("Model", model)
            .with("Size", 512_000_000_000u64)
            .with("MediaType", media)
    });
    i.set(
        Storage,
        Reading {
            rows: disks.to_vec(),
            issue: None,
        },
    );
    i.set(
        Drives,
        Reading {
            rows: disks.into_iter().rev().collect(),
            issue: None,
        },
    );
    assert_eq!(i.get(Space).rows.len(), 1);
    let report = Report::build(&i);
    let parts: Vec<_> = report
        .parts
        .iter()
        .filter(|p| p.kind == PartKind::Disk)
        .collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(
        parts
            .iter()
            .map(|p| p.facts[2].value.as_deref())
            .collect::<Vec<_>>(),
        [Some("HDD"), Some("SSD"), None]
    );
    assert_eq!(codes(&i), [DiskDetails]);
    let text = Card::at(&report, "", SAMPLE_TIME).unwrap().text();
    for bus in ["SATA", "NVMe", "USB"] {
        assert!(!text.contains(bus));
    }
    i.set(Storage, Reading::failed("WMI provider offline"));
    assert_eq!(codes(&i), [DiskDetails; 3]);
    assert_ne!(Report::build(&i).assessment.level, Good);
}

#[test]
fn audit_cpu_and_mixed_modules_do_not_infer_undetected_slot_or_channel_data() {
    let mut i = desktop();
    assert!(Report::build(&i).profile.ryzen);
    i.set(
        Cpu,
        Reading::one(
            Row::default()
                .with("Name", "12th Gen Intel(R) Core(TM) i7-12700")
                .with("NumberOfCores", 12)
                .with("NumberOfLogicalProcessors", 20),
        ),
    );
    let mut ram = modules(2);
    ram.rows[0].set("Capacity", 8u64 << 30);
    i.set(Modules, ram.clone());
    i.set(Installed, installed(24));
    let report = Report::build(&i);
    assert!(!report.profile.ryzen);
    assert_eq!(report.checks[1].level, Review);
    assert!(codes(&i).is_empty());
    let text = Card::at(&report, "", SAMPLE_TIME).unwrap().text();
    assert!(text.contains("용량 불일치"));
    assert!(!text.contains("듀얼채널") && !text.contains("DIMM"));
    ram.issue = Some("WMI partial");
    i.set(Modules, ram);
    i.set(Installed, installed(32));
    assert_eq!(codes(&i), [RamModulesPartial]);
    assert_eq!(Report::build(&i).checks[1].level, Unknown);
}
