// Legacy force-directed graph layout — preserved for reference.
// Replaced by CircleLayout in graph.rs.

#![allow(dead_code)]

#[cfg(test)]
use crate::notes::Note;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_force_layout_step() {
        let notes = vec![note("a", &["b"]), note("b", &["a"])];
        let graph = crate::graph::Graph::from_notes(&notes);
        let mut layout = ForceLayout::new(graph.nodes.len());
        let initial = layout.positions.clone();
        layout.step(&graph.adjacency);
        assert_ne!(layout.positions, initial);
    }

    fn note(name: &str, links: &[&str]) -> Note {
        Note {
            name: name.into(),
            path: format!("{}.md", name).into(),
            content: String::new(),
            links: links.iter().map(|s| s.to_string()).collect(),
            backlinks: vec![],
        }
    }
}

const LAYOUT_K: f32 = 8.0;
const LAYOUT_DAMPING: f32 = 0.9;
const LAYOUT_COOLING: f32 = 0.995;
const LAYOUT_MIN_TEMP: f32 = 0.1;
const LAYOUT_INIT_TEMP: f32 = 5.0;
const LAYOUT_MIN_DIST: f32 = 0.01;
const LAYOUT_INIT_RADIUS: f32 = 3.0;
const LAYOUT_BOUNDS_PAD: f32 = 3.0;
const LAYOUT_MIN_BOUND: f32 = 3.0;

fn vec2_add(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    (a.0 + b.0, a.1 + b.1)
}

fn vec2_sub(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    (a.0 - b.0, a.1 - b.1)
}

fn vec2_mul(a: (f32, f32), s: f32) -> (f32, f32) {
    (a.0 * s, a.1 * s)
}

fn vec2_len(a: (f32, f32)) -> f32 {
    (a.0 * a.0 + a.1 * a.1).sqrt()
}

fn vec2_clamp(a: (f32, f32), max: f32) -> (f32, f32) {
    let len = vec2_len(a);
    if len > max {
        vec2_mul(a, max / len)
    } else {
        a
    }
}

#[derive(Debug, Clone)]
pub struct ForceLayout {
    pub positions: Vec<(f32, f32)>,
    velocities: Vec<(f32, f32)>,
    temperature: f32,
}

impl ForceLayout {
    pub fn new(n: usize) -> Self {
        if n == 0 {
            return Self { positions: vec![], velocities: vec![], temperature: LAYOUT_INIT_TEMP };
        }
        let positions: Vec<(f32, f32)> = (0..n)
            .map(|i| {
                let angle = 2.0 * std::f32::consts::PI * i as f32 / n as f32;
                (angle.cos() * LAYOUT_INIT_RADIUS, angle.sin() * LAYOUT_INIT_RADIUS)
            })
            .collect();
        Self { positions, velocities: vec![(0.0, 0.0); n], temperature: LAYOUT_INIT_TEMP }
    }

    pub fn step(&mut self, adjacency: &[Vec<usize>]) {
        let n = self.positions.len();
        if n < 2 {
            return;
        }
        let temp = self.temperature;
        let mut forces = vec![(0.0f32, 0.0f32); n];

        let apply_force = |forces: &mut Vec<(f32, f32)>, i: usize, j: usize, magnitude: f32| {
            let d = vec2_sub(self.positions[i], self.positions[j]);
            let dist = vec2_len(d).max(LAYOUT_MIN_DIST);
            let f = vec2_mul(d, magnitude / dist);
            forces[i] = vec2_add(forces[i], f);
            forces[j] = vec2_sub(forces[j], f);
        };

        for i in 0..n {
            for j in (i + 1)..n {
                let dist = vec2_len(vec2_sub(self.positions[i], self.positions[j]))
                    .max(LAYOUT_MIN_DIST);
                apply_force(&mut forces, i, j, LAYOUT_K * LAYOUT_K / dist);
            }
        }

        for i in 0..n {
            for &j in &adjacency[i] {
                if i < j {
                    let dist = vec2_len(vec2_sub(self.positions[i], self.positions[j]))
                        .max(LAYOUT_MIN_DIST);
                    apply_force(&mut forces, i, j, dist * dist / LAYOUT_K);
                }
            }
        }

        for i in 0..n {
            self.velocities[i] = vec2_clamp(
                vec2_mul(vec2_add(self.velocities[i], forces[i]), LAYOUT_DAMPING),
                temp,
            );
            self.positions[i] = vec2_add(self.positions[i], self.velocities[i]);
        }

        self.temperature = (self.temperature * LAYOUT_COOLING).max(LAYOUT_MIN_TEMP);
    }

    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        if self.positions.is_empty() {
            return (-5.0, 5.0, -5.0, 5.0);
        }
        let (mut min_x, mut max_x, mut min_y, mut max_y) =
            (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for &(x, y) in &self.positions {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        (
            (min_x - LAYOUT_BOUNDS_PAD).min(-LAYOUT_MIN_BOUND) as f64,
            (max_x + LAYOUT_BOUNDS_PAD).max(LAYOUT_MIN_BOUND) as f64,
            (min_y - LAYOUT_BOUNDS_PAD).min(-LAYOUT_MIN_BOUND) as f64,
            (max_y + LAYOUT_BOUNDS_PAD).max(LAYOUT_MIN_BOUND) as f64,
        )
    }
}
