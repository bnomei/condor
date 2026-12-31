//! Prepared TRA* corridor search and portal-midpoint cache policies.
//!
//! Each TRA* builder implements [`PreparedNavmeshBuilder`] and produces a map
//! with a `search` method.
//! [`PreparedNavmesh::query`] selects endpoint cells, then [corridor BFS](super::channel_search)
//! minimizes portal hops between them. [Local refinement](super::ta_star) can
//! shorten the midpoint route without finding the shortest Euclidean path.
//! The budget applies to corridor BFS, not cache access or refinement.
//!
//! Geometry and adjacency stay fixed. Adaptive policies lock the map's cache
//! while collecting a corridor's midpoints and release it before refinement.
//! After an availability change, [materialize](crate::DynamicNavmeshState::materialize)
//! the enabled mesh and preprocess it again. Cached midpoints stay with the old map.
//!
//! | Builder | Midpoint retention |
//! | --- | --- |
//! | [`TRAStarBuilder`] | Compute per query |
//! | [`TRAStarPortalTransitionCacheBuilder`] | Eager directed `(from,to)` midpoint table |
//! | [`TRAStarWaypointDatabaseStaticBuilder`] | Eager per-cell waypoint lists |
//! | [`TRAStarWaypointDatabaseLazyQueryBuilder`] | Midpoints from the corridor's portals; no retention |
//! | [`TRAStarWaypointDatabaseAdaptiveLruBuilder`] | Single-tier LRU across queries |
//! | [`TRAStarWaypointDatabaseTwoTierLruBuilder`] | Probation → protected segmented LRU |
//! | [`TRAStarWaypointDatabaseCostAwareEvictionBuilder`] | Eviction by recency and portal length |
//! | Fixed admission, promotion and demotion builders | Minimum portal length, hit count and overflow rules |
//! | [`TRAStarWaypointDatabasePolicyProfileBuilder`] | Named combination of fixed rules |
//!
//! # Examples
//!
//! ```
//! use condor_navmesh::{
//!     Navmesh, NavmeshCell, Point2, PreparedNavmesh, PreparedNavmeshBuilder, TRAStarBuilder,
//! };
//!
//! let navmesh = Navmesh::new(
//!     vec![NavmeshCell::new(
//!         "cell-0",
//!         vec![
//!             Point2::new(0.0, 0.0),
//!             Point2::new(2.0, 0.0),
//!             Point2::new(0.0, 2.0),
//!         ],
//!     )],
//!     vec![],
//! );
//! let builder = TRAStarBuilder;
//! let prepared = builder.preprocess(&navmesh).expect("prep fails only with invalid navmesh");
//! assert_eq!(prepared.name(), "tra-star");
//! ```
use std::collections::{BTreeMap, VecDeque};

use crate::navmesh::points_equal;
use crate::{
    Navmesh, NavmeshQuery, NavmeshQueryResult, NavmeshSearchResult, Point2, PolygonPath,
    PreparedNavmesh, PreparedNavmeshBuildError, PreparedNavmeshBuilder, StaticPreparedNavmesh,
    StaticPreparedNavmeshBuilder,
};

const ADAPTIVE_LRU_CAPACITY: usize = 256;
const COST_AWARE_EVICTION_WEIGHT: f64 = 0.35;
const FIXED_ADMISSION_COST_THRESHOLD: f64 = 2.5;
const FIXED_PROMOTION_RULE_HITS: usize = 2;

/// Prepares a mesh for repeated TRA* searches without a waypoint cache.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarBuilder;

impl PreparedNavmeshBuilder for TRAStarBuilder {
    type Map = PreparedTRAStar;

    fn name(&self) -> &'static str {
        "tra-star"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = StaticPreparedNavmeshBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStar { prepared })
    }
}

/// TRA* routing on one [`StaticPreparedNavmesh`] snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedTRAStar {
    prepared: StaticPreparedNavmesh,
}

impl PreparedTRAStar {
    /// Builder for repeated queries without a midpoint cache.
    #[must_use]
    pub fn builder() -> TRAStarBuilder {
        TRAStarBuilder
    }

    /// Borrowed static prepared navmesh (adjacency / portal tables).
    #[must_use]
    pub fn prepared_navmesh(&self) -> &StaticPreparedNavmesh {
        &self.prepared
    }

    /// Routes with freshly computed portal midpoints and TA* refinement.
    ///
    /// Invalid endpoints and exhausted budgets return errors. Disconnected
    /// cells or an unwalkable midpoint route yield `NoPath` with visit stats.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(&self.prepared, query, default_midpoint_seed)
    }
}

impl PreparedNavmesh for PreparedTRAStar {
    fn name(&self) -> &'static str {
        "tra-star"
    }

    fn navmesh(&self) -> &Navmesh {
        self.prepared.navmesh()
    }

    fn locate_point(&self, point: Point2) -> Option<usize> {
        self.prepared.locate_point(point)
    }

    fn locate_cells(&self, point: Point2) -> Vec<usize> {
        self.prepared.locate_cells(point)
    }

    fn query(&self, query: NavmeshQuery) -> NavmeshQueryResult {
        self.prepared.query(query)
    }

    fn cells_connected(&self, start_cell: usize, goal_cell: usize) -> bool {
        self.prepared.cells_connected(start_cell, goal_cell)
    }

    fn neighbors(&self, cell_index: usize) -> Option<&[usize]> {
        self.prepared.neighbors(cell_index)
    }

    fn portals_from(&self, cell_index: usize) -> Option<&[crate::NavmeshPortal]> {
        self.prepared.portals_from(cell_index)
    }

    fn portal_between(&self, left_cell: usize, right_cell: usize) -> Option<crate::NavmeshPortal> {
        self.prepared.portal_between(left_cell, right_cell)
    }
}

/// Caches one midpoint per directed cell pair for the lifetime of the map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarPortalTransitionCacheBuilder;

impl PreparedNavmeshBuilder for TRAStarPortalTransitionCacheBuilder {
    type Map = PreparedTRAStarPortalTransitionCache;

    fn name(&self) -> &'static str {
        "tra-star-portal-transition-cache"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarPortalTransitionCache::from_prepared(
            prepared,
        ))
    }
}

/// Prepared TRA* with an eager map from directed cell transitions to portal midpoints.
///
/// Parallel openings share a key. The first portal in mesh order supplies
/// the midpoint, matching [`PreparedNavmesh::portal_between`].
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedTRAStarPortalTransitionCache {
    prepared: PreparedTRAStar,
    portal_transition_midpoints: BTreeMap<(usize, usize), Point2>,
}

impl PreparedTRAStarPortalTransitionCache {
    /// Builder for a midpoint table keyed by directed cell pair.
    #[must_use]
    pub fn builder() -> TRAStarPortalTransitionCacheBuilder {
        TRAStarPortalTransitionCacheBuilder
    }

    /// The same mesh and indexes without the transition cache.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Number of directed `(from_cell, to_cell)` midpoint entries retained after preprocess.
    #[must_use]
    pub fn portal_transition_count(&self) -> usize {
        self.portal_transition_midpoints.len()
    }

    /// Routes with precomputed portal-midpoint seeds and funnel string-pull.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_transitions(cells, corridor),
        )
    }

    fn from_prepared(prepared: PreparedTRAStar) -> Self {
        let mut portal_transition_midpoints = BTreeMap::new();
        for cell_index in 0..prepared.navmesh().cells().len() {
            let Some(portals) = prepared.portals_from(cell_index) else {
                continue;
            };

            for &portal in portals {
                let neighbor = if portal.left_cell == cell_index {
                    portal.right_cell
                } else {
                    portal.left_cell
                };
                portal_transition_midpoints
                    .entry((cell_index, neighbor))
                    .or_insert_with(|| crate::algorithms::channel_search::portal_midpoint(&portal));
            }
        }

        Self {
            prepared,
            portal_transition_midpoints,
        }
    }

    fn midpoint_seed_from_transitions(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        cells
            .windows(2)
            .enumerate()
            .map(|(index, pair)| {
                self.portal_transition_midpoints
                    .get(&(pair[0], pair[1]))
                    .copied()
                    .or_else(|| {
                        corridor.portals.get(index).copied().map(|portal| {
                            crate::algorithms::channel_search::portal_midpoint(&portal)
                        })
                    })
                    .unwrap_or(corridor.goal)
            })
            .collect()
    }
}

/// Eager per-cell portal-midpoint waypoint lists (full static database, no eviction).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseStaticBuilder;

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseStaticBuilder {
    type Map = PreparedTRAStarWaypointDatabaseStatic;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-static"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarWaypointDatabaseStatic::from_prepared(
            prepared,
        ))
    }
}

/// Computes midpoints for each query and keeps none of them.
///
/// Uses the same seeds as [`TRAStarBuilder`] under a distinct policy name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseLazyQueryBuilder;

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseLazyQueryBuilder {
    type Map = PreparedTRAStarWaypointDatabaseLazyQuery;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-lazy-query"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarWaypointDatabaseLazyQuery::from_prepared(
            prepared,
        ))
    }
}

/// Capacity-bounded single-tier LRU of portal midpoints across queries (recency only).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseAdaptiveLruBuilder;

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseAdaptiveLruBuilder {
    type Map = PreparedTRAStarWaypointDatabaseAdaptiveLru;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-adaptive-lru"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarWaypointDatabaseAdaptiveLru::from_prepared(
            prepared,
            ADAPTIVE_LRU_CAPACITY,
        ))
    }
}

/// Two-tier probation/protected midpoint LRU; first hit promotes into protected.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseTwoTierLruBuilder;

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseTwoTierLruBuilder {
    type Map = PreparedTRAStarWaypointDatabaseTwoTierLru;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-two-tier-lru"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarWaypointDatabaseTwoTierLru::from_prepared(
            prepared,
            ADAPTIVE_LRU_CAPACITY,
        ))
    }
}

/// Favors eviction of older entries and shorter portals, starting in probation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseCostAwareEvictionBuilder;

/// Retains midpoints only for portals at least `2.5` world units long.
///
/// Below-threshold midpoints still seed the current query; they are not stored.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder;

/// Promotes admitted midpoints on the second cache hit, excluding insertion.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseFixedPromotionRuleBuilder;

/// Applies fixed admission and promotion but evicts the least recently used
/// protected entry on overflow instead of returning it to probation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabaseFixedDemotionRuleBuilder;

/// Named rules for midpoint admission, promotion and protected overflow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TRAStarWaypointDatabasePolicyProfile {
    /// Admits portals at least `2.5` world units long, promotes after two probation
    /// hits and evicts the least recently used protected entry on overflow.
    #[default]
    V1,
}

impl TRAStarWaypointDatabasePolicyProfile {
    /// Stable algorithm name string for this profile (matches builder `name()`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::V1 => "tra-star-waypoint-database-policy-profile-v1",
        }
    }

    /// Minimum portal length in world units for cache admission.
    #[must_use]
    pub const fn admission_cost_threshold(self) -> f64 {
        match self {
            Self::V1 => FIXED_ADMISSION_COST_THRESHOLD,
        }
    }

    /// Probation hits required before promoting a midpoint into the protected tier.
    #[must_use]
    pub const fn promotion_hits_required(self) -> usize {
        match self {
            Self::V1 => FIXED_PROMOTION_RULE_HITS,
        }
    }
}

/// Prepares TRA* with the cache rules and algorithm name of a
/// [`TRAStarWaypointDatabasePolicyProfile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TRAStarWaypointDatabasePolicyProfileBuilder {
    profile: TRAStarWaypointDatabasePolicyProfile,
}

impl TRAStarWaypointDatabasePolicyProfileBuilder {
    /// Builds with the given named policy profile.
    #[must_use]
    pub const fn new(profile: TRAStarWaypointDatabasePolicyProfile) -> Self {
        Self { profile }
    }

    /// Policy profile this builder will materialize.
    #[must_use]
    pub const fn policy_profile(self) -> TRAStarWaypointDatabasePolicyProfile {
        self.profile
    }
}

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseCostAwareEvictionBuilder {
    type Map = PreparedTRAStarWaypointDatabaseCostAwareEviction;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-cost-aware-eviction"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(
            PreparedTRAStarWaypointDatabaseCostAwareEviction::from_prepared(
                prepared,
                ADAPTIVE_LRU_CAPACITY,
            ),
        )
    }
}

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder {
    type Map = PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-fixed-admission-threshold"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(
            PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold::from_prepared(
                prepared,
                ADAPTIVE_LRU_CAPACITY,
                FIXED_ADMISSION_COST_THRESHOLD,
            ),
        )
    }
}

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseFixedPromotionRuleBuilder {
    type Map = PreparedTRAStarWaypointDatabaseFixedPromotionRule;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-fixed-promotion-rule"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(
            PreparedTRAStarWaypointDatabaseFixedPromotionRule::from_prepared(
                prepared,
                ADAPTIVE_LRU_CAPACITY,
                FIXED_ADMISSION_COST_THRESHOLD,
                FIXED_PROMOTION_RULE_HITS,
            ),
        )
    }
}

impl PreparedNavmeshBuilder for TRAStarWaypointDatabaseFixedDemotionRuleBuilder {
    type Map = PreparedTRAStarWaypointDatabaseFixedDemotionRule;

    fn name(&self) -> &'static str {
        "tra-star-waypoint-database-fixed-demotion-rule"
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(
            PreparedTRAStarWaypointDatabaseFixedDemotionRule::from_prepared(
                prepared,
                ADAPTIVE_LRU_CAPACITY,
                FIXED_ADMISSION_COST_THRESHOLD,
                FIXED_PROMOTION_RULE_HITS,
            ),
        )
    }
}

impl PreparedNavmeshBuilder for TRAStarWaypointDatabasePolicyProfileBuilder {
    type Map = PreparedTRAStarWaypointDatabasePolicyProfile;

    fn name(&self) -> &'static str {
        self.profile.name()
    }

    fn preprocess(&self, navmesh: &Navmesh) -> Result<Self::Map, PreparedNavmeshBuildError> {
        let prepared = TRAStarBuilder.preprocess(navmesh)?;
        Ok(PreparedTRAStarWaypointDatabasePolicyProfile::from_prepared(
            prepared,
            self.profile,
        ))
    }
}

/// Prepared TRA* with an eager per-cell portal-midpoint waypoint database.
///
/// Each cell's midpoints follow its prepared neighbor row. Parallel openings
/// keep separate entries, and a cell-pair lookup selects the first opening in
/// mesh order, just like corridor construction. Queries never evict entries.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedTRAStarWaypointDatabaseStatic {
    prepared: PreparedTRAStar,
    offsets: Vec<usize>,
    midpoints: Vec<Point2>,
}

/// Prepared TRA* that computes midpoints on demand without cross-query retention.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedTRAStarWaypointDatabaseLazyQuery {
    prepared: PreparedTRAStar,
}

#[derive(Debug, Default)]
struct WaypointLruCache {
    entries: BTreeMap<(usize, usize), Point2>,
    order: VecDeque<(usize, usize)>,
}

impl WaypointLruCache {
    fn get(&mut self, key: (usize, usize)) -> Option<Point2> {
        let waypoint = self.entries.get(&key).copied()?;
        self.promote(key);
        Some(waypoint)
    }

    fn insert(&mut self, key: (usize, usize), waypoint: Point2, capacity: usize) {
        if self.entries.insert(key, waypoint).is_some() {
            self.promote(key);
            return;
        }

        self.order.push_back(key);
        while self.entries.len() > capacity {
            if let Some(evicted) = self.order.pop_front() {
                self.entries.remove(&evicted);
            } else {
                break;
            }
        }
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    fn promote(&mut self, key: (usize, usize)) {
        if let Some(position) = self.order.iter().position(|entry| *entry == key) {
            let _ = self.order.remove(position);
        }
        self.order.push_back(key);
    }
}

/// Prepared TRA* with a capacity-bounded single-tier LRU of portal midpoints.
///
/// Midpoints fill on first use and survive across queries until capacity eviction (recency only).
#[derive(Debug)]
pub struct PreparedTRAStarWaypointDatabaseAdaptiveLru {
    prepared: PreparedTRAStar,
    capacity: usize,
    waypoint_lru_cache: std::sync::Mutex<WaypointLruCache>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LruTier {
    Probation,
    Protected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProtectedOverflowPolicy {
    DemoteToProbation,
    EvictLeastRecentProtected,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct SegmentedWaypointEntry {
    waypoint: Point2,
    tier: LruTier,
}

#[derive(Debug, Default)]
struct WaypointSegmentedLruCache {
    entries: BTreeMap<(usize, usize), SegmentedWaypointEntry>,
    probation_order: VecDeque<(usize, usize)>,
    protected_order: VecDeque<(usize, usize)>,
}

impl WaypointSegmentedLruCache {
    fn get(&mut self, key: (usize, usize), protected_capacity: usize) -> Option<Point2> {
        let entry = *self.entries.get(&key)?;
        match entry.tier {
            LruTier::Probation => {
                Self::remove_from_order(&mut self.probation_order, key);
                if let Some(slot) = self.entries.get_mut(&key) {
                    slot.tier = LruTier::Protected;
                }
                self.protected_order.push_back(key);
                self.rebalance_protected(protected_capacity);
            }
            LruTier::Protected => {
                Self::remove_from_order(&mut self.protected_order, key);
                self.protected_order.push_back(key);
            }
        }
        Some(entry.waypoint)
    }

    fn insert(
        &mut self,
        key: (usize, usize),
        waypoint: Point2,
        capacity: usize,
        protected_capacity: usize,
    ) {
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.waypoint = waypoint;
            let _ = self.get(key, protected_capacity);
            return;
        }

        self.entries.insert(
            key,
            SegmentedWaypointEntry {
                waypoint,
                tier: LruTier::Probation,
            },
        );
        self.probation_order.push_back(key);

        self.evict_to_capacity(capacity);
        self.rebalance_protected(protected_capacity);
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    fn probation_len(&self) -> usize {
        self.probation_order.len()
    }

    fn protected_len(&self) -> usize {
        self.protected_order.len()
    }

    fn evict_to_capacity(&mut self, capacity: usize) {
        while self.entries.len() > capacity {
            let evicted = self
                .probation_order
                .pop_front()
                .or_else(|| self.protected_order.pop_front());
            if let Some(key) = evicted {
                self.entries.remove(&key);
            } else {
                break;
            }
        }
    }

    fn rebalance_protected(&mut self, protected_capacity: usize) {
        while self.protected_order.len() > protected_capacity {
            let Some(demoted) = self.protected_order.pop_front() else {
                break;
            };

            if let Some(entry) = self.entries.get_mut(&demoted) {
                entry.tier = LruTier::Probation;
                Self::remove_from_order(&mut self.probation_order, demoted);
                self.probation_order.push_back(demoted);
            }
        }
    }

    fn remove_from_order(order: &mut VecDeque<(usize, usize)>, key: (usize, usize)) {
        if let Some(position) = order.iter().position(|entry| *entry == key) {
            let _ = order.remove(position);
        }
    }
}

/// Prepared TRA* with probation/protected two-tier LRU midpoint cache.
///
/// First hit promotes probation → protected; protected overflow demotes to probation.
#[derive(Debug)]
pub struct PreparedTRAStarWaypointDatabaseTwoTierLru {
    prepared: PreparedTRAStar,
    capacity: usize,
    protected_capacity: usize,
    waypoint_lru_cache: std::sync::Mutex<WaypointSegmentedLruCache>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct CostAwareWaypointEntry {
    waypoint: Point2,
    tier: LruTier,
    cost_signal: f64,
    probation_hits: usize,
}

#[derive(Debug, Default)]
struct WaypointCostAwareCache {
    entries: BTreeMap<(usize, usize), CostAwareWaypointEntry>,
    probation_order: VecDeque<(usize, usize)>,
    protected_order: VecDeque<(usize, usize)>,
}

impl WaypointCostAwareCache {
    fn get(
        &mut self,
        key: (usize, usize),
        protected_capacity: usize,
        promotion_hits_required: usize,
        overflow_policy: ProtectedOverflowPolicy,
    ) -> Option<Point2> {
        let entry = self.entries.get(&key).copied()?;
        match entry.tier {
            LruTier::Probation => {
                Self::remove_from_order(&mut self.probation_order, key);
                if entry.probation_hits + 1 >= promotion_hits_required {
                    if let Some(stored) = self.entries.get_mut(&key) {
                        stored.tier = LruTier::Protected;
                        stored.probation_hits = 0;
                    }
                    self.protected_order.push_back(key);
                    self.rebalance_protected(protected_capacity, overflow_policy);
                } else {
                    if let Some(stored) = self.entries.get_mut(&key) {
                        stored.probation_hits += 1;
                    }
                    self.probation_order.push_back(key);
                }
            }
            LruTier::Protected => {
                Self::remove_from_order(&mut self.protected_order, key);
                self.protected_order.push_back(key);
            }
        }
        Some(entry.waypoint)
    }

    fn insert(
        &mut self,
        key: (usize, usize),
        waypoint: Point2,
        cost_signal: f64,
        capacity: usize,
        protected_capacity: usize,
    ) {
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.waypoint = waypoint;
            entry.cost_signal = cost_signal;
            let _ = self.get(
                key,
                protected_capacity,
                1,
                ProtectedOverflowPolicy::DemoteToProbation,
            );
            return;
        }

        self.entries.insert(
            key,
            CostAwareWaypointEntry {
                waypoint,
                tier: LruTier::Probation,
                cost_signal,
                probation_hits: 0,
            },
        );
        self.probation_order.push_back(key);

        self.evict_to_capacity(capacity);
        self.rebalance_protected(
            protected_capacity,
            ProtectedOverflowPolicy::DemoteToProbation,
        );
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    fn probation_len(&self) -> usize {
        self.probation_order.len()
    }

    fn protected_len(&self) -> usize {
        self.protected_order.len()
    }

    fn evict_to_capacity(&mut self, capacity: usize) {
        while self.entries.len() > capacity {
            self.evict_one();
        }
    }

    fn evict_one(&mut self) {
        let from_probation = !self.probation_order.is_empty();
        let order = if from_probation {
            &self.probation_order
        } else {
            &self.protected_order
        };

        let Some((index, key)) = self.select_eviction_candidate(order) else {
            return;
        };

        if from_probation {
            let _ = self.probation_order.remove(index);
        } else {
            let _ = self.protected_order.remove(index);
        }
        self.entries.remove(&key);
    }

    fn select_eviction_candidate(
        &self,
        order: &VecDeque<(usize, usize)>,
    ) -> Option<(usize, (usize, usize))> {
        let len = order.len();
        order
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(index, key)| {
                self.entries.get(&key).map(|entry| {
                    let recency_priority = (len.saturating_sub(index)) as f64 / len.max(1) as f64;
                    let low_cost_priority = 1.0 / (1.0 + entry.cost_signal);
                    let eviction_priority = recency_priority * (1.0 - COST_AWARE_EVICTION_WEIGHT)
                        + low_cost_priority * COST_AWARE_EVICTION_WEIGHT;
                    (index, key, eviction_priority)
                })
            })
            .max_by(|(_, _, left), (_, _, right)| left.total_cmp(right))
            .map(|(index, key, _)| (index, key))
    }

    fn rebalance_protected(
        &mut self,
        protected_capacity: usize,
        overflow_policy: ProtectedOverflowPolicy,
    ) {
        while self.protected_order.len() > protected_capacity {
            let Some(demoted) = self.protected_order.pop_front() else {
                break;
            };

            match overflow_policy {
                ProtectedOverflowPolicy::DemoteToProbation => {
                    if let Some(entry) = self.entries.get_mut(&demoted) {
                        entry.tier = LruTier::Probation;
                        entry.probation_hits = 0;
                        Self::remove_from_order(&mut self.probation_order, demoted);
                        self.probation_order.push_back(demoted);
                    }
                }
                ProtectedOverflowPolicy::EvictLeastRecentProtected => {
                    self.entries.remove(&demoted);
                }
            }
        }
    }

    fn remove_from_order(order: &mut VecDeque<(usize, usize)>, key: (usize, usize)) {
        if let Some(position) = order.iter().position(|entry| *entry == key) {
            let _ = order.remove(position);
        }
    }
}

/// Prepared TRA* with eviction based on recency and portal length, not route cost.
#[derive(Debug)]
pub struct PreparedTRAStarWaypointDatabaseCostAwareEviction {
    prepared: PreparedTRAStar,
    capacity: usize,
    protected_capacity: usize,
    waypoint_cost_cache: std::sync::Mutex<WaypointCostAwareCache>,
}

/// Prepared TRA* with a minimum portal length for cache admission.
///
/// Midpoints below the threshold are still used for the current seed but are not retained.
#[derive(Debug)]
pub struct PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold {
    prepared: PreparedTRAStar,
    capacity: usize,
    protected_capacity: usize,
    admission_threshold: f64,
    waypoint_cost_cache: std::sync::Mutex<WaypointCostAwareCache>,
}

/// Prepared TRA* with a minimum portal length for admission and a hit count for promotion.
#[derive(Debug)]
pub struct PreparedTRAStarWaypointDatabaseFixedPromotionRule {
    prepared: PreparedTRAStar,
    capacity: usize,
    protected_capacity: usize,
    admission_threshold: f64,
    promotion_hits_required: usize,
    waypoint_cost_cache: std::sync::Mutex<WaypointCostAwareCache>,
}

/// Prepared TRA* that drops midpoints when the protected tier overflows.
///
/// Protected overflow evicts the least-recent protected entry rather than demoting to probation.
#[derive(Debug)]
pub struct PreparedTRAStarWaypointDatabaseFixedDemotionRule {
    prepared: PreparedTRAStar,
    capacity: usize,
    protected_capacity: usize,
    admission_threshold: f64,
    promotion_hits_required: usize,
    waypoint_cost_cache: std::sync::Mutex<WaypointCostAwareCache>,
}

/// Prepared TRA* bound to a named [`TRAStarWaypointDatabasePolicyProfile`].
///
/// V1 delegates to [`PreparedTRAStarWaypointDatabaseFixedDemotionRule`].
#[derive(Debug)]
pub struct PreparedTRAStarWaypointDatabasePolicyProfile {
    profile: TRAStarWaypointDatabasePolicyProfile,
    waypoint_policy: PreparedTRAStarWaypointDatabaseFixedDemotionRule,
}

impl PreparedTRAStarWaypointDatabaseStatic {
    /// Builder for per-cell midpoint lists in mesh portal order.
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseStaticBuilder {
        TRAStarWaypointDatabaseStaticBuilder
    }

    /// The same mesh and indexes without the midpoint lists.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Total directed midpoint entries in the eager waypoint database.
    #[must_use]
    pub fn waypoint_entry_count(&self) -> usize {
        self.midpoints.len()
    }

    /// Routes using the static waypoint database for funnel midpoint seeds.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_waypoint_database(cells, corridor),
        )
    }

    fn from_prepared(prepared: PreparedTRAStar) -> Self {
        let mut offsets = Vec::with_capacity(prepared.navmesh().cells().len());
        let mut midpoints = Vec::with_capacity(2 * prepared.navmesh().portals().len());
        for cell in 0..prepared.navmesh().cells().len() {
            offsets.push(midpoints.len());
            midpoints.extend(
                prepared
                    .portals_from(cell)
                    .expect("indexed cell")
                    .iter()
                    .map(crate::algorithms::channel_search::portal_midpoint),
            );
        }

        Self {
            prepared,
            offsets,
            midpoints,
        }
    }

    fn lookup_waypoint(&self, from_cell: usize, to_cell: usize) -> Option<Point2> {
        // Match corridor materialization: the first portal wins for parallel openings.
        let index = self
            .prepared
            .neighbors(from_cell)?
            .iter()
            .position(|&neighbor| neighbor == to_cell)?;
        Some(self.midpoints[self.offsets[from_cell] + index])
    }

    fn midpoint_seed_from_waypoint_database(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        cells
            .windows(2)
            .enumerate()
            .map(|(index, pair)| {
                self.lookup_waypoint(pair[0], pair[1])
                    .or_else(|| {
                        corridor.portals.get(index).copied().map(|portal| {
                            crate::algorithms::channel_search::portal_midpoint(&portal)
                        })
                    })
                    .unwrap_or(corridor.goal)
            })
            .collect()
    }
}

impl PreparedTRAStarWaypointDatabaseLazyQuery {
    /// Builder for per-query waypoint generation.
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseLazyQueryBuilder {
        TRAStarWaypointDatabaseLazyQueryBuilder
    }

    /// The base map used for corridor selection.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Routes with midpoints computed for this query alone.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_lazy_waypoint_database(cells, corridor),
        )
    }

    fn from_prepared(prepared: PreparedTRAStar) -> Self {
        Self { prepared }
    }

    fn midpoint_seed_from_lazy_waypoint_database(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        // Portal order here follows the corridor, not the mesh's portal list.
        cells
            .windows(2)
            .enumerate()
            .map(|(index, pair)| {
                corridor
                    .portals
                    .get(index)
                    .copied()
                    .or_else(|| self.prepared.portal_between(pair[0], pair[1]))
                    .map(|portal| crate::algorithms::channel_search::portal_midpoint(&portal))
                    .unwrap_or(corridor.goal)
            })
            .collect()
    }
}

impl PreparedTRAStarWaypointDatabaseAdaptiveLru {
    /// Builder for a single-tier midpoint LRU.
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseAdaptiveLruBuilder {
        TRAStarWaypointDatabaseAdaptiveLruBuilder
    }

    /// Searches on this base map bypass the midpoint cache.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Maximum midpoint entries retained in the adaptive LRU.
    #[must_use]
    pub fn lru_capacity(&self) -> usize {
        self.capacity
    }

    /// Midpoints currently held in the adaptive LRU (across queries).
    #[must_use]
    pub fn retained_waypoint_count(&self) -> usize {
        self.waypoint_lru_cache
            .lock()
            .expect("adaptive waypoint cache lock should not be poisoned")
            .len()
    }

    /// Routes while updating the adaptive LRU midpoint cache.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_adaptive_lru(cells, corridor),
        )
    }

    fn from_prepared(prepared: PreparedTRAStar, capacity: usize) -> Self {
        Self {
            prepared,
            capacity,
            waypoint_lru_cache: std::sync::Mutex::new(WaypointLruCache::default()),
        }
    }

    fn midpoint_seed_from_adaptive_lru(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        let mut cache = self
            .waypoint_lru_cache
            .lock()
            .expect("adaptive waypoint cache lock should not be poisoned");
        let mut seed = Vec::with_capacity(corridor.portals.len());
        for (index, pair) in cells.windows(2).enumerate() {
            let key = (pair[0], pair[1]);
            let waypoint = if let Some(cached) = cache.get(key) {
                cached
            } else if let Some(portal) = corridor
                .portals
                .get(index)
                .copied()
                .or_else(|| self.prepared.portal_between(pair[0], pair[1]))
            {
                let midpoint = crate::algorithms::channel_search::portal_midpoint(&portal);
                cache.insert(key, midpoint, self.capacity);
                midpoint
            } else {
                corridor.goal
            };
            seed.push(waypoint);
        }
        seed
    }
}

impl PreparedTRAStarWaypointDatabaseTwoTierLru {
    /// Builder for a two-tier midpoint LRU.
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseTwoTierLruBuilder {
        TRAStarWaypointDatabaseTwoTierLruBuilder
    }

    /// Searches on this base map bypass the midpoint cache.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Total midpoint capacity across probation and protected segments.
    #[must_use]
    pub fn lru_capacity(&self) -> usize {
        self.capacity
    }

    /// Maximum protected entries before demotion to probation.
    #[must_use]
    pub fn protected_segment_capacity(&self) -> usize {
        self.protected_capacity
    }

    /// Midpoints currently retained in either tier.
    #[must_use]
    pub fn retained_waypoint_count(&self) -> usize {
        self.waypoint_lru_cache
            .lock()
            .expect("segmented waypoint cache lock should not be poisoned")
            .len()
    }

    /// Midpoints currently in the probation segment.
    #[must_use]
    pub fn retained_probation_count(&self) -> usize {
        self.waypoint_lru_cache
            .lock()
            .expect("segmented waypoint cache lock should not be poisoned")
            .probation_len()
    }

    /// Midpoints currently in the protected segment.
    #[must_use]
    pub fn retained_protected_count(&self) -> usize {
        self.waypoint_lru_cache
            .lock()
            .expect("segmented waypoint cache lock should not be poisoned")
            .protected_len()
    }

    /// Routes while updating the two-tier midpoint LRU.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_two_tier_lru(cells, corridor),
        )
    }

    fn from_prepared(prepared: PreparedTRAStar, capacity: usize) -> Self {
        let protected_capacity = capacity / 2;
        Self {
            prepared,
            capacity,
            protected_capacity,
            waypoint_lru_cache: std::sync::Mutex::new(WaypointSegmentedLruCache::default()),
        }
    }

    fn midpoint_seed_from_two_tier_lru(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        let mut cache = self
            .waypoint_lru_cache
            .lock()
            .expect("segmented waypoint cache lock should not be poisoned");
        let mut seed = Vec::with_capacity(corridor.portals.len());
        for (index, pair) in cells.windows(2).enumerate() {
            let key = (pair[0], pair[1]);
            let waypoint = if let Some(cached) = cache.get(key, self.protected_capacity) {
                cached
            } else if let Some(portal) = corridor
                .portals
                .get(index)
                .copied()
                .or_else(|| self.prepared.portal_between(pair[0], pair[1]))
            {
                let midpoint = crate::algorithms::channel_search::portal_midpoint(&portal);
                cache.insert(key, midpoint, self.capacity, self.protected_capacity);
                midpoint
            } else {
                corridor.goal
            };
            seed.push(waypoint);
        }
        seed
    }
}

impl PreparedTRAStarWaypointDatabaseCostAwareEviction {
    /// Builder for eviction by recency and portal length.
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseCostAwareEvictionBuilder {
        TRAStarWaypointDatabaseCostAwareEvictionBuilder
    }

    /// Searches on this base map bypass the midpoint cache.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Total midpoint capacity before cost-weighted eviction.
    #[must_use]
    pub fn eviction_capacity(&self) -> usize {
        self.capacity
    }

    /// Maximum protected entries before demotion to probation.
    #[must_use]
    pub fn protected_segment_capacity(&self) -> usize {
        self.protected_capacity
    }

    /// Midpoints currently retained under the cost-aware policy.
    #[must_use]
    pub fn retained_waypoint_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("cost-aware waypoint cache lock should not be poisoned")
            .len()
    }

    /// Midpoints currently in probation.
    #[must_use]
    pub fn retained_probation_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("cost-aware waypoint cache lock should not be poisoned")
            .probation_len()
    }

    /// Midpoints currently in the protected segment.
    #[must_use]
    pub fn retained_protected_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("cost-aware waypoint cache lock should not be poisoned")
            .protected_len()
    }

    /// Routes while updating the cost-aware midpoint cache.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_cost_aware_eviction(cells, corridor),
        )
    }

    fn from_prepared(prepared: PreparedTRAStar, capacity: usize) -> Self {
        let protected_capacity = capacity / 2;
        Self {
            prepared,
            capacity,
            protected_capacity,
            waypoint_cost_cache: std::sync::Mutex::new(WaypointCostAwareCache::default()),
        }
    }

    fn midpoint_seed_from_cost_aware_eviction(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        let mut cache = self
            .waypoint_cost_cache
            .lock()
            .expect("cost-aware waypoint cache lock should not be poisoned");
        let mut seed = Vec::with_capacity(corridor.portals.len());
        for (index, pair) in cells.windows(2).enumerate() {
            let key = (pair[0], pair[1]);
            let waypoint = if let Some(cached) = cache.get(
                key,
                self.protected_capacity,
                1,
                ProtectedOverflowPolicy::DemoteToProbation,
            ) {
                cached
            } else if let Some(portal) = corridor
                .portals
                .get(index)
                .copied()
                .or_else(|| self.prepared.portal_between(pair[0], pair[1]))
            {
                let midpoint = crate::algorithms::channel_search::portal_midpoint(&portal);
                let cost_signal = segment_cost(portal.start, portal.end);
                cache.insert(
                    key,
                    midpoint,
                    cost_signal,
                    self.capacity,
                    self.protected_capacity,
                );
                midpoint
            } else {
                corridor.goal
            };
            seed.push(waypoint);
        }
        seed
    }
}

impl PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold {
    /// Builder for admission by portal length.
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder {
        TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
    }

    /// Searches on this base map bypass the midpoint cache.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Minimum portal length in world units for cache admission.
    #[must_use]
    pub fn admission_cost_threshold(&self) -> f64 {
        self.admission_threshold
    }

    /// Total midpoint capacity before eviction.
    #[must_use]
    pub fn eviction_capacity(&self) -> usize {
        self.capacity
    }

    /// Maximum protected entries before demotion to probation.
    #[must_use]
    pub fn protected_segment_capacity(&self) -> usize {
        self.protected_capacity
    }

    /// Retained midpoints for portals at or above the admission threshold.
    #[must_use]
    pub fn retained_waypoint_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-threshold waypoint cache lock should not be poisoned")
            .len()
    }

    /// Midpoints currently in probation.
    #[must_use]
    pub fn retained_probation_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-threshold waypoint cache lock should not be poisoned")
            .probation_len()
    }

    /// Midpoints currently in the protected segment.
    #[must_use]
    pub fn retained_protected_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-threshold waypoint cache lock should not be poisoned")
            .protected_len()
    }

    /// Routes while applying the fixed admission-threshold cache policy.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_fixed_admission_threshold(cells, corridor),
        )
    }

    fn from_prepared(prepared: PreparedTRAStar, capacity: usize, admission_threshold: f64) -> Self {
        let protected_capacity = capacity / 2;
        Self {
            prepared,
            capacity,
            protected_capacity,
            admission_threshold,
            waypoint_cost_cache: std::sync::Mutex::new(WaypointCostAwareCache::default()),
        }
    }

    fn midpoint_seed_from_fixed_admission_threshold(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        let mut cache = self
            .waypoint_cost_cache
            .lock()
            .expect("fixed-threshold waypoint cache lock should not be poisoned");
        let mut seed = Vec::with_capacity(corridor.portals.len());
        for (index, pair) in cells.windows(2).enumerate() {
            let key = (pair[0], pair[1]);
            let waypoint = if let Some(cached) = cache.get(
                key,
                self.protected_capacity,
                1,
                ProtectedOverflowPolicy::DemoteToProbation,
            ) {
                cached
            } else if let Some(portal) = corridor
                .portals
                .get(index)
                .copied()
                .or_else(|| self.prepared.portal_between(pair[0], pair[1]))
            {
                let midpoint = crate::algorithms::channel_search::portal_midpoint(&portal);
                let cost_signal = segment_cost(portal.start, portal.end);
                if cost_signal >= self.admission_threshold {
                    cache.insert(
                        key,
                        midpoint,
                        cost_signal,
                        self.capacity,
                        self.protected_capacity,
                    );
                }
                midpoint
            } else {
                corridor.goal
            };
            seed.push(waypoint);
        }
        seed
    }
}

impl PreparedTRAStarWaypointDatabaseFixedPromotionRule {
    /// Builder for promotion on repeated probation hits.
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseFixedPromotionRuleBuilder {
        TRAStarWaypointDatabaseFixedPromotionRuleBuilder
    }

    /// Searches on this base map bypass the midpoint cache.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Minimum portal length in world units for cache admission.
    #[must_use]
    pub fn admission_cost_threshold(&self) -> f64 {
        self.admission_threshold
    }

    /// Probation hits required before promoting into the protected tier.
    #[must_use]
    pub fn promotion_hits_required(&self) -> usize {
        self.promotion_hits_required
    }

    /// Total midpoint capacity before eviction.
    #[must_use]
    pub fn eviction_capacity(&self) -> usize {
        self.capacity
    }

    /// Maximum protected entries before demotion to probation.
    #[must_use]
    pub fn protected_segment_capacity(&self) -> usize {
        self.protected_capacity
    }

    /// Midpoints currently retained under the promotion rule.
    #[must_use]
    pub fn retained_waypoint_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-promotion waypoint cache lock should not be poisoned")
            .len()
    }

    /// Midpoints currently in probation.
    #[must_use]
    pub fn retained_probation_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-promotion waypoint cache lock should not be poisoned")
            .probation_len()
    }

    /// Midpoints currently in the protected segment.
    #[must_use]
    pub fn retained_protected_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-promotion waypoint cache lock should not be poisoned")
            .protected_len()
    }

    /// Routes while applying fixed admission + multi-hit promotion.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_fixed_promotion_rule(cells, corridor),
        )
    }

    fn from_prepared(
        prepared: PreparedTRAStar,
        capacity: usize,
        admission_threshold: f64,
        promotion_hits_required: usize,
    ) -> Self {
        let protected_capacity = capacity / 2;
        Self {
            prepared,
            capacity,
            protected_capacity,
            admission_threshold,
            promotion_hits_required,
            waypoint_cost_cache: std::sync::Mutex::new(WaypointCostAwareCache::default()),
        }
    }

    fn midpoint_seed_from_fixed_promotion_rule(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        let mut cache = self
            .waypoint_cost_cache
            .lock()
            .expect("fixed-promotion waypoint cache lock should not be poisoned");
        let mut seed = Vec::with_capacity(corridor.portals.len());
        for (index, pair) in cells.windows(2).enumerate() {
            let key = (pair[0], pair[1]);
            let waypoint = if let Some(cached) = cache.get(
                key,
                self.protected_capacity,
                self.promotion_hits_required,
                ProtectedOverflowPolicy::DemoteToProbation,
            ) {
                cached
            } else if let Some(portal) = corridor
                .portals
                .get(index)
                .copied()
                .or_else(|| self.prepared.portal_between(pair[0], pair[1]))
            {
                let midpoint = crate::algorithms::channel_search::portal_midpoint(&portal);
                let cost_signal = segment_cost(portal.start, portal.end);
                if cost_signal >= self.admission_threshold {
                    cache.insert(
                        key,
                        midpoint,
                        cost_signal,
                        self.capacity,
                        self.protected_capacity,
                    );
                }
                midpoint
            } else {
                corridor.goal
            };
            seed.push(waypoint);
        }
        seed
    }
}

impl PreparedTRAStarWaypointDatabaseFixedDemotionRule {
    /// Builder for eviction on protected overflow.
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabaseFixedDemotionRuleBuilder {
        TRAStarWaypointDatabaseFixedDemotionRuleBuilder
    }

    /// Searches on this base map bypass the midpoint cache.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        &self.prepared
    }

    /// Minimum portal length in world units for cache admission.
    #[must_use]
    pub fn admission_cost_threshold(&self) -> f64 {
        self.admission_threshold
    }

    /// Probation hits required before promoting into the protected tier.
    #[must_use]
    pub fn promotion_hits_required(&self) -> usize {
        self.promotion_hits_required
    }

    /// Total midpoint capacity before eviction.
    #[must_use]
    pub fn eviction_capacity(&self) -> usize {
        self.capacity
    }

    /// Maximum protected entries before eviction from that tier.
    #[must_use]
    pub fn protected_segment_capacity(&self) -> usize {
        self.protected_capacity
    }

    /// Midpoints currently retained under the demotion rule.
    #[must_use]
    pub fn retained_waypoint_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-demotion waypoint cache lock should not be poisoned")
            .len()
    }

    /// Midpoints currently in probation.
    #[must_use]
    pub fn retained_probation_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-demotion waypoint cache lock should not be poisoned")
            .probation_len()
    }

    /// Midpoints currently in the protected segment.
    #[must_use]
    pub fn retained_protected_count(&self) -> usize {
        self.waypoint_cost_cache
            .lock()
            .expect("fixed-demotion waypoint cache lock should not be poisoned")
            .protected_len()
    }

    /// Routes while evicting the least recently used protected midpoint on overflow.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        search_with_midpoint_seed(
            self.prepared.prepared_navmesh(),
            query,
            |corridor, cells| self.midpoint_seed_from_fixed_demotion_rule(cells, corridor),
        )
    }

    fn from_prepared(
        prepared: PreparedTRAStar,
        capacity: usize,
        admission_threshold: f64,
        promotion_hits_required: usize,
    ) -> Self {
        let protected_capacity = capacity / 2;
        Self {
            prepared,
            capacity,
            protected_capacity,
            admission_threshold,
            promotion_hits_required,
            waypoint_cost_cache: std::sync::Mutex::new(WaypointCostAwareCache::default()),
        }
    }

    fn midpoint_seed_from_fixed_demotion_rule(
        &self,
        cells: &[usize],
        corridor: &crate::navmesh::corridor::NavmeshCorridor,
    ) -> Vec<Point2> {
        let mut cache = self
            .waypoint_cost_cache
            .lock()
            .expect("fixed-demotion waypoint cache lock should not be poisoned");
        let mut seed = Vec::with_capacity(corridor.portals.len());
        for (index, pair) in cells.windows(2).enumerate() {
            let key = (pair[0], pair[1]);
            let waypoint = if let Some(cached) = cache.get(
                key,
                self.protected_capacity,
                self.promotion_hits_required,
                ProtectedOverflowPolicy::EvictLeastRecentProtected,
            ) {
                cached
            } else if let Some(portal) = corridor
                .portals
                .get(index)
                .copied()
                .or_else(|| self.prepared.portal_between(pair[0], pair[1]))
            {
                let midpoint = crate::algorithms::channel_search::portal_midpoint(&portal);
                let cost_signal = segment_cost(portal.start, portal.end);
                if cost_signal >= self.admission_threshold {
                    cache.insert(
                        key,
                        midpoint,
                        cost_signal,
                        self.capacity,
                        self.protected_capacity,
                    );
                }
                midpoint
            } else {
                corridor.goal
            };
            seed.push(waypoint);
        }
        seed
    }
}

impl PreparedTRAStarWaypointDatabasePolicyProfile {
    /// Returns a default-profile [`TRAStarWaypointDatabasePolicyProfileBuilder`].
    #[must_use]
    pub fn builder() -> TRAStarWaypointDatabasePolicyProfileBuilder {
        TRAStarWaypointDatabasePolicyProfileBuilder::default()
    }

    /// Named policy profile bound into this prepared map.
    #[must_use]
    pub fn policy_profile(&self) -> TRAStarWaypointDatabasePolicyProfile {
        self.profile
    }

    /// Searches on this base map bypass the midpoint cache.
    #[must_use]
    pub fn prepared_tra_star(&self) -> &PreparedTRAStar {
        self.waypoint_policy.prepared_tra_star()
    }

    /// Profile admission cost threshold (see [`TRAStarWaypointDatabasePolicyProfile`]).
    #[must_use]
    pub fn admission_cost_threshold(&self) -> f64 {
        self.waypoint_policy.admission_cost_threshold()
    }

    /// Profile promotion hit count.
    #[must_use]
    pub fn promotion_hits_required(&self) -> usize {
        self.waypoint_policy.promotion_hits_required()
    }

    /// Total midpoint capacity before eviction.
    #[must_use]
    pub fn eviction_capacity(&self) -> usize {
        self.waypoint_policy.eviction_capacity()
    }

    /// Maximum protected entries under the selected profile.
    #[must_use]
    pub fn protected_segment_capacity(&self) -> usize {
        self.waypoint_policy.protected_segment_capacity()
    }

    /// Midpoints currently retained under the bound profile.
    #[must_use]
    pub fn retained_waypoint_count(&self) -> usize {
        self.waypoint_policy.retained_waypoint_count()
    }

    /// Midpoints currently in probation.
    #[must_use]
    pub fn retained_probation_count(&self) -> usize {
        self.waypoint_policy.retained_probation_count()
    }

    /// Midpoints currently in the protected segment.
    #[must_use]
    pub fn retained_protected_count(&self) -> usize {
        self.waypoint_policy.retained_protected_count()
    }

    /// Routes under the bound policy profile's midpoint cache rules.
    pub fn search(&self, query: NavmeshQuery) -> NavmeshSearchResult {
        self.waypoint_policy.search(query)
    }

    fn from_prepared(
        prepared: PreparedTRAStar,
        profile: TRAStarWaypointDatabasePolicyProfile,
    ) -> Self {
        let waypoint_policy = match profile {
            TRAStarWaypointDatabasePolicyProfile::V1 => {
                PreparedTRAStarWaypointDatabaseFixedDemotionRule::from_prepared(
                    prepared,
                    ADAPTIVE_LRU_CAPACITY,
                    profile.admission_cost_threshold(),
                    profile.promotion_hits_required(),
                )
            }
        };
        Self {
            profile,
            waypoint_policy,
        }
    }
}

/// Keeps each policy's report name while reusing the base map's point-location
/// and connectivity indexes instead of the trait's default scans.
macro_rules! impl_delegating_prepared_navmesh {
    ($ty:ty, $field:ident, $name_expr:expr) => {
        impl PreparedNavmesh for $ty {
            fn name(&self) -> &'static str {
                $name_expr(self)
            }

            fn navmesh(&self) -> &Navmesh {
                self.$field.navmesh()
            }

            fn locate_point(&self, point: Point2) -> Option<usize> {
                self.$field.locate_point(point)
            }

            fn locate_cells(&self, point: Point2) -> Vec<usize> {
                self.$field.locate_cells(point)
            }

            fn query(&self, query: NavmeshQuery) -> NavmeshQueryResult {
                self.$field.query(query)
            }

            fn cells_connected(&self, start_cell: usize, goal_cell: usize) -> bool {
                self.$field.cells_connected(start_cell, goal_cell)
            }

            fn neighbors(&self, cell_index: usize) -> Option<&[usize]> {
                self.$field.neighbors(cell_index)
            }

            fn portals_from(&self, cell_index: usize) -> Option<&[crate::NavmeshPortal]> {
                self.$field.portals_from(cell_index)
            }

            fn portal_between(
                &self,
                left_cell: usize,
                right_cell: usize,
            ) -> Option<crate::NavmeshPortal> {
                self.$field.portal_between(left_cell, right_cell)
            }
        }
    };
}

impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabaseStatic,
    prepared,
    |_| "tra-star-waypoint-database-static"
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabaseLazyQuery,
    prepared,
    |_| "tra-star-waypoint-database-lazy-query"
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabaseAdaptiveLru,
    prepared,
    |_| "tra-star-waypoint-database-adaptive-lru"
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabaseTwoTierLru,
    prepared,
    |_| "tra-star-waypoint-database-two-tier-lru"
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabaseCostAwareEviction,
    prepared,
    |_| "tra-star-waypoint-database-cost-aware-eviction"
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabaseFixedAdmissionThreshold,
    prepared,
    |_| "tra-star-waypoint-database-fixed-admission-threshold"
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabaseFixedPromotionRule,
    prepared,
    |_| "tra-star-waypoint-database-fixed-promotion-rule"
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabaseFixedDemotionRule,
    prepared,
    |_| "tra-star-waypoint-database-fixed-demotion-rule"
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarWaypointDatabasePolicyProfile,
    waypoint_policy,
    |this: &Self| this.profile.name()
);
impl_delegating_prepared_navmesh!(
    PreparedTRAStarPortalTransitionCache,
    prepared,
    |_| "tra-star-portal-transition-cache"
);

fn search_with_midpoint_seed(
    prepared: &StaticPreparedNavmesh,
    query: NavmeshQuery,
    midpoint_seed_builder: impl Fn(&crate::navmesh::corridor::NavmeshCorridor, &[usize]) -> Vec<Point2>,
) -> NavmeshSearchResult {
    let (start_cell, goal_cell) = match prepared.query(query) {
        NavmeshQueryResult::Connected {
            start_cell,
            goal_cell,
        } => (start_cell, goal_cell),
        NavmeshQueryResult::InvalidStart => {
            return Err(crate::NavmeshSearchError::InvalidStart { point: query.start });
        }
        NavmeshQueryResult::InvalidGoal => {
            return Err(crate::NavmeshSearchError::InvalidGoal { point: query.goal });
        }
        NavmeshQueryResult::NoPath { .. } => return crate::navmesh::search_not_found(0),
    };

    if points_equal(query.start, query.goal) {
        return crate::navmesh::search_found(
            PolygonPath::from_points(vec![query.start])
                .expect("polygon path contains at least one point"),
            1,
        );
    }

    let (Some(cells), visited_nodes) = super::channel_search::corridor_bfs_sorted(
        prepared.navmesh().cells().len(),
        start_cell,
        goal_cell,
        query.budget,
        |cell| prepared.sorted_neighbors(cell),
    )?
    else {
        return crate::navmesh::search_not_found(0);
    };

    let Some(corridor) = prepared.materialize_owned_corridor(query.start, query.goal, cells) else {
        return crate::navmesh::search_not_found(visited_nodes);
    };

    // Refine a query-local seed: a portal endpoint chosen for this turn must
    // never replace the cached midpoint for a future query.
    let midpoint_seed = midpoint_seed_builder(&corridor, &corridor.cells);
    let accel = prepared.walk_accel();
    super::ta_star::search_refined_corridor(
        prepared.navmesh(),
        &corridor,
        midpoint_seed,
        visited_nodes,
        Some(&accel),
    )
}

fn default_midpoint_seed(
    corridor: &crate::navmesh::corridor::NavmeshCorridor,
    _cells: &[usize],
) -> Vec<Point2> {
    corridor
        .portals
        .iter()
        .map(crate::algorithms::channel_search::portal_midpoint)
        .collect()
}

fn segment_cost(a: Point2, b: Point2) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}
