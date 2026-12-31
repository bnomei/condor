//! Per-ring checks for sealed contacts and crossings hidden by merged samples.
//!
//! A physical boundary hit either touches a seal or lies in a free edge's
//! closed tolerance band. Winding is constant in each gap between bands.
//! Comparing rational cuts on the stored coordinates preserves gaps too small
//! to represent as distinct `f64` parameters. The outer tails cannot bracket
//! an interior crossing. Passing this check alone does not establish visibility.

use super::{EPSILON, Point2, Polygon, WorldBounds, edge_lies_on_world_boundary, polygon_edges};
use std::cmp::Ordering;

impl Polygon {
    pub(crate) fn vetoes_segment(&self, start: Point2, end: Point2, bounds: WorldBounds) -> bool {
        let vertices = self.vertices();
        if vertices.len() < 3
            || vertices
                .iter()
                .chain([&start, &end])
                .any(|p| !p.x.is_finite() || !p.y.is_finite())
        {
            return false;
        }
        let ring = super::ring_bounds(vertices, 0.0);
        if start.x.max(end.x) < ring.min.x
            || start.x.min(end.x) > ring.max.x
            || start.y.max(end.y) < ring.min.y
            || start.y.min(end.y) > ring.max.y
        {
            return false;
        }

        // If the boxes meet only at a corner, an edge can reach that
        // extreme on both axes only at a vertex, and the leg at an endpoint.
        let corner_only = (start.x.max(end.x) == ring.min.x || start.x.min(end.x) == ring.max.x)
            && (start.y.max(end.y) == ring.min.y || start.y.min(end.y) == ring.max.y);

        // A supporting line also rules out interior crossings. Every
        // unmatched vertex must lie strictly on the same side of the line.
        // Each product has two subtractions and one multiplication. Leave
        // cancellation, overflow and underflow to the exact walk below.
        let mut side = None;
        let supporting = vertices.iter().all(|&p| {
            if p == start || p == end {
                return true;
            }
            let x = (end.x - start.x) * (p.y - start.y);
            let y = (end.y - start.y) * (p.x - start.x);
            let margin = 8.0 * f64::EPSILON * (x.abs() + y.abs()) + f64::MIN_POSITIVE;
            (x - y).abs() > margin && *side.get_or_insert(x > y) == (x > y)
        });
        if corner_only || supporting {
            // Contact is possible only at a matched endpoint or on an
            // edge joining two of them. Distant seals cannot block the leg.
            return polygon_edges(vertices).any(|(a, b)| {
                (a == start || a == end || b == start || b == end)
                    && edge_lies_on_world_boundary(a, b, bounds)
            });
        }

        // One binary scale for coordinates. Cross, dot and their tolerance
        // share its square. Never round a cut to a representable parameter.
        let scale = vertices
            .iter()
            .chain([&start, &end])
            .flat_map(|p| [p.x, p.y])
            .filter(|&x| x != 0.0)
            .map(exponent)
            .fold(exponent(EPSILON), i32::min);
        let exact = |p: Point2| Vector(Int::scaled(p.x, scale), Int::scaled(p.y, scale));
        let start = exact(start);
        let end = exact(end);
        let ray = end.minus(&start);
        let epsilon = Int::scaled(EPSILON, 2 * scale);
        let zero = Int(Vec::new());
        let mut bands = Vec::new();
        let mut winding = 0;
        for (a, b) in polygon_edges(vertices) {
            let sealed = edge_lies_on_world_boundary(a, b, bounds);
            let tolerance = if sealed { &zero } else { &epsilon };
            let (a, b) = (exact(a), exact(b));
            let edge = b.minus(&a);
            let left = start.minus(&a);
            let right = end.minus(&a);
            let c = edge.cross(&left);
            let d = edge.cross(&right);

            // Cast along the leg from minus infinity. Half-open side tests
            // count a through-vertex once and a tangent twice or not at all.
            // At a crossing c(t) increases if a is on the positive side.
            let a_positive = ray.cross(&left).sign() < 0;
            let b_positive = ray.cross(&start.minus(&b)).sign() < 0;
            let mut change = i32::from(a_positive) - i32::from(b_positive);
            if change != 0 && c.sign() == change {
                winding += change; // intersection before the start
                change = 0;
            }

            let mut band = Band::whole();
            if !band.clip(tolerance.plus(&c), tolerance.plus(&d))
                || !band.clip(tolerance.minus(&c), tolerance.minus(&d))
                || !band.clip(
                    tolerance.plus(&edge.dot(&left)),
                    tolerance.plus(&edge.dot(&right)),
                )
                || !band.clip(
                    tolerance.plus(&edge.dot(&b.minus(&start))),
                    tolerance.plus(&edge.dot(&b.minus(&end))),
                )
            {
                continue;
            }
            if sealed {
                return true;
            }
            // A crossing after the end can only contribute if this band
            // reaches t=1, in which case there is no subsequent gap.
            bands.push((band, change));
        }

        bands.sort_unstable_by(|(a, _), (b, _)| a.lo.compare(&b.lo));
        let mut bands = bands.into_iter();
        let Some((first, change)) = bands.next() else {
            return false;
        };
        let mut hi = first.hi;
        winding += change;
        for (band, change) in bands {
            if winding != 0 && hi.compare(&band.lo).is_lt() {
                return true;
            }
            if hi.compare(&band.hi).is_lt() {
                hi = band.hi;
            }
            winding += change;
        }
        false
    }
}

// Numerator and positive denominator. Comparing by cross multiplication
// distinguishes a one-ulp gap from two closed bands sharing a single cut.
struct Cut(Int, Int);

impl Cut {
    fn compare(&self, other: &Self) -> Ordering {
        self.0
            .times(&other.1)
            .minus(&other.0.times(&self.1))
            .sign()
            .cmp(&0)
    }
}

struct Band {
    lo: Cut,
    hi: Cut,
}

impl Band {
    fn whole() -> Self {
        Self {
            lo: Cut(Int(Vec::new()), Int(vec![1])),
            hi: Cut(Int(vec![1]), Int(vec![1])),
        }
    }

    // Retain (1-t)*left + t*right >= 0, including isolated points.
    fn clip(&mut self, left: Int, right: Int) -> bool {
        if left.sign() < 0 {
            if right.sign() < 0 {
                return false;
            }
            let cut = Cut(Int(Vec::new()).minus(&left), right.minus(&left));
            if self.lo.compare(&cut).is_lt() {
                self.lo = cut;
            }
        } else if right.sign() < 0 {
            let denominator = left.minus(&right);
            let cut = Cut(left, denominator);
            if self.hi.compare(&cut).is_gt() {
                self.hi = cut;
            }
        } else {
            return true;
        }
        !self.lo.compare(&self.hi).is_gt()
    }
}

struct Vector(Int, Int);

impl Vector {
    fn minus(&self, other: &Self) -> Self {
        Self(self.0.minus(&other.0), self.1.minus(&other.1))
    }

    fn cross(&self, other: &Self) -> Int {
        self.0.times(&other.1).minus(&self.1.times(&other.0))
    }

    fn dot(&self, other: &Self) -> Int {
        self.0.times(&other.0).plus(&self.1.times(&other.1))
    }
}

// Exponent of the low significand bit, including subnormals.
fn exponent(x: f64) -> i32 {
    ((x.abs().to_bits() >> 52) as i32).max(1) - 1023 - 52
}

// Signed radix-2^26 digits, least significant first. Even the widest finite
// coordinates need at most 2098 bits on a common scale. The largest product
// here multiplies two quadratic expressions (< 163 digits each), so each
// convolution sum and its carry fit in i64 (163 * 2^52 < 2^60).
struct Int(Vec<i64>);

impl Int {
    const BASE: i64 = 1 << 26;

    fn scaled(x: f64, scale: i32) -> Self {
        if x == 0.0 {
            return Self(Vec::new());
        }
        let shift = (exponent(x) - scale) as usize;
        let hidden = u64::from(x.is_normal()) << 52;
        let mantissa = hidden | (x.to_bits() & ((1 << 52) - 1));
        let mut digits = vec![0; shift / 26];
        let mut value = i128::from(mantissa) << (shift % 26);
        if x < 0.0 {
            value = -value;
        }
        while value != 0 {
            digits.push((value % i128::from(Self::BASE)) as i64);
            value /= i128::from(Self::BASE);
        }
        Self(digits)
    }

    fn sign(&self) -> i32 {
        self.0.last().copied().unwrap_or(0).signum() as i32
    }

    fn normalized(mut digits: Vec<i64>) -> Self {
        let mut carry = 0;
        for d in &mut digits {
            let sum = *d + carry;
            *d = sum % Self::BASE;
            carry = sum / Self::BASE;
        }
        if carry != 0 {
            digits.push(carry);
        }
        while digits.last() == Some(&0) {
            digits.pop();
        }
        Self(digits)
    }

    fn plus(&self, other: &Self) -> Self {
        self.combine(other, 1)
    }

    fn minus(&self, other: &Self) -> Self {
        self.combine(other, -1)
    }

    fn combine(&self, other: &Self, sign: i64) -> Self {
        let mut digits = self.0.clone();
        digits.resize(digits.len().max(other.0.len()), 0);
        for (a, b) in digits.iter_mut().zip(&other.0) {
            *a += sign * b;
        }
        Self::normalized(digits)
    }

    fn times(&self, other: &Self) -> Self {
        let mut digits = vec![0; self.0.len() + other.0.len()];
        for (i, &a) in self.0.iter().enumerate() {
            if a != 0 {
                for (d, &b) in digits[i..].iter_mut().zip(&other.0) {
                    *d += a * b;
                }
            }
        }
        Self::normalized(digits)
    }
}
