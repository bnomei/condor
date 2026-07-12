#![allow(dead_code)]

use condor::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Anya, Grid, Point,
    any_angle::exact_oracle_v0::{
        AnyAngleVisibilityGraphOracle, approximately_equal, segment_is_legal,
    },
    grid::Cell,
    polygonal::Point2,
};

pub fn assert_anya_matches_oracle(grid: &Grid, request: AnyAngleSearchRequest, label: &str) {
    let oracle = AnyAngleVisibilityGraphOracle
        .search(grid, request)
        .expect("oracle request should be valid");
    let anya = Anya
        .search(grid, request)
        .expect("anya request should be valid");

    assert_eq!(
        anya.is_found(),
        oracle.is_found(),
        "reachability mismatch for {label}"
    );
    if !oracle.is_found() {
        return;
    }

    let oracle_cost = oracle.path().expect("oracle path").cost();
    let path = anya.path().expect("anya path");
    assert_eq!(path.points().first(), Some(&request.start), "{label} start");
    assert_eq!(path.points().last(), Some(&request.goal), "{label} goal");
    for pair in path.points().windows(2) {
        assert!(
            segment_is_legal(grid, pair[0], pair[1]),
            "illegal segment on {label}"
        );
    }
    assert!(
        approximately_equal(path.cost(), oracle_cost),
        "cost mismatch on {label}: anya {}, oracle {oracle_cost}",
        path.cost()
    );
}

pub fn grid_from_mask(width: usize, height: usize, mask: u64, cell_count: usize) -> Grid {
    let mut grid = Grid::new(width, height).expect("grid");
    for cell in 0..cell_count {
        if mask & (1 << cell) != 0 {
            let x = cell % width;
            let y = cell / width;
            grid.set_cell(Point::new(x, y), Cell::Blocked)
                .expect("block");
        }
    }
    grid
}

pub fn reflect_horizontal(grid: &Grid) -> Grid {
    let mut out = Grid::new(grid.width(), grid.height()).expect("grid");
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.cell(Point::new(x, y)) == Some(Cell::Blocked) {
                let rx = grid.width() - 1 - x;
                out.set_cell(Point::new(rx, y), Cell::Blocked)
                    .expect("block");
            }
        }
    }
    out
}

pub fn rotate_quarter(grid: &Grid) -> Grid {
    let w = grid.width();
    let h = grid.height();
    let mut out = Grid::new(h, w).expect("grid");
    for y in 0..h {
        for x in 0..w {
            if grid.cell(Point::new(x, y)) == Some(Cell::Blocked) {
                out.set_cell(Point::new(h - 1 - y, x), Cell::Blocked)
                    .expect("block");
            }
        }
    }
    out
}

pub fn translate_request(
    request: AnyAngleSearchRequest,
    dx: f64,
    dy: f64,
) -> AnyAngleSearchRequest {
    AnyAngleSearchRequest::new(
        Point2::new(request.start.x + dx, request.start.y + dy),
        Point2::new(request.goal.x + dx, request.goal.y + dy),
    )
}
