//! Shared dataset contract and inference. Training dependencies stay in the local tool.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug)]
pub struct Rule {
    lower: Vec<f64>,
    pub names: Vec<String>,
}

impl Rule {
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        let mut rule = Self {
            lower: vec![],
            names: vec![],
        };
        for line in text.lines().map(str::trim).filter(|s| !s.is_empty()) {
            let (lo, name) = line
                .split_once('=')
                .ok_or("Gunakan satu batas bawah = nama kategori per baris.")?;
            let lo = lo
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| "Batas S harus berupa angka.")?;
            let name = name.trim();
            if !lo.is_finite() || rule.lower.last().map_or(lo != 0., |prev| lo <= *prev) {
                return Err("Mulai dari 0, lalu tulis batas S yang lebih besar pada setiap baris.");
            }
            if name.is_empty()
                || name.chars().count() > 60
                || name.chars().any(char::is_control)
                || rule
                    .names
                    .iter()
                    .any(|n| n.to_lowercase() == name.to_lowercase())
            {
                return Err("Isi nama kategori unik sepanjang 1–60 karakter.");
            }
            rule.names.push(name.to_owned());
            rule.lower.push(lo);
        }
        if rule.names.len() < 2 {
            return Err("Masukkan minimal dua kategori hasil wawancara.");
        }
        Ok(rule)
    }
    pub fn class(&self, s: f64) -> Option<usize> {
        if !s.is_finite() || s <= 0. {
            return None;
        }
        self.lower.partition_point(|&lo| lo <= s).checked_sub(1)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Sample {
    pub result: i64,
    pub device: i64,
    pub assessment: i64,
    pub values: Vec<f64>,
    pub class: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Dataset {
    pub process: i64,
    pub version: i64,
    pub rule: i64,
    pub features: Vec<i64>,
    pub labels: Vec<String>,
    pub samples: Vec<Sample>,
}

impl Dataset {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.samples.len() < 60 {
            return Err("Pilih satu proses WP dengan minimal 60 perangkat berbeda.");
        }
        if !(5..=6).contains(&self.features.len())
            || self.features.iter().collect::<HashSet<_>>().len() != self.features.len()
        {
            return Err("Dataset membutuhkan 5–6 kriteria yang berbeda.");
        }
        let mut names = HashSet::new();
        if self.labels.len() < 2
            || self
                .labels
                .iter()
                .any(|s| s.trim().is_empty() || !names.insert(s.trim().to_lowercase()))
        {
            return Err("Dataset membutuhkan minimal dua kategori yang berbeda.");
        }
        let mut devices = HashSet::new();
        let mut results = HashSet::new();
        let mut assessments = HashSet::new();
        let mut counts = vec![0; self.labels.len()];
        for s in &self.samples {
            if !devices.insert(s.device)
                || !results.insert(s.result)
                || !assessments.insert(s.assessment)
                || s.values.len() != self.features.len()
                || s.class >= counts.len()
                || s.values.iter().any(|v| !v.is_finite() || *v <= 0.)
            {
                return Err("Ada sumber data ganda, nilai tidak sah atau label tidak cocok.");
            }
            counts[s.class] += 1;
        }
        if counts.len() < 2 || counts.contains(&0) {
            return Err("Setiap kategori harus memiliki contoh untuk pelatihan.");
        }
        Ok(())
    }
}

use smartcore::{
    linalg::basic::matrix::DenseMatrix, tree::decision_tree_classifier::DecisionTreeClassifier,
};

type Tree = DecisionTreeClassifier<f64, usize, DenseMatrix<f64>, Vec<usize>>;

#[derive(Serialize, Deserialize)]
pub struct Model {
    pub features: Vec<i64>,
    pub labels: Vec<String>,
    pub algorithm: Algorithm,
}

#[derive(Serialize, Deserialize)]
pub enum Algorithm {
    Tree(Tree),
    Neural {
        min: Vec<f64>,
        range: Vec<f64>,
        first: Vec<f32>,
        hidden_bias: Vec<f32>,
        second: Vec<f32>,
        output_bias: Vec<f32>,
    },
}

#[derive(Serialize, Deserialize)]
pub struct ClassScore {
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
    pub support: usize,
}
#[derive(Serialize, Deserialize)]
pub struct Evaluation {
    pub train: Vec<i64>,
    pub test: Vec<i64>,
    pub matrix: Vec<Vec<usize>>,
    pub scores: Vec<ClassScore>,
    pub accuracy: f64,
    pub macro_f1: f64,
    pub settings: String,
}

pub(crate) fn scale(x: &[f64], min: &[f64], range: &[f64]) -> Vec<f32> {
    x.iter()
        .zip(min)
        .zip(range)
        .map(|((&v, &lo), &r)| ((v - lo) / r) as f32)
        .collect()
}

fn dense(x: &[f32], w: &[f32], bias: &[f32]) -> Result<Vec<f32>, &'static str> {
    if bias.is_empty() || x.len() * bias.len() != w.len() {
        return Err("Dimensi model salah.");
    }
    let mut y = bias.to_vec();
    for (v, row) in x.iter().zip(w.chunks_exact(bias.len())) {
        for (out, weight) in y.iter_mut().zip(row) {
            *out += v * weight;
        }
    }
    if !y.iter().all(|v| v.is_finite()) {
        return Err("Keluaran model tidak terhingga.");
    }
    Ok(y)
}

impl Model {
    pub fn predict(&self, x: &[f64]) -> Result<usize, &'static str> {
        if x.len() != self.features.len()
            || x.is_empty()
            || x.iter().any(|n| !n.is_finite() || *n <= 0.)
        {
            return Err("Nilai fitur tidak sesuai dengan model.");
        }
        let index = match &self.algorithm {
            Algorithm::Tree(tree) => {
                let matrix = DenseMatrix::from_2d_vec(&vec![x.to_vec()])
                    .map_err(|_| "Input model salah.")?;
                tree.predict(&matrix).map_err(|_| "Prediksi pohon gagal.")?[0]
            }
            Algorithm::Neural {
                min,
                range,
                first,
                hidden_bias,
                second,
                output_bias,
            } => {
                if min.len() != x.len()
                    || range.len() != x.len()
                    || output_bias.len() != self.labels.len()
                {
                    return Err("Dimensi model tidak cocok.");
                }
                let mut h = dense(&scale(x, min, range), first, hidden_bias)?;
                for v in &mut h {
                    *v = v.tanh();
                }
                // Softmax preserves the order of the logits.
                let logits = dense(&h, second, output_bias)?;
                (0..logits.len())
                    .max_by(|&a, &b| logits[a].total_cmp(&logits[b]))
                    .ok_or("Kelas kosong.")?
            }
        };
        if index >= self.labels.len() {
            return Err("Label tidak tersedia.");
        }
        Ok(index)
    }
}

#[cfg(feature = "training")]
pub mod train;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_uses_unrounded_score_and_includes_lower_bound() {
        let rule = Rule::parse("0 = A\n1,25 = B\n2 = C").unwrap();
        assert_eq!(rule.class(1.24999999), Some(0));
        assert_eq!(rule.class(1.25), Some(1));
        assert_eq!(rule.class(2.), Some(2));
        assert_eq!(rule.class(f64::NAN), None);
        assert_eq!(rule.class(0.), None);
    }

    #[test]
    fn no_implicit_rule_or_ambiguous_classes() {
        for invalid in [
            "",
            "0=A",
            "1=A\n2=B",
            "0=A\n1=A",
            "0=A\n0=B",
            "0=A\n2=B\n1=C",
            "0=A\nNaN=B",
            "0=A\n1=",
        ] {
            assert!(Rule::parse(invalid).is_err(), "{invalid}");
        }
    }
}
