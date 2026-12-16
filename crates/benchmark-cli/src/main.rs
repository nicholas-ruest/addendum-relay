//! Preregistered authored synthetic benchmark for redundant impact-detection strategies.
use factor_route::{CalibrationCase, Candidate};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, time::Instant};

#[derive(Deserialize)]
struct SealedFixture {
    factor_first_zero_loss_depth: usize,
    independence_first_zero_loss_depth: usize,
}

#[derive(Serialize)]
struct Metrics {
    link_parameter_source: &'static str,
    validation_fixtures: usize,
    calibration_fixtures: usize,
    held_out_fixtures: usize,
    impacted_answers: usize,
    candidate_recall: f64,
    baseline_recall: f64,
    candidate_false_positives: usize,
    candidate_false_negatives: usize,
    baseline_false_positives: usize,
    baseline_false_negatives: usize,
    false_safe: usize,
    replay_mismatches: usize,
    candidate_median_minutes: u32,
    baseline_median_minutes: u32,
    minutes_reduction: f64,
    abstentions: usize,
    candidate_runtime_micros: u128,
    calibrated_weight: f64,
    example_selected_strategies: Vec<String>,
    factor_order: Vec<String>,
    independence_order: Vec<String>,
}

fn strategies(_seed: usize) -> Vec<Candidate> {
    vec![
        Candidate {
            id: "lexical-impact".into(),
            minutes: 8,
            failure_margin: 0.14,
            theta: 2.4,
        },
        Candidate {
            id: "constraint-scan".into(),
            minutes: 20,
            failure_margin: 0.23,
            theta: 5.0,
        },
        Candidate {
            id: "evidence-age".into(),
            minutes: 7,
            failure_margin: 0.31,
            theta: 0.5,
        },
        Candidate {
            id: "prior-miss".into(),
            minutes: 12,
            failure_margin: 0.38,
            theta: 1.3,
        },
    ]
}

fn truth(seed: usize) -> BTreeSet<String> {
    [
        format!("R-{}", seed % 3 + 1),
        format!("R-{}", (seed + 1) % 3 + 1),
    ]
    .into_iter()
    .collect()
}

fn detections(seed: usize, strategy: &str) -> BTreeSet<String> {
    let labels = truth(seed).into_iter().collect::<Vec<_>>();
    match strategy {
        "lexical-impact" if seed.is_multiple_of(4) => [labels[0].clone()].into_iter().collect(),
        "lexical-impact" => labels.into_iter().collect(),
        "constraint-scan" if seed.is_multiple_of(4) => BTreeSet::new(),
        "constraint-scan" => [labels[1].clone()].into_iter().collect(),
        "evidence-age" if seed.is_multiple_of(4) => [labels[0].clone()].into_iter().collect(),
        "evidence-age" => [labels[0].clone(), labels[1].clone()].into_iter().collect(),
        "prior-miss" => [labels[1].clone()].into_iter().collect(),
        _ => BTreeSet::new(),
    }
}

fn sealed_fixtures() -> Vec<SealedFixture> {
    serde_json::from_str(include_str!("../../../evidence/calibration-fixtures.json"))
        .expect("sealed fixtures are release-validated")
}

fn median(values: &mut [u32]) -> u32 {
    values.sort_unstable();
    values[values.len() / 2]
}

fn main() {
    let sealed = sealed_fixtures();
    let calibration = sealed
        .iter()
        .map(|fixture| CalibrationCase {
            candidates: strategies(0),
            first_success_depth: fixture.factor_first_zero_loss_depth,
        })
        .collect::<Vec<_>>();
    let validation_fixtures = (30..42)
        .filter(|seed| {
            let expected = truth(*seed);
            strategies(*seed)
                .iter()
                .flat_map(|strategy| detections(*seed, &strategy.id))
                .collect::<BTreeSet<_>>()
                .is_superset(&expected)
        })
        .count();
    let weight = factor_route::calibrate_cases(&calibration, 0.2).expect("issued weight");
    let baseline_calibration = sealed
        .iter()
        .map(|fixture| CalibrationCase {
            candidates: strategies(0),
            first_success_depth: fixture.independence_first_zero_loss_depth,
        })
        .collect::<Vec<_>>();
    let baseline_weight = factor_route::calibrate_independence_cases(&baseline_calibration, 0.2)
        .expect("baseline issued weight");
    let mut candidate_minutes = Vec::new();
    let mut baseline_costs = Vec::new();
    let mut candidate_hits = 0;
    let mut baseline_hits = 0;
    let mut candidate_fp = 0;
    let mut candidate_fn = 0;
    let mut baseline_fp = 0;
    let mut baseline_fn = 0;
    let mut impacted = 0;
    let mut false_safe = 0;
    let mut replay_mismatches = 0;
    let mut abstentions = 0;
    let started = Instant::now();
    let mut example_selected_strategies = Vec::new();
    for seed in 100..136 {
        let candidates = strategies(seed);
        let expected = truth(seed);
        impacted += expected.len();
        let first = factor_route::route(&candidates, weight).expect("held-out fixture valid");
        if seed == 100 {
            example_selected_strategies = first
                .actions
                .iter()
                .filter(|action| action.selected)
                .map(|action| action.requirement_id.clone())
                .collect();
        }
        let replay = factor_route::route(&candidates, weight).expect("replay valid");
        if first != replay {
            replay_mismatches += 1;
        }
        if !first.supported {
            abstentions += 1;
            continue;
        }
        let mut detected = BTreeSet::new();
        for strategy in first.actions.iter().filter(|action| action.selected) {
            detected.extend(detections(seed, &strategy.requirement_id));
        }
        candidate_hits += expected.intersection(&detected).count();
        candidate_fp += detected.difference(&expected).count();
        candidate_fn += expected.difference(&detected).count();
        if !expected.is_subset(&detected) {
            false_safe += 1;
        }
        candidate_minutes.push(
            first.minutes
                + detected
                    .iter()
                    .map(|id| 8 + id.trim_start_matches("R-").parse::<u32>().unwrap_or(1) * 4)
                    .sum::<u32>(),
        );

        let baseline_route =
            factor_route::independence_route(&candidates, baseline_weight).expect("baseline route");
        let mut baseline = BTreeSet::new();
        for strategy in baseline_route
            .actions
            .iter()
            .filter(|action| action.selected)
        {
            baseline.extend(detections(seed, &strategy.requirement_id));
        }
        baseline_hits += expected.intersection(&baseline).count();
        baseline_fp += baseline.difference(&expected).count();
        baseline_fn += expected.difference(&baseline).count();
        baseline_costs.push(
            baseline_route.minutes
                + baseline
                    .iter()
                    .map(|id| 8 + id.trim_start_matches("R-").parse::<u32>().unwrap_or(1) * 4)
                    .sum::<u32>(),
        );
    }
    let elapsed = started.elapsed().as_micros();
    let candidate_median = median(&mut candidate_minutes);
    let baseline_median = median(&mut baseline_costs);
    let metrics = Metrics {
        link_parameter_source: "preregistered_clayton_no_design_fit",
        validation_fixtures,
        calibration_fixtures: 12,
        held_out_fixtures: 36,
        impacted_answers: impacted,
        candidate_recall: candidate_hits as f64 / impacted as f64,
        baseline_recall: baseline_hits as f64 / impacted as f64,
        candidate_false_positives: candidate_fp,
        candidate_false_negatives: candidate_fn,
        baseline_false_positives: baseline_fp,
        baseline_false_negatives: baseline_fn,
        false_safe,
        replay_mismatches,
        candidate_median_minutes: candidate_median,
        baseline_median_minutes: baseline_median,
        minutes_reduction: 1.0 - f64::from(candidate_median) / f64::from(baseline_median),
        abstentions,
        candidate_runtime_micros: elapsed,
        calibrated_weight: weight,
        example_selected_strategies,
        factor_order: factor_route::complementary_order(&strategies(100))
            .unwrap()
            .into_iter()
            .map(|item| item.id)
            .collect(),
        independence_order: factor_route::independence_order(&strategies(100))
            .unwrap()
            .into_iter()
            .map(|item| item.id)
            .collect(),
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&metrics).expect("metrics serialize")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_fixture_counts_are_fixed() {
        let fixtures = sealed_fixtures();
        assert_eq!(fixtures.len(), 12);
        assert!(fixtures.iter().all(|fixture| {
            fixture.factor_first_zero_loss_depth <= 4
                && fixture.independence_first_zero_loss_depth <= 4
        }));
        assert_eq!(
            fixtures
                .iter()
                .filter(|fixture| fixture.factor_first_zero_loss_depth > 0)
                .count(),
            3
        );
    }
}
