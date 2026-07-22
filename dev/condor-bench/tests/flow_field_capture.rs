use condor_grid::{FlowDirection, FlowFieldBuilder, Grid, Point};

#[path = "flow_field_foundation.rs"]
#[allow(dead_code)]
mod flow_field_foundation;

#[test]
fn prepared_flow_field_answers_a_direct_query() {
    let grid = Grid::new(3, 1).expect("small grid is valid");
    let field = FlowFieldBuilder::new()
        .preprocess(&grid, Point::new(2, 0))
        .expect("open goal is valid");

    assert_eq!(field.integration_at(Point::new(0, 0)), Some(2));
    assert_eq!(field.direction_at(Point::new(0, 0)), FlowDirection::Right);
}
