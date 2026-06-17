use condor::stability_matrix::{StabilityClass, StabilityMatrix};

#[test]
fn stability_matrix_values_stable() {
    let rows = StabilityMatrix::rows();
    assert!(
        rows.iter()
            .any(|row| row.surface == "Static grid search (AStar/Bfs)"
                && row.stability_class == StabilityClass::Stable)
    );
    assert!(
        rows.iter()
            .any(|row| row.surface == "Dynamic grid replanning (D* Lite)"
                && row.stability_class == StabilityClass::WatchOnly)
    );
    assert!(
        rows.iter()
            .any(|row| row.surface == "Consumer surface index discovery"
                && row.stability_class == StabilityClass::Supporting)
    );
    let watch_notes: Vec<_> = rows
        .iter()
        .filter(|row| row.stability_class == StabilityClass::WatchOnly)
        .filter_map(|row| row.note)
        .collect();
    assert!(watch_notes.len() >= 2);
}
