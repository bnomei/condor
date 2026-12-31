//! Resolves ambiguous gate contacts by affine alignment or rational replay.
//! Replay follows the selected events within their original time and position
//! bounds. A missing certificate establishes neither collision nor clearance.

use super::*;

impl Body {
    // If both endpoints follow the same affine corner track on one axis,
    // the straight flight does too, even for irrational contact times. This
    // extends the courier's coordinate, not the gate's motion piece.
    pub(super) fn aligned(&self, id: u8, a: &Event, b: &Event, i: usize, t: i64) -> Option<i64> {
        let track = |e: &Event| {
            if let Site::Corner(owner, c) = e.site
                && owner == id
            {
                let k = self.pieces[self.pieces.partition_point(|k| k.t <= e.t.0) - 1];
                let x = k.at(0)[i] + corner(self.size, c)[i];
                Some((x, k.v[i]))
            } else {
                None
            }
        };
        let (x, v) = track(a).or_else(|| track(b))?;
        [a, b]
            .iter()
            .all(|e| track(e) == Some((x, v)) || e.p[i] - e.t.scale(v) == exact(x))
            .then_some(x + v * t)
    }
}

// Time in seconds and coordinates in tenths, all over one denominator.
#[derive(Clone, Copy)]
pub(super) struct Stamp {
    pub(super) t: i64,
    p: Pair,
    pub(super) d: i64,
}

impl Stamp {
    // Only for integer key dates and the exact sides there. Scale by d
    // before squaring so equality is meaningful even for a third of a second.
    pub(super) fn offset(self, i: usize, coordinate: i64) -> i64 {
        coordinate / CLOCK * self.d - self.p[i]
    }

    pub(super) fn radius2(self, t: i64, i: usize, side: i64) -> i64 {
        let dt = t / CLOCK * self.d - self.t;
        100 * dt * dt - self.offset(i, side).pow(2)
    }
}

fn whole_root(n: i64) -> Option<i64> {
    let r = n.checked_isqrt()?;
    (r * r == n).then_some(r)
}

impl Course {
    pub(super) fn rebuild(&self, arena: &Prefix, mut index: usize) -> Option<Stamp> {
        let mut chain = Vec::new();
        while index != 0 {
            chain.push(index);
            index = arena[index].1;
        }
        let start = Stamp {
            t: 0,
            p: self.start.map(|x| x / CLOCK),
            d: 1,
        };
        chain
            .into_iter()
            .rev()
            .try_fold(start, |s, j| self.extend(s, arena[j].0))
    }

    // Re-solve the selected event rather than rounding to a nearby rational.
    // The reduced denominator cap (1024) keeps back-extrapolated offsets
    // below 8 million in units scaled by the incoming denominator.
    pub(super) fn extend(&self, a: Stamp, e: Event) -> Option<Stamp> {
        let (t, p, d) = match e.site {
            Site::Start => return None,
            Site::Goal => {
                let p: Pair = self.goal.map(|x| x / CLOCK * a.d);
                let x = p[0] - a.p[0];
                let y = p[1] - a.p[1];
                (
                    10 * a.t + whole_root(x * x + y * y)?,
                    p.map(|x| x * 10),
                    10 * a.d,
                )
            }
            Site::Turn(id, j, face, sign) => {
                let body = &self.bodies[usize::from(id)];
                let k = body.pieces[usize::from(j)];
                let t = k.t / CLOCK * a.d;
                let i = usize::from(face / 2);
                let mut p = a.p;
                p[i] = (k.origin[i] + i64::from(face % 2) * body.size[i]) / CLOCK * a.d;
                let u = p[i] - a.p[i];
                p[1 - i] += i64::from(sign) * whole_root(100 * (t - a.t) * (t - a.t) - u * u)?;
                (t, p, a.d)
            }
            Site::Corner(id, c) => {
                let body = &self.bodies[usize::from(id)];
                // intercept() never emits a box straddling an interior key.
                let k = body.pieces[body.pieces.partition_point(|k| k.t <= e.t.0) - 1];
                let z = corner(body.size, c);
                let base: Pair = from_fn(|i| (k.at(0)[i] + z[i]) / CLOCK);
                let [x, y]: Pair = from_fn(|i| base[i] * a.d + k.v[i] * a.t - a.p[i]);
                let [u, v] = k.v;
                let f = 100 - u * u - v * v;
                let b = x * u + y * v;
                let t = a.t * f + b + whole_root(b * b + f * (x * x + y * y))?;
                let d = a.d * f;
                (t, from_fn(|i| base[i] * d + k.v[i] * t), d)
            }
        };
        let inside = |n, b: Band| mul(b.0, d) <= mul(n, CLOCK) && mul(n, CLOCK) <= mul(b.1, d);
        if t * a.d <= a.t * d
            || t > 256 * d
            || !inside(t, e.t)
            || (0..2).any(|i| p[i].abs() > 2560 * d || !inside(p[i], e.p[i]))
        {
            return None;
        }
        let mut g = d;
        for mut n in [t, p[0].abs(), p[1].abs()] {
            while n != 0 {
                (g, n) = (n, g % n);
            }
        }
        (d / g <= 1024).then_some(Stamp {
            t: t / g,
            p: p.map(|x| x / g),
            d: d / g,
        })
    }
}

impl Body {
    // Homogeneous interpolation: q<=2^20, dt<=256q, so every difference to
    // a corner is at most 5120*q*dt < 2^61. Determinants fit signed i128.
    pub(super) fn rational_hit(&self, a: Stamp, b: Stamp) -> Result<bool, Error> {
        let q = a.d * b.d;
        let begin = a.t * b.d;
        let end = b.t * a.d;
        let dt = end - begin;
        let size = self.size.map(|x| x / CLOCK * q * dt);
        for (j, k) in self.pieces.iter().enumerate() {
            let key = k.t / CLOCK * q;
            let s = begin.max(key);
            let h = self
                .pieces
                .get(j + 1)
                .map_or(end, |next| end.min(next.t / CLOCK * q));
            if s >= h {
                continue;
            }
            let relative = |t| {
                from_fn(|i| {
                    let x = a.p[i] * b.d * (end - t) + b.p[i] * a.d * (t - begin);
                    exact(x - (k.origin[i] / CLOCK * q + k.v[i] * (t - key)) * dt)
                })
            };
            if open_chord(relative(s), relative(h), size)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
