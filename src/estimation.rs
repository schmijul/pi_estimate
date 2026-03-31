pub struct PiState {
    pub n_sides: u64,
    pub pi_lower: f64,
    pub pi_upper: f64,
    pub pi_estimate: f64,
    pub abs_error: f64,
}

pub fn estimate_for_sides(n_sides: u64) -> PiState {
    let n = n_sides as f64;
    let theta = std::f64::consts::PI / n;
    let pi_lower = n * theta.sin();
    let pi_upper = n * theta.tan();
    let pi_estimate = (pi_lower + pi_upper) / 2.0;
    let abs_error = (pi_estimate - std::f64::consts::PI).abs();

    PiState {
        n_sides,
        pi_lower,
        pi_upper,
        pi_estimate,
        abs_error,
    }
}

#[cfg(test)]
mod tests {
    use super::estimate_for_sides;

    #[test]
    fn bounds_include_pi() {
        let state = estimate_for_sides(6);
        let pi = std::f64::consts::PI;
        assert!(state.pi_lower <= pi);
        assert!(state.pi_upper >= pi);
    }

    #[test]
    fn convergence_improves_with_more_sides() {
        let mut n = 6_u64;
        let mut prev_error = estimate_for_sides(n).abs_error;
        for _ in 0..10 {
            n *= 2;
            let current = estimate_for_sides(n);
            assert!(current.abs_error < prev_error);
            prev_error = current.abs_error;
        }
    }

    #[test]
    fn finite_values() {
        let state = estimate_for_sides(1_048_576);
        assert!(state.pi_lower.is_finite());
        assert!(state.pi_upper.is_finite());
        assert!(state.pi_estimate.is_finite());
        assert!(state.abs_error.is_finite());
    }
}
