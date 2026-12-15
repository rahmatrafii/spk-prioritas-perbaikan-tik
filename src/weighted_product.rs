#[derive(Clone, Copy)]
pub enum Direction {
    Benefit,
    Cost,
}

pub struct Criterion {
    pub weight: f64,
    pub direction: Direction,
}

pub struct Alternative {
    pub device_id: i64,
    pub values: Vec<f64>,
}

#[derive(Debug)]
pub struct Score {
    pub alternative_index: usize,
    pub s: f64,
    pub v: f64,
    pub rank: i32,
}

#[derive(Debug)]
pub struct Calculation {
    pub normalized_weights: Vec<f64>,
    pub scores: Vec<Score>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    InvalidWeights,
    InvalidAlternatives,
    InvalidValues,
    UnrepresentableScore,
}

const TIE_TOLERANCE: f64 = 1e-12;

pub(crate) fn positive_finite(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

pub fn calculate(
    criteria: &[Criterion],
    alternatives: &[Alternative],
) -> Result<Calculation, Error> {
    if criteria.is_empty()
        || criteria
            .iter()
            .any(|criterion| !positive_finite(criterion.weight))
    {
        return Err(Error::InvalidWeights);
    }
    if !(2..=i32::MAX as usize).contains(&alternatives.len()) {
        return Err(Error::InvalidAlternatives);
    }

    // Scaling by the largest weight keeps the normalization sum finite.
    let max_weight = criteria
        .iter()
        .map(|criterion| criterion.weight)
        .fold(0.0, f64::max);
    let weight_sum: f64 = criteria
        .iter()
        .map(|criterion| criterion.weight / max_weight)
        .sum();
    let normalized_weights: Vec<_> = criteria
        .iter()
        .map(|criterion| (criterion.weight / max_weight) / weight_sum)
        .collect();
    if normalized_weights
        .iter()
        .any(|&weight| !positive_finite(weight))
    {
        return Err(Error::InvalidWeights);
    }
    let exponents: Vec<_> = criteria
        .iter()
        .zip(&normalized_weights)
        .map(|(criterion, &weight)| match criterion.direction {
            Direction::Benefit => weight,
            Direction::Cost => -weight,
        })
        .collect();

    let mut scores = Vec::with_capacity(alternatives.len());
    for (alternative_index, alternative) in alternatives.iter().enumerate() {
        if alternative.values.len() != criteria.len()
            || alternative
                .values
                .iter()
                .any(|&value| !positive_finite(value))
        {
            return Err(Error::InvalidValues);
        }
        // log(S) turns the product into a sum and avoids overflowing intermediate products.
        let log_s: f64 = alternative
            .values
            .iter()
            .zip(&exponents)
            .map(|(&value, exponent)| exponent * value.ln())
            .sum();
        let s = log_s.exp();
        if !positive_finite(s) {
            return Err(Error::UnrepresentableScore);
        }
        scores.push(Score {
            alternative_index,
            s,
            v: 0.0,
            rank: 0,
        });
    }

    let max_s = scores.iter().map(|score| score.s).fold(0.0, f64::max);
    let sum_scaled: f64 = scores.iter().map(|score| score.s / max_s).sum();
    for score in &mut scores {
        score.v = (score.s / max_s) / sum_scaled;
        if !positive_finite(score.v) || score.v > 1.0 {
            return Err(Error::UnrepresentableScore);
        }
    }
    scores.sort_by(|a, b| b.v.total_cmp(&a.v));

    let mut start = 0;
    while start < scores.len() {
        // Compare each group with its highest score, so a chain of close scores cannot extend a tie.
        let anchor = scores[start].v;
        let end = start
            + scores[start..].partition_point(|score| (anchor - score.v) / anchor <= TIE_TOLERANCE);
        for score in &mut scores[start..end] {
            score.rank = (start + 1) as i32;
        }
        scores[start..end].sort_by_key(|score| alternatives[score.alternative_index].device_id);
        start = end;
    }

    Ok(Calculation {
        normalized_weights,
        scores,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn criterion(weight: f64, direction: Direction) -> Criterion {
        Criterion { weight, direction }
    }

    fn alternative(device_id: i64, values: &[f64]) -> Alternative {
        Alternative {
            device_id,
            values: values.to_vec(),
        }
    }

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
    }

    #[test]
    fn matches_hand_calculation() {
        let result = calculate(
            &[
                criterion(1.0, Direction::Benefit),
                criterion(1.0, Direction::Cost),
            ],
            &[alternative(2, &[4.0, 4.0]), alternative(1, &[8.0, 2.0])],
        )
        .unwrap();
        assert_eq!(result.normalized_weights, [0.5, 0.5]);
        assert_eq!(result.scores[0].alternative_index, 1);
        assert_eq!(result.scores[0].rank, 1);
        assert_eq!(result.scores[1].rank, 2);
        close(result.scores[0].s, 2.0);
        close(result.scores[1].s, 1.0);
        close(result.scores[0].v, 2.0 / 3.0);
        close(result.scores[1].v, 1.0 / 3.0);
        close(result.scores.iter().map(|score| score.v).sum(), 1.0);
    }

    #[test]
    fn tied_scores_use_device_order_and_competition_ranks() {
        let result = calculate(
            &[
                criterion(1.0, Direction::Benefit),
                criterion(1.0, Direction::Cost),
            ],
            &[
                alternative(9, &[8.0, 2.0]),
                alternative(3, &[4.0, 1.0]),
                alternative(1, &[1.0, 1.0]),
            ],
        )
        .unwrap();
        let order: Vec<_> = result
            .scores
            .iter()
            .map(|score| (score.alternative_index, score.rank))
            .collect();
        assert_eq!(order, [(1, 1), (0, 1), (2, 3)]);
    }

    #[test]
    fn rejects_bad_weights_values_and_unrepresentable_scores() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let alternatives = [alternative(1, &[1.0]), alternative(2, &[bad])];
            assert_eq!(
                calculate(&[criterion(bad, Direction::Benefit)], &alternatives).unwrap_err(),
                Error::InvalidWeights
            );
            assert_eq!(
                calculate(&[criterion(1.0, Direction::Benefit)], &alternatives).unwrap_err(),
                Error::InvalidValues
            );
        }
        assert_eq!(
            calculate(
                &[criterion(1.0, Direction::Benefit)],
                &[alternative(1, &[1.0]), alternative(2, &[])],
            )
            .unwrap_err(),
            Error::InvalidValues
        );
        assert_eq!(
            calculate(
                &[criterion(1.0, Direction::Cost)],
                &[alternative(1, &[1.0]), alternative(2, &[f64::from_bits(1)])],
            )
            .unwrap_err(),
            Error::UnrepresentableScore
        );
    }

    #[test]
    fn scales_large_weights_and_score_totals() {
        let result = calculate(
            &[
                criterion(f64::MAX, Direction::Benefit),
                criterion(f64::MAX, Direction::Benefit),
            ],
            &[
                alternative(1, &[1e308, 1e308]),
                alternative(2, &[1e308, 1e308]),
            ],
        )
        .unwrap();
        assert_eq!(result.normalized_weights, [0.5, 0.5]);
        close(result.scores[0].v, 0.5);
        close(result.scores[1].v, 0.5);
    }
}
