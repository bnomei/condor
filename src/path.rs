use crate::point::Point;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    steps: Vec<Point>,
}

impl Path {
    #[must_use]
    pub fn from_steps(steps: Vec<Point>) -> Self {
        assert!(!steps.is_empty(), "paths must contain at least one point");
        Self { steps }
    }

    #[must_use]
    pub fn steps(&self) -> &[Point] {
        &self.steps
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        false
    }

    #[must_use]
    pub fn cost(&self) -> usize {
        self.steps.len().saturating_sub(1)
    }

    #[must_use]
    pub fn start(&self) -> Point {
        self.steps[0]
    }

    #[must_use]
    pub fn goal(&self) -> Point {
        self.steps[self.steps.len() - 1]
    }
}
