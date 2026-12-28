//! Keep a player's choices around two towers when the pass between them gets dearer.

use condor::{Path, Point, RoutePin, RoutePinError, RoutePins, RoutePost};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut map = condor::grid!["...3.", ".#.#.", ".3..."]?;
    let [fort, pass, port] = [4, 2, 0].map(|x| Point::new(x, 1));
    let mut towers = [1, 3].map(|x| RoutePost {
        key: x as u64,
        generation: 8,
        cell: Point::new(x, 1),
    });

    // The player drew a path south of the east tower, then north of the west one.
    let drawn = Path::from_steps(vec![
        fort,
        Point::new(4, 2),
        Point::new(3, 2),
        Point::new(2, 2),
        pass,
        Point::new(2, 0),
        Point::new(1, 0),
        Point::new(0, 0),
        port,
    ])?;
    let pins = towers.map(|post| RoutePin::pick(&map, post, &drawn).expect("valid drawing"));
    let live = |key| towers.iter().copied().find(|post| post.key == key);
    assert_eq!(RoutePins::new(&map, fort, port)?.query(&pins, live)?, drawn);

    // The drawing now costs 9. Each choice alone still works for 8.
    map.set_traversal_cost(pass, 2)?;
    let trip = RoutePins::new(&map, fort, port)?;
    match trip.query(&pins, live) {
        Err(RoutePinError::Conflict { price, from, to }) => {
            println!("Choose between pins {from} and {to} to keep the fare at {price}.");
            for pin in pins {
                let option = trip.query(&[pin], live)?;
                assert_eq!(option.cost(), 8);
                println!("Offer {:?}", option.steps());
            }
        }
        other => panic!("expected a choice, got {other:?}"),
    }

    // A replacement at the same coordinates must not inherit the old choice.
    towers[0].generation += 1;
    let current = |key| towers.iter().copied().find(|post| post.key == key);
    assert_eq!(trip.query(&pins, current), Err(RoutePinError::Lost(0)));
    println!("West tower replaced. Ask the player to pick again.");
    Ok(())
}
