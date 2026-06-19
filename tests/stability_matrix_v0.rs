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
    let prepared_baseline = rows
        .iter()
        .find(|row| row.surface == "Prepared static grid baseline (StaticPreparedGrid)")
        .expect("prepared baseline row missing");
    assert_eq!(
        prepared_baseline.stability_class,
        StabilityClass::Supporting
    );
    assert!(
        prepared_baseline
            .note
            .expect("prepared baseline should explain its maturity")
            .contains("not an acceleration claim")
    );
    let hpa_consumer = rows
        .iter()
        .find(|row| row.surface == "Prepared grid HPA* consumer (HPAStarBuilder)")
        .expect("prepared HPA* consumer row missing");
    assert_eq!(hpa_consumer.stability_class, StabilityClass::WatchOnly);
    assert!(
        hpa_consumer
            .note
            .expect("HPA* consumer should explain its maturity")
            .contains("first concrete prepared-grid consumer")
    );
    let watch_notes: Vec<_> = rows
        .iter()
        .filter(|row| row.stability_class == StabilityClass::WatchOnly)
        .filter_map(|row| row.note)
        .collect();
    assert!(watch_notes.len() >= 2);
}
