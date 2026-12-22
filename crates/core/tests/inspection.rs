use dahagorae_core::{
    hardware::{Feed::*, Inventory, PartKind, Reading, Report, Row, bytes},
    quality::{Level::*, evaluate, max_refresh},
    shipping::Card,
};

fn rows(rows: Vec<Row>) -> Reading {
    Reading { rows, issue: None }
}
fn module(kind: u32, hz: u32, gb: u64) -> Row {
    Row::default()
        .with("SMBIOSMemoryType", kind)
        .with("ConfiguredClockSpeed", hz)
        .with("Capacity", gb << 30)
}
fn inv(feed: dahagorae_core::hardware::Feed, reading: Reading) -> Inventory {
    let mut i = Inventory::default();
    i.set(feed, reading);
    i
}

#[test]
fn no_readings_leave_all_seven_unknown() {
    let report = Report::build(&Inventory::default());
    assert_eq!(report.checks.len(), 7);
    assert!(report.checks.iter().all(|c| c.level == Unknown));
    assert_eq!(report.parts.len(), 5);
    assert!(
        report
            .parts
            .iter()
            .flat_map(|p| &p.facts)
            .all(|f| f.value.is_none())
    );
    assert!(!report.profile.ryzen);
    assert!(!report.has_measurements());
}
#[test]
fn speed_boundaries_and_unsupported_modules() {
    for (kind, speed, level) in [
        (26, 2666, Review),
        (26, 2667, Good),
        (34, 4800, Review),
        (34, 4801, Good),
        (25, 1600, Unknown),
        (26, 0, Unknown),
        (34, 65535, Unknown),
    ] {
        let checks = evaluate(&inv(Modules, Reading::one(module(kind, speed, 8))));
        assert_eq!(checks[0].level, level);
        assert_eq!(
            checks[1].level,
            if matches!(speed, 0 | 65535) {
                Unknown
            } else {
                Review
            }
        );
        assert!(checks[1].detail.contains("모듈 1개"));
    }
}
#[test]
fn mismatches_partial_modules_and_sums() {
    let a = module(26, 3200, 8);
    for (b, level) in [
        (a.clone(), Good),
        (module(26, 3200, 16), Review),
        (module(26, 3000, 8), Review),
        (Row::default(), Unknown),
    ] {
        let i = inv(Modules, rows(vec![a.clone(), b]));
        assert_eq!(evaluate(&i)[1].level, level);
        let report = Report::build(&i);
        let total = &report.parts[2].facts[0];
        assert_eq!(total.value.is_none(), level == Unknown);
    }
    let mut i = inv(Modules, Reading::one(a));
    i.set(
        Installed,
        Reading::one(Row::default().with("Bytes", 16u64 << 30)),
    );
    let report = Report::build(&i);
    let ram = &report.parts[2];
    assert_eq!(ram.facts[0].value.as_deref(), Some("16 GiB"));
    assert!(report.assessment.components.iter().any(|f| f.code
        == dahagorae_core::assessment::IssueCode::RamCapacityMismatch
        && f.message.contains("16 GiB")
        && f.message.contains("8 GiB")));
}
#[test]
fn partial_timeouts_never_make_a_good_report() {
    let mut data = Reading::one(module(26, 3600, 8));
    data.issue = Some("시간 초과");
    let r = Report::build(&inv(Modules, data));
    assert_eq!(r.checks[0].level, Unknown);
    assert_eq!(r.checks[1].level, Unknown);
    assert!(r.parts[2].facts[0].value.is_none());
    assert!(r.parts[2].facts[1].value.is_some());
}
#[test]
fn devices_and_codes() {
    for (n, v) in [
        (0, Good),
        (22, Good),
        (28, Warning),
        (43, Warning),
        (12, Review),
        (u32::MAX, Unknown),
    ] {
        let r = inv(
            Devices,
            Reading::one(
                Row::default()
                    .with("ConfigManagerErrorCode", n)
                    .with("Name", "테스트 장치"),
            ),
        );
        let c = &evaluate(&r)[2];
        assert_eq!(c.level, v);
        assert_eq!(
            c.detail.contains("테스트 장치"),
            matches!(v, Warning | Review)
        );
    }
}
#[test]
fn refresh_uses_only_current_resolution() {
    let modes = [
        (1920, 1080, 60),
        (1280, 720, 240),
        (1920, 1080, 75),
        (1920, 1080, u32::MAX),
    ];
    assert_eq!(max_refresh(1920, 1080, modes), Some(75));
    assert_eq!(max_refresh(1024, 768, modes), None);
    for (now, level) in [(60, Review), (75, Good), (120, Unknown), (1, Unknown)] {
        let i = inv(
            Displays,
            Reading::one(
                Row::default()
                    .with("Width", 1920)
                    .with("Height", 1080)
                    .with("Current", now)
                    .with("Maximum", 75),
            ),
        );
        assert_eq!(evaluate(&i)[3].level, level);
    }
}
#[test]
fn disk_style_and_largest_single_extent() {
    for (style, extent, level) in [
        (0, 0u64, Warning),
        (1, 9_999_999_999, Good),
        (2, 10_000_000_000, Warning),
        (3, 0, Unknown),
    ] {
        let row = Row::default()
            .with("PartitionStyle", style)
            .with("LargestFreeExtent", extent);
        let checks = evaluate(&inv(Layout, rows(vec![row.clone(), row])));
        assert_eq!(checks[4].level, level);
    }
}
#[test]
fn free_space_exact_boundary_and_overflow_safe() {
    for (size, free, level) in [
        (100u64, 0, Review),
        (100, 20, Good),
        (100, 101, Unknown),
        (0, 0, Unknown),
        (10000, 1999, Review),
        (u64::MAX - 1, u64::MAX - 2, Good),
    ] {
        let row = Row::default().with("Size", size).with("FreeSpace", free);
        assert_eq!(evaluate(&inv(Space, Reading::one(row)))[5].level, level);
    }
}
#[test]
fn boot_three_states() {
    for (n, v) in [(1, Good), (0, Info), (2, Unknown)] {
        assert_eq!(
            evaluate(&inv(
                SecureBoot,
                Reading::one(Row::default().with("UEFISecureBootEnabled", n))
            ))[6]
                .level,
            v
        );
    }
}
#[test]
fn partial_space_and_boot_errors_do_not_report_good() {
    let mut space_read = Reading::one(Row::default().with("Size", 100u64).with("FreeSpace", 80u64));
    space_read.issue = Some("일부 조회 실패");
    assert_eq!(evaluate(&inv(Space, space_read))[5].level, Unknown);

    let mut boot_read = Reading::one(Row::default().with("UEFISecureBootEnabled", 1));
    boot_read.issue = Some("일부 조회 실패");
    assert_eq!(evaluate(&inv(SecureBoot, boot_read))[6].level, Unknown);
}
#[test]
fn identical_gpus_are_matched_by_occurrence_and_vram_is_dedicated() {
    let a = Row::default()
        .with("Name", "NVIDIA GeForce RTX 4070")
        .with("DedicatedVideoMemory", 12u64 << 30);
    let mut i = inv(
        Dxgi,
        rows(vec![
            a.clone(),
            a.clone(),
            a.clone().with("AdapterType", 64),
            a.clone().with("Flags", 2),
        ]),
    );
    i.set(
        Video,
        rows(vec![
            a.clone(),
            a,
            Row::default().with("Name", "Virtual Display"),
            Row::default()
                .with("Name", "Intel GPU")
                .with("AdapterRAM", 32u64 << 30),
        ]),
    );
    let r = Report::build(&i);
    let gpu = r
        .parts
        .iter()
        .filter(|p| p.kind == PartKind::Gpu)
        .collect::<Vec<_>>();
    assert_eq!(gpu.len(), 3);
    assert_eq!(gpu[0].facts[1].value.as_deref(), Some("12 GiB"));
    assert!(gpu[2].facts[1].value.is_none());
    assert_eq!(gpu[0].facts[0].value, gpu[1].facts[0].value);
}
#[test]
fn discrete_and_integrated_gpus_preserve_classification_without_a_tweak_profile() {
    for (name, bit) in [
        ("NVIDIA GeForce RTX 3060", Some(0)),
        ("NVIDIA GeForce GTX 1080", Some(1)),
        ("AMD Radeon Graphics", None),
        ("AMD Radeon RX 6800", None),
        ("Intel(R) Arc(TM) A770", None),
        ("Intel Arc Graphics", Some(0)),
    ] {
        let mut gpu = Row::default().with("Name", name);
        if let Some(bit) = bit {
            gpu.set("Integrated", bit);
        }
        let mut i = inv(Dxgi, Reading::one(gpu));
        i.set(
            Cpu,
            Reading::one(Row::default().with("Name", "AMD Ryzen 5")),
        );
        let report = Report::build(&i);
        let gpu = report
            .parts
            .iter()
            .find(|p| p.kind == PartKind::Gpu)
            .unwrap();
        assert_eq!(gpu.integrated, bit.map(|v| v == 1));
        assert_eq!(
            serde_json::to_value(&report.profile).unwrap(),
            serde_json::json!({"ryzen":true})
        );
    }
}
#[test]
fn cpu_and_storage_do_not_conflate_providers() {
    let mut i = inv(
        Cpu,
        rows(vec![
            Row::default().with("Name", "CPU A"),
            Row::default().with("Name", "CPU B"),
        ]),
    );
    let disk = Row::default()
        .with("Model", "Disk")
        .with("Size", 512_110_190_592u64)
        .with("MediaType", 4);
    i.set(Storage, Reading::one(disk.clone()));
    i.set(Drives, rows(vec![disk.clone(), disk]));
    let r = Report::build(&i);
    assert_eq!(r.parts[1].title, "CPU 2");
    assert_eq!(
        r.parts.iter().filter(|p| p.kind == PartKind::Disk).count(),
        1
    );
    assert_eq!(bytes(512_110_190_592, true), "512.11 GB · 476.94 GiB");
    i.set(Storage, Reading::failed("시간 초과"));
    let r = Report::build(&i);
    assert_eq!(
        r.parts.iter().filter(|p| p.kind == PartKind::Disk).count(),
        2
    );
    assert!(
        r.parts
            .iter()
            .filter(|p| p.kind == PartKind::Disk)
            .all(|p| p.facts[2].value.is_none())
    );
}
#[test]
fn shipping_respects_lines_and_screens_split_identifiers() {
    let report = Report::build(&Inventory::default());
    let sample = Card::create(&report, "  CPU 점검 완료 \r\n\n 팬 점검 완료 ").unwrap();
    assert_eq!(sample.memo.as_deref(), Some("CPU 점검 완료\n팬 점검 완료"));
    assert!(
        sample
            .text()
            .starts_with("【 🐋 다하고래 · PC 출고 카드 】\r\n\r\n")
    );
    assert!(sample.text().contains("사용자 작성 · 벤치마크 / 세팅 메모\r\nCPU 점검 완료\r\n팬 점검 완료\r\n\r\nWindows 기본 설정 및 부품 정보 기준"));
    assert!(
        sample
            .text()
            .ends_with("온도·부하·하드웨어 안정성 테스트 미실시")
    );
    for bad in [
        "PC\n이름 TEST",
        "test@exam\nple.com",
        "AA:BB:CC:\nDD:EE:FF",
        "이전\nDESKTOP-123ABC\n이후",
    ] {
        assert!(Card::create(&report, bad).is_err());
    }
}
#[test]
fn memo_and_export_use_allowlist() {
    let mut i = inv(
        Devices,
        Reading::one(
            Row::default()
                .with("Name", "민감 장치명")
                .with("ConfigManagerErrorCode", 43),
        ),
    );
    i.set(
        Cpu,
        Reading::one(Row::default().with("Name", "DESKTOP-0ABCDEF")),
    );
    i.set(
        Modules,
        rows(vec![module(34, 6000, 16), module(34, 6000, 16)]),
    );
    let r = Report::build(&i);
    let text = Card::create(&r, "  ").unwrap().text();
    for s in [
        "메모",
        "DESKTOP-",
        "민감 장치명",
        "HKLM",
        "Win32_",
        "ConfigManager",
    ] {
        assert!(!text.contains(s), "{s}");
    }
    assert!(text.contains("6000 MHz (WMI) / 6000 MHz (WMI)"));
    assert!(text.contains("장치 드라이버 상태"));
    assert!(
        Card::create(&r, "테스트 완료")
            .unwrap()
            .text()
            .contains("테스트 완료")
    );
    for bad in [
        r"C:\Users\abc",
        r"D:\업무\세팅",
        r"\\server\private",
        r"PCI\VEN_1234&DEV_ABCD",
        "사용자 계정 가나다",
        "aa:bb:cc:dd:ee:ff",
        "aabb.ccdd.eeff",
        "AABBCCDDEEFF",
        "PC 이름 홍길동",
        "serial number: 1234",
        "name@test.net",
        "DESK\u{200b}TOP-1234",
        "시리얼: 345",
    ] {
        assert!(Card::create(&r, bad).is_err(), "{bad}");
    }
    assert!(Card::create(&r, &"한".repeat(160)).is_ok());
    assert!(Card::create(&r, &"한".repeat(161)).is_err());
}
