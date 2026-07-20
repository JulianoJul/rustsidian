//! Circle layout — nodes arranged evenly on a circle, edges as chords.

use crate::notes::Note;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_index_of() {
        let notes = vec![note("a", &["b"]), note("b", &[])];
        let graph = Graph::from_notes(&notes);
        assert_eq!(graph.index_of("a"), Some(0));
        assert_eq!(graph.index_of("b"), Some(1));
        assert_eq!(graph.index_of("c"), None);
    }

    #[test]
    fn test_graph_from_notes() {
        let notes = vec![note("a", &["b", "c"]), note("b", &["a"]), note("c", &[])];
        let graph = Graph::from_notes(&notes);
        assert_eq!(graph.nodes, vec!["a", "b", "c"]);
        assert_eq!(graph.edges.len(), 2);
        assert!(graph.edges.contains(&(0, 1)));
        assert!(graph.edges.contains(&(0, 2)));
    }

    #[test]
    fn test_graph_no_self_loops() {
        let notes = vec![note("a", &["a"])];
        let graph = Graph::from_notes(&notes);
        assert!(graph.edges.is_empty());
    }

    #[test]
    fn test_circle_layout_positions() {
        let layout = CircleLayout::new(4);
        assert_eq!(layout.positions.len(), 4);
        let (x, y) = layout.positions[0];
        assert!((x - layout.radius).abs() < 0.001);
        assert!(y.abs() < 0.001);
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

#[derive(Debug, Clone)]
pub struct Graph {
    pub nodes: Vec<String>,
    pub edges: Vec<(usize, usize)>,
    pub adjacency: Vec<Vec<usize>>,
}

impl Graph {
    pub fn from_notes(notes: &[Note]) -> Self {
        let nodes: Vec<String> = notes.iter().map(|n| n.name.clone()).collect();

        let name_to_idx: std::collections::HashMap<&str, usize> = nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), i))
            .collect();

        let mut edge_set: std::collections::HashSet<(usize, usize)> =
            std::collections::HashSet::new();

        for note in notes {
            if let Some(&from) = name_to_idx.get(note.name.as_str()) {
                for link in &note.links {
                    if let Some(&to) = name_to_idx.get(link.as_str()) {
                        if from != to {
                            let e = if from < to { (from, to) } else { (to, from) };
                            edge_set.insert(e);
                        }
                    }
                }
            }
        }

        let mut edges: Vec<(usize, usize)> = edge_set.into_iter().collect();
        edges.sort();

        let mut adjacency = vec![Vec::new(); nodes.len()];
        for &(a, b) in &edges {
            adjacency[a].push(b);
            adjacency[b].push(a);
        }

        Self { nodes, edges, adjacency }
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n == name)
    }
}

#[derive(Debug, Clone)]
pub struct CircleLayout {
    pub positions: Vec<(f32, f32)>,
    pub radius: f32,
}

impl CircleLayout {
    pub fn new(n: usize) -> Self {
        if n == 0 {
            return Self { positions: vec![], radius: 0.0 };
        }
        let radius = (n as f32).sqrt() * 3.0 + 1.0;
        let positions: Vec<(f32, f32)> = (0..n)
            .map(|i| {
                let angle = 2.0 * std::f32::consts::PI * i as f32 / n as f32;
                (angle.cos() * radius, angle.sin() * radius)
            })
            .collect();
        Self { positions, radius }
    }

    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        let r = self.radius + 3.0;
        (-r as f64, r as f64, -r as f64, r as f64)
    }
}
