//! Preview one trip without changing the grid. `DoorAtlas` preserves A* tie-breaking
//! for a fixed list of gates. `EditBand` allows edits beyond those gates and may
//! return any cheapest route. Neither supports budgets or visit counts.

use std::num::NonZeroUsize;

use condor::{AStar, DoorAtlas, EditBand, Pathfinder, Point, SearchRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let courtyard = condor::grid!["...", ".#.", "..."]?;
    let depot = Point::new(0, 1);
    let shop = Point::new(2, 1);
    let [north, wall, south] = [0, 1, 2].map(|y| Point::new(1, y));
    let open = NonZeroUsize::new(1);

    // The atlas owns a snapshot. Supply both gates every time, south first.
    let atlas = DoorAtlas::new(&courtyard, depot, shop, &[south, north])?;
    assert_eq!(atlas.query(&[None, None])?, None);
    let detour = atlas.query(&[open, None])?.expect("south gate is open");
    assert!(detour.steps().contains(&south));
    println!(
        "South gate only: {:?} costs {}",
        detour.steps(),
        detour.cost()
    );

    let live = AStar.search(&courtyard, SearchRequest::new(depot, shop))?;
    assert_eq!(atlas.query(&[open, open])?.as_ref(), live.path());

    // Each preview starts from the borrowed grid. The last write per cell wins.
    let mut editor = EditBand::new(&courtyard, depot, shop)?;
    let expensive = Some(NonZeroUsize::MAX);
    let (price, steps) = editor
        .preview(&[(wall, expensive), (wall, open)])?
        .expect("shortcut is open");
    assert_eq!(price, 2);
    println!("New shortcut: {steps:?} costs {price}");

    // Above usize::MAX, DoorAtlas returns None but EditBand reports the u128 fare.
    assert_eq!(atlas.query(&[expensive, None])?, None);
    let (wide, _) = editor
        .preview(&[(south, expensive), (north, None)])?
        .expect("south gate is open");
    assert_eq!(wide, usize::MAX as u128 + 3);
    println!("Maximum south toll: {wide}");

    // An empty proposal leaves the wall intact, unlike the earlier shortcut.
    let (base_price, _) = editor.preview(&[])?.expect("both gates are open");
    assert_eq!(base_price, 4);
    assert_eq!(steps, [depot, wall, shop]); // Each preview returns owned steps.
    Ok(())
}
