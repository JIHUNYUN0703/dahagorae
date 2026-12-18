//! User-invoked live smoke check. Only metadata and temporary file verification.
use dahagorae_core::utility::{CATALOG, State};
#[tokio::main]
async fn main() {
    let checks = win_adapter::utilities::scan(
        CATALOG.clone(),
        CATALOG.to_vec(),
        false,
        Default::default(),
        |item, i, total| {
            println!(
                "{i:02}/{total} {} {:?} {} → {} {}",
                item.id,
                item.state,
                item.installed.as_deref().unwrap_or("—"),
                item.latest.as_deref().unwrap_or("—"),
                item.note
            );
        },
    )
    .await;
    assert_eq!(checks.len(), CATALOG.len());
    assert!(checks.iter().all(|i| i.state != State::Unavailable));
}
