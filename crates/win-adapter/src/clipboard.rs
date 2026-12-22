//! Windows clipboard formats for the shipping card, including a DIB fallback.
use crate::system::{pc, wide};
use std::{io::Cursor, time::Duration};
use windows::Win32::{
    Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND},
    System::{
        DataExchange::*,
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        Ole::{CF_DIB, CF_UNICODETEXT},
    },
};

const BUSY: &str = "다른 프로그램이 클립보드를 사용 중입니다. 잠시 뒤 다시 시도하세요.";
const FAILED: &str = "클립보드에 복사하지 못했습니다.";
const INVALID: &str = "카드 이미지를 확인할 수 없습니다.";
const EXCLUSIONS: [&str; 3] = [
    "ExcludeClipboardContentFromMonitorProcessing",
    "CanIncludeInClipboardHistory",
    "CanUploadToCloudClipboard",
];
const MAX_PNG: usize = 12 * 1024 * 1024;

struct Allocation(HGLOBAL);
impl Allocation {
    fn new(bytes: &[u8]) -> Result<Self, &'static str> {
        unsafe {
            let memory = Self(GlobalAlloc(GMEM_MOVEABLE, bytes.len()).map_err(|_| FAILED)?);
            let target = GlobalLock(memory.0).cast::<u8>();
            if target.is_null() {
                return Err(FAILED);
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), target, bytes.len());
            let _ = GlobalUnlock(memory.0);
            Ok(memory)
        }
    }
    fn transfer(self, format: u32) -> Result<(), &'static str> {
        unsafe { SetClipboardData(format, Some(HANDLE(self.0.0))) }.map_err(|_| FAILED)?;
        // SetClipboardData now owns the memory.
        std::mem::forget(self);
        Ok(())
    }
}
impl Drop for Allocation {
    fn drop(&mut self) {
        unsafe {
            let _ = GlobalFree(Some(self.0));
        }
    }
}
struct Opened;
impl Drop for Opened {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

fn register(name: &str) -> Result<u32, &'static str> {
    let n = unsafe { RegisterClipboardFormatW(pc(&wide(name))) };
    if n == 0 { Err(FAILED) } else { Ok(n) }
}

fn publish(owner: isize, formats: &[(u32, &[u8])]) -> Result<(), &'static str> {
    if owner == 0 {
        return Err(FAILED);
    }
    let mut prepared = Vec::new();
    // Prepare every allocation first. If a privacy marker cannot be set, do
    // not publish any of the user's data.
    for flag in EXCLUSIONS {
        prepared.push((register(flag)?, Allocation::new(&[0; 4])?));
    }
    for &(format, data) in formats {
        prepared.push((format, Allocation::new(data)?));
    }
    for attempt in 0..8 {
        if unsafe { OpenClipboard(Some(HWND(owner as *mut _))) }.is_ok() {
            let _guard = Opened;
            unsafe { EmptyClipboard() }.map_err(|_| FAILED)?;
            for (format, allocation) in prepared {
                allocation.transfer(format)?;
            }
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis((attempt + 1) * 8));
    }
    Err(BUSY)
}

fn text_bytes(text: &str) -> Vec<u8> {
    wide(text).into_iter().flat_map(u16::to_le_bytes).collect()
}
pub fn copy_text(owner: isize, text: &str) -> Result<(), &'static str> {
    publish(owner, &[(CF_UNICODETEXT.0.into(), &text_bytes(text))])
}

fn bitmap(png: &[u8]) -> Result<Vec<u8>, &'static str> {
    if png.is_empty() || png.len() > MAX_PNG {
        return Err(INVALID);
    }
    let decoder = png::Decoder::new_with_limits(
        Cursor::new(png),
        png::Limits {
            bytes: 64 * 1024 * 1024,
        },
    );
    let mut reader = decoder.read_info().map_err(|_| INVALID)?;
    let meta = reader.info();
    if meta.width == 0
        || meta.width > 2048
        || meta.height == 0
        || meta.height > 8192
        || meta.animation_control.is_some()
        || meta.bit_depth != png::BitDepth::Eight
        || !matches!(meta.color_type, png::ColorType::Rgba | png::ColorType::Rgb)
    {
        return Err(INVALID);
    }
    let len = reader.output_buffer_size().ok_or(INVALID)?;
    if len > 64 * 1024 * 1024 {
        return Err(INVALID);
    }
    let mut pixels = vec![0; len];
    let info = reader.next_frame(&mut pixels).map_err(|_| INVALID)?;
    let w = info.width as usize;
    let h = info.height as usize;
    let channels = if info.color_type == png::ColorType::Rgba {
        4
    } else {
        3
    };
    // 32-bit BI_RGB, positive height, bottom row first. Flatten alpha on white.
    let mut dib = vec![0u8; 40 + 4 * w * h];
    dib[..4].copy_from_slice(&40u32.to_le_bytes());
    dib[4..8].copy_from_slice(&info.width.to_le_bytes());
    dib[8..12].copy_from_slice(&info.height.to_le_bytes());
    dib[12..14].copy_from_slice(&1u16.to_le_bytes());
    dib[14..16].copy_from_slice(&32u16.to_le_bytes());
    dib[20..24].copy_from_slice(&((4 * w * h) as u32).to_le_bytes());
    for (i, rgba) in pixels[..info.buffer_size()]
        .chunks_exact(channels)
        .enumerate()
    {
        let offset = 40 + ((h - i / w - 1) * w + i % w) * 4;
        let alpha = u32::from(*rgba.get(3).unwrap_or(&255));
        for c in 0..3 {
            dib[offset + c] =
                ((u32::from(rgba[2 - c]) * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
        }
        dib[offset + 3] = 255;
    }
    Ok(dib)
}
pub fn copy_png(owner: isize, png: &[u8]) -> Result<(), &'static str> {
    let dib = bitmap(png)?;
    publish(owner, &[(register("PNG")?, png), (CF_DIB.0.into(), &dib)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_samples_convert_to_dib_and_unicode_without_publishing() {
        let png = include_bytes!("../../../verification/shipping-card-sample.png");
        let dib = bitmap(png).expect("the real Canvas PNG must fit the Windows decoder");
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
        assert_eq!(&dib[4..8], &width.to_le_bytes());
        assert_eq!(&dib[8..12], &height.to_le_bytes());
        assert_eq!(&dib[14..16], &32u16.to_le_bytes());
        assert_eq!(dib.len(), 40 + 4 * width as usize * height as usize);

        let text = include_str!("../../../verification/shipping-card-sample.txt")
            .lines()
            .collect::<Vec<_>>()
            .join("\r\n");
        let bytes = text_bytes(&text);
        let (units, rest) = bytes.as_chunks::<2>();
        assert!(rest.is_empty());
        let mut utf16: Vec<u16> = units.iter().copied().map(u16::from_le_bytes).collect();
        assert_eq!(utf16.pop(), Some(0));
        let decoded = String::from_utf16(&utf16).unwrap();
        assert_eq!(decoded, text);
        assert!(decoded.contains("용량 정보 불일치"));
        assert!(decoded.contains("출고 전 확인 필요"));
    }

    #[test]
    fn encodings_without_touching_system_clipboard() {
        let mut data = vec![];
        let mut encoder = png::Encoder::new(&mut data, 1, 2);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&[255, 0, 0, 255, 0, 0, 255, 255])
            .unwrap();
        let dib = bitmap(&data).unwrap();
        assert_eq!(&dib[40..], &[255, 0, 0, 255, 0, 0, 255, 255]);
        assert!(bitmap(b"not a png").is_err());
        let header = "【 🐋 다하고래 · PC 출고 카드 】";
        let bytes = text_bytes(header);
        let (units, rest) = bytes.as_chunks::<2>();
        assert!(rest.is_empty());
        let utf16 = units
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect::<Vec<_>>();
        assert_eq!(utf16.last(), Some(&0));
        assert_eq!(
            String::from_utf16(&utf16[..utf16.len() - 1]).unwrap(),
            header
        );
        assert_eq!(EXCLUSIONS.len(), 3);
        assert!(publish(0, &[]).is_err());
    }
}
