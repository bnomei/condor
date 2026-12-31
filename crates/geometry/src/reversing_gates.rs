//! Private `continuous/gate-contacts` search for a unit-speed point courier
//! among slower, disjoint translating rectangles. Turns have no cost and
//! touching a gate boundary is legal.
//!
//! Corner intercepts and side contacts at velocity changes are candidate
//! events. Collision tests cover each linear motion interval, not just the
//! key times. Unresolved contacts, timing uncertainty and search limits
//! return errors rather than deadline misses.

use std::{array::from_fn, cell::OnceCell, cmp::Reverse, collections::BinaryHeap};

mod contacts;

// Velocities in tenths: multiplying by a clock value gives a length directly.
const CLOCK: i64 = 100 << 28;
const TILE: i64 = 10 * CLOCK;
const MAX_GAP: i64 = 16_384;
const CAP: usize = 8192;
type Pair = [i64; 2];
type Point = [Band; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Band(i64, i64);

fn exact(x: i64) -> Band {
    Band(x, x)
}

// The float estimates each sum of products; the integer stores it modulo 2^64.
// The frame and horizon bound times by 2^43 and extrapolated lengths by 2^49.
// For sums below 2^104 the assumed rounding margin is 2^54, so an estimate
// with magnitude below WHOLE leaves room for the true value in signed i64.
#[derive(Clone, Copy)]
struct Sum(f64, i64);

const WHOLE: f64 = (1u64 << 62) as f64;

fn product(a: i64, b: i64) -> Sum {
    Sum(a as f64 * b as f64, a.wrapping_mul(b))
}

impl Sum {
    fn negative(self) -> bool {
        if self.0.abs() < WHOLE {
            self.1 < 0
        } else {
            self.0 < 0.0
        }
    }

    // Floor root and remainder. For the bounded radicands here (below 2^103),
    // the correction assumes the estimated root is at most one integer off.
    fn root(self) -> (i64, i64) {
        let r = self.0.sqrt() as i64;
        let rest = self.1.wrapping_sub(r.wrapping_mul(r));
        debug_assert!((-2 * r..=4 * r + 4).contains(&rest));
        if rest < 0 {
            (r - 1, rest + 2 * r - 1)
        } else if rest > 2 * r {
            (r + 1, rest - 2 * r - 1)
        } else {
            (r, rest)
        }
    }

    // Floor division for d > 0. The wrapped remainder corrects the estimate
    // unless it saturates at ±WHOLE, outside the supported length range.
    fn quotient(self, d: i64) -> i64 {
        let near = self.0 / d as f64;
        if near.abs() >= WHOLE {
            return near.clamp(-WHOLE, WHOLE) as i64;
        }
        let q = near as i64;
        q + self.1.wrapping_sub(q.wrapping_mul(d)).div_euclid(d)
    }

    // Enclosure of one root.
    fn sqrt(self) -> Band {
        let (r, rest) = self.root();
        Band(r, r + i64::from(rest > 0))
    }
}

impl std::ops::Add for Sum {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1.wrapping_add(b.1))
    }
}

// Has the sign of r^2 - x^2 - y^2. Near a tie the wrapped half decides.
fn lead(r: i64, [x, y]: Pair) -> f64 {
    let float = |a: i64| a as f64 * a as f64;
    let whole = |a: i64| a.wrapping_mul(a);
    let near = float(r) - float(x) - float(y);
    if near.abs() < WHOLE {
        whole(r).wrapping_sub(whole(x)).wrapping_sub(whole(y)) as f64
    } else {
        near
    }
}

// Widen before multiplying the scaled coordinates of rational contacts.
fn mul(a: i64, b: i64) -> i128 {
    i128::from(a) * i128::from(b)
}

impl Band {
    fn shift(self, x: i64) -> Self {
        Self(self.0 + x, self.1 + x)
    }

    fn scale(self, x: i64) -> Self {
        let (a, b) = (self.0 * x, self.1 * x);
        Self(a.min(b), a.max(b))
    }

    // Least and greatest distance from zero.
    fn abs(self) -> Self {
        Self(self.0.max(-self.1).max(0), self.1.max(-self.0))
    }

    fn divide(self, d: i64) -> Self {
        Self(self.0.div_euclid(d), -(-self.1).div_euclid(d))
    }

    fn times(self, b: Self) -> (i128, i128) {
        let (x, y) = (mul(self.0, b.0), mul(self.0, b.1));
        let (z, w) = (mul(self.1, b.0), mul(self.1, b.1));
        (x.min(y).min(z).min(w), x.max(y).max(z).max(w))
    }
}

impl std::ops::Add for Band {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}

impl std::ops::Sub for Band {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.1, self.1 - b.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Site {
    Start,
    Goal,
    Corner(u8, u8),
    // Body, new motion piece, side (low x, high x, low y, high y), root sign.
    Turn(u8, u8, u8, i8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Event {
    site: Site,
    t: Band,
    p: Point,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Error {
    Invalid,
    Contact,
    Root,
    Clock,
    Limit,
}

#[derive(Clone, Copy, Debug)]
struct Piece {
    t: i64,
    origin: Pair,
    v: Pair,
}

impl Piece {
    fn at(self, t: i64) -> Pair {
        from_fn(|i| self.origin[i] + (t - self.t) * self.v[i])
    }
}

struct Body {
    size: Pair,
    pieces: Vec<Piece>,
    swept: Point,
}

fn corner(size: Pair, c: u8) -> Pair {
    from_fn(|i| if c & (1 << i) == 0 { 0 } else { size[i] })
}

// Closed separation for validation. This also handles a stationary relative
// point: a zero normal never certifies a separating line.
fn separated(a: Pair, b: Pair, size: Pair) -> bool {
    if (0..2).any(|i| a[i].max(b[i]) < 0 || a[i].min(b[i]) > size[i]) {
        return true;
    }
    let sign = |c| {
        let [x, y] = corner(size, c);
        (mul(a[0] - x, b[1] - y) - mul(a[1] - y, b[0] - x)).signum()
    };
    let s = sign(0);
    s != 0 && (1..4).all(|c| sign(c) == s)
}

#[derive(Clone, Debug)]
struct Gate {
    rect: [i16; 4],
    keys: Vec<(u16, [i8; 2])>,
}

struct Course {
    start: Pair,
    goal: Pair,
    end: i64,
    bodies: Vec<Body>,
}

impl Course {
    fn new(start: [i16; 2], goal: [i16; 2], seconds: u16, gates: &[Gate]) -> Result<Self, Error> {
        let tile = |x| i64::from(x) * TILE;
        let start = start.map(tile);
        let goal = goal.map(tile);
        let end = i64::from(seconds) * CLOCK;
        let frame = 256 * TILE;
        if !(1..=256).contains(&seconds)
            || gates.len() > 128
            || start.into_iter().chain(goal).any(|x| x.abs() > frame)
        {
            return Err(Error::Invalid);
        }
        let mut bodies: Vec<Body> = Vec::with_capacity(gates.len());
        for gate in gates {
            let [x, y, r, h] = gate.rect.map(tile);
            let size = [r - x, h - y];
            if x >= r
                || y >= h
                || gate.keys.len() > 32
                || gate.keys.first().map(|k| k.0) != Some(0)
                || (x < start[0] && start[0] < r && y < start[1] && start[1] < h)
            {
                return Err(Error::Invalid);
            }
            let mut pieces = Vec::with_capacity(gate.keys.len());
            let mut origin = [x, y];
            let mut swept = [Band(x, r), Band(y, h)];
            for (i, &(date, v)) in gate.keys.iter().enumerate() {
                let stop = gate.keys.get(i + 1).map_or(seconds, |k| k.0);
                let v = v.map(i64::from);
                if date >= stop || stop > seconds || v[0] * v[0] + v[1] * v[1] >= 100 {
                    return Err(Error::Invalid);
                }
                let k = Piece {
                    t: i64::from(date) * CLOCK,
                    origin,
                    v,
                };
                let last = k.at(i64::from(stop) * CLOCK);
                if (0..2).any(|j| {
                    origin[j].min(last[j]) <= -frame || origin[j].max(last[j]) + size[j] >= frame
                }) || !separated(
                    from_fn(|j| goal[j] - origin[j]),
                    from_fn(|j| goal[j] - last[j]),
                    size,
                ) {
                    return Err(Error::Invalid);
                }
                for j in 0..2 {
                    swept[j].0 = swept[j].0.min(last[j]);
                    swept[j].1 = swept[j].1.max(last[j] + size[j]);
                }
                pieces.push(k);
                origin = last;
            }
            for other in &bodies {
                let sum = from_fn(|i| size[i] + other.size[i]);
                let (mut a, mut b, mut t) = (0, 0, 0);
                while t < end {
                    let u = pieces.get(a + 1).map_or(end, |k| k.t);
                    let v = other.pieces.get(b + 1).map_or(end, |k| k.t);
                    let rel = |s| {
                        let p = pieces[a].at(s);
                        let q = other.pieces[b].at(s);
                        from_fn(|j| p[j] + size[j] - q[j])
                    };
                    if !separated(rel(t), rel(u.min(v)), sum) {
                        return Err(Error::Invalid);
                    }
                    t = u.min(v);
                    a += usize::from(t == u);
                    b += usize::from(t == v);
                }
            }
            bodies.push(Body {
                size,
                pieces,
                swept,
            });
        }
        Ok(Self {
            start,
            goal,
            end,
            bodies,
        })
    }
}

// Separating axes of a nonzero relative chord and a rectangle. Equal limiting
// projections are legal. Uncertain axes cannot establish a penetration.
fn open_chord(a: Point, b: Point, size: Pair) -> Result<bool, Error> {
    let mut strict = true;
    for i in 0..2 {
        if a[i].1.max(b[i].1) <= 0 || a[i].0.min(b[i].0) >= size[i] {
            return Ok(false);
        }
        strict &= a[i].0.max(b[i].0) > 0 && a[i].1.min(b[i].1) < size[i];
    }
    let mut left = false;
    let mut right = false;
    let mut maybe_left = false;
    let mut maybe_right = false;
    for c in 0..4 {
        let [x, y] = corner(size, c);
        let p = a[0].shift(-x).times(b[1].shift(-y));
        let q = a[1].shift(-y).times(b[0].shift(-x));
        left |= p.0 > q.1;
        right |= p.1 < q.0;
        maybe_left |= p.1 > q.0;
        maybe_right |= p.0 < q.1;
    }
    if !maybe_left || !maybe_right {
        Ok(false)
    } else if strict && left && right {
        Ok(true)
    } else {
        Err(Error::Contact)
    }
}

// A float center and radius holding an enclosure. Ends are below 2^49, so
// only a computed center or a determinant needs a rounding margin.
#[derive(Clone, Copy)]
struct Ball(f64, f64);

impl From<Band> for Ball {
    fn from(b: Band) -> Self {
        Self((b.0 + b.1) as f64 * 0.5, (b.1 - b.0) as f64 * 0.5)
    }
}

// The floating-point filter returns None for an unresolved contact. Only
// then does the caller need the tighter integer intervals in open_chord.
#[inline(always)]
fn clear_chord(a: [Ball; 2], b: [Ball; 2], size: [f64; 2]) -> Option<bool> {
    let mut strict = true;
    for i in 0..2 {
        let (al, ah) = (a[i].0 - a[i].1, a[i].0 + a[i].1);
        let (bl, bh) = (b[i].0 - b[i].1, b[i].0 + b[i].1);
        if ah.max(bh) <= 0.0 || al.min(bl) >= size[i] {
            return Some(false);
        }
        strict &= al.max(bl) > 0.0 && ah.min(bh) < size[i];
    }
    const ROUND: f64 = 1.0 / (1u64 << 50) as f64;
    let (mut left, mut right, mut maybe_left, mut maybe_right) = (false, false, false, false);
    for (x, y) in [
        (0.0, 0.0),
        (size[0], 0.0),
        (0.0, size[1]),
        (size[0], size[1]),
    ] {
        let (ax, ay, bx, by) = (a[0].0 - x, a[1].0 - y, b[0].0 - x, b[1].0 - y);
        let (p, q) = (ax * by, ay * bx);
        let slack = (ax.abs() + a[0].1) * b[1].1
            + by.abs() * a[0].1
            + (ay.abs() + a[1].1) * b[0].1
            + bx.abs() * a[1].1;
        let slack = slack * 1.000_001 + (p.abs() + q.abs()) * ROUND;
        let det = p - q;
        left |= det > slack;
        right |= det < -slack;
        maybe_left |= det > -slack;
        maybe_right |= det < slack;
    }
    if !maybe_left || !maybe_right {
        Some(false)
    } else if strict && left && right {
        Some(true)
    } else {
        None
    }
}

impl Body {
    // The range deficit decreases strictly. Locate the affine piece before
    // solving its quadratic. The end pieces may be extrapolated for a bound,
    // never for a collision decision. Move positional error into launch time
    // by the triangle inequality, without assuming visibility is monotone.
    fn intercept(
        &self,
        id: u8,
        c: u8,
        a: &Event,
        first: usize,
        stop: &Piece,
        stamp: impl FnOnce() -> Result<contacts::Stamp, Error>,
    ) -> Result<Option<Event>, Error> {
        let z = corner(self.size, c);
        // For a key after departure, positive means the corner is in reach.
        let past =
            |k: &Piece, s: i64| lead(10 * (k.t - s), from_fn(|i| k.origin[i] + z[i] - a.p[i].0));
        // Equality assigns an intercept to the piece ending at that key.
        let reach = |mut i: usize, s: i64| {
            while let Some(k) = self.pieces.get(i + 1)
                && (k.t <= s || past(k, s) < 0.0)
            {
                i += 1;
            }
            i
        };
        let root = |k: &Piece, s: i64| {
            let p = k.at(s);
            let [x, y]: Pair = from_fn(|i| p[i] + z[i] - a.p[i].0);
            let [u, v] = k.v;
            let f = 100 - u * u - v * v;
            let b = u * x + v * y;
            let (r, rest) = (product(b, b) + product(x, f * x) + product(y, f * y)).root();
            let (q, more) = ((r + b).div_euclid(f), (r + b).rem_euclid(f));
            Band(q, q + i64::from(rest | more != 0)).shift(s)
        };
        let err = (a.p[0].1 - a.p[0].0 + a.p[1].1 - a.p[1].0 + 9) / 10;
        let s = a.t.0 - err;
        // `stop` is one tick past the limit. Equality there is already too late.
        if past(stop, s) <= 0.0 {
            return Ok(None);
        }
        // Skipping pieces before the departure's own only moves a root that
        // is no later than the departure. That is refused below either way.
        let index = reach(first, s);
        let low = root(&self.pieces[index], s);
        let hi = if err == 0 && a.t.0 == a.t.1 {
            low.1
        } else {
            let s = a.t.1 + err;
            root(&self.pieces[reach(index, s)], s).1
        };
        if hi == a.t.0 {
            return Ok(None);
        }
        if low.0 <= a.t.1 || hi - low.0 > MAX_GAP {
            return Err(Error::Clock);
        }
        // Rounded down, only an arrival at the next key itself reaches it.
        let next = index + 1;
        let j = next + usize::from(self.pieces.get(next).is_some_and(|k| k.t <= low.0));
        if let Some(&key) = self.pieces.get(j)
            && key.t < hi
        {
            let s = stamp()?;
            let p: Pair = from_fn(|i| key.origin[i] + z[i]);
            if s.radius2(key.t, 0, p[0]) != s.offset(1, p[1]).pow(2) {
                return Err(Error::Root);
            }
            return Ok(Some(Event {
                site: Site::Corner(id, c),
                t: exact(key.t),
                p: p.map(exact),
            }));
        }
        let k = self.pieces[j - 1];
        let base = k.at(low.0);
        let p = from_fn(|i| Band(0, hi - low.0).scale(k.v[i]).shift(base[i] + z[i]));
        Ok(Some(Event {
            site: Site::Corner(id, c),
            t: Band(low.0, hi),
            p,
        }))
    }

    fn relative(&self, id: u8, e: &Event, k: &Piece) -> Point {
        if let Site::Corner(owner, c) = e.site
            && owner == id
        {
            return corner(self.size, c).map(exact);
        }
        from_fn(|i| e.p[i].shift(-k.origin[i]) - e.t.shift(-k.t).scale(k.v[i]))
    }

    // The motion piece an event happens in, the later one at a key.
    fn piece(&self, t: i64) -> usize {
        self.pieces.partition_point(|k| k.t <= t) - 1
    }

    fn blocks<const REFINE: bool>(&self, id: u8, leg: &Leg) -> Result<bool, Error> {
        let Leg { a, b, hull, flight } = leg;
        if (0..2).any(|i| hull[i].1 <= self.swept[i].0 || hull[i].0 >= self.swept[i].1) {
            return Ok(false);
        }
        // Outward-rounded enclosures at a key inside the flight.
        let cut = |k: &Piece| -> Point {
            from_fn(|i| {
                if REFINE && let Some(x) = self.aligned(id, a, b, i, k.t) {
                    return exact(x - k.origin[i]);
                }
                let x = a.p[i].shift(-k.origin[i]);
                let y = b.p[i].shift(-k.origin[i]);
                // A mean weighted by the time left and the time spent, each
                // rounded outward. Both are positive at this key.
                let (left, spent) = (b.t.shift(-k.t), exact(k.t) - a.t);
                let d = b.t - a.t;
                let low = |x: i64, y: i64| {
                    let heavy = |x: i64, w: Band| product(x, if x < 0 { w.1 } else { w.0 });
                    let n = heavy(x, left) + heavy(y, spent);
                    n.quotient(if n.negative() { d.0 } else { d.1 })
                };
                let z = Band(low(x.0, y.0), -low(-x.1, -y.1));
                Band(z.0.max(x.0.min(y.0)), z.1.min(x.1.max(y.1)))
            })
        };
        let near = |k: &Piece| flight.get_or_init(|| Flight::new(a, b)).meet(k);
        let size = self.size.map(|x| x as f64);
        let first = self.piece(a.t.0);
        let mut start = self.relative(id, a, &self.pieces[first]).map(Ball::from);
        for j in first.. {
            let piece = &self.pieces[j];
            let next = self.pieces.get(j + 1).filter(|k| k.t < b.t.1);
            if next.is_some_and(|k| k.t <= a.t.1 || k.t >= b.t.0) {
                return Err(Error::Contact);
            }
            let split = match next {
                Some(k) => near(k),
                None => self.relative(id, b, piece).map(Ball::from),
            };
            let hit = clear_chord(start, split, size).map_or_else(
                || {
                    let start = if j == first {
                        self.relative(id, a, piece)
                    } else {
                        cut(piece)
                    };
                    let end = next.map_or_else(|| self.relative(id, b, piece), cut);
                    open_chord(start, end, self.size)
                },
                Ok,
            )?;
            if hit || next.is_none() {
                return Ok(hit);
            }
            start = split;
        }
        unreachable!("the last piece has no next key")
    }

    // Only a drop in outward normal speed can break local convexity.
    fn turns(
        &self,
        id: u8,
        a: &Event,
        first: usize,
        horizon: i64,
        mut offer: impl FnMut(Event),
        mut stamp: impl FnMut() -> Result<contacts::Stamp, Error>,
    ) -> Result<(), Error> {
        for (j, k) in self.pieces.iter().enumerate().skip(first + 1) {
            if k.t >= horizon {
                break;
            }
            if k.t <= a.t.1 {
                return Err(Error::Root);
            }
            for i in 0..2 {
                let before = self.pieces[j - 1].v[i];
                if before == k.v[i] {
                    continue;
                }
                let high = before > k.v[i];
                let s = k.origin[i] + if high { self.size[i] } else { 0 };
                let far = (exact(k.t) - a.t).scale(10);
                let near = a.p[i].shift(-s).abs();
                let along = 1 - i;
                let lo = k.origin[along];
                let hi = lo + self.size[along];
                // Skip a side wholly outside or wholly inside the reachable disk.
                let ends = (hi - a.p[along].0).max(a.p[along].1 - lo);
                if far.1 < near.0 || far.0 >= near.1 + ends {
                    continue;
                }
                let r = if far.0 < near.1 {
                    if stamp()?.radius2(k.t, i, s) != 0 {
                        return Err(Error::Root);
                    }
                    exact(0)
                } else {
                    let low = product(far.0 - near.1, far.0 + near.1).sqrt();
                    let high = product(far.1 - near.0, far.1 + near.0).sqrt();
                    Band(low.0, high.1)
                };
                for sign in [-1, 1] {
                    if sign == 1 && r.1 == 0 {
                        continue;
                    }
                    let x = a.p[along] + r.scale(sign);
                    if x.1 <= lo || x.0 >= hi {
                        continue;
                    }
                    if x.0 <= lo || x.1 >= hi {
                        // A root exactly at a side endpoint belongs to the
                        // corner generator. Test the selected sign as well.
                        let a = stamp()?;
                        let delta = a.offset(along, if x.0 <= lo { lo } else { hi });
                        if delta * sign >= 0 && delta * delta == a.radius2(k.t, i, s) {
                            continue;
                        }
                        return Err(Error::Root);
                    }
                    if x.1 - x.0 > 10 * MAX_GAP {
                        return Err(Error::Clock);
                    }
                    let mut p = [exact(s); 2];
                    p[along] = x;
                    offer(Event {
                        site: Site::Turn(id, j as u8, 2 * i as u8 + u8::from(high), sign as i8),
                        p,
                        t: exact(k.t),
                    });
                }
            }
        }
        Ok(())
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Work {
    departures: usize,
    intercepts: usize,
    dated: usize,
    queued: usize,
    offers: usize,
    direct: usize,
    aligned: usize,
    rational: usize,
    clocks: usize,
    roots: usize,
    replay: usize,
}

// One proposed leg with the box around both of its ends.
struct Leg<'a> {
    a: &'a Event,
    b: &'a Event,
    hull: Point,
    flight: OnceCell<Flight>,
}

// The straight line between the centers of both ends, and a radius around it
// that holds every enclosure cut from this leg at a key.
struct Flight {
    from: f64,
    start: [f64; 2],
    rate: [f64; 2],
    radius: [f64; 2],
}

impl Flight {
    // Uncertain dates move a weighted mean by at most twice its reach,
    // together below 2^49 ticks, times their share of the flight. Rounding
    // moves it by less than two ticks.
    fn new(a: &Event, b: &Event) -> Self {
        let (from, to) = (Ball::from(a.t), Ball::from(b.t));
        let (p, q) = (a.p.map(Ball::from), b.p.map(Ball::from));
        let span = to.0 - from.0;
        let blur = from.1 + to.1;
        let blur = 2.0 + blur * (1u64 << 49) as f64 / (span - blur);
        Self {
            from: from.0,
            start: from_fn(|i| p[i].0),
            rate: from_fn(|i| (q[i].0 - p[i].0) / span),
            radius: from_fn(|i| p[i].1.max(q[i].1) + blur),
        }
    }

    // Relative to the body at the start of this piece.
    fn meet(&self, k: &Piece) -> [Ball; 2] {
        let t = k.t as f64 - self.from;
        from_fn(|i| {
            let x = self.start[i] + t * self.rate[i];
            Ball(x - k.origin[i] as f64, self.radius[i])
        })
    }
}

// Bound arrival time from the nearest and farthest positions in the event box.
#[inline(always)]
fn finish(a: Event, goal: Pair) -> Band {
    let x = a.p[0].shift(-goal[0]).abs();
    let y = a.p[1].shift(-goal[1]).abs();
    let low = (product(x.0, x.0) + product(y.0, y.0)).sqrt();
    let high = (product(x.1, x.1) + product(y.1, y.1)).sqrt();
    a.t + Band(low.0, high.1).divide(10)
}

// Whether finish(a, goal).0 <= limit, without its root.
fn in_time(a: Event, goal: Pair, limit: i64) -> bool {
    let [x, y]: Pair = from_fn(|i| a.p[i].shift(-goal[i]).abs().0);
    let r = 10 * (limit + 1 - a.t.0);
    r > 0 && lead(r, [x, y]) > 0.0
}

type Answer = Result<Option<Vec<Event>>, Error>;
type Prefix = [(Event, usize)];

impl Course {
    fn blocked(
        &self,
        arena: &Prefix,
        index: usize,
        b: Event,
        work: &mut Work,
    ) -> Result<bool, Error> {
        let (a, b) = (&arena[index].0, &b);
        let hull = from_fn(|i| Band(a.p[i].0.min(b.p[i].0), a.p[i].1.max(b.p[i].1)));
        let flight = OnceCell::new();
        let leg = Leg { a, b, hull, flight };
        let mut uncertain = false;
        for (id, body) in (0..).zip(&self.bodies) {
            work.direct += 1;
            let hit = body
                .blocks::<false>(id, &leg)
                .or_else(|_| {
                    work.aligned += 1;
                    body.blocks::<true>(id, &leg)
                })
                .or_else(|_| {
                    work.rational += 1;
                    let start = self.rebuild(arena, index).ok_or(Error::Contact)?;
                    let end = self.extend(start, *b).ok_or(Error::Contact)?;
                    body.rational_hit(start, end)
                });
            match hit {
                Ok(true) => return Ok(true),
                Ok(false) => (),
                Err(_) => uncertain = true,
            }
        }
        if uncertain {
            Err(Error::Contact)
        } else {
            Ok(false)
        }
    }

    // The deadline is in centiseconds. Returned bands enclose contact times
    // and positions; their rounded endpoints are not waypoints to interpolate.
    // Ok(None) means the search finished without a route by the deadline.
    fn route(&self, cs: u16, work: &mut Work) -> Answer {
        let deadline = i64::from(cs) * (CLOCK / 100);
        if deadline > self.end {
            return Err(Error::Invalid);
        }
        let start = Event {
            site: Site::Start,
            t: exact(0),
            p: self.start.map(exact),
        };
        if self.start == self.goal {
            return Ok(Some(vec![start]));
        }
        let mut labels = vec![[self.end + 1; 4]; self.bodies.len()];
        let mut arena = Vec::with_capacity(8);
        arena.push((start, 0usize));
        let mut queue = BinaryHeap::with_capacity(8);
        // Earliest finish first, then queue order, in one word: a bound stays
        // below 2^46 and an index below CAP.
        let rank = |bound: i64, index: usize| Reverse(bound as u64 * CAP as u64 + index as u64);
        queue.push(rank(finish(start, self.goal).0, 0));
        let mut offers = Vec::new();
        let mut best = None;
        let mut limit = deadline;
        // Each body's motion rekeyed to the tick after the limit.
        let after = |limit: i64| -> Vec<Piece> {
            let t = limit + 1;
            let stop = |b: &Body| {
                let k = b.pieces[b.piece(t)];
                Piece {
                    t,
                    origin: k.at(t),
                    ..k
                }
            };
            self.bodies.iter().map(stop).collect()
        };
        let mut stops = after(limit);
        while let Some(Reverse(key)) = queue.pop() {
            let index = (key % CAP as u64) as usize;
            if key / CAP as u64 > limit as u64 {
                break;
            }
            let a = arena[index].0;
            if let Site::Corner(id, c) = a.site
                && labels[usize::from(id)][usize::from(c)] < a.t.0
            {
                continue;
            }
            work.departures += 1;
            let mut end = Event {
                site: Site::Goal,
                t: finish(a, self.goal),
                p: self.goal.map(exact),
            };
            if end.t.1 > deadline && end.t.0 <= deadline {
                work.clocks += 1;
                if let Some(s) = self
                    .rebuild(&arena, index)
                    .and_then(|s| self.extend(s, end))
                {
                    end.t = exact(s.t * CLOCK).divide(s.d);
                }
            }
            if end.t.0 <= a.t.1 || end.t.1 > self.end {
                return Err(Error::Clock);
            }
            // A legal last leg saturates the Euclidean bound for this prefix.
            if !self.blocked(&arena, index, end, work)? {
                if end.t.1 - end.t.0 > MAX_GAP || end.t.1 > deadline {
                    return Err(Error::Clock);
                }
                if best.is_none() || end.t.1 < limit {
                    limit = end.t.1;
                    stops = after(limit);
                    best = Some((end, index));
                }
                continue;
            }
            offers.clear();
            let mut stamp = || {
                work.roots += 1;
                self.rebuild(&arena, index).ok_or(Error::Root)
            };
            for ((id, body), (label, stop)) in
                (0..).zip(&self.bodies).zip(labels.iter().zip(&stops))
            {
                let first = body.piece(a.t.0);
                for (c, &upper) in (0..).zip(label) {
                    if upper <= a.t.0 || a.site == Site::Corner(id, c) {
                        continue;
                    }
                    work.intercepts += 1;
                    if let Some(b) = body.intercept(id, c, &a, first, stop, &mut stamp)?
                        && b.t.0 < upper
                        && in_time(b, self.goal, limit)
                    {
                        offers.push(b);
                    }
                }
                let mut dated = 0;
                let offer = |b| {
                    dated += 1;
                    if in_time(b, self.goal, limit) {
                        offers.push(b);
                    }
                };
                body.turns(id, &a, first, limit, offer, &mut stamp)?;
                work.dated += dated;
            }
            if offers.iter().any(|b| b.t.1 > self.end) {
                return Err(Error::Clock);
            }
            work.offers += offers.len();
            for &b in &offers {
                if self.blocked(&arena, index, b, work)? {
                    continue;
                }
                if let Site::Corner(id, c) = b.site {
                    let label = &mut labels[usize::from(id)][usize::from(c)];
                    *label = b.t.1.min(*label);
                }
                if arena.len() == CAP {
                    return Err(Error::Limit);
                }
                queue.push(rank(finish(b, self.goal).0, arena.len()));
                arena.push((b, index));
                work.queued += 1;
            }
        }
        let Some((end, mut cursor)) = best else {
            return Ok(None);
        };
        let mut path = vec![end];
        loop {
            let (e, parent) = arena[cursor];
            work.replay += 1;
            if self.blocked(&arena, cursor, *path.last().unwrap(), work)? {
                return Err(Error::Contact);
            }
            path.push(e);
            if cursor == 0 {
                break;
            }
            cursor = parent;
        }
        path.reverse();
        Ok(Some(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate(rect: [i16; 4], keys: &[(u16, [i8; 2])]) -> Gate {
        Gate {
            rect,
            keys: keys.to_vec(),
        }
    }

    fn rising() -> Gate {
        gate([-2, -11, 2, -1], &[(0, [0, 8]), (5, [0, -8])])
    }

    fn trip(map: &Course, deadline: u16) -> Answer {
        map.route(deadline, &mut Work::default())
    }

    #[test]
    fn courier_example() {
        let map = Course::new([-4, 0], [4, 0], 10, &[rising()]).unwrap();
        let path = trip(&map, 1000).unwrap().unwrap();
        assert_eq!(path.len(), 3);
        assert_eq!(path[1].site, Site::Turn(0, 1, 3, 1));
        assert_eq!(path[1].p, [exact(0), exact(3 * TILE)]);
        assert_eq!(path[1].t, exact(5 * CLOCK));
        assert_eq!(path[2].t, exact(10 * CLOCK));
        for e in path {
            println!(
                "{:?}: ({},{}) at {} s",
                e.site,
                e.p[0].0 / TILE,
                e.p[1].0 / TILE,
                e.t.0 / CLOCK
            );
        }
        assert_eq!(trip(&map, 999), Ok(None));
        println!("9.99 s: Miss");
        let sluice = Course::new(
            [-12, 0],
            [12, 0],
            40,
            &[gate([-8, -1, -6, 3], &[(0, [2, -5]), (5, [-2, -3])])],
        )
        .unwrap();
        assert_eq!(trip(&sluice, 2403), Ok(None));
        let delivery = trip(&sluice, 2404).unwrap().unwrap();
        assert_eq!(delivery[1].site, Site::Corner(0, 2));
        let arrival = delivery.last().unwrap().t;
        assert!(arrival.0 > 2403 * (CLOCK / 100) && arrival.1 <= 2404 * (CLOCK / 100));
        println!("Sluice: too late for 24.03 s. Take the upper left corner for 24.04 s.");
        println!("Arrival ticks at {CLOCK} Hz: {arrival:?}");
        let graze = Course::new(
            [0, 0],
            [23, 56],
            62,
            &[
                gate([5, 0, 7, 14], &[(0, [0, 8])]),
                gate([11, 20, 12, 21], &[(0, [0, 0])]),
            ],
        )
        .unwrap();
        let exit = trip(&graze, 6100).unwrap().unwrap();
        assert_eq!(exit.last().unwrap().t, exact(61 * CLOCK));
        assert_eq!(trip(&graze, 6099), Ok(None));
        println!("Exit: too late for 60.99 s. Skim (11,21) at 24 s and arrive at 61 s.");
    }

    #[test]
    fn two_dated_bends_distinct_motion_and_simultaneous_reversals() {
        let mut a = rising();
        a.keys.extend([(10, [0, 8]), (15, [0, -8])]);
        let b = gate([8, -19, 12, -9], &[(0, [0, 8]), (15, [0, -7])]);
        let map = Course::new([-4, 0], [14, 0], 20, &[a, b]).unwrap();
        let path = trip(&map, 2000).unwrap().unwrap();
        assert_eq!(
            path.iter().map(|e| e.t).collect::<Vec<_>>(),
            [0, 5, 15, 20].map(|s| exact(s * CLOCK))
        );
        assert_eq!(path[2].p, [exact(10 * TILE), exact(3 * TILE)]);
        assert_eq!(trip(&map, 1999), Ok(None));
    }

    #[test]
    fn touch_at_reversal_is_legal_even_without_a_bend() {
        let gate = gate([-2, -14, 2, -4], &[(0, [0, 8]), (5, [0, -8])]);
        let map = Course::new([-5, 0], [5, 0], 10, &[gate]).unwrap();
        assert_eq!(trip(&map, 1000).unwrap().unwrap().len(), 2);
        assert_eq!(trip(&map, 999), Ok(None));
    }

    #[test]
    fn validate_closed_sweeps_and_dates_before_search() {
        for bad in [
            vec![gate([-2, -1, 1, 2], &[(0, [8, 6])])],
            vec![gate([-2, -1, 1, 2], &[(0, [0, 0]), (0, [0, 3])])],
            vec![gate([2, 0, 4, 1], &[(0, [3, 0]), (5, [-3, 0])])],
            vec![
                gate([-3, -1, -2, 1], &[(0, [6, 0])]),
                gate([2, 1, 3, 2], &[(0, [-5, 0])]),
            ],
            vec![gate([250, 0, 252, 2], &[(0, [4, 0])])],
        ] {
            assert!(matches!(
                Course::new([-5, 0], [5, 0], 10, &bad),
                Err(Error::Invalid)
            ));
        }
        let map = Course::new([2, 0], [2, 0], 1, &[]).unwrap();
        assert_eq!(trip(&map, 0).unwrap().unwrap().len(), 1);
        assert_eq!(trip(&map, 101), Err(Error::Invalid));
    }

    #[test]
    fn ray_slide_first_hit_and_finite_affine_windows() {
        let at = |s| Event {
            site: Site::Goal,
            t: exact(s * CLOCK),
            p: [exact((s - 5) * TILE), exact(0)],
        };
        let a = Event {
            site: Site::Start,
            ..at(0)
        };
        for (gates, entry) in [
            (vec![rising()], 3),
            (vec![gate([-2, -4, 2, 0], &[(0, [0, 0]), (5, [0, 3])])], 5),
            (vec![gate([1, -1, 2, 1], &[(0, [0, 0]), (8, [8, 0])])], 6),
            (
                vec![
                    gate([0, -1, 1, 1], &[(0, [0, 0])]),
                    gate([5, -1, 6, 1], &[(0, [-3, 0])]),
                ],
                5,
            ),
        ] {
            let map = Course::new([-5, 0], [5, 9], 10, &gates).unwrap();
            let mut work = Work::default();
            for b in (1..=10).map(at) {
                assert_eq!(
                    map.blocked(&[(a, 0)], 0, b, &mut work),
                    Ok(b.t.0 > entry * CLOCK)
                );
            }
        }
    }
}
