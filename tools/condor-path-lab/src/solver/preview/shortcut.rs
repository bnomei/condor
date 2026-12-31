//! Shortcuts through an ordered list of grid vertices, not a fresh any-angle
//! search. Both endpoints require authored planar coordinates. Every original
//! leg must be legal, including legs skipped by the returned path.

use condor_grid::{ShortcutError, shortcut_waypoints};

use super::{
    ActiveSurface, AgentOutcome, AgentPair, Decision, Grid, Point2, Preview, RunReport, Serialize,
    SolverId, batch_from_agents,
};
use crate::solver::{planar_endpoint, planar_route_points};

pub const SHORTCUT_HELP: &str = "shortcut [x,y ...] · grid vertices
Enter middle stops in order. Repeat OK.
Agent starts at #0. Goal comes last.
shortcut alone checks the direct leg.
aa-legal-corner-touch: shortcut 3,2 3,2
< > inspect input · Space plays route
One Agent (A or --agent), PlanarX/Y.
Unit costs, ≤4096 stops, no budget.
Every original leg must be legal.";

/// Retained occurrences in the original list, including the Agent at index
/// zero and the Goal last. Repeated coordinates keep distinct indices.
/// A refusal supplies no playback route.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum ShortcutResult {
    Found {
        kept_indices: Vec<usize>,
        length: f64,
    },
    Refused {
        reason: String,
    },
}

pub(super) fn run(
    grid: &Grid,
    surface: &ActiveSurface,
    (agent, pair): AgentPair,
    mut stops: Vec<Point2>,
    input: &str,
    id: SolverId,
) -> Result<RunReport, String> {
    let (_, _, goal) = pair?;
    let endpoint = |iid: &str| {
        surface
            .entities
            .iter()
            .find(|e| e.iid == iid)
            .and_then(planar_endpoint)
            .map(|(x, y)| Point2::new(x, y))
            .ok_or("shortcut needs PlanarX/Y on both Agent and Goal")
    };
    stops.insert(0, endpoint(&agent)?);
    stops.push(endpoint(&goal)?);
    let (result, route, selected) = match shortcut_waypoints(grid, &stops) {
        Ok(shortcut) => (
            ShortcutResult::Found {
                kept_indices: shortcut.kept_indices().to_vec(),
                length: shortcut.path().cost(),
            },
            planar_route_points(shortcut.path().points()),
            0,
        ),
        Err(error) => {
            let selected = match error {
                ShortcutError::InvalidWaypoint(i) | ShortcutError::InvalidLeg(i) => i,
                _ => 0,
            };
            (
                ShortcutResult::Refused {
                    reason: error.to_string(),
                },
                vec![],
                selected,
            )
        }
    };
    let mut preview = Preview::new(
        input,
        Decision::Shortcut {
            original: stops.iter().map(|p| [p.x, p.y]).collect(),
            result,
        },
    );
    preview.selected = selected;
    let outcome = AgentOutcome::Preview { preview, route };
    Ok(batch_from_agents(id, [(agent, outcome)].into(), vec![]))
}
