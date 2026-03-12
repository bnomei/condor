# Topological Fracture Search (TFS)
## A Novel Continuous Pathfinding Algorithm

*Domain: Algorithmic Pathfinding, Graph Search, Motion Planning*

Program note:
This document is the user-authored research intake for one continuous family,
not the entire continuous roadmap.
See `docs/continuous-competitor-portfolio-v0.md` for the staged comparator
slate now planned alongside TFS.

---

### 1. Problem Space Definition & Survey of Existing Methods

#### Problem Space Definition
We define a pure environment free from artificial discretizations. 
* **Space:** Continuous $\mathbb{R}^2$ Euclidean space. Obstacles are disjoint simple polygons.
* **Agents:** Single-agent (treated as a point; obstacles are Minkowski-bloated by the agent's radius).
* **Objective:** Strict mathematical optimality (finding the exact continuous shortest path), with anytime bounded-suboptimal capabilities.
* **Constraints:** Extreme memory constraints. We refuse to pre-allocate $O(\text{Area})$ memory for grids or precompute $O(V^2)$ global visibility graphs. The environment is static but subject to localized dynamic updates.

#### Survey of Existing Families & Bottlenecks
1. **Combinatorial Graph Search (A\*, Dijkstra, JPS, Theta\*):** Discretizes space into lattices.
   * *Strengths:* Mathematically complete; leverages mature heuristics.
   * *Bottleneck:* **The Curse of Empty Space.** Memory and compute scale linearly with the volume of free space. They suffer catastrophically from "U-trap" local minima, where the algorithm must blindly evaluate thousands of empty interior cells before spilling around the edges.
2. **Sampling-Based (RRT\*, PRM):** Randomly samples configuration space.
   * *Strengths:* Scales brilliantly to high dimensions (e.g., 6-DOF robot arms).
   * *Bottleneck:* **Topological Ignorance.** Relies on probabilistic luck to navigate narrow corridors. Paths are inherently jagged, and true optimality takes asymptotic (infinite) time.
3. **Precomputed Abstractions (NavMeshes, Visibility Graphs):** Exact mathematical reductions.
   * *Strengths:* Ultra-fast runtime queries; mathematically optimal.
   * *Bottleneck:* **Rigidity.** Requires $O(V^3)$ or $O(V^2 \log V)$ precomputation. A single dynamic obstacle invalidates the precomputed mesh, requiring expensive localized rebuilding.

#### The Unsatisfactory Reality
Current exact algorithms force a harsh trilemma: we must exhaustively evaluate empty space (Grid A\*), blindly guess (RRT), or statically precompute everything (VisGraphs). Almost all search algorithms are *bottom-up*—they expand a wavefront from the start, hoping to hit the goal. We lack a truly *top-down* continuous paradigm that evaluates only the macroscopic geometry actively obstructing the ideal path.

---

### 2. Three Candidate Novel Ideas

#### Candidate 1: Boundary Integral Harmonic Routing (BIHR)
* **Core Insight:** Harmonic potential fields ($\nabla^2 u = 0$) mathematically guarantee *zero* local minima. However, solving PDEs on a dense grid is immensely slow. BIHR borrows the **Boundary Element Method (BEM)** from fluid dynamics, converting the volumetric PDE into a boundary integral. We only discretize the perimeters of obstacles.
* **Difference:** Eliminates internal volume discretization entirely while retaining the smooth, local-minima-free fluid flow of continuous fields.
* **Complexity:** Space is $O(P)$ (total obstacle perimeter). Time is $O(P^3)$ to invert the boundary matrix.
* **Best for / Failure:** Best for vast open spaces with highly complex, organic boundaries. Fails if the map contains millions of micro-obstacles, as matrix inversion scales poorly.

#### Candidate 2: Silhouette-Diffraction A\* (SDA\*)
* **Core Insight:** Treat the path as a light ray. SDA\* shoots a ray $S \to G$. If an obstacle blocks it, the algorithm computes the left/right extreme "silhouette" vertices of the occluding object relative to the current viewpoint. It branches, creating new search nodes at these silhouettes, and repeats.
* **Difference:** Lazily constructs a minimal, view-dependent Visibility Graph on the fly without exploring empty space.
* **Complexity:** Space $O(K)$ active silhouettes. Time $O(E \log N)$ where $E$ is expanded view-rays.
* **Best for / Failure:** Unbeatable for sparse continuous environments. Degrades to full VisGraph complexity in "forests" of densely packed pillars.

#### Candidate 3: Topological Fracture Search (TFS)
* **Core Insight:** Instead of expanding spatial states, TFS searches top-down in the space of *topological homotopy classes*. Initialize with a straight line $S \to G$. If it intersects an obstacle, the problem physically fractures into two distinct constraints: the path must route *Left* or *Right* around the obstacle's hull. We spawn two candidate trajectories, physically pull them taut, and push them to a Priority Queue.
* **Difference:** Unifies multi-agent Conflict-Based Search (CBS) logic with single-agent continuous geometry. It searches over macroscopic constraint deformations rather than spatial micro-steps.
* **Best for / Failure:** Outperforms in large maps with massive macro-obstacles and giant U-traps. Fails in "checkerboard" mazes where a straight line intersects hundreds of walls simultaneously.

---

### 3. Selected Algorithm: Topological Fracture Search (TFS)

#### A. Intuition
Imagine a rubber band stretched directly from Start to Goal. If a boulder is in the way, the band cannot pass through it. You must resolve this by pulling the band either around the *left* side of the boulder or the *right* side. The universe splits into two possibilities. In each universe, you let the band snap taut against the new geometric constraints. If the taut band hits another boulder, you split that universe again. You explore these possibilities in a priority queue sorted by the stretched length of the bands. The first band that clears all boulders is globally optimal.

#### B. Formal Problem Definition
Given continuous space $\mathbb{R}^2$, start $S$, goal $G$, and disjoint polygonal obstacles $\mathcal{O}$. Find a continuous piecewise-linear curve $\gamma$ from $S$ to $G$ where $\gamma \cap \text{interior}(\mathcal{O}) = \emptyset$, minimizing the Euclidean path integral $\int ||\gamma'(t)|| dt$.

#### C. Data Structures
1. **`PathNode`**:
   * `anchors`: An ordered list of obstacle vertices the path is forced to wrap around.
   * `taut_path`: The piecewise-linear polyline minimizing distance through those anchors.
   * `cost`: The exact Euclidean length of `taut_path`.
2. **`OpenList`**: Min-Priority Queue of `PathNode`s, ordered by `cost`.
3. **`BVH`**: Bounding Volume Hierarchy for $O(\log N)$ fast segment-obstacle intersection queries.
4. **`VisitedSet`**: Hash set of anchor sequences to prune redundant topological permutations.

#### D. Step-by-Step Procedure
1. **Initialize**: Create a root `PathNode` with a straight `taut_path` $S \to G$. Push to `OpenList`.
2. **Pop**: Extract the node with minimal `cost`.
3. **Intersect**: Query the BVH to find the *first* obstacle $O_{collision}$ that the `taut_path` collides with.
4. **Optimality Stop**: If no collision exists, **return `taut_path`**. It is globally optimal.
5. **Fracture (Bisect)**:
   * Find the entry and exit points where the `taut_path` pierces $O_{collision}$.
   * The polygon boundary between these points splits into a "Left/Clockwise Chain" and a "Right/Counter-Clockwise Chain".
   * **Branch Left**: Splice the CW Chain vertices into the `anchors`. Apply a Funnel Algorithm (string-pulling) to physically snap the path taut through this updated sequence (removing slack/concavities). Push to `OpenList`.
   * **Branch Right**: Splice the CCW Chain vertices. Pull taut. Push to `OpenList`.
6. **Recurse**: Loop to Step 2.

#### E. Pseudocode (Python-like)
```python
import heapq

class PathNode:
    def __init__(self, anchors, taut_path, cost):
        self.anchors = anchors
        self.taut_path = taut_path
        self.cost = cost
        
    def __lt__(self, other):
        return self.cost < other.cost

def topological_fracture_search(start, goal, bvh_obstacles):
    root_path = [start, goal]
    open_list = [
        PathNode(anchors=[start, goal], taut_path=root_path, cost=distance(start, goal))
    ]
    visited = set() 
    
    while open_list:
        curr = heapq.heappop(open_list)
        
        # O(log N) raycast against BVH
        collision = find_first_collision(curr.taut_path, bvh_obstacles)
        
        if not collision:
            return curr.taut_path # Globally optimal path found!
            
        obs, segment_idx = collision
        
        # Bisect the obstacle's perimeter relative to the colliding segment
        cw_chain, ccw_chain = split_perimeter(
            obs, curr.taut_path[segment_idx], curr.taut_path[segment_idx+1]
        )
        
        for chain in (cw_chain, ccw_chain):
            # Inject new constraint vertices into the sequence
            new_anchors = curr.anchors[:segment_idx+1] + chain + curr.anchors[segment_idx+1:]
            
            # String-pulling (Funnel algorithm) to snap the path taut in O(V) time
            new_taut_path = compute_funnel_path(new_anchors)
            
            # Prune redundant identical topological routes
            path_hash = hash(tuple(new_taut_path))
            if path_hash not in visited:
                visited.add(path_hash)
                child = PathNode(new_anchors, new_taut_path, path_length(new_taut_path))
                heapq.heappush(open_list, child)
                
    return None
