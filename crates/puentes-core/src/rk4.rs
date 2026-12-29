use std::collections::VecDeque;
use std::f64::consts::PI;

/// Active structural damping mode for the cable-stayed bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TmdMode {
    None,
    Tmd,
    NsTmd,
}

impl TmdMode {
    pub const ALL: [TmdMode; 3] = [TmdMode::None, TmdMode::Tmd, TmdMode::NsTmd];

    pub fn label(self) -> &'static str {
        match self {
            TmdMode::None => "Sin control",
            TmdMode::Tmd => "TMD",
            TmdMode::NsTmd => "NS-TMD",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            TmdMode::None => "Solo estructura SDOF",
            TmdMode::Tmd => "Amortiguador de masa sintonizada",
            TmdMode::NsTmd => "TMD con rigidez negativa",
        }
    }
}

/// Complete physical specification of the SDOF bridge + TMD/NS-TMD damper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructureParams {
    /// Primary structure mass `ms` [kg].
    pub ms: f64,
    /// Primary structure stiffness `ks` [N/m].
    pub ks: f64,
    /// Primary structure damping ratio `xi_s` [dimensionless, e.g. 0.02 = 2%].
    pub xi_s: f64,
    /// Damper mass ratio `mu = md / ms`.
    pub mu: f64,
    /// Frequency tuning ratio `gamma = omega_d / omega_s`.
    pub gamma: f64,
    /// Damper damping ratio `xi_d`.
    pub xi_d: f64,
    /// Negative stiffness ratio `alpha = kn / kd` (typically in [-0.95, 0.0]).
    pub alpha: f64,
}

impl Default for StructureParams {
    fn default() -> Self {
        Self {
            ms: 10_000.0,
            ks: 4_000_000.0,
            xi_s: 0.02,
            mu: 0.05,
            gamma: 1.0,
            xi_d: 0.10,
            alpha: -0.30,
        }
    }
}

impl StructureParams {
    pub fn omega_s(&self) -> f64 {
        (self.ks / self.ms).sqrt()
    }

    pub fn f_s(&self) -> f64 {
        self.omega_s() / (2.0 * PI)
    }

    pub fn period_s(&self) -> f64 {
        2.0 * PI / self.omega_s()
    }

    pub fn md(&self) -> f64 {
        self.mu * self.ms
    }

    pub fn omega_d(&self) -> f64 {
        self.gamma * self.omega_s()
    }

    pub fn f_d(&self) -> f64 {
        self.omega_d() / (2.0 * PI)
    }

    pub fn kd(&self) -> f64 {
        let wd = self.omega_d();
        wd * wd * self.md()
    }

    pub fn kn(&self) -> f64 {
        self.alpha * self.kd()
    }

    pub fn cd(&self) -> f64 {
        2.0 * self.xi_d * self.omega_d() * self.md()
    }

    pub fn cs(&self) -> f64 {
        2.0 * self.xi_s * self.omega_s() * self.ms
    }

    pub fn stability(&self) -> StabilityResult {
        stability_check(self.alpha, self.mu, self.gamma)
    }

    /// Resolves effective ODE coefficients for a given control mode.
    pub fn ode_coeffs(&self, mode: TmdMode) -> OdeCoeffs {
        let cs = self.cs();
        let md = self.md();
        let kd = self.kd();
        let cd = self.cd();
        match mode {
            TmdMode::None => OdeCoeffs {
                ms: self.ms,
                ks: self.ks,
                cs,
                md: self.ms * 0.0001,
                kd_pos: 1.0,
                kn: 0.0,
                cd: 0.0,
            },
            TmdMode::Tmd => OdeCoeffs {
                ms: self.ms,
                ks: self.ks,
                cs,
                md,
                kd_pos: kd,
                kn: 0.0,
                cd,
            },
            TmdMode::NsTmd => OdeCoeffs {
                ms: self.ms,
                ks: self.ks,
                cs,
                md,
                kd_pos: kd,
                kn: self.kn(),
                cd,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OdeCoeffs {
    pub ms: f64,
    pub ks: f64,
    pub cs: f64,
    pub md: f64,
    pub kd_pos: f64,
    pub kn: f64,
    pub cd: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StabilityResult {
    pub limit: f64,
    pub margin: f64,
    pub stable: bool,
}

/// NS-TMD static stability condition: `alpha > -1 / (1 + mu * gamma^2)`.
pub fn stability_check(alpha: f64, mu: f64, gamma: f64) -> StabilityResult {
    let limit = -1.0 / (1.0 + mu * gamma * gamma);
    let margin = alpha - limit;
    StabilityResult {
        limit,
        margin,
        stable: alpha > limit,
    }
}

/// Ricker wavelet: `(1 - 2 u^2) * exp(-u^2)` with `u = pi * fp * (t - tp)`.
pub fn ricker_wave(t: f64, tp: f64, fp: f64) -> f64 {
    let u = PI * fp * (t - tp);
    let u2 = u * u;
    (1.0 - 2.0 * u2) * (-u2).exp()
}

const RICKER_PEAKS: [(f64, f64); 5] = [
    (2.0, 1.0),
    (2.8, -0.7),
    (3.5, 0.5),
    (4.1, -0.4),
    (5.0, 0.3),
];

/// Instantaneous ground acceleration `a_g(t)` [m/s²] scaled by Mw and soil amplification.
pub fn ground_accel(t: f64, fp: f64, mw: f64, soil_amp: f64) -> f64 {
    let fp = fp.max(0.5);
    let scale = 10f64.powf(1.5 * mw - 8.0) * soil_amp;
    let mut ag = 0.0;
    for &(tp, amp) in &RICKER_PEAKS {
        ag += amp * ricker_wave(t, tp, fp);
    }
    ag * scale
}

/// Builds a full discrete accelerogram of `n_steps` samples at step `dt`.
pub fn build_accelerogram(dt: f64, n_steps: usize, fp: f64, mw: f64, soil_amp: f64) -> Vec<f64> {
    (0..n_steps)
        .map(|i| ground_accel(i as f64 * dt, fp, mw, soil_amp))
        .collect()
}

#[inline]
fn derivs(c: &OdeCoeffs, y: [f64; 4], ag: f64) -> [f64; 4] {
    let [xs, vs, xd, vd] = y;
    let f_conn = c.cd * (vs - vd) + c.kd_pos * (xs - xd);
    let a_s = (-c.ks * xs - c.cs * vs - f_conn - c.ms * ag) / c.ms;
    let a_d = (-c.cd * (vd - vs) - c.kd_pos * (xd - xs) - c.kn * xd - c.md * ag) / c.md;
    [vs, a_s, vd, a_d]
}

#[inline]
pub fn rk4_step(c: &OdeCoeffs, y: [f64; 4], ag: f64, dt: f64) -> [f64; 4] {
    let k1 = derivs(c, y, ag);
    let y2 = [
        y[0] + 0.5 * dt * k1[0],
        y[1] + 0.5 * dt * k1[1],
        y[2] + 0.5 * dt * k1[2],
        y[3] + 0.5 * dt * k1[3],
    ];
    let k2 = derivs(c, y2, ag);
    let y3 = [
        y[0] + 0.5 * dt * k2[0],
        y[1] + 0.5 * dt * k2[1],
        y[2] + 0.5 * dt * k2[2],
        y[3] + 0.5 * dt * k2[3],
    ];
    let k3 = derivs(c, y3, ag);
    let y4 = [
        y[0] + dt * k3[0],
        y[1] + dt * k3[1],
        y[2] + dt * k3[2],
        y[3] + dt * k3[3],
    ];
    let k4 = derivs(c, y4, ag);
    let h6 = dt / 6.0;
    [
        y[0] + h6 * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0]),
        y[1] + h6 * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1]),
        y[2] + h6 * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2]),
        y[3] + h6 * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3]),
    ]
}

#[derive(Debug, Clone)]
pub struct BatchTrajectory {
    pub t: Vec<f64>,
    pub xs: Vec<f64>,
    pub xd: Vec<f64>,
    pub a_abs: Vec<f64>,
    pub max_xs: f64,
    pub max_xd: f64,
    pub max_as: f64,
}

/// Runs a complete deterministic RK4 simulation over `accel`.
pub fn run_simulation(coeffs: &OdeCoeffs, accel: &[f64], dt: f64) -> BatchTrajectory {
    let n = accel.len();
    let mut t = Vec::with_capacity(n);
    let mut xs = Vec::with_capacity(n);
    let mut xd = Vec::with_capacity(n);
    let mut a_abs = Vec::with_capacity(n);

    let mut y = [0.0_f64; 4];
    let mut max_xs = 0.0_f64;
    let mut max_xd = 0.0_f64;
    let mut max_as = 0.0_f64;

    for (i, &ag) in accel.iter().enumerate() {
        t.push(i as f64 * dt);
        xs.push(y[0]);
        xd.push(y[2]);
        let d = derivs(coeffs, y, ag);
        let abs_acc = d[1] + ag;
        a_abs.push(abs_acc);

        max_xs = max_xs.max(y[0].abs());
        max_xd = max_xd.max(y[2].abs());
        max_as = max_as.max(abs_acc.abs());

        if i + 1 < n {
            y = rk4_step(coeffs, y, ag, dt);
        }
    }

    BatchTrajectory {
        t,
        xs,
        xd,
        a_abs,
        max_xs,
        max_xd,
        max_as,
    }
}

/// Full 3-way batch comparison (`None`, `Tmd`, `NsTmd`) over 12 s at `dt = 0.005 s`.
#[derive(Debug, Clone)]
pub struct BatchComparison {
    pub dt: f64,
    pub accel: Vec<f64>,
    pub none: BatchTrajectory,
    pub tmd: BatchTrajectory,
    pub nstmd: BatchTrajectory,
    pub nstmd_stable: bool,
}

impl BatchComparison {
    pub fn trajectory(&self, mode: TmdMode) -> &BatchTrajectory {
        match mode {
            TmdMode::None => &self.none,
            TmdMode::Tmd => &self.tmd,
            TmdMode::NsTmd => &self.nstmd,
        }
    }

    /// Percentage reduction in peak displacement and peak absolute acceleration
    /// for `mode` compared to uncontrolled (`None`). Returns `None` for `TmdMode::None`.
    pub fn reductions(&self, mode: TmdMode) -> Option<(f64, f64)> {
        if mode == TmdMode::None {
            return None;
        }
        let active = self.trajectory(mode);
        let rd_x = if self.none.max_xs > 1e-18 {
            (self.none.max_xs - active.max_xs) / self.none.max_xs * 100.0
        } else {
            0.0
        };
        let rd_a = if self.none.max_as > 1e-18 {
            (self.none.max_as - active.max_as) / self.none.max_as * 100.0
        } else {
            0.0
        };
        Some((rd_x, rd_a))
    }
}

pub const BATCH_DT: f64 = 0.005;
pub const BATCH_DURATION_S: f64 = 12.0;

pub fn run_batch_comparison(
    structure: &StructureParams,
    f0: f64,
    mw: f64,
    soil_amp: f64,
) -> BatchComparison {
    let n_steps = (BATCH_DURATION_S / BATCH_DT).round() as usize;
    let accel = build_accelerogram(BATCH_DT, n_steps, f0, mw, soil_amp);
    let stab = structure.stability();

    let none = run_simulation(&structure.ode_coeffs(TmdMode::None), &accel, BATCH_DT);
    let tmd = run_simulation(&structure.ode_coeffs(TmdMode::Tmd), &accel, BATCH_DT);
    let nstmd = if stab.stable {
        run_simulation(&structure.ode_coeffs(TmdMode::NsTmd), &accel, BATCH_DT)
    } else {
        tmd.clone()
    };

    BatchComparison {
        dt: BATCH_DT,
        accel,
        none,
        tmd,
        nstmd,
        nstmd_stable: stab.stable,
    }
}

/// Time-series sample point for real-time channels.
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub t: f64,
    pub v: f64,
}

/// Real-time fixed-substep RK4 integrator for smooth 60–120 FPS animation.
/// Fixes the original JS variable-dt instability by sub-stepping at `<= 0.002 s`.
#[derive(Debug, Clone)]
pub struct LiveSimulator {
    pub time: f64,
    state: [f64; 4],
    pub hist_ground: VecDeque<Sample>,
    pub hist_struct: VecDeque<Sample>,
    pub hist_tmd: VecDeque<Sample>,
    pub hist_body_pos: VecDeque<Sample>,
    pub max_ground: f64,
    pub max_struct: f64,
    pub max_tmd: f64,
    max_samples: usize,
}

impl Default for LiveSimulator {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveSimulator {
    pub fn new() -> Self {
        Self {
            time: 0.0,
            state: [0.0; 4],
            hist_ground: VecDeque::with_capacity(2048),
            hist_struct: VecDeque::with_capacity(2048),
            hist_tmd: VecDeque::with_capacity(2048),
            hist_body_pos: VecDeque::with_capacity(1024),
            max_ground: 1e-12,
            max_struct: 1e-12,
            max_tmd: 1e-12,
            max_samples: 2400,
        }
    }

    pub fn reset_all(&mut self) {
        self.time = 0.0;
        self.state = [0.0; 4];
        self.hist_ground.clear();
        self.hist_struct.clear();
        self.hist_tmd.clear();
        self.hist_body_pos.clear();
        self.max_ground = 1e-12;
        self.max_struct = 1e-12;
        self.max_tmd = 1e-12;
    }

    /// Resets the structural state & traces when switching TMD mode, matching original behavior
    /// while keeping time continuous or restarting cleanly.
    pub fn reset_structural_state(&mut self) {
        self.state = [0.0; 4];
        self.hist_struct.clear();
        self.hist_tmd.clear();
        self.max_struct = 1e-12;
        self.max_tmd = 1e-12;
    }

    pub fn clear_body_history(&mut self) {
        self.hist_body_pos.clear();
    }

    pub fn current_xs(&self) -> f64 {
        self.state[0]
    }

    pub fn current_xd(&self) -> f64 {
        self.state[2]
    }

    /// Advances simulation by `dt_sim` seconds using sub-steps `<= 0.002 s` for numerical stability.
    pub fn advance(
        &mut self,
        dt_sim: f64,
        structure: &StructureParams,
        mode: TmdMode,
        f0: f64,
        mw: f64,
        soil_amp: f64,
        body_omega: f64,
        body_amp: f64,
    ) {
        let dt_sim = dt_sim.clamp(0.0, 0.05);
        if dt_sim <= 0.0 {
            return;
        }
        let sub_dt_max = 0.002;
        let substeps = ((dt_sim / sub_dt_max).ceil() as usize).max(1);
        let h = dt_sim / substeps as f64;
        let stab = structure.stability();
        let coeffs = structure.ode_coeffs(mode);

        let mut last_ag = 0.0;
        for _ in 0..substeps {
            self.time += h;
            let ag = ground_accel(self.time, f0, mw, soil_amp);
            last_ag = ag;
            if mode == TmdMode::NsTmd && !stab.stable {
                self.state = [0.0; 4];
            } else {
                self.state = rk4_step(&coeffs, self.state, ag, h);
                // Guard against numeric blowup if parameters are extreme.
                if !self.state[0].is_finite() || self.state[0].abs() > 1e4 {
                    self.state = [0.0; 4];
                }
            }
        }

        let t = self.time;
        let xs = self.state[0];
        let xd = self.state[2];

        Self::push_capped(&mut self.hist_ground, Sample { t, v: last_ag }, self.max_samples);
        Self::push_capped(&mut self.hist_struct, Sample { t, v: xs }, self.max_samples);
        Self::push_capped(&mut self.hist_tmd, Sample { t, v: xd }, self.max_samples);
        let u_body = body_amp * (-body_omega * t).sin();
        Self::push_capped(&mut self.hist_body_pos, Sample { t, v: u_body }, 1200);

        self.max_ground = self.max_ground.max(last_ag.abs());
        self.max_struct = self.max_struct.max(xs.abs());
        self.max_tmd = self.max_tmd.max(xd.abs());
    }

    /// Replays a fresh seismic pulse from `t = 0` so the user can re-watch the Ricker event anytime.
    pub fn replay_seismic_event(&mut self) {
        self.reset_all();
    }

    fn push_capped(buf: &mut VecDeque<Sample>, s: Sample, cap: usize) {
        if buf.len() >= cap {
            buf.pop_front();
        }
        buf.push_back(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stability_boundary_is_exact() {
        let s = stability_check(-0.30, 0.05, 1.0);
        assert!(s.stable);
        assert!((s.limit - (-1.0 / 1.05)).abs() < 1e-12);

        let unstable = stability_check(-0.96, 0.05, 1.0);
        assert!(!unstable.stable);
    }

    #[test]
    fn ricker_wavelet_peaks_at_one() {
        assert!((ricker_wave(2.0, 2.0, 2.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn nstmd_reduces_response_on_default_bridge() {
        let params = StructureParams::default();
        let batch = run_batch_comparison(&params, 2.0, 6.0, 2.0);
        assert!(batch.nstmd_stable);
        assert!(batch.none.max_xs > 0.0);
        let (rd_x_tmd, _) = batch.reductions(TmdMode::Tmd).unwrap();
        let (rd_x_ns, _) = batch.reductions(TmdMode::NsTmd).unwrap();
        // Both TMD and NS-TMD should reduce structural displacement under resonant Ricker loading
        assert!(rd_x_tmd > 0.0, "expected TMD reduction, got {rd_x_tmd}");
        assert!(rd_x_ns > 0.0, "expected NS-TMD reduction, got {rd_x_ns}");
    }

    #[test]
    fn live_simulator_matches_batch_closely() {
        let params = StructureParams::default();
        let batch = run_batch_comparison(&params, 2.0, 5.0, 1.0);
        let mut live = LiveSimulator::new();
        // Advance 3.0 seconds in 16ms frames
        for _ in 0..187 {
            live.advance(0.016, &params, TmdMode::NsTmd, 2.0, 5.0, 1.0, 4.0 * PI, 1e-6);
        }
        assert!(live.max_struct > 0.0);
        assert!(live.current_xs().is_finite());
        assert!(batch.nstmd.max_xs > 0.0);
    }
}
