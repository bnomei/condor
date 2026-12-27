//! Preview a courier's trip across a courtyard without committing editor changes.
//! These exports are in this checkout, not in the 0.7.2 release. Preparation
//! costs time and memory, so build once and reuse for each proposal.
//! Both APIs use `grid` alone. Neither accepts a budget or returns visit counts.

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

    // Reopen both gates. Even on a tie, the steps and price match unlimited A*.
    let live = AStar.search(&courtyard, SearchRequest::new(depot, shop))?;
    assert_eq!(atlas.query(&[open, open])?.as_ref(), live.path());

    // The editor borrows the base. Try replacing the wall with a toll gate.
    // Each proposal stands alone and the last write at each point wins.
    let mut editor = EditBand::new(&courtyard, depot, shop)?;
    let expensive = Some(NonZeroUsize::MAX);
    let (price, steps) = editor
        .preview(&[(wall, expensive), (wall, open)])?
        .expect("shortcut is open");
    assert_eq!(price, 2);
    println!("New shortcut: {steps:?} costs {price}");

    // Force a crossing above usize::MAX. Only EditBand returns the wide price.
    assert_eq!(atlas.query(&[expensive, None])?, None);
    let (wide, _) = editor
        .preview(&[(south, expensive), (north, None)])?
        .expect("south gate is open");
    assert_eq!(wide, usize::MAX as u128 + 3);
    println!("Maximum south toll: {wide}");

    // No writes: the original wall is back. Either minimum route is valid.
    let (base_price, _) = editor.preview(&[])?.expect("both gates are open");
    assert_eq!(base_price, 4);
    assert_eq!(steps, [depot, wall, shop]); // Earlier steps are still ours.
    Ok(())
}
