use crate::{registry, system::string};
use dahagorae_core::{
    hardware::{Reading, Row},
    quality::max_refresh,
};
use std::{collections::BTreeSet, ffi::c_void};
use windows::{
    Wdk::Graphics::Direct3D::{
        D3DKMT_CLOSEADAPTER, D3DKMT_OPENADAPTERFROMLUID, D3DKMT_QUERYADAPTERINFO,
        D3DKMTCloseAdapter, D3DKMTOpenAdapterFromLuid, D3DKMTQueryAdapterInfo,
        KMTQAITYPE_ADAPTERTYPE,
    },
    Win32::{
        Foundation::{FreeLibrary, LUID},
        Graphics::{
            DXCore::{IDXCoreAdapter, IDXCoreAdapterFactory, IsIntegrated},
            Dxgi::*,
            Gdi::*,
        },
        System::{
            LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
            SystemInformation::*,
            Threading::GetActiveProcessorCount,
        },
    },
    core::{GUID, HRESULT, Interface, PCWSTR, s, w},
};

fn relationship_count(kind: LOGICAL_PROCESSOR_RELATIONSHIP) -> Option<usize> {
    let mut len = 0;
    unsafe {
        let _ = GetLogicalProcessorInformationEx(kind, None, &mut len);
    }
    if !(8..=16_777_216).contains(&len) {
        return None;
    }
    let mut buffer = vec![0u64; (len as usize).div_ceil(8)];
    unsafe { GetLogicalProcessorInformationEx(kind, Some(buffer.as_mut_ptr().cast()), &mut len) }
        .ok()?;
    if len as usize > buffer.len() * 8 {
        return None;
    }
    // Each variable-length record starts with a relationship type and its byte size.
    let mut bytes =
        unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), len as usize) };
    let mut count = 0;
    while !bytes.is_empty() {
        if bytes.len() < 8 || i32::from_le_bytes(bytes[..4].try_into().ok()?) != kind.0 {
            return None;
        }
        let size = u32::from_le_bytes(bytes[4..8].try_into().ok()?) as usize;
        if size < 8 || size > bytes.len() {
            return None;
        }
        bytes = &bytes[size..];
        count += 1;
    }
    (count > 0).then_some(count)
}
pub(crate) fn supplement_cpu(data: &mut Reading) {
    if data.rows.len() > 1 || relationship_count(RelationProcessorPackage) != Some(1) {
        return;
    }
    if data.rows.is_empty() {
        data.rows.push(Row::default());
    }
    let row = &mut data.rows[0];
    if row.text("Name").is_none()
        && let Some(s) = registry::hardware_text(r"CentralProcessor\0", "ProcessorNameString")
    {
        row.set("ProcessorNameString", s);
    }
    if row.positive("NumberOfCores").is_none()
        && let Some(n) = relationship_count(RelationProcessorCore)
    {
        row.set("ActiveCores", n);
    }
    if row.positive("NumberOfLogicalProcessors").is_none() {
        row.set("ActiveThreads", unsafe {
            GetActiveProcessorCount(u16::MAX)
        });
    }
}

pub(crate) fn installed() -> Reading {
    let mut kb = 0;
    if unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) }.is_ok()
        && let Some(size) = kb.checked_mul(1024).filter(|&s| s > 0)
    {
        return Reading::one(Row::default().with("Bytes", size));
    }
    Reading::failed("설치량 조회 실패")
}

pub(crate) fn native_x64() -> bool {
    let mut info = SYSTEM_INFO::default();
    unsafe {
        GetNativeSystemInfo(&mut info);
        info.Anonymous.Anonymous.wProcessorArchitecture == PROCESSOR_ARCHITECTURE_AMD64
    }
}

fn wddm_type(luid: LUID) -> Option<u32> {
    let mut open = D3DKMT_OPENADAPTERFROMLUID {
        AdapterLuid: luid,
        hAdapter: 0,
    };
    unsafe { D3DKMTOpenAdapterFromLuid(&mut open) }.ok().ok()?;
    let mut bits = 0u32;
    let mut query = D3DKMT_QUERYADAPTERINFO {
        hAdapter: open.hAdapter,
        Type: KMTQAITYPE_ADAPTERTYPE,
        pPrivateDriverData: (&raw mut bits).cast(),
        PrivateDriverDataSize: 4,
    };
    let status = unsafe { D3DKMTQueryAdapterInfo(&mut query) };
    unsafe {
        let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
            hAdapter: open.hAdapter,
        });
    }
    status.is_ok().then_some(bits)
}

// DXCore is optional on older Windows 10 machines. Avoid a load-time import
// and keep both COM interfaces scoped inside the module's lifetime.
fn integrated(luid: LUID) -> Option<bool> {
    type FactoryFn = unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> HRESULT;
    unsafe {
        let dll = LoadLibraryExW(w!("dxcore.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let result = (|| {
            let symbol = GetProcAddress(dll, s!("DXCoreCreateAdapterFactory"))?;
            let create: FactoryFn = std::mem::transmute(symbol);
            let mut raw = std::ptr::null_mut();
            create(&IDXCoreAdapterFactory::IID, &mut raw).ok().ok()?;
            if raw.is_null() {
                return None;
            }
            let factory = IDXCoreAdapterFactory::from_raw(raw);
            let adapter: IDXCoreAdapter = factory.GetAdapterByLuid(&luid).ok()?;
            let mut bit = 2u8;
            adapter
                .GetProperty(IsIntegrated, 1, (&raw mut bit).cast())
                .ok()?;
            (bit <= 1).then_some(bit == 1)
        })();
        let _ = FreeLibrary(dll);
        result
    }
}

pub(crate) fn graphics() -> Reading {
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
        return Reading::failed("DXGI 초기화 실패");
    };
    let mut result = Reading::default();
    let mut seen = BTreeSet::new();
    for i in 0..256 {
        let adapter = match unsafe { factory.EnumAdapters1(i) } {
            Ok(a) => a,
            Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(_) => {
                result.issue = Some("그래픽 장치 열거 중단");
                break;
            }
        };
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            result.issue = Some("그래픽 장치 일부 미확인");
            continue;
        };
        let luid = desc.AdapterLuid;
        let key = (luid.HighPart, luid.LowPart);
        if key != (0, 0) && !seen.insert(key) {
            continue;
        }
        let mut row = Row::default()
            .with("Name", string(&desc.Description))
            .with("VendorId", desc.VendorId)
            .with("DedicatedVideoMemory", desc.DedicatedVideoMemory)
            .with("Flags", desc.Flags);
        if let Some(kind) = wddm_type(luid) {
            row.set("AdapterType", kind);
        }
        if let Some(bit) = integrated(luid) {
            row.set("Integrated", bit as u8);
        }
        result.rows.push(row);
    }
    result
}

fn display(name: PCWSTR) -> Row {
    let mode = || DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    let mut now = mode();
    if !unsafe { EnumDisplaySettingsW(name, ENUM_CURRENT_SETTINGS, &mut now) }.as_bool() {
        return Row::default();
    }
    let mut row = Row::default()
        .with("Width", now.dmPelsWidth)
        .with("Height", now.dmPelsHeight)
        .with("Current", now.dmDisplayFrequency);
    let mut modes = Vec::new();
    for index in 0..65536 {
        let mut m = mode();
        if !unsafe { EnumDisplaySettingsW(name, ENUM_DISPLAY_SETTINGS_MODE(index), &mut m) }
            .as_bool()
        {
            if let Some(max) = max_refresh(now.dmPelsWidth, now.dmPelsHeight, modes) {
                row.set("Maximum", max);
            }
            break;
        }
        modes.push((m.dmPelsWidth, m.dmPelsHeight, m.dmDisplayFrequency));
    }
    row
}

pub(crate) fn displays() -> Reading {
    let mut result = Reading::default();
    for index in 0..128 {
        let mut device = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), index, &mut device, 0) }.as_bool() {
            break;
        }
        if !device
            .StateFlags
            .contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP)
            || device.StateFlags.contains(DISPLAY_DEVICE_MIRRORING_DRIVER)
        {
            continue;
        }
        device.DeviceName[31] = 0;
        result
            .rows
            .push(display(PCWSTR(device.DeviceName.as_ptr())));
    }
    if result.rows.is_empty() {
        result.issue = Some("활성 화면 미확인");
    }
    result
}
