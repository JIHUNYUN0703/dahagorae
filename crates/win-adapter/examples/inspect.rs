//! Explicit, read-only smoke test. No persistence or clipboard access.
#[tokio::main]
async fn main() {
    let (report, drivers) = win_adapter::hardware::detect(|_, _, _| {}).await;
    eprintln!(
        "driver guides: {}",
        serde_json::to_string(&drivers).unwrap()
    );
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
    let settings = win_adapter::admin::WindowsSettings::default();
    let state = dahagorae_core::finish::snapshot(&settings);
    let groups = state.presets();
    eprintln!(
        "elevated: {}, selected: {}, changes: {}, unreadable: {}",
        win_adapter::admin::elevated(),
        groups.iter().filter(|g| g.selected).count(),
        groups
            .iter()
            .filter(|g| g.selected)
            .map(|g| g.changes)
            .sum::<usize>(),
        groups.iter().filter(|g| !g.readable).count()
    );
}
