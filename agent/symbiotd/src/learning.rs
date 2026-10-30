//! Local isolation forest. Feature order is stable and exported with datasets.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
pub const FEATURES: [&str; 6] = [
    "category",
    "hour_utc",
    "destination_port",
    "argument_count",
    "executable_length",
    "outcome_failure",
];
pub fn features(e: &Value) -> Vec<f64> {
    let category = match e["event"]["category"].as_str().unwrap_or("") {
        "process" => 1.,
        "network" => 2.,
        "dns" => 3.,
        "file" => 4.,
        "device" => 5.,
        _ => 0.,
    };
    vec![
        category,
        e["@timestamp"]
            .as_str()
            .and_then(|s| s.get(11..13))
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.),
        e["destination"]["port"].as_f64().unwrap_or(0.),
        e["process"]["args"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0) as f64,
        e["process"]["executable"]
            .as_str()
            .map(str::len)
            .unwrap_or(0) as f64,
        if e["event"]["outcome"] == "failure" {
            1.
        } else {
            0.
        },
    ]
}
#[derive(Clone, Serialize, Deserialize)]
pub enum Node {
    Leaf(usize),
    Split {
        feature: usize,
        value: f64,
        left: Box<Node>,
        right: Box<Node>,
    },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Forest {
    pub trees: Vec<Node>,
    pub sample_size: usize,
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn index(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
}
fn c(n: usize) -> f64 {
    if n <= 1 {
        0.
    } else if n == 2 {
        1.
    } else {
        2. * ((n - 1) as f64).ln() + 2. * 0.5772156649 - 2. * (n - 1) as f64 / n as f64
    }
}
fn build(rows: &[&Vec<f64>], depth: usize, height: usize, rng: &mut Rng) -> Node {
    if rows.len() < 2 || depth >= height {
        return Node::Leaf(rows.len());
    }
    let dims: Vec<_> = (0..FEATURES.len())
        .filter_map(|i| {
            let min = rows.iter().map(|r| r[i]).fold(f64::INFINITY, f64::min);
            let max = rows.iter().map(|r| r[i]).fold(f64::NEG_INFINITY, f64::max);
            (max > min).then_some((i, min, max))
        })
        .collect();
    if dims.is_empty() {
        return Node::Leaf(rows.len());
    }
    let (feature, min, max) = dims[rng.index(dims.len())];
    let value = min + (max - min) * (rng.next() as f64 / (u64::MAX as f64 + 1.));
    let (left, right): (Vec<_>, Vec<_>) = rows.iter().copied().partition(|r| r[feature] <= value);
    if left.is_empty() || right.is_empty() {
        return Node::Leaf(rows.len());
    }
    Node::Split {
        feature,
        value,
        left: Box::new(build(&left, depth + 1, height, rng)),
        right: Box::new(build(&right, depth + 1, height, rng)),
    }
}
fn length(n: &Node, row: &[f64], depth: usize) -> f64 {
    match n {
        Node::Leaf(size) => depth as f64 + c(*size),
        Node::Split {
            feature,
            value,
            left,
            right,
        } => length(
            if row[*feature] <= *value { left } else { right },
            row,
            depth + 1,
        ),
    }
}
impl Forest {
    pub fn train(rows: &[Vec<f64>], seed: u64) -> Self {
        Self::train_with_progress(rows, seed, |_| true).expect("uncancelled training")
    }
    pub fn train_with_progress(
        rows: &[Vec<f64>],
        seed: u64,
        mut progress: impl FnMut(usize) -> bool,
    ) -> Option<Self> {
        let mut rng = Rng(seed.max(1));
        let sample_size = rows.len().min(256);
        let mut trees = Vec::new();
        for tree in 0..200 {
            if !progress(tree / 2) {
                return None;
            }
            let mut indices: Vec<_> = (0..rows.len()).collect();
            for i in 0..sample_size {
                let j = i + rng.index(indices.len() - i);
                indices.swap(i, j);
            }
            let sample: Vec<_> = indices[..sample_size].iter().map(|i| &rows[*i]).collect();
            trees.push(build(&sample, 0, 8, &mut rng));
        }
        Some(Self { trees, sample_size })
    }
    /// Negative score convention: values nearer -1 are more anomalous.
    pub fn score(&self, row: &[f64]) -> f64 {
        -2_f64.powf(
            -self.trees.iter().map(|n| length(n, row, 0)).sum::<f64>()
                / self.trees.len() as f64
                / c(self.sample_size).max(1.),
        )
    }
    pub fn metadata(&self) -> Value {
        json!({"algorithm":"isolation_forest","trees":self.trees.len(),"sample_size":self.sample_size,"features":FEATURES,"feature_version":"desktop-observed-1"})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_and_outlier() {
        let rows: Vec<_> = (0..1000)
            .map(|i| vec![1., (i % 24) as f64, 443., 1., 20. + (i % 5) as f64, 0.])
            .collect();
        let a = Forest::train(&rows, 42);
        let b = Forest::train(&rows, 42);
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
        assert!(a.score(&[5., 23., 65535., 100., 1000., 1.]) < a.score(&rows[400]));
    }
    #[test]
    fn constant_data_is_finite() {
        let f = Forest::train(&vec![vec![0.; 6]; 1000], 7);
        assert!(f.score(&[0.; 6]).is_finite());
    }
}
