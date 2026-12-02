use serde::{Deserialize, Serialize};
use suitesparse_ffi::CscMatrix;

const NONPRODUCTIVE_TOLERANCE: f64 = 1e-12;
const MAX_ITERATIONS: usize = 2_048;
const MAX_BALANCING_SWEEPS: usize = 64;
const BALANCING_TOLERANCE: f64 = 1e-11;
const DEFAULT_WARNING_RHO: f64 = 0.70;
const DEFAULT_STRICT_BLOCK_RHO: f64 = 0.80;

/// Mathematical productivity classification for a nonnegative supply matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductivityStatus {
    Productive,
    Singular,
    NonProductive,
    Indeterminate,
    SignedOrUnsupported,
}

/// Policy-level feedback classification derived from SCC spectral bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackPolicyBand {
    Acceptable,
    WarningHighFeedback,
    StrictBlockedFeedback,
    Singular,
    NonProductive,
    Indeterminate,
    SignedOrUnsupported,
}

/// Configurable spectral-radius thresholds for policy-level feedback classification.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FeedbackPolicyThresholds {
    pub warning_rho: f64,
    pub strict_block_rho: f64,
}

impl Default for FeedbackPolicyThresholds {
    fn default() -> Self {
        Self::new(DEFAULT_WARNING_RHO, DEFAULT_STRICT_BLOCK_RHO)
    }
}

impl FeedbackPolicyThresholds {
    #[must_use]
    pub const fn new(warning_rho: f64, strict_block_rho: f64) -> Self {
        Self {
            warning_rho,
            strict_block_rho,
        }
    }

    fn is_valid(self) -> bool {
        self.warning_rho.is_finite()
            && self.strict_block_rho.is_finite()
            && self.warning_rho >= 0.0
            && self.warning_rho <= self.strict_block_rho
            && self.strict_block_rho < 1.0 - NONPRODUCTIVE_TOLERANCE
    }

    fn classify_productive_rho(self, rho: f64) -> FeedbackPolicyBand {
        if rho >= self.strict_block_rho {
            FeedbackPolicyBand::StrictBlockedFeedback
        } else if rho >= self.warning_rho {
            FeedbackPolicyBand::WarningHighFeedback
        } else {
            FeedbackPolicyBand::Acceptable
        }
    }

    /// Classify a single SCC block under these policy thresholds.
    #[must_use]
    pub fn classify_block(self, block: &SccBlockDiagnostic) -> FeedbackPolicyBand {
        if !self.is_valid() {
            return FeedbackPolicyBand::Indeterminate;
        }
        match block.status {
            ProductivityStatus::SignedOrUnsupported => FeedbackPolicyBand::SignedOrUnsupported,
            ProductivityStatus::NonProductive => FeedbackPolicyBand::NonProductive,
            ProductivityStatus::Singular => FeedbackPolicyBand::Singular,
            ProductivityStatus::Indeterminate => FeedbackPolicyBand::Indeterminate,
            ProductivityStatus::Productive => {
                let Some([lo, hi]) = block.rho_bounds.or_else(|| block.rho.map(|rho| [rho, rho]))
                else {
                    return FeedbackPolicyBand::Indeterminate;
                };
                if !lo.is_finite() || !hi.is_finite() || lo > hi {
                    return FeedbackPolicyBand::Indeterminate;
                }
                let lo_band = self.classify_productive_rho(lo);
                let hi_band = self.classify_productive_rho(hi);
                if lo_band == hi_band {
                    lo_band
                } else {
                    FeedbackPolicyBand::Indeterminate
                }
            }
        }
    }

    /// Classify an entire productivity report under these policy thresholds.
    #[must_use]
    pub fn classify_report(self, report: &SccProductivityReport) -> FeedbackPolicyBand {
        if !self.is_valid() {
            return FeedbackPolicyBand::Indeterminate;
        }
        if report.status == ProductivityStatus::SignedOrUnsupported {
            return FeedbackPolicyBand::SignedOrUnsupported;
        }
        let mut worst = FeedbackPolicyBand::Acceptable;
        for block in &report.blocks {
            let band = self.classify_block(block);
            if band_severity(band) > band_severity(worst) {
                worst = band;
            }
        }
        worst
    }
}

const fn band_severity(band: FeedbackPolicyBand) -> u8 {
    match band {
        FeedbackPolicyBand::Acceptable => 0,
        FeedbackPolicyBand::WarningHighFeedback => 1,
        FeedbackPolicyBand::StrictBlockedFeedback => 2,
        FeedbackPolicyBand::Indeterminate => 3,
        FeedbackPolicyBand::Singular => 4,
        FeedbackPolicyBand::NonProductive => 5,
        FeedbackPolicyBand::SignedOrUnsupported => 6,
    }
}

/// A nonzero supply coefficient, in original matrix coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SccEdge {
    pub provider: usize,
    pub consumer: usize,
    pub coefficient: f64,
}

/// Diagnostic for a component that contains feedback.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SccBlockDiagnostic {
    pub nodes: Vec<usize>,
    pub edges: Vec<SccEdge>,
    pub rho: Option<f64>,
    pub rho_bounds: Option<[f64; 2]>,
    pub status: ProductivityStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SccProductivityReport {
    pub status: ProductivityStatus,
    /// None when the graph cannot be classified, or a block radius is unavailable.
    pub max_rho: Option<f64>,
    pub nonproductive_tolerance: f64,
    pub blocks: Vec<SccBlockDiagnostic>,
}

/// Inspect a square technosphere in the explicit convention `M = I - T`.
///
/// Row indices are providers and column indices are consumers. The diagnostic
/// accepts only nonnegative `T` (including feedback represented on the
/// diagonal). It neither factorizes nor modifies the matrix.
#[must_use]
pub fn preflight_scc_productivity(matrix: &CscMatrix) -> SccProductivityReport {
    let unsupported = SccProductivityReport {
        status: ProductivityStatus::SignedOrUnsupported,
        max_rho: None,
        nonproductive_tolerance: NONPRODUCTIVE_TOLERANCE,
        blocks: Vec::new(),
    };
    if matrix.nrows != matrix.ncols || matrix.validate().is_err() {
        return unsupported;
    }
    // Validated CSC dimensions, row indices, and column pointers are nonnegative.
    let n = usize::try_from(matrix.ncols).expect("validated column count");
    let mut graph = vec![Vec::new(); n];
    for (consumer, outgoing) in graph.iter_mut().enumerate() {
        let mut diagonal = 1.0;
        let start = usize::try_from(matrix.col_ptr[consumer]).expect("validated column start");
        let end = usize::try_from(matrix.col_ptr[consumer + 1]).expect("validated column end");
        for index in start..end {
            let provider = usize::try_from(matrix.row_idx[index]).expect("validated row index");
            let value = matrix.values[index];
            if !value.is_finite() {
                return unsupported;
            }
            if provider == consumer {
                diagonal -= value;
            } else if value < 0.0 {
                outgoing.push((provider, -value));
            } else if value > 0.0 {
                return unsupported;
            }
        }
        if diagonal < 0.0 {
            return unsupported;
        }
        if diagonal > 0.0 {
            outgoing.push((consumer, diagonal));
        }
    }

    let mut blocks = Vec::new();
    let mut local = vec![usize::MAX; n];
    for nodes in tarjan(&graph) {
        for (index, &node) in nodes.iter().enumerate() {
            local[node] = index;
        }
        let mut edges = Vec::new();
        let mut coefficients = Vec::new();
        for (consumer_local, &consumer) in nodes.iter().enumerate() {
            for &(provider, coefficient) in &graph[consumer] {
                let provider_local = local[provider];
                if provider_local != usize::MAX {
                    edges.push(SccEdge {
                        provider,
                        consumer,
                        coefficient,
                    });
                    coefficients.push((provider_local, consumer_local, coefficient));
                }
            }
        }
        for &node in &nodes {
            local[node] = usize::MAX;
        }
        if edges.is_empty() {
            continue;
        }
        let bounds = radius_bounds(nodes.len(), &coefficients);
        let status = classify_bounds(bounds);
        blocks.push(SccBlockDiagnostic {
            nodes,
            edges,
            rho: bounds.map(|[lo, hi]| lo + (hi - lo) * 0.5),
            rho_bounds: bounds,
            status,
        });
    }
    let status = if blocks
        .iter()
        .any(|b| b.status == ProductivityStatus::NonProductive)
    {
        ProductivityStatus::NonProductive
    } else if blocks
        .iter()
        .any(|b| b.status == ProductivityStatus::Singular)
    {
        ProductivityStatus::Singular
    } else if blocks
        .iter()
        .any(|b| b.status == ProductivityStatus::Indeterminate)
    {
        ProductivityStatus::Indeterminate
    } else {
        ProductivityStatus::Productive
    };
    let max_rho = blocks.iter().try_fold(0.0_f64, |largest, block| {
        block.rho.map(|rho| largest.max(rho))
    });
    SccProductivityReport {
        status,
        max_rho,
        nonproductive_tolerance: NONPRODUCTIVE_TOLERANCE,
        blocks,
    }
}

fn classify_bounds(bounds: Option<[f64; 2]>) -> ProductivityStatus {
    let Some([lo, hi]) = bounds else {
        return ProductivityStatus::Indeterminate;
    };
    if !lo.is_finite() || !hi.is_finite() || lo > hi {
        return ProductivityStatus::Indeterminate;
    }
    if lo > 1.0 + NONPRODUCTIVE_TOLERANCE {
        ProductivityStatus::NonProductive
    } else if lo >= 1.0 - NONPRODUCTIVE_TOLERANCE && hi <= 1.0 + NONPRODUCTIVE_TOLERANCE {
        ProductivityStatus::Singular
    } else if hi < 1.0 - NONPRODUCTIVE_TOLERANCE {
        ProductivityStatus::Productive
    } else {
        ProductivityStatus::Indeterminate
    }
}

/// Iterative Tarjan traversal, so a long supply chain does not use the call stack.
fn tarjan(graph: &[Vec<(usize, f64)>]) -> Vec<Vec<usize>> {
    let mut index = vec![usize::MAX; graph.len()];
    let mut low = index.clone();
    let mut on_stack = vec![false; graph.len()];
    let mut stack = Vec::new();
    let mut dfs = Vec::new();
    let mut components = Vec::new();
    let mut next_index = 0;
    for root in 0..graph.len() {
        if index[root] != usize::MAX {
            continue;
        }
        dfs.push((root, 0));
        while let Some((node, next)) = dfs.last_mut() {
            let node = *node;
            if index[node] == usize::MAX {
                index[node] = next_index;
                low[node] = next_index;
                next_index += 1;
                stack.push(node);
                on_stack[node] = true;
            }
            if let Some(&(neighbor, _)) = graph[node].get(*next) {
                *next += 1;
                if index[neighbor] == usize::MAX {
                    dfs.push((neighbor, 0));
                } else if on_stack[neighbor] {
                    low[node] = low[node].min(index[neighbor]);
                }
                continue;
            }
            dfs.pop();
            if let Some(&(parent, _)) = dfs.last() {
                low[parent] = low[parent].min(low[node]);
            }
            if low[node] == index[node] {
                let start = stack
                    .iter()
                    .rposition(|&candidate| candidate == node)
                    .expect("a component root remains on the Tarjan stack");
                let mut nodes = stack.split_off(start);
                for &member in &nodes {
                    on_stack[member] = false;
                }
                nodes.sort_unstable();
                components.push(nodes);
            }
        }
    }
    components.sort_unstable_by_key(|nodes| nodes[0]);
    components
}

fn radius_bounds(n: usize, entries: &[(usize, usize, f64)]) -> Option<[f64; 2]> {
    if n <= 2 {
        let mut coefficients = [[0.0_f64; 2]; 2];
        for &(row, col, value) in entries {
            coefficients[row][col] = value;
        }
        let [[diagonal_left, upper], [lower, diagonal_right]] = coefficients;
        // Splitting factors avoids overflow in b*c and in (a+d).
        let rho = (diagonal_left * 0.5 + diagonal_right * 0.5)
            + ((diagonal_left - diagonal_right) * 0.5).hypot(upper.sqrt() * lower.sqrt());
        return rho.is_finite().then_some([rho, rho]);
    }

    let mut log_entries = Vec::with_capacity(entries.len());
    for &(row, col, value) in entries {
        if !value.is_finite() || value <= 0.0 {
            return None;
        }
        log_entries.push((row, col, value.ln()));
    }

    let phi = balance_log_matrix(n, &log_entries)?;
    let max_log = log_entries
        .iter()
        .map(|&(row, col, log_v)| log_v + phi[col] - phi[row])
        .fold(f64::NEG_INFINITY, f64::max);
    if !max_log.is_finite() {
        return None;
    }

    let mut scaled_entries = Vec::with_capacity(log_entries.len());
    let mut row_eps = vec![0.0_f64; n];
    for &(row, col, log_v) in &log_entries {
        let weight = (log_v + phi[col] - phi[row] - max_log).exp();
        if weight == 0.0 {
            // Preserve a conservative Collatz-Wielandt upper bound if extreme dynamic range underflows.
            row_eps[row] += f64::MIN_POSITIVE;
        } else {
            scaled_entries.push((row, col, weight));
        }
    }

    collatz_wielandt_bounds(n, &scaled_entries, &row_eps, max_log)
}

/// Damped log-domain Osborne balancing keeps multiscale cycle products well-conditioned.
fn balance_log_matrix(n: usize, log_entries: &[(usize, usize, f64)]) -> Option<Vec<f64>> {
    let node_count = f64::from(u32::try_from(n).ok()?);
    let mut phi = vec![0.0_f64; n];
    let mut row_max = vec![f64::NEG_INFINITY; n];
    let mut col_max = vec![f64::NEG_INFINITY; n];
    let mut row_sum = vec![0.0_f64; n];
    let mut col_sum = vec![0.0_f64; n];
    for _ in 0..MAX_BALANCING_SWEEPS {
        row_max.fill(f64::NEG_INFINITY);
        col_max.fill(f64::NEG_INFINITY);
        row_sum.fill(0.0);
        col_sum.fill(0.0);
        for &(row, col, log_v) in log_entries {
            let shifted = log_v + phi[col] - phi[row];
            row_max[row] = row_max[row].max(shifted);
            col_max[col] = col_max[col].max(shifted);
        }
        for &(row, col, log_v) in log_entries {
            let shifted = log_v + phi[col] - phi[row];
            row_sum[row] += (shifted - row_max[row]).exp();
            col_sum[col] += (shifted - col_max[col]).exp();
        }
        let mut max_imbalance = 0.0_f64;
        for i in 0..n {
            if !row_max[i].is_finite()
                || !col_max[i].is_finite()
                || row_sum[i] <= 0.0
                || col_sum[i] <= 0.0
            {
                continue;
            }
            let r_i = row_max[i] + row_sum[i].ln();
            let c_i = col_max[i] + col_sum[i].ln();
            let delta = r_i - c_i;
            max_imbalance = max_imbalance.max(delta.abs());
            phi[i] += 0.25 * delta;
        }
        let mean_phi = phi.iter().sum::<f64>() / node_count;
        for value in &mut phi {
            *value -= mean_phi;
        }
        if max_imbalance < BALANCING_TOLERANCE {
            break;
        }
    }
    Some(phi)
}

fn collatz_wielandt_bounds(
    n: usize,
    scaled_entries: &[(usize, usize, f64)],
    row_eps: &[f64],
    max_log: f64,
) -> Option<[f64; 2]> {
    let mut x = vec![1.0; n];
    let mut y = vec![0.0; n];
    let mut lower = 0.0_f64;
    let mut upper = f64::INFINITY;
    for _ in 0..MAX_ITERATIONS {
        y.fill(0.0);
        for &(row, col, weight) in scaled_entries {
            y[row] += weight * x[col];
        }
        let x_max = x.iter().copied().fold(0.0_f64, f64::max);
        let mut lo_iter = f64::INFINITY;
        let mut hi_iter = 0.0_f64;
        let mut total_x = 0.0_f64;
        let mut total_y = 0.0_f64;
        for ((&a, &b), &eps) in x.iter().zip(&y).zip(row_eps) {
            lo_iter = lo_iter.min(b / a);
            hi_iter = hi_iter.max((b + eps * x_max) / a);
            total_x += a;
            total_y += b;
        }
        if lo_iter > 0.0 && lo_iter.is_finite() {
            let candidate_lower = (lo_iter.ln() + max_log).exp();
            if candidate_lower.is_finite() {
                lower = lower.max(candidate_lower);
            }
        }
        if hi_iter > 0.0 && hi_iter.is_finite() {
            let candidate_upper = (hi_iter.ln() + max_log).exp();
            if candidate_upper.is_finite() {
                upper = upper.min(candidate_upper);
            }
        }
        if upper.is_finite() && upper - lower <= 1e-13 * upper {
            break;
        }
        let shift = if total_y > 0.0 && total_x > 0.0 && (total_y / total_x).is_finite() {
            total_y / total_x
        } else {
            1.0
        };
        let mut norm = 0.0_f64;
        for (&a, b) in x.iter().zip(y.iter_mut()) {
            *b += shift * a;
            norm = norm.max(*b);
        }
        if !norm.is_finite() || norm <= 0.0 {
            return None;
        }
        for (a, &b) in x.iter_mut().zip(&y) {
            *a = (b / norm).max(f64::MIN_POSITIVE);
        }
    }
    (lower.is_finite() && upper.is_finite()).then_some([lower.min(upper), upper])
}

#[cfg(test)]
mod tests {
    use super::*;
    use suitesparse_ffi::MatrixTriplet;

    fn preflight(n: i32, feedback: &[(i32, i32, f64)]) -> SccProductivityReport {
        let entries = (0..n)
            .map(|i| MatrixTriplet {
                row: i,
                col: i,
                value: 1.0,
            })
            .chain(feedback.iter().map(|&(row, col, value)| MatrixTriplet {
                row,
                col,
                value: -value,
            }));
        preflight_scc_productivity(&CscMatrix::from_triplet_iter(n, n, entries, 0.0).unwrap())
    }

    #[test]
    fn unit_diagonal_distinguishes_singular_and_nonproductive_two_cycles() {
        let nonproductive = preflight(2, &[(0, 1, 1.0), (1, 0, 1.25)]);
        assert_eq!(nonproductive.status, ProductivityStatus::NonProductive);
        assert!((nonproductive.max_rho.unwrap() - 1.25_f64.sqrt()).abs() < 1e-14);
        assert_eq!(nonproductive.blocks[0].nodes, vec![0, 1]);
        assert_eq!(nonproductive.blocks[0].edges.len(), 2);

        let singular = preflight(2, &[(0, 1, 1.0), (1, 0, 1.0)]);
        assert_eq!(singular.status, ProductivityStatus::Singular);
        assert!((singular.max_rho.unwrap() - 1.0).abs() < 1e-14);
        assert_eq!(singular.blocks[0].nodes, vec![0, 1]);
        assert_eq!(singular.blocks[0].edges.len(), 2);
    }

    #[test]
    fn mathematical_status_decouples_from_configurable_policy_bands() {
        let defaults = FeedbackPolicyThresholds::default();
        let custom = FeedbackPolicyThresholds::new(0.60, 0.90);
        for (rho, expected_math, expected_default_band, expected_custom_band) in [
            (
                0.50,
                ProductivityStatus::Productive,
                FeedbackPolicyBand::Acceptable,
                FeedbackPolicyBand::Acceptable,
            ),
            (
                0.75,
                ProductivityStatus::Productive,
                FeedbackPolicyBand::WarningHighFeedback,
                FeedbackPolicyBand::WarningHighFeedback,
            ),
            (
                0.85,
                ProductivityStatus::Productive,
                FeedbackPolicyBand::StrictBlockedFeedback,
                FeedbackPolicyBand::WarningHighFeedback,
            ),
            (
                1.00,
                ProductivityStatus::Singular,
                FeedbackPolicyBand::Singular,
                FeedbackPolicyBand::Singular,
            ),
            (
                1.05,
                ProductivityStatus::NonProductive,
                FeedbackPolicyBand::NonProductive,
                FeedbackPolicyBand::NonProductive,
            ),
        ] {
            let report = preflight(1, &[(0, 0, rho)]);
            assert_eq!(report.status, expected_math);
            assert_eq!(report.max_rho, Some(rho));
            assert_eq!(defaults.classify_report(&report), expected_default_band);
            assert_eq!(custom.classify_report(&report), expected_custom_band);
        }

        let invalid = FeedbackPolicyThresholds::new(0.90, 0.80);
        assert_eq!(
            invalid.classify_report(&preflight(1, &[(0, 0, 0.5)])),
            FeedbackPolicyBand::Indeterminate
        );
        let out_of_range = FeedbackPolicyThresholds::new(0.70, 1.0);
        assert_eq!(
            out_of_range.classify_report(&preflight(1, &[(0, 0, 0.5)])),
            FeedbackPolicyBand::Indeterminate
        );
    }

    #[test]
    fn productive_multiscale_dag_and_signed_operator() {
        let report = preflight(3, &[(0, 1, 1e-22), (1, 2, 1e9)]);
        assert_eq!(report.status, ProductivityStatus::Productive);
        assert_eq!(report.max_rho, Some(0.0));
        assert_eq!(report.blocks, []);
        let signed = preflight(2, &[(0, 1, -1.0)]);
        assert_eq!(signed.status, ProductivityStatus::SignedOrUnsupported);
        assert_eq!(
            FeedbackPolicyThresholds::default().classify_report(&signed),
            FeedbackPolicyBand::SignedOrUnsupported
        );
    }

    #[test]
    fn iterative_bounds_cover_periodic_and_multiscale_three_cycles() {
        let defaults = FeedbackPolicyThresholds::default();

        let periodic = preflight(4, &[(0, 1, 0.5), (1, 2, 1.0), (2, 0, 0.8), (2, 3, 1e9)]);
        let [lo, hi] = periodic.blocks[0].rho_bounds.unwrap();
        let expected = 0.4_f64.cbrt();
        assert!(lo <= expected + 1e-14 && hi >= expected - 1e-14);
        assert!(hi - lo < 1e-10);
        assert_eq!(periodic.status, ProductivityStatus::Productive);
        assert_eq!(
            defaults.classify_report(&periodic),
            FeedbackPolicyBand::WarningHighFeedback
        );

        let multiscale_singular = preflight(3, &[(0, 1, 1e-20), (1, 2, 1e10), (2, 0, 1e10)]);
        let [s_lo, s_hi] = multiscale_singular.blocks[0].rho_bounds.unwrap();
        assert!(s_hi - s_lo < 1e-12);
        assert!((multiscale_singular.max_rho.unwrap() - 1.0).abs() < 1e-12);
        assert_eq!(multiscale_singular.status, ProductivityStatus::Singular);

        let multiscale_nonproductive = preflight(3, &[(0, 1, 2e-20), (1, 2, 1e10), (2, 0, 1e10)]);
        assert_eq!(
            multiscale_nonproductive.status,
            ProductivityStatus::NonProductive
        );
        assert!((multiscale_nonproductive.max_rho.unwrap() - 2.0_f64.cbrt()).abs() < 1e-12);

        let multiscale_warning = preflight(3, &[(0, 1, 0.5e-20), (1, 2, 1e10), (2, 0, 1e10)]);
        assert_eq!(multiscale_warning.status, ProductivityStatus::Productive);
        assert_eq!(
            defaults.classify_report(&multiscale_warning),
            FeedbackPolicyBand::WarningHighFeedback
        );
    }
}
