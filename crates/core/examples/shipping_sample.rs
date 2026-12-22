//! Synthetic data only. No host inspection, file writes, network or clipboard.
#[path = "../tests/common/mod.rs"]
mod common;
use common::{SAMPLE_MEMO, SAMPLE_TIME, sample_report};
use dahagorae_core::{catalog::CATALOG, drivers, shipping::Card};
use serde_json::json;

fn main() {
    let report = sample_report();
    let card = Card::at(&report, SAMPLE_MEMO, SAMPLE_TIME).unwrap();
    println!(
        "{}",
        json!({
            "card": card,
            "text": card.text(),
            "startup": {
                "catalog": CATALOG.to_vec(), "catalogWarning": null,
                "driverFallback": drivers::guide(None),
                "inspection": {
                    "time": SAMPLE_TIME, "generation": 1, "drivers": [], "report": report
                },
                "availability": [], "queue": null, "active": null, "result": null,
                "elevated": false, "toolsReady": false,
            }
        })
    );
}
