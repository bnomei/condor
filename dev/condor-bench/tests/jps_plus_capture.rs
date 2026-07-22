use condor_grid::{
    Grid, JpsPlusBuilder, Point, PreparedGridSearch, PreprocessedGridBuilder, SearchRequest,
};

#[test]
fn prepared_jps_plus_preprocesses_and_queries_an_open_grid() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let prepared = JpsPlusBuilder::new()
        .preprocess(&grid)
        .expect("uniform open grid is supported");
    let result = prepared
        .search(SearchRequest::new(Point::new(0, 0), Point::new(2, 2)))
        .expect("open endpoints are valid");

    assert!(result.is_found());
    assert_eq!(result.path().map(|path| path.cost()), Some(4));
}
