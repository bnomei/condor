//! Flat/cone interval successors, turn roots, goal candidates, and dominance.

use std::cell::Cell;
use std::collections::HashMap;

use crate::{Grid, polygonal::Point2};

use super::{
    diagnostics::AnyaDiagnostics,
    geometry::{
        IntervalKind, best_interval_goal_candidate, interval_state_key, is_turn_candidate,
        project_cone_to_row, segment_legal, split_points_for_pinch_change,
    },
    runs::{RowRun, RowRunIndex},
    state::{HeapEntry, IntervalState, StateArena, StateId, heap_entry_for},
};

#[derive(Debug, Clone, Copy, PartialEq)]
struct IntervalSpan {
    left: f64,
    right: f64,
}

#[derive(Clone, Hash, PartialEq, Eq)]
pub(crate) struct DominanceKey {
    row: i32,
    root_x: i32,
    root_y: i32,
    kind: IntervalKind,
    left: i32,
    right: i32,
}

pub struct SuccessorContext<'a> {
    pub grid: &'a Grid,
    pub runs: &'a RowRunIndex,
    pub goal: Point2,
    pub arena: &'a mut StateArena,
    pub best_by_interval: &'a mut HashMap<DominanceKey, (f64, StateId)>,
    pub diagnostics: &'a mut AnyaDiagnostics,
    pub best_goal_cost: &'a Cell<f64>,
    pub goal_state: &'a Cell<Option<StateId>>,
    pub pending_heap: &'a mut Vec<HeapEntry>,
}

pub fn expand_state(ctx: &mut SuccessorContext<'_>, state_id: StateId, state: IntervalState) {
    ctx.diagnostics.expanded += 1;
    try_goal_on_interval(ctx, state_id, &state);
    try_goal_via_interval_point(ctx, state_id, &state);
    try_goal_from_root(ctx, state_id, &state);

    let row = state.row;
    for delta in [-1, 1] {
        let target_row = row + delta;
        if target_row < 0 || target_row as usize > ctx.runs.height() {
            continue;
        }
        project_to_row(ctx, state_id, &state, target_row);
    }

    emit_turn_successors(ctx, state_id, &state);
}

fn try_goal_on_interval(ctx: &mut SuccessorContext<'_>, state_id: StateId, state: &IntervalState) {
    let goal = ctx.goal;
    let goal_row = goal.y.round() as i32;
    if goal_row != state.row {
        return;
    }
    if goal.x + 1e-12 < state.left || goal.x > state.right + 1e-12 {
        return;
    }
    if !segment_legal(ctx.grid, state.root, goal) {
        return;
    }
    let cost = state.root_g + state.root.distance_to(goal);
    record_goal(ctx, state_id, cost);
}

fn try_goal_via_interval_point(
    ctx: &mut SuccessorContext<'_>,
    state_id: StateId,
    state: &IntervalState,
) {
    let (probe, cost) = best_interval_goal_candidate(
        state.root,
        state.root_g,
        state.row as f64,
        state.left,
        state.right,
        ctx.goal,
    );
    if !segment_legal(ctx.grid, state.root, probe) || !segment_legal(ctx.grid, probe, ctx.goal) {
        return;
    }
    record_goal(ctx, state_id, cost);
}

fn try_goal_from_root(ctx: &mut SuccessorContext<'_>, state_id: StateId, state: &IntervalState) {
    if !segment_legal(ctx.grid, state.root, ctx.goal) {
        return;
    }
    let cost = state.root_g + state.root.distance_to(ctx.goal);
    record_goal(ctx, state_id, cost);
}

fn record_goal(ctx: &mut SuccessorContext<'_>, predecessor: StateId, cost: f64) {
    ctx.diagnostics.goal_candidates += 1;
    if cost + 1e-12 < ctx.best_goal_cost.get() {
        ctx.best_goal_cost.set(cost);
        ctx.goal_state.set(Some(predecessor));
        ctx.diagnostics.goal_improvements += 1;
    }
}

fn project_to_row(
    ctx: &mut SuccessorContext<'_>,
    predecessor: StateId,
    state: &IntervalState,
    target_row: i32,
) {
    let Some((cone_left, cone_right)) = project_cone_to_row(
        state.root,
        state.row as f64,
        state.left,
        state.right,
        target_row as f64,
    ) else {
        return;
    };
    ctx.diagnostics.run_projections += 1;

    for run in ctx.runs.runs_on_row(target_row) {
        let Some(span) = intersect_spans(cone_left, cone_right, run.left, run.right) else {
            continue;
        };
        for sub in split_span(ctx.grid, target_row, span) {
            push_interval(
                ctx,
                predecessor,
                IntervalState {
                    row: target_row,
                    left: sub.left,
                    right: sub.right,
                    root: state.root,
                    root_g: state.root_g,
                    predecessor: Some(predecessor),
                    kind: IntervalKind::Cone,
                    generation: 0,
                },
            );
            ctx.diagnostics.cone_successors += 1;
            emit_turn_corners_in_span(ctx, predecessor, state, target_row, sub.left, sub.right);
        }
    }
}

fn emit_turn_successors(
    ctx: &mut SuccessorContext<'_>,
    predecessor: StateId,
    state: &IntervalState,
) {
    emit_turn_corners_in_span(ctx, predecessor, state, state.row, state.left, state.right);
}

fn emit_turn_corners_in_span(
    ctx: &mut SuccessorContext<'_>,
    predecessor: StateId,
    parent: &IntervalState,
    row: i32,
    left: f64,
    right: f64,
) {
    let vx_left = left.round() as i32;
    let vx_right = right.round() as i32;
    for vx in vx_left..=vx_right {
        if !is_turn_candidate(ctx.grid, vx, row) {
            continue;
        }
        let corner = Point2::new(vx as f64, row as f64);
        if !segment_legal(ctx.grid, parent.root, corner) {
            continue;
        }
        let new_g = parent.root_g + parent.root.distance_to(corner);
        let Some(run) = ctx.runs.run_containing(corner) else {
            continue;
        };
        let flat_left = parent.left.max(run.left).max(left);
        let flat_right = parent.right.min(run.right).min(right);
        if flat_right + 1e-12 < flat_left {
            continue;
        }
        push_interval(
            ctx,
            predecessor,
            IntervalState {
                row,
                left: flat_left,
                right: flat_right,
                root: corner,
                root_g: new_g,
                predecessor: Some(predecessor),
                kind: IntervalKind::Flat,
                generation: 0,
            },
        );
        ctx.diagnostics.flat_successors += 1;
    }
}

fn split_span(grid: &Grid, row: i32, span: IntervalSpan) -> Vec<IntervalSpan> {
    let left = span.left.round() as i32;
    let right = span.right.round() as i32;
    let mut bounds = vec![left];
    bounds.extend(split_points_for_pinch_change(grid, row, left, right));
    for x in left..=right {
        if is_turn_candidate(grid, x, row) {
            bounds.push(x);
        }
    }
    bounds.sort_unstable();
    bounds.dedup();
    bounds.push(right + 1);

    let mut out = Vec::new();
    for window in bounds.windows(2) {
        let sub_left = window[0] as f64;
        let sub_right = (window[1] - 1) as f64;
        if sub_right + 1e-12 >= sub_left {
            out.push(IntervalSpan {
                left: sub_left.max(span.left),
                right: sub_right.min(span.right),
            });
        }
    }
    if out.is_empty() {
        out.push(span);
    }
    out
}

fn intersect_spans(a0: f64, a1: f64, b0: f64, b1: f64) -> Option<IntervalSpan> {
    let left = if a0.is_finite() { a0.max(b0) } else { b0 };
    let right = if a1.is_finite() { a1.min(b1) } else { b1 };
    if right + 1e-12 < left {
        return None;
    }
    Some(IntervalSpan { left, right })
}

pub fn push_interval(ctx: &mut SuccessorContext<'_>, _predecessor: StateId, state: IntervalState) {
    ctx.diagnostics.generated += 1;
    if !state.root_g.is_finite() {
        return;
    }

    let key = DominanceKey {
        row: state.row,
        root_x: state.root.x.round() as i32,
        root_y: state.root.y.round() as i32,
        kind: state.kind,
        left: state.left.round() as i32,
        right: state.right.round() as i32,
    };

    if let Some((best_g, _)) = ctx.best_by_interval.get(&key)
        && *best_g <= state.root_g + 1e-12
    {
        ctx.diagnostics.dominated += 1;
        return;
    }

    apply_same_root_dominance(ctx, &state);

    let key_f = interval_state_key(
        state.root,
        state.root_g,
        state.row as f64,
        state.left,
        state.right,
        ctx.goal,
    );
    if !key_f.is_finite() {
        return;
    }

    let state_id = ctx.arena.push(state);
    ctx.best_by_interval.insert(key, (state.root_g, state_id));

    match state.kind {
        IntervalKind::Flat => ctx.diagnostics.flat_states += 1,
        IntervalKind::Cone => ctx.diagnostics.cone_states += 1,
    }

    ctx.diagnostics.pushed += 1;
    ctx.diagnostics.state_bytes = ctx.arena.bytes();
    ctx.pending_heap
        .push(heap_entry_for(state_id, &state, key_f));
}

fn apply_same_root_dominance(ctx: &mut SuccessorContext<'_>, state: &IntervalState) {
    let dominated_keys: Vec<DominanceKey> = ctx
        .best_by_interval
        .iter()
        .filter_map(|(key, (g, _))| {
            if key.row != state.row
                || key.root_x != state.root.x.round() as i32
                || key.root_y != state.root.y.round() as i32
                || key.kind != state.kind
            {
                return None;
            }
            let contained =
                key.left >= state.left.round() as i32 && key.right <= state.right.round() as i32;
            if contained && state.root_g <= *g + 1e-12 {
                Some(key.clone())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    for key in dominated_keys {
        ctx.best_by_interval.remove(&key);
        ctx.diagnostics.dominated += 1;
    }
}

pub fn initial_state(start: Point2, run: RowRun) -> IntervalState {
    IntervalState {
        row: start.y.round() as i32,
        left: run.left,
        right: run.right,
        root: start,
        root_g: 0.0,
        predecessor: None,
        kind: IntervalKind::Flat,
        generation: 0,
    }
}
