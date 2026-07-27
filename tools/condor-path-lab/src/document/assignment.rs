//! Agent→Goal resolution: explicit EntityRef, sole goal, seeded random fallback.
//!
//! Builds a per-Agent [`ResolvedGoal`] map for planar execution without mutating
//! LDtk. Prefer the Agent's Goal EntityRef when valid; otherwise sole-goal or a
//! seeded ChaCha8 draw among Goals. Session-only identifier remaps live in
//! [`AssignmentConfig`].

use std::{collections::BTreeMap, fmt};

use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use super::ldtk::EntityView;

/// Session-only identifier mapping for Agent / Goal / Goal field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignmentConfig {
    /// Entity identifier treated as Agent (default `"Agent"`).
    pub agent_identifier: String,
    /// Entity identifier treated as Goal (default `"Goal"`).
    pub goal_identifier: String,
    /// Agent field that holds an EntityRef to a Goal (default `"Goal"`).
    pub goal_field_identifier: String,
}

impl Default for AssignmentConfig {
    fn default() -> Self {
        Self {
            agent_identifier: "Agent".into(),
            goal_identifier: "Goal".into(),
            goal_field_identifier: "Goal".into(),
        }
    }
}

/// Resolved Goal choice or a per-Agent planar-execution error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedGoal {
    /// Agent's Goal EntityRef points at a valid same-level Goal.
    Explicit(String),
    /// Exactly one Goal exists on the level; used when the ref is empty.
    SoleGoal(String),
    /// Multi-goal fallback drawn with the session seed.
    SeededRandom(String),
    /// Agent cannot participate; see [`AssignmentError`].
    Invalid(AssignmentError),
}

/// Why an Agent cannot participate in planar execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssignmentError {
    /// Level has no Goal entities under the current identifier map.
    NoGoals,
    /// EntityRef target is missing or not on this level.
    DanglingRef { agent_iid: String, goal_iid: String },
    /// EntityRef target exists but is not a Goal role.
    WrongRole {
        agent_iid: String,
        target_iid: String,
    },
    /// Goal EntityRef targets a different level (unsupported).
    CrossLevel { agent_iid: String, detail: String },
    /// Goal field is an array EntityRef (unsupported; single ref only).
    ArrayRef { agent_iid: String },
    /// Goal field type or value is not a usable EntityRef.
    InvalidField { agent_iid: String, detail: String },
}

impl fmt::Display for AssignmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoGoals => write!(f, "no Goal entities available"),
            Self::DanglingRef {
                agent_iid,
                goal_iid,
            } => {
                write!(f, "agent {agent_iid} Goal ref {goal_iid} does not exist")
            }
            Self::WrongRole {
                agent_iid,
                target_iid,
            } => write!(
                f,
                "agent {agent_iid} Goal ref {target_iid} is not a Goal entity"
            ),
            Self::CrossLevel { agent_iid, detail } => {
                write!(f, "agent {agent_iid} cross-level Goal ref: {detail}")
            }
            Self::ArrayRef { agent_iid } => {
                write!(f, "agent {agent_iid} Goal field is an array (unsupported)")
            }
            Self::InvalidField { agent_iid, detail } => {
                write!(f, "agent {agent_iid} Goal field invalid: {detail}")
            }
        }
    }
}

impl std::error::Error for AssignmentError {}

/// Current assignment seed, resolved map, and config.
#[derive(Debug, Clone)]
pub struct AssignmentState {
    /// Session-only Agent/Goal identifier mapping.
    pub config: AssignmentConfig,
    /// Seed for multi-goal random fallback (never written to LDtk).
    pub seed: u64,
    /// Monotonic revision bumped when resolution inputs change.
    pub revision: u64,
    /// Per-Agent iid → resolved Goal or error.
    pub resolved: BTreeMap<String, ResolvedGoal>,
    /// When set, only these Agent iids participate in solver pair collection.
    ///
    /// Used by headless `--run --agent` filters. `None` means every Agent on the
    /// active level participates (normal TUI behaviour).
    pub participant_filter: Option<std::collections::BTreeSet<String>>,
}

impl AssignmentState {
    /// Builds an empty assignment state; call `resolve_assignments` (or
    /// `WorldSession::refresh_assignments`) to fill `resolved`.
    ///
    /// The seed drives only seeded-random Goal picks when an Agent has no
    /// explicit EntityRef and more than one Goal exists. It never dirties LDtk.
    pub fn new(config: AssignmentConfig, seed: u64) -> Self {
        Self {
            config,
            seed,
            revision: 0,
            resolved: BTreeMap::new(),
            participant_filter: None,
        }
    }

    /// True when `agent_iid` should participate in the current run.
    pub fn participates(&self, agent_iid: &str) -> bool {
        self.participant_filter
            .as_ref()
            .is_none_or(|filter| filter.contains(agent_iid))
    }
}

/// Sorts Agent/Goal IIDs, then resolves each Agent using the frozen priority rules.
pub fn resolve_assignments(
    agents: &[EntityView],
    goals: &[EntityView],
    config: &AssignmentConfig,
    seed: u64,
) -> BTreeMap<String, ResolvedGoal> {
    let mut entities = agents.to_vec();
    entities.extend_from_slice(goals);
    resolve_assignments_with_entities(agents, goals, &entities, config, seed)
}

/// Resolves assignments using the complete project entity index so that a
/// dangling reference, a wrong-role target, and a target in another level or
/// world remain distinct user-facing errors.
pub fn resolve_assignments_with_entities(
    agents: &[EntityView],
    goals: &[EntityView],
    all_entities: &[EntityView],
    config: &AssignmentConfig,
    seed: u64,
) -> BTreeMap<String, ResolvedGoal> {
    let mut agent_list: Vec<&EntityView> = agents.iter().collect();
    let mut goal_list: Vec<&EntityView> = goals.iter().collect();
    agent_list.sort_by(|a, b| a.iid.cmp(&b.iid));
    goal_list.sort_by(|a, b| a.iid.cmp(&b.iid));

    let goal_iids: Vec<String> = goal_list.iter().map(|g| g.iid.clone()).collect();
    let goal_set: std::collections::BTreeSet<&str> = goal_iids.iter().map(String::as_str).collect();

    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut out = BTreeMap::new();

    for agent in agent_list {
        let resolved = match read_explicit_goal(agent, config) {
            ExplicitRead::None => {
                if goal_iids.is_empty() {
                    ResolvedGoal::Invalid(AssignmentError::NoGoals)
                } else if goal_iids.len() == 1 {
                    ResolvedGoal::SoleGoal(goal_iids[0].clone())
                } else {
                    let idx = rng.random_range(0..goal_iids.len());
                    ResolvedGoal::SeededRandom(goal_iids[idx].clone())
                }
            }
            ExplicitRead::Null => {
                // Explicit null behaves like unlinked for fallback rules.
                if goal_iids.is_empty() {
                    ResolvedGoal::Invalid(AssignmentError::NoGoals)
                } else if goal_iids.len() == 1 {
                    ResolvedGoal::SoleGoal(goal_iids[0].clone())
                } else {
                    let idx = rng.random_range(0..goal_iids.len());
                    ResolvedGoal::SeededRandom(goal_iids[idx].clone())
                }
            }
            ExplicitRead::Array => ResolvedGoal::Invalid(AssignmentError::ArrayRef {
                agent_iid: agent.iid.clone(),
            }),
            ExplicitRead::Invalid(detail) => ResolvedGoal::Invalid(AssignmentError::InvalidField {
                agent_iid: agent.iid.clone(),
                detail,
            }),
            ExplicitRead::Iid {
                goal_iid,
                level_iid,
                world_iid,
            } => {
                if level_iid
                    .as_deref()
                    .is_some_and(|level| level != agent.level_iid)
                    || world_iid
                        .as_deref()
                        .is_some_and(|world| Some(world) != agent.world_iid.as_deref())
                {
                    ResolvedGoal::Invalid(AssignmentError::CrossLevel {
                        agent_iid: agent.iid.clone(),
                        detail: "EntityRef declares another level or world".into(),
                    })
                } else if let Some(target) = all_entities.iter().find(|entity| {
                    entity.iid == goal_iid
                        && entity.level_iid == agent.level_iid
                        && entity.world_iid == agent.world_iid
                }) {
                    if target.identifier != config.goal_identifier {
                        ResolvedGoal::Invalid(AssignmentError::WrongRole {
                            agent_iid: agent.iid.clone(),
                            target_iid: goal_iid,
                        })
                    } else if !goal_set.contains(goal_iid.as_str()) {
                        ResolvedGoal::Invalid(AssignmentError::DanglingRef {
                            agent_iid: agent.iid.clone(),
                            goal_iid,
                        })
                    } else {
                        ResolvedGoal::Explicit(goal_iid)
                    }
                } else if all_entities.iter().any(|entity| entity.iid == goal_iid) {
                    ResolvedGoal::Invalid(AssignmentError::CrossLevel {
                        agent_iid: agent.iid.clone(),
                        detail: format!("target {goal_iid} is not on the Agent level"),
                    })
                } else {
                    ResolvedGoal::Invalid(AssignmentError::DanglingRef {
                        agent_iid: agent.iid.clone(),
                        goal_iid,
                    })
                }
            }
        };
        out.insert(agent.iid.clone(), resolved);
    }
    out
}

enum ExplicitRead {
    None,
    Null,
    Array,
    Invalid(String),
    Iid {
        goal_iid: String,
        level_iid: Option<String>,
        world_iid: Option<String>,
    },
}

fn read_explicit_goal(agent: &EntityView, config: &AssignmentConfig) -> ExplicitRead {
    let Some(field) = agent
        .fields
        .iter()
        .find(|f| f.identifier == config.goal_field_identifier)
    else {
        return ExplicitRead::None;
    };
    if field.is_array {
        return ExplicitRead::Array;
    }
    if field.type_name != "EntityRef" {
        return ExplicitRead::Invalid(format!(
            "Goal field has type {}, expected EntityRef",
            field.type_name
        ));
    }
    match &field.value {
        None => ExplicitRead::Null,
        Some(serde_json::Value::Null) => ExplicitRead::Null,
        Some(serde_json::Value::Object(map)) => {
            // Compact same-level: { "entityIid": "..." }
            if let Some(serde_json::Value::String(iid)) = map.get("entityIid") {
                return ExplicitRead::Iid {
                    goal_iid: iid.clone(),
                    level_iid: map
                        .get("levelIid")
                        .and_then(|value| value.as_str())
                        .map(str::to_string),
                    world_iid: map
                        .get("worldIid")
                        .and_then(|value| value.as_str())
                        .map(str::to_string),
                };
            }
            ExplicitRead::Invalid("EntityRef object missing entityIid".into())
        }
        Some(other) => ExplicitRead::Invalid(format!("unexpected Goal field value: {other}")),
    }
}

/// Advances the assignment seed and revision; does not dirty LDtk.
pub fn reroll_assignment_seed(state: &mut AssignmentState) {
    state.seed = state.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    state.revision = state.revision.wrapping_add(1);
}

impl ResolvedGoal {
    /// Goal entity iid when this Agent can participate in planar execution.
    ///
    /// Returns `None` for `Invalid`, including dangling refs, wrong-role
    /// targets, cross-level EntityRefs, and empty Goal sets.
    pub fn goal_iid(&self) -> Option<&str> {
        match self {
            Self::Explicit(id) | Self::SoleGoal(id) | Self::SeededRandom(id) => Some(id.as_str()),
            Self::Invalid(_) => None,
        }
    }

    /// Short UI tag for how the Goal was chosen: explicit EntityRef, sole Goal
    /// on the level, assignment-seed random among Goals, or invalid.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Explicit(_) => "explicit",
            Self::SoleGoal(_) => "sole",
            Self::SeededRandom(_) => "seeded",
            Self::Invalid(_) => "invalid",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::ldtk::{EntityView, FieldView};

    fn entity(id: &str, iid: &str, fields: Vec<FieldView>) -> EntityView {
        EntityView {
            iid: iid.into(),
            identifier: id.into(),
            level_iid: "level-a".into(),
            world_iid: None,
            px: (0, 0),
            grid: (0, 0),
            pivot: (0.5, 1.0),
            width: 16,
            height: 16,
            fields,
        }
    }

    #[test]
    fn explicit_wins_over_seed() {
        let agents = vec![entity(
            "Agent",
            "a1",
            vec![FieldView {
                identifier: "Goal".into(),
                type_name: "EntityRef".into(),
                def_uid: 1,
                can_be_null: true,
                is_array: false,
                array_min_length: None,
                array_max_length: None,
                value: Some(serde_json::json!({"entityIid": "g2"})),
                real_editor_values: serde_json::json!([]),
            }],
        )];
        let goals = vec![entity("Goal", "g1", vec![]), entity("Goal", "g2", vec![])];
        let resolved = resolve_assignments(&agents, &goals, &AssignmentConfig::default(), 42);
        assert_eq!(
            resolved.get("a1"),
            Some(&ResolvedGoal::Explicit("g2".into()))
        );
    }

    #[test]
    fn sole_goal_shared() {
        let agents = vec![entity("Agent", "a1", vec![]), entity("Agent", "a2", vec![])];
        let goals = vec![entity("Goal", "g1", vec![])];
        let resolved = resolve_assignments(&agents, &goals, &AssignmentConfig::default(), 1);
        assert_eq!(
            resolved.get("a1"),
            Some(&ResolvedGoal::SoleGoal("g1".into()))
        );
        assert_eq!(
            resolved.get("a2"),
            Some(&ResolvedGoal::SoleGoal("g1".into()))
        );
    }

    #[test]
    fn seeded_is_stable_for_seed() {
        let agents = vec![entity("Agent", "a1", vec![]), entity("Agent", "a2", vec![])];
        let goals = vec![
            entity("Goal", "g1", vec![]),
            entity("Goal", "g2", vec![]),
            entity("Goal", "g3", vec![]),
        ];
        let a = resolve_assignments(&agents, &goals, &AssignmentConfig::default(), 99);
        let b = resolve_assignments(&agents, &goals, &AssignmentConfig::default(), 99);
        assert_eq!(a, b);
    }

    #[test]
    fn all_entity_index_distinguishes_wrong_role_and_cross_level() {
        let linked_agent = entity(
            "Agent",
            "a1",
            vec![FieldView {
                identifier: "Goal".into(),
                type_name: "EntityRef".into(),
                def_uid: 1,
                can_be_null: true,
                is_array: false,
                array_min_length: None,
                array_max_length: None,
                value: Some(serde_json::json!({"entityIid": "obstacle"})),
                real_editor_values: serde_json::json!([]),
            }],
        );
        let goal = entity("Goal", "g1", vec![]);
        let wrong_role = entity("Obstacle", "obstacle", vec![]);
        let resolved = resolve_assignments_with_entities(
            std::slice::from_ref(&linked_agent),
            std::slice::from_ref(&goal),
            &[linked_agent.clone(), goal.clone(), wrong_role],
            &AssignmentConfig::default(),
            1,
        );
        assert!(matches!(
            resolved.get("a1"),
            Some(ResolvedGoal::Invalid(AssignmentError::WrongRole { .. }))
        ));

        let mut foreign_goal = goal;
        foreign_goal.level_iid = "level-b".into();
        let mut cross_agent = linked_agent;
        cross_agent.fields[0].value = Some(serde_json::json!({"entityIid": "g1"}));
        let resolved = resolve_assignments_with_entities(
            std::slice::from_ref(&cross_agent),
            &[],
            &[cross_agent.clone(), foreign_goal],
            &AssignmentConfig::default(),
            1,
        );
        assert!(matches!(
            resolved.get("a1"),
            Some(ResolvedGoal::Invalid(AssignmentError::CrossLevel { .. }))
        ));
    }
}
