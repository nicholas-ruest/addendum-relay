//! Cost-aware review routing adapted from FactorRoute's factor-copula, complementary
//! ordering, Lagrangian depth, and entry-weight calibration procedure.
use contract_model::ReviewAction;
use thiserror::Error;

/// Candidate review action. `failure_margin` is the smoothed probability that the
/// action alone fails to expose the relevant change; `theta` is a preregistered
/// Clayton link parameter (this crate does not claim to fit the paper's model).
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    /// Stable strategy identity.
    pub id: String,
    /// Estimated execution or inspection cost.
    pub minutes: u32,
    /// Smoothed probability that this strategy misses the task.
    pub failure_margin: f64,
    /// Preregistered Clayton link parameter.
    pub theta: f64,
}

/// Routed nested prefix chosen by the LG objective.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    /// Strategies in complementary order with prefix selection markers.
    pub actions: Vec<ReviewAction>,
    /// Joint failure estimate at the selected depth.
    pub residual_risk: f64,
    /// Selected strategy cost.
    pub minutes: u32,
    /// Frozen conformal entry weight.
    pub calibrated_weight: f64,
    /// Whether a finite route was issued.
    pub supported: bool,
}

/// Events emitted by the Routing aggregate.
#[derive(Clone, Debug, PartialEq)]
pub enum RouteEvent {
    /// A calibrated strategy prefix was selected.
    Selected {
        /// Selected calibrated strategy identities.
        strategy_ids: Vec<String>,
        /// Accepted held-out calibration weight.
        calibrated_weight: f64,
    },
    /// Calibration declined to issue a finite route.
    Abstained {
        /// Stable human-readable abstention reason.
        reason: String,
    },
}

/// Outbound Routing context event port.
pub trait RoutePort {
    /// Publish one routing decision event.
    fn publish(&mut self, event: RouteEvent);
}

/// Invalid or non-issued routing state.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum RouteError {
    /// Inputs violate supported bounds.
    #[error("routing inputs are outside the supported boundary")]
    Invalid,
    /// Calibration could not issue a finite weight.
    #[error("entry-weight calibration did not issue a finite rule")]
    NotIssued,
}

/// One labelled, disjoint calibration opportunity.
#[derive(Clone, Debug, PartialEq)]
pub struct CalibrationCase {
    /// Candidate strategies for this opportunity.
    pub candidates: Vec<Candidate>,
    /// First complementary-order depth at which the labelled detection loss is zero.
    pub first_success_depth: usize,
}

/// Clayton conditional link C(U <= v | W = w), FactorRoute appendix B.1.
#[must_use]
pub fn clayton_conditional(v: f64, w: f64, theta: f64) -> f64 {
    (1.0 + w.powf(theta) * (v.powf(-theta) - 1.0)).powf(-1.0 - 1.0 / theta)
}

/// One-factor joint failure q(S), evaluated by positive midpoint quadrature.
#[must_use]
pub fn joint_failure(items: &[Candidate]) -> f64 {
    if items.is_empty() {
        return 1.0;
    }
    const STEPS: u32 = 2_048;
    let total = (0..STEPS)
        .map(|index| {
            let w = (f64::from(index) + 0.5) / f64::from(STEPS);
            items
                .iter()
                .map(|item| clayton_conditional(item.failure_margin, w, item.theta))
                .product::<f64>()
        })
        .sum::<f64>();
    (total / f64::from(STEPS)).clamp(0.0, 1.0)
}

/// Independence baseline for the same joint-failure quantity.
#[must_use]
pub fn independent_joint_failure(items: &[Candidate]) -> f64 {
    items.iter().map(|item| item.failure_margin).product()
}

/// FactorRoute-F complementary order: start with the best margin, then maximize
/// incremental coverage q(S)-q(S union {j}).
pub fn complementary_order(candidates: &[Candidate]) -> Result<Vec<Candidate>, RouteError> {
    validate(candidates)?;
    let mut remaining = candidates.to_vec();
    remaining.sort_by(|a, b| {
        a.failure_margin
            .total_cmp(&b.failure_margin)
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut ordered = vec![remaining.remove(0)];
    while !remaining.is_empty() {
        let before = joint_failure(&ordered);
        let (best_index, _) = remaining
            .iter()
            .enumerate()
            .map(|(index, candidate)| {
                let mut extended = ordered.clone();
                extended.push(candidate.clone());
                (index, before - joint_failure(&extended))
            })
            .max_by(|(ia, ga), (ib, gb)| ga.total_cmp(gb).then_with(|| ib.cmp(ia)))
            .ok_or(RouteError::Invalid)?;
        ordered.push(remaining.remove(best_index));
    }
    Ok(ordered)
}

/// Independence baseline order: increasing marginal failure probability.
pub fn independence_order(candidates: &[Candidate]) -> Result<Vec<Candidate>, RouteError> {
    validate(candidates)?;
    let mut ordered = candidates.to_vec();
    ordered.sort_by(|a, b| {
        a.failure_margin
            .total_cmp(&b.failure_margin)
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(ordered)
}

/// Entry weights e_t from FactorRoute theorem 4.1. Review costs are normalized
/// by full-route minutes so the adapted cost and risk occupy a bounded scale.
#[must_use]
pub fn entry_weights(ordered: &[Candidate]) -> Vec<f64> {
    let total_minutes = ordered.iter().map(|item| item.minutes).sum::<u32>().max(1);
    let mut costs = Vec::with_capacity(ordered.len());
    let mut risks = Vec::with_capacity(ordered.len());
    for depth in 0..ordered.len() {
        costs.push(
            f64::from(
                ordered[..=depth]
                    .iter()
                    .map(|item| item.minutes)
                    .sum::<u32>(),
            ) / f64::from(total_minutes),
        );
        risks.push(joint_failure(&ordered[..=depth]));
    }
    let mut weights = vec![0.0];
    for t in 1..ordered.len() {
        let mut entry = 1.0_f64;
        for s in t..ordered.len() {
            let mut lower_max = 0.0_f64;
            for r in 0..t {
                let delta_cost = (costs[s] - costs[r]).max(0.0);
                let delta_risk = (risks[r] - risks[s]).max(0.0);
                let value = if delta_cost == 0.0 {
                    0.0
                } else {
                    delta_cost / (delta_cost + delta_risk)
                };
                lower_max = lower_max.max(value);
            }
            entry = entry.min(lower_max);
        }
        weights.push(entry.max(*weights.last().unwrap_or(&0.0)));
    }
    weights
}

/// Entry weights for the independence-LG baseline.
#[must_use]
pub fn independence_entry_weights(ordered: &[Candidate]) -> Vec<f64> {
    let total_minutes = ordered.iter().map(|item| item.minutes).sum::<u32>().max(1);
    let costs = (0..ordered.len())
        .map(|depth| {
            f64::from(
                ordered[..=depth]
                    .iter()
                    .map(|item| item.minutes)
                    .sum::<u32>(),
            ) / f64::from(total_minutes)
        })
        .collect::<Vec<_>>();
    let risks = (0..ordered.len())
        .map(|depth| independent_joint_failure(&ordered[..=depth]))
        .collect::<Vec<_>>();
    let mut weights = vec![0.0];
    for t in 1..ordered.len() {
        let mut entry = 1.0_f64;
        for s in t..ordered.len() {
            let mut lower_max = 0.0_f64;
            for r in 0..t {
                let d = (costs[s] - costs[r]).max(0.0);
                let z = (risks[r] - risks[s]).max(0.0);
                lower_max = lower_max.max(if d == 0.0 { 0.0 } else { d / (d + z) });
            }
            entry = entry.min(lower_max);
        }
        weights.push(entry.max(*weights.last().unwrap_or(&0.0)));
    }
    weights
}

/// Equation 11 entry-weight conformal calibration. `success_depths[i]` is the
/// first zero-loss depth for calibration fixture i.
pub fn calibrate_weight(
    ordered: &[Candidate],
    success_depths: &[usize],
    alpha: f64,
) -> Result<f64, RouteError> {
    if success_depths.is_empty() || !(0.0..1.0).contains(&alpha) {
        return Err(RouteError::Invalid);
    }
    let entries = entry_weights(ordered);
    let mut scores = success_depths
        .iter()
        .map(|depth| entries.get(*depth).copied().ok_or(RouteError::Invalid))
        .collect::<Result<Vec<_>, _>>()?;
    scores.sort_by(f64::total_cmp);
    let n = scores.len();
    let k = n + 1 - (alpha * (n + 1) as f64).floor() as usize;
    if k == 0 || k > n {
        return Err(RouteError::NotIssued);
    }
    Ok(scores[k - 1])
}

/// Equation 11 across separate labelled opportunities, each with its own order
/// and entry weights. This prevents calibration from depending on a live query.
pub fn calibrate_cases(cases: &[CalibrationCase], alpha: f64) -> Result<f64, RouteError> {
    if cases.is_empty() || !(0.0..1.0).contains(&alpha) {
        return Err(RouteError::Invalid);
    }
    let mut scores = cases
        .iter()
        .map(|case| {
            let ordered = complementary_order(&case.candidates)?;
            entry_weights(&ordered)
                .get(case.first_success_depth)
                .copied()
                .ok_or(RouteError::Invalid)
        })
        .collect::<Result<Vec<_>, _>>()?;
    scores.sort_by(f64::total_cmp);
    let n = scores.len();
    let k = n + 1 - (alpha * (n + 1) as f64).floor() as usize;
    if k == 0 || k > n {
        return Err(RouteError::NotIssued);
    }
    Ok(scores[k - 1])
}

/// Equation 11 calibration for the reproducible independence-LG baseline.
pub fn calibrate_independence_cases(
    cases: &[CalibrationCase],
    alpha: f64,
) -> Result<f64, RouteError> {
    if cases.is_empty() || !(0.0..1.0).contains(&alpha) {
        return Err(RouteError::Invalid);
    }
    let mut scores = cases
        .iter()
        .map(|case| {
            let ordered = independence_order(&case.candidates)?;
            independence_entry_weights(&ordered)
                .get(case.first_success_depth)
                .copied()
                .ok_or(RouteError::Invalid)
        })
        .collect::<Result<Vec<_>, _>>()?;
    scores.sort_by(f64::total_cmp);
    let n = scores.len();
    let k = n + 1 - (alpha * (n + 1) as f64).floor() as usize;
    if k == 0 || k > n {
        return Err(RouteError::NotIssued);
    }
    Ok(scores[k - 1])
}

/// Select max argmin_t (1-u)b_t + u r_t along the complementary order.
pub fn route(candidates: &[Candidate], calibrated_weight: f64) -> Result<Route, RouteError> {
    validate(candidates)?;
    if !(0.0..=1.0).contains(&calibrated_weight) {
        return Err(RouteError::Invalid);
    }
    let ordered = complementary_order(candidates)?;
    let chosen_depth = entry_weights(&ordered)
        .iter()
        .rposition(|entry| calibrated_weight + 1e-12 >= *entry)
        .ok_or(RouteError::Invalid)?;
    let minutes = ordered[..=chosen_depth]
        .iter()
        .map(|item| item.minutes)
        .sum();
    let residual_risk = joint_failure(&ordered[..=chosen_depth]);
    let actions = ordered
        .iter()
        .enumerate()
        .map(|(index, item)| ReviewAction {
            requirement_id: item.id.clone(),
            minutes: item.minutes,
            marginal_risk: item.failure_margin,
            selected: index <= chosen_depth,
        })
        .collect();
    Ok(Route {
        actions,
        residual_risk,
        minutes,
        calibrated_weight,
        supported: residual_risk.is_finite(),
    })
}

/// Route a calibrated strategy set and publish the selected prefix.
pub fn route_and_emit<P: RoutePort>(
    candidates: &[Candidate],
    calibrated_weight: f64,
    port: &mut P,
) -> Result<Route, RouteError> {
    match route(candidates, calibrated_weight) {
        Ok(result) => {
            port.publish(RouteEvent::Selected {
                strategy_ids: result
                    .actions
                    .iter()
                    .filter(|action| action.selected)
                    .map(|action| action.requirement_id.clone())
                    .collect(),
                calibrated_weight,
            });
            Ok(result)
        }
        Err(error) => {
            port.publish(RouteEvent::Abstained {
                reason: error.to_string(),
            });
            Err(error)
        }
    }
}

/// Reproducible prior baseline: independence margins, marginal order, and LG depth.
pub fn independence_route(
    candidates: &[Candidate],
    calibrated_weight: f64,
) -> Result<Route, RouteError> {
    validate(candidates)?;
    if !(0.0..=1.0).contains(&calibrated_weight) {
        return Err(RouteError::Invalid);
    }
    let ordered = independence_order(candidates)?;
    let chosen_depth = independence_entry_weights(&ordered)
        .iter()
        .rposition(|entry| calibrated_weight + 1e-12 >= *entry)
        .ok_or(RouteError::Invalid)?;
    let minutes = ordered[..=chosen_depth]
        .iter()
        .map(|item| item.minutes)
        .sum();
    let residual_risk = independent_joint_failure(&ordered[..=chosen_depth]);
    let actions = ordered
        .iter()
        .enumerate()
        .map(|(index, item)| ReviewAction {
            requirement_id: item.id.clone(),
            minutes: item.minutes,
            marginal_risk: item.failure_margin,
            selected: index <= chosen_depth,
        })
        .collect();
    Ok(Route {
        actions,
        residual_risk,
        minutes,
        calibrated_weight,
        supported: residual_risk.is_finite(),
    })
}

fn validate(candidates: &[Candidate]) -> Result<(), RouteError> {
    if candidates.is_empty()
        || candidates.iter().any(|item| {
            item.id.trim().is_empty()
                || item.minutes == 0
                || item.minutes > 480
                || !(0.000_001..0.999_999).contains(&item.failure_margin)
                || !(0.000_001..=20.0).contains(&item.theta)
        })
    {
        Err(RouteError::Invalid)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidates() -> Vec<Candidate> {
        vec![
            Candidate {
                id: "R1".into(),
                minutes: 10,
                failure_margin: 0.18,
                theta: 1.4,
            },
            Candidate {
                id: "R2".into(),
                minutes: 20,
                failure_margin: 0.30,
                theta: 2.0,
            },
            Candidate {
                id: "R3".into(),
                minutes: 8,
                failure_margin: 0.42,
                theta: 1.1,
            },
        ]
    }
    fn production_strategies() -> Vec<Candidate> {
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
    #[test]
    fn clayton_link_preserves_margin_numerically() {
        let candidate = Candidate {
            id: "R".into(),
            minutes: 1,
            failure_margin: 0.31,
            theta: 1.8,
        };
        assert!((joint_failure(&[candidate]) - 0.31).abs() < 0.002);
    }
    #[test]
    fn complementary_order_uses_joint_increment() {
        let ordered = complementary_order(&candidates()).unwrap();
        assert_eq!(ordered.len(), 3);
        assert_eq!(ordered[0].id, "R1");
    }
    #[test]
    fn lg_and_entry_weight_calibration_issue_nested_route() {
        let ordered = complementary_order(&candidates()).unwrap();
        let weight =
            calibrate_weight(&ordered, &[0, 1, 1, 2, 1, 2, 1, 1, 2, 1, 2, 1], 0.2).unwrap();
        let routed = route(&candidates(), weight).unwrap();
        assert!(routed.supported);
        assert!(routed.actions.iter().any(|action| action.selected));
    }
    #[test]
    fn case_calibration_uses_each_cases_own_order() {
        let cases = (0..12)
            .map(|index| CalibrationCase {
                candidates: candidates()
                    .into_iter()
                    .map(|mut item| {
                        item.minutes += index % 3;
                        item
                    })
                    .collect(),
                first_success_depth: 1,
            })
            .collect::<Vec<_>>();
        assert!(calibrate_cases(&cases, 0.2).unwrap().is_finite());
    }
    #[test]
    fn exact_entry_weight_selects_the_declared_depth() {
        let candidates = production_strategies();
        let ordered = complementary_order(&candidates).unwrap();
        let weight = entry_weights(&ordered)[2];
        let route = route(&candidates, weight).unwrap();
        assert_eq!(
            route
                .actions
                .iter()
                .filter(|action| action.selected)
                .count(),
            3
        );
    }
    #[test]
    fn routing_emits_selected_strategy_ids() {
        #[derive(Default)]
        struct Events(Vec<RouteEvent>);
        impl RoutePort for Events {
            fn publish(&mut self, event: RouteEvent) {
                self.0.push(event);
            }
        }
        let candidates = candidates();
        let ordered = complementary_order(&candidates).unwrap();
        let weight = entry_weights(&ordered)[1];
        let mut events = Events::default();
        let routed = route_and_emit(&candidates, weight, &mut events).unwrap();
        assert_eq!(events.0.len(), 1);
        assert!(routed.actions.iter().any(|action| action.selected));
    }
    #[test]
    fn factor_and_independence_orders_are_observably_different() {
        let candidates = production_strategies();
        let factor = complementary_order(&candidates)
            .unwrap()
            .into_iter()
            .map(|item| item.id)
            .collect::<Vec<_>>();
        let independent = independence_order(&candidates)
            .unwrap()
            .into_iter()
            .map(|item| item.id)
            .collect::<Vec<_>>();
        assert_eq!(
            &factor[..3],
            ["lexical-impact", "evidence-age", "prior-miss"]
        );
        assert_eq!(
            &independent[..3],
            ["lexical-impact", "constraint-scan", "evidence-age"]
        );
    }
    #[test]
    fn calibration_is_the_exact_finite_sample_order_statistic() {
        let candidates = production_strategies();
        let depths = [2, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0];
        let cases = depths
            .into_iter()
            .map(|first_success_depth| CalibrationCase {
                candidates: candidates.clone(),
                first_success_depth,
            })
            .collect::<Vec<_>>();
        let ordered = complementary_order(&candidates).unwrap();
        let entries = entry_weights(&ordered);
        let mut expected = depths.map(|depth| entries[depth]);
        expected.sort_by(f64::total_cmp);
        let k = expected.len() + 1 - (0.2 * (expected.len() + 1) as f64).floor() as usize;
        assert_eq!(calibrate_cases(&cases, 0.2).unwrap(), expected[k - 1]);
    }
}
