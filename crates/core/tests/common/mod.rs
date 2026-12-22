use dahagorae_core::hardware::{Feed::*, Inventory, Reading, Row};

pub fn modules(n: usize) -> Reading {
    Reading {
        rows: vec![
            Row::default()
                .with("SMBIOSMemoryType", 34)
                .with("ConfiguredClockSpeed", 5600)
                .with("Capacity", 16u64 << 30);
            n
        ],
        issue: None,
    }
}

pub fn display(hz: u32) -> Reading {
    Reading::one(
        Row::default()
            .with("Width", 2560)
            .with("Height", 1440)
            .with("Current", hz)
            .with("Maximum", 144),
    )
}

pub fn desktop() -> Inventory {
    let mut i = Inventory::default();
    for (feed, row) in [
        (
            Cpu,
            Row::default()
                .with("Name", "AMD Ryzen 7 7800X3D 8-Core Processor")
                .with("NumberOfCores", 8)
                .with("NumberOfLogicalProcessors", 16),
        ),
        (
            Dxgi,
            Row::default()
                .with("Name", "NVIDIA GeForce RTX 4070 Ti SUPER")
                .with("Integrated", 0)
                .with("DedicatedVideoMemory", 16u64 << 30),
        ),
        (Installed, Row::default().with("Bytes", 32u64 << 30)),
        (
            Storage,
            Row::default()
                .with("Model", "Samsung SSD 990 PRO 1TB")
                .with("MediaType", 4)
                .with("Size", 1_000_204_886_016u64),
        ),
        (Board, Row::default().with("Product", "B650M GAMING X AX")),
        (Bios, Row::default().with("SMBIOSBIOSVersion", "F31")),
        (Devices, Row::default().with("ConfigManagerErrorCode", 0)),
        (
            Layout,
            Row::default()
                .with("Number", 0)
                .with("PartitionStyle", 2)
                .with("LargestFreeExtent", 0),
        ),
        (
            Space,
            Row::default()
                .with("Size", 1_000_000_000_000u64)
                .with("FreeSpace", 780_000_000_000u64),
        ),
        (SecureBoot, Row::default().with("UEFISecureBootEnabled", 1)),
    ] {
        i.set(feed, Reading::one(row));
    }
    i.set(Modules, modules(2));
    i.set(Displays, display(144));
    for feed in [Drives, Video, OperatingSystem] {
        i.set(feed, Reading::default());
    }
    i
}

pub const SAMPLE_TIME: &str = "20261221_093000";
pub const SAMPLE_MEMO: &str = "출고 전 BIOS에서 슬롯별 용량 확인 예정\n모니터 144 Hz 설정";

pub fn sample_report() -> dahagorae_core::hardware::Report {
    let mut i = desktop();
    i.set(
        Installed,
        Reading::one(Row::default().with("Bytes", 64u64 << 30)),
    );
    dahagorae_core::hardware::Report::build(&i)
}
