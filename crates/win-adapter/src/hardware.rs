use crate::{native, registry};
use dahagorae_core::{
    drivers::{self, DriverGuide},
    hardware::{Feed, HardwarePort, Inventory, Reading, Report, Row},
    quality::problem,
};
use std::{
    sync::{Arc, LazyLock},
    time::Duration,
};
use tokio::{
    sync::{Semaphore, oneshot},
    task::JoinSet,
};
use wmi::{Variant, WMIConnection};

const CIM: &str = r"ROOT\CIMV2";
const STORAGE: &str = r"ROOT\Microsoft\Windows\Storage";

fn query(namespace: &str, table: &str, fields: &[&'static str]) -> Reading {
    let Ok(wmi) = WMIConnection::with_namespace_path(namespace) else {
        return Reading::failed("WMI 연결 실패");
    };
    let sql = format!("SELECT {} FROM {table}", fields.join(", "));
    let Ok(iter) = wmi.exec_query(sql) else {
        return Reading::failed("WMI 조회 실패");
    };
    let mut data = Reading::default();
    for object in iter {
        let Ok(object) = object else {
            data.issue = Some("일부 조회 실패");
            break;
        };
        let mut row = Row::default();
        for &key in fields {
            match object.get_property(key) {
                Ok(Variant::String(v)) => row.set(key, v),
                Ok(Variant::UI1(v)) => row.set(key, v),
                Ok(Variant::UI2(v)) => row.set(key, v),
                Ok(Variant::UI4(v)) => row.set(key, v),
                Ok(Variant::UI8(v)) => row.set(key, v),
                Ok(Variant::I2(v)) => row.set(key, v),
                Ok(Variant::I4(v)) => row.set(key, v),
                Ok(Variant::I8(v)) => row.set(key, v),
                _ => (),
            }
        }
        data.rows.push(row);
        if data.rows.len() >= 16384 {
            data.issue = Some("열거 한도 초과");
            break;
        }
    }
    data
}

pub(crate) fn latest_restore_sequence() -> Option<i64> {
    let read = query(r"ROOT\DEFAULT", "SystemRestore", &["SequenceNumber"]);
    if read.issue.is_some() {
        return None;
    }
    read.rows.iter().try_fold(0i64, |max, r| {
        Some(max.max(i64::try_from(r.num("SequenceNumber")?).ok()?))
    })
}

fn board(bios: bool) -> Reading {
    let (class, field, key) = if bios {
        ("Win32_BIOS", "SMBIOSBIOSVersion", "BIOSVersion")
    } else {
        ("Win32_BaseBoard", "Product", "BaseBoardProduct")
    };
    let mut read = query(CIM, class, &[field]);
    if read.rows.len() <= 1
        && read.single().and_then(|r| r.text(field)).is_none()
        && let Some(v) = registry::hardware_text("BIOS", key)
    {
        if read.rows.is_empty() {
            read.rows.push(Row::default());
        }
        read.rows[0].set(key, v);
    }
    read
}
fn devices() -> Reading {
    let code = "ConfigManagerErrorCode";
    let mut read = query(CIM, "Win32_PnPEntity", &[code]);
    // Query names only for problem devices, never for the whole PnP inventory.
    if read.rows.iter().any(|r| problem(r.num(code))) {
        let errors = query(
            CIM,
            "Win32_PnPEntity WHERE ConfigManagerErrorCode <> 0 AND ConfigManagerErrorCode <> 22",
            &[code, "Name"],
        );
        if !errors.incomplete() {
            for row in errors.rows {
                if let Some(name) = row.text("Name")
                    && let Some(target) = read
                        .rows
                        .iter_mut()
                        .find(|r| r.num(code) == row.num(code) && r.text("Name").is_none())
                {
                    target.set("Name", name);
                }
            }
        }
    }
    read
}

pub struct WindowsProbe;
impl HardwarePort for WindowsProbe {
    fn read(&self, feed: Feed) -> Reading {
        use Feed::*;
        match feed {
            Cpu => {
                let mut read = query(
                    CIM,
                    "Win32_Processor",
                    &["Name", "NumberOfCores", "NumberOfLogicalProcessors"],
                );
                native::supplement_cpu(&mut read);
                read
            }
            Dxgi => native::graphics(),
            Video => query(CIM, "Win32_VideoController", &["Name"]),
            Installed => native::installed(),
            Modules => query(
                CIM,
                "Win32_PhysicalMemory",
                &["Capacity", "ConfiguredClockSpeed", "SMBIOSMemoryType"],
            ),
            Storage => query(
                STORAGE,
                "MSFT_PhysicalDisk",
                &["Model", "Size", "MediaType"],
            ),
            Drives => query(CIM, "Win32_DiskDrive", &["Model", "Size"]),
            Board => board(false),
            Bios => board(true),
            Devices => devices(),
            Displays => native::displays(),
            Layout => query(
                STORAGE,
                "MSFT_Disk",
                &["Number", "PartitionStyle", "LargestFreeExtent"],
            ),
            Space => query(
                CIM,
                "Win32_LogicalDisk WHERE DeviceID = 'C:'",
                &["Size", "FreeSpace"],
            ),
            SecureBoot => registry::secure_boot().map_or_else(
                || Reading::failed("값 미확인"),
                |v| Reading::one(Row::default().with("UEFISecureBootEnabled", v)),
            ),
            OperatingSystem => {
                let mut os = query(
                    CIM,
                    "Win32_OperatingSystem",
                    &[
                        "Caption",
                        "Version",
                        "BuildNumber",
                        "ProductType",
                        "OSArchitecture",
                    ],
                );
                // Older GTX 10/16 and RTX 20 notebook and desktop adapters can
                // report identical model names. Only read the chassis class.
                let pc = query(CIM, "Win32_ComputerSystem", &["PCSystemType"]);
                for row in &mut os.rows {
                    row.set("NativeX64", u8::from(native::native_x64()));
                    if pc.issue.is_none()
                        && let Some(kind) = pc.single().and_then(|r| r.num("PCSystemType"))
                    {
                        row.set("PCSystemType", kind);
                    }
                }
                os
            }
        }
    }
}

// A stuck COM provider is isolated from Tokio's blocking pool. A permit lives on
// the native thread until it actually exits, including after a UI timeout.
static SLOTS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(28)));
async fn collect(probe: Arc<dyn HardwarePort>, feed: Feed, limit: Duration) -> (Feed, Reading) {
    let Ok(permit) = SLOTS.clone().try_acquire_owned() else {
        return (feed, Reading::failed("이전 조회 진행 중"));
    };
    let (tx, rx) = oneshot::channel();
    let _ = std::thread::Builder::new()
        .name(format!("probe-{feed:?}"))
        .spawn(move || {
            let _permit = permit;
            let _ = tx.send(probe.read(feed));
        });
    let read = match tokio::time::timeout(limit, rx).await {
        Ok(Ok(data)) => data,
        Ok(Err(_)) => Reading::failed("조회 중단"),
        Err(_) => Reading::failed("시간 초과"),
    };
    (feed, read)
}

async fn inventory(
    feeds: &[Feed],
    mut progress: impl FnMut(usize, usize, &'static str),
) -> Inventory {
    let probe = Arc::new(WindowsProbe);
    let mut tasks = JoinSet::new();
    for &feed in feeds {
        tasks.spawn(collect(probe.clone(), feed, Duration::from_secs(10)));
    }
    let mut data = Inventory::default();
    while let Some(done) = tasks.join_next().await {
        if let Ok((feed, read)) = done {
            data.set(feed, read);
            progress(feeds.len() - tasks.len(), feeds.len(), feed.name());
        }
    }
    data
}

pub async fn detect(
    progress: impl FnMut(usize, usize, &'static str),
) -> (Report, Vec<DriverGuide>) {
    let data = inventory(&Feed::ALL, progress).await;
    (Report::build(&data), drivers::from_inventory(&data))
}

/// A driver click before full inspection should not reset presets or a shipping card.
pub async fn driver_guides() -> Vec<DriverGuide> {
    let data = inventory(
        &[Feed::Dxgi, Feed::Video, Feed::OperatingSystem],
        |_, _, _| {},
    )
    .await;
    drivers::from_inventory(&data)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Slow;
    impl HardwarePort for Slow {
        fn read(&self, _: Feed) -> Reading {
            std::thread::sleep(Duration::from_millis(100));
            Reading::default()
        }
    }
    #[tokio::test]
    async fn a_stalled_provider_is_bounded() {
        let (_, result) = collect(Arc::new(Slow), Feed::Bios, Duration::from_millis(2)).await;
        assert_eq!(result.issue, Some("시간 초과"));
    }
}
