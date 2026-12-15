use super::*;
use burn_autodiff::Autodiff;
use burn_ndarray::NdArray;
use burn_tensor::{Tensor, TensorData, activation::log_softmax};
use rand::{Rng, SeedableRng, rngs::StdRng, seq::SliceRandom};
use smartcore::tree::decision_tree_classifier::DecisionTreeClassifierParameters;

pub struct Run {
    pub split: i32,
    pub name: &'static str,
    pub model: Model,
    pub evaluation: Evaluation,
}

type Partition<'a> = (Vec<&'a Sample>, Vec<&'a Sample>);

// Allocate approximately proportional test counts while retaining a training example per class.
fn partition(d: &Dataset, seed: u64, n: usize) -> Result<Partition<'_>, String> {
    let mut groups = vec![vec![]; d.labels.len()];
    for s in &d.samples {
        groups[s.class].push(s)
    }
    let mut rng = StdRng::seed_from_u64(seed);
    let mut sizes = vec![0; groups.len()];
    for _ in 0..n {
        let i = (0..groups.len())
            .filter(|&i| sizes[i] + 1 < groups[i].len())
            .max_by_key(|&i| {
                let deficit = (groups[i].len() * n) as i64 - (sizes[i] * d.samples.len()) as i64;
                (sizes[i] == 0, deficit)
            })
            .ok_or("Terlalu sedikit contoh untuk membagi semua kelas.")?;
        sizes[i] += 1;
    }
    let (mut train, mut test) = (vec![], vec![]);
    for (mut group, size) in groups.into_iter().zip(sizes) {
        group.shuffle(&mut rng);
        train.extend(group.split_off(size));
        test.extend(group);
    }
    train.shuffle(&mut rng);
    test.shuffle(&mut rng);
    Ok((train, test))
}

fn metrics(matrix: &[Vec<usize>]) -> Vec<ClassScore> {
    let ratio = |a: usize, b: usize| if b == 0 { 0. } else { a as f64 / b as f64 };
    matrix
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let support = row.iter().sum();
            let predicted: usize = matrix.iter().map(|r| r[i]).sum();
            let tp = row[i];
            ClassScore {
                support,
                precision: ratio(tp, predicted),
                recall: ratio(tp, support),
                f1: ratio(2 * tp, support + predicted),
            }
        })
        .collect()
}

type T = Tensor<Autodiff<NdArray<f32>>, 2>;
const HIDDEN: usize = 12;
const EPOCHS: usize = 200;
const RATE: f32 = 0.15;

fn matrix(values: Vec<f32>, rows: usize, cols: usize) -> T {
    T::from_data(TensorData::new(values, [rows, cols]), &Default::default())
}

fn neural(train: &[&Sample], width: usize, classes: usize, seed: u64) -> Result<Algorithm, String> {
    let mut min = vec![f64::INFINITY; width];
    let mut max = vec![f64::NEG_INFINITY; width];
    for s in train {
        for (i, &x) in s.values.iter().enumerate() {
            min[i] = min[i].min(x);
            max[i] = max[i].max(x);
        }
    }
    let range: Vec<_> = max
        .iter()
        .zip(&min)
        .map(|(hi, lo)| if hi == lo { 1. } else { hi - lo })
        .collect();
    let x = matrix(
        train
            .iter()
            .flat_map(|s| scale(&s.values, &min, &range))
            .collect(),
        train.len(),
        width,
    );
    let mut one_hot = vec![0.; train.len() * classes];
    for (i, s) in train.iter().enumerate() {
        one_hot[i * classes + s.class] = 1.;
    }
    let y = matrix(one_hot, train.len(), classes);
    let mut rng = StdRng::seed_from_u64(seed);
    let mut init = |r: usize, c: usize| {
        let lim = (6.0 / (r + c) as f32).sqrt();
        matrix(
            (0..r * c).map(|_| rng.random_range(-lim..lim)).collect(),
            r,
            c,
        )
        .require_grad()
    };
    let mut w = init(width, HIDDEN);
    let mut b = matrix(vec![0.; HIDDEN], 1, HIDDEN).require_grad();
    let mut v = init(HIDDEN, classes);
    let mut c = matrix(vec![0.; classes], 1, classes).require_grad();
    for _ in 0..EPOCHS {
        let hidden = (x.clone().matmul(w.clone()) + b.clone()).tanh();
        let logits = hidden.matmul(v.clone()) + c.clone();
        let loss = (log_softmax(logits, 1) * y.clone()).sum().neg() / train.len() as f32;
        let mut grads = loss.backward();
        for p in [&mut w, &mut b, &mut v, &mut c] {
            let g = p.grad_remove(&mut grads).ok_or("Gradien tidak tersedia.")?;
            *p = T::from_inner(p.clone().inner() - g * RATE).require_grad();
        }
    }
    let read = |t: T| {
        t.into_data()
            .to_vec::<f32>()
            .map_err(|_| "Bobot jaringan tidak terbaca.")
    };
    Ok(Algorithm::Neural {
        min,
        range,
        first: read(w)?,
        hidden_bias: read(b)?,
        second: read(v)?,
        output_bias: read(c)?,
    })
}

pub fn train(d: &Dataset, seed: u64) -> Result<Vec<Run>, String> {
    d.validate()?;
    let mut runs = Vec::new();
    for split in [70, 80] {
        let size = (d.samples.len() * (100 - split as usize) + 50) / 100;
        let (training, test) = partition(d, seed, size)?;
        let x = training
            .iter()
            .map(|s| s.values.clone())
            .collect::<Vec<_>>();
        let y = training.iter().map(|s| s.class).collect::<Vec<_>>();
        let config = DecisionTreeClassifierParameters {
            seed: Some(seed),
            ..Default::default()
        }
        .with_max_depth(6)
        .with_min_samples_leaf(2);
        let tree = Tree::fit(
            &DenseMatrix::from_2d_vec(&x).map_err(|e| e.to_string())?,
            &y,
            config,
        )
        .map_err(|e| e.to_string())?;
        let network = neural(&training, d.features.len(), d.labels.len(), seed)?;
        for (name, algorithm, settings) in [
            (
                "Decision Tree",
                Algorithm::Tree(tree),
                "SmartCore · Gini · kedalaman maks. 6 · min. 2 per daun · nilai asli".to_owned(),
            ),
            (
                "Backpropagation",
                network,
                format!(
                    "Burn · Min–maks data latih · {HIDDEN} tanh · softmax · SGD satu batch · laju {RATE} · {EPOCHS} epoch"
                ),
            ),
        ] {
            let model = Model {
                features: d.features.clone(),
                labels: d.labels.clone(),
                algorithm,
            };
            let mut matrix = vec![vec![0; d.labels.len()]; d.labels.len()];
            for s in &test {
                matrix[s.class][model.predict(&s.values)?] += 1
            }
            let scores = metrics(&matrix);
            let macro_f1 = scores.iter().map(|s| s.f1).sum::<f64>() / scores.len() as f64;
            let accuracy = matrix
                .iter()
                .enumerate()
                .map(|(i, row)| row[i])
                .sum::<usize>() as f64
                / test.len() as f64;
            let evaluation = Evaluation {
                train: training.iter().map(|s| s.result).collect(),
                test: test.iter().map(|s| s.result).collect(),
                matrix,
                scores,
                accuracy,
                macro_f1,
                settings,
            };
            runs.push(Run {
                split,
                name,
                model,
                evaluation,
            });
        }
    }
    Ok(runs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Dataset {
        Dataset {
            process: 1,
            version: 1,
            rule: 1,
            features: vec![1, 2, 3, 4, 5],
            labels: vec!["A".into(), "B".into()],
            samples: (0..60)
                .map(|i| Sample {
                    result: i,
                    device: i,
                    assessment: i,
                    values: vec![1. + (i % 2) as f64; 5],
                    class: (i % 2) as usize,
                })
                .collect(),
        }
    }

    #[test]
    fn four_reproducible_runs_with_shared_splits() {
        let d = fixture();
        let runs = train(&d, 17).unwrap();
        assert_eq!(runs.len(), 4);
        for (pair, n) in runs.as_chunks::<2>().0.iter().zip([18, 12]) {
            assert_eq!(pair[0].evaluation.test, pair[1].evaluation.test);
            let e = &pair[0].evaluation;
            assert_eq!(e.test.len(), n);
            assert_eq!(
                e.test,
                partition(&d, 17, n)
                    .unwrap()
                    .1
                    .iter()
                    .map(|s| s.result)
                    .collect::<Vec<_>>()
            );
            assert!(e.train.iter().all(|id| !e.test.contains(id)));
            assert_eq!(e.test.len() + e.train.len(), 60);
            for run in pair {
                let json = serde_json::to_string(&run.model).unwrap();
                let model: Model = serde_json::from_str(&json).unwrap();
                assert_eq!(model.predict(&[1.; 5]).unwrap(), 0);
                assert_eq!(model.predict(&[2.; 5]).unwrap(), 1);
                assert!(model.predict(&[1.; 4]).is_err());
                assert_eq!(run.evaluation.accuracy, 1.);
            }
        }
    }

    #[test]
    fn rare_class_stays_in_training_and_scaling_excludes_test_data() {
        let mut d = fixture();
        d.labels.push("C".into());
        d.samples[0].class = 2;
        d.features.push(6);
        for sample in &mut d.samples {
            sample.values.push(1.);
        }
        let held_out = partition(&d, 17, 18).unwrap().1[0].result;
        d.samples[held_out as usize].values[5] = 999.;
        let runs = train(&d, 17).unwrap();
        for run in &runs {
            assert!(run.evaluation.train.contains(&0));
            assert_eq!(run.evaluation.scores[2].support, 0);
            assert_eq!(run.evaluation.matrix.len(), 3);
        }
        let Algorithm::Neural { min, range, .. } = &runs[1].model.algorithm else {
            panic!("expected neural model");
        };
        assert!(runs[1].evaluation.test.contains(&held_out));
        assert_eq!((min[5], range[5]), (1., 1.));
    }

    #[test]
    fn known_metrics_and_undefined_denominators() {
        let stats = metrics(&[vec![2, 1, 0], vec![0, 1, 0], vec![0, 0, 0]]);
        assert_eq!(stats[0].precision, 1.);
        assert_eq!(stats[0].recall, 2. / 3.);
        assert_eq!(stats[0].f1, 0.8);
        assert_eq!(stats[2].f1, 0.);
    }

    #[test]
    fn invalid_dataset_is_blocked() {
        let mut d = fixture();
        d.samples[0].device = 1;
        assert!(d.validate().is_err());
        d.samples.remove(0);
        assert!(d.validate().is_err());
    }

    #[test]
    fn training_requires_distinct_labels_and_source_ids() {
        let mut d = fixture();
        d.labels[1] = d.labels[0].clone();
        assert!(d.validate().is_err());
        let mut d = fixture();
        d.samples[1].result = d.samples[0].result;
        assert!(d.validate().is_err());
        let mut d = fixture();
        d.labels.pop();
        for s in &mut d.samples {
            s.class = 0;
        }
        assert!(d.validate().is_err());
    }
}
