use regex::Regex;
use std::sync::LazyLock;

// No comparison with the local user's or computer's real identity is necessary.
// ASCII boundaries also catch identifiers immediately followed by a Korean particle.
static IDENTIFIER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(?:(?-u:\b)(?:(?:[a-f0-9]{2}[:-]){5}[a-f0-9]{2}|[a-f0-9]{4}(?:\.[a-f0-9]{4}){2}|",
        r"[a-f0-9]{12}|(?:desktop|laptop|win)-[a-z0-9]{4,}|01[016789][- ]?\d{3,4}[- ]?\d{4})(?-u:\b)|",
        r"[a-z]:[\\/]|\\\\[^\\/\s]+[\\/]|[\w.%+-]+@[\w.-]+\.\w+|",
        r"(?-u:\b)(?:PCI|USB|HID|ACPI|DISPLAY|SCSI)\\[^\s]+|",
        r"%(?:USERPROFILE|LOCALAPPDATA|APPDATA|TEMP|TMP|HOMEPATH|USERNAME|COMPUTERNAME)%|",
        r"(?-u:\b)(?:serial(?:number|\s+(?:number|no))?|s/n|mac(?:\s*address)?|pc[\s_-]*name|",
        r"user[\s_-]*name|computer[\s_-]*name|hostname)\s*[:=#\s]|",
        r"사용자\s*(?:이름|명|계정)|컴퓨터\s*이름|시리얼(?:\s*번호)?|일련번호|PC\s*(?:이름|명)|MAC\s*주소)"
    )).unwrap()
});
static CONTROLS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{Cc}\p{Cf}]+").unwrap());

pub fn safe_label(raw: &str) -> Option<String> {
    if raw.len() > 1200 || raw.chars().count() > 300 || IDENTIFIER.is_match(raw) {
        return None;
    }
    let filtered = CONTROLS.replace_all(raw, " ");
    let label = filtered.trim();
    if label.is_empty()
        || IDENTIFIER.is_match(label)
        || IDENTIFIER.is_match(&CONTROLS.replace_all(raw, ""))
    {
        None
    } else {
        Some(label.to_owned())
    }
}

pub fn model(raw: &str) -> Option<String> {
    let label = safe_label(raw)?;
    match label.to_ascii_uppercase().as_str() {
        "0"
        | "UNKNOWN"
        | "미확인"
        | "알 수 없음"
        | "N/A"
        | "NONE"
        | "NOT SPECIFIED"
        | "NOT AVAILABLE"
        | "DEFAULT STRING"
        | "TO BE FILLED BY O.E.M."
        | "TO BE FILLED BY O.E.M"
        | "TO BE FILLED BY OEM"
        | "BASE BOARD PRODUCT NAME"
        | "SYSTEM PRODUCT NAME" => None,
        _ => Some(label),
    }
}
