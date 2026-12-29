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

const RICKER_PEAKS: [(f64, f64); 5] =
    [(2.0, 1.0), (2.8, -0.7), (3.5, 0.5), (4.1, -0.4), (5.0, 0.3)];

/// Standard gravity [m/s²].
pub const G0: f64 = 9.80665;
/// Assumed distance from the site to the fault rupture [km].
pub const SITE_DISTANCE_KM: f64 = 40.0;
/// Magnitude range offered by the app. The upper bound is the limit of the regression.
pub const MW_RANGE: (f64, f64) = (3.0, 7.7);
/// Below this magnitude the regression is extrapolated.
pub const MW_REGRESSION_MIN: f64 = 5.0;

/// Median peak horizontal acceleration on rock [m/s²], Joyner & Boore (1981):
/// `log10 A[g] = -1.02 + 0.249 M - log10 r - 0.00255 r`, `r = sqrt(d² + 7.3²)`.
/// Source: USGS Open-File Report 82-591, eq. 4, with P = 0 (50th percentile).
pub fn peak_rock_accel(mw: f64, distance_km: f64) -> f64 {
    let r = distance_km.hypot(7.3);
    10f64.powf(-1.02 + 0.249 * mw - r.log10() - 0.00255 * r) * G0
}

/// Instantaneous ground acceleration `a_g(t)` [m/s²] scaled by Mw and soil amplification.
pub fn ground_accel(t: f64, fp: f64, mw: f64, soil_amp: f64) -> f64 {
    let fp = fp.max(0.5);
    let scale = peak_rock_accel(mw, SITE_DISTANCE_KM) * soil_amp;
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

/// Linear interpolation of a series sampled every [`BATCH_DT`], clamped to its ends.
pub fn sample_at(series: &[f64], t: f64) -> f64 {
    let Some(last) = series.len().checked_sub(1) else {
        return 0.0;
    };
    let pos = (t / BATCH_DT).clamp(0.0, last as f64);
    let i = pos as usize;
    let next = series[(i + 1).min(last)];
    series[i] + (next - series[i]) * (pos - i as f64)
}

/// Response of the three control modes to the same accelerogram.
#[derive(Debug, Clone)]
pub struct BatchComparison {
    pub accel: Vec<f64>,
    pub max_ground: f64,
    pub none: BatchTrajectory,
    pub tmd: BatchTrajectory,
    /// `None` when the negative stiffness makes the system unstable.
    pub nstmd: Option<BatchTrajectory>,
}

impl BatchComparison {
    /// Trajectory for `mode`, or `None` if that configuration is unstable.
    pub fn trajectory(&self, mode: TmdMode) -> Option<&BatchTrajectory> {
        match mode {
            TmdMode::None => Some(&self.none),
            TmdMode::Tmd => Some(&self.tmd),
            TmdMode::NsTmd => self.nstmd.as_ref(),
        }
    }

    /// Percentage reduction in peak displacement and peak absolute acceleration against
    /// the uncontrolled bridge. `None` for the uncontrolled mode and unstable systems.
    pub fn reductions(&self, mode: TmdMode) -> Option<(f64, f64)> {
        if mode == TmdMode::None {
            return None;
        }
        let active = self.trajectory(mode)?;
        let cut = |base: f64, now: f64| {
            if base > 1e-18 {
                (base - now) / base * 100.0
            } else {
                0.0
            }
        };
        Some((
            cut(self.none.max_xs, active.max_xs),
            cut(self.none.max_as, active.max_as),
        ))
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
    let n_steps = (BATCH_DURATION_S / BATCH_DT).round() as usize + 1;
    let accel = build_accelerogram(BATCH_DT, n_steps, f0, mw, soil_amp);
    let run = |mode| run_simulation(&structure.ode_coeffs(mode), &accel, BATCH_DT);

    BatchComparison {
        max_ground: accel.iter().fold(0.0, |m, a| a.abs().max(m)),
        none: run(TmdMode::None),
        tmd: run(TmdMode::Tmd),
        nstmd: structure.stability().stable.then(|| run(TmdMode::NsTmd)),
        accel,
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
    fn rock_accel_matches_hand_computed_values() {
        // r = sqrt(40² + 7.3²) = 40.6607 km
        // M 5.0: log A = -1.02 + 1.245 - 1.609175 - 0.103685 = -1.487860 -> 0.032519 g
        assert!((peak_rock_accel(5.0, 40.0) / G0 - 0.032519).abs() < 1e-5);
        // M 7.5: log A = -0.865360 -> 0.136345 g
        assert!((peak_rock_accel(7.5, 40.0) / G0 - 0.136345).abs() < 1e-5);
    }

    #[test]
    fn reductions_do_not_depend_on_the_magnitude_scale() {
        // The model is linear, so the study's percentages survive the recalibration.
        // Reference values computed with the original scale 10^(1.5 Mw - 8) at Mw 5.
        for mw in [3.0, 5.0, 7.7] {
            let b = run_batch_comparison(&StructureParams::default(), 2.0, mw, 1.0);
            let (tmd, _) = b.reductions(TmdMode::Tmd).unwrap();
            let (ns, _) = b.reductions(TmdMode::NsTmd).unwrap();
            assert!((tmd - 26.1).abs() < 0.1, "TMD {tmd}");
            assert!((ns - 33.0).abs() < 0.1, "NS-TMD {ns}");
        }
    }

    #[test]
    fn unstable_nstmd_reports_no_results() {
        let params = StructureParams {
            alpha: -0.95,
            mu: 0.20,
            ..Default::default()
        };
        let b = run_batch_comparison(&params, 2.0, 6.0, 1.0);
        assert!(b.trajectory(TmdMode::NsTmd).is_none());
        assert!(b.reductions(TmdMode::NsTmd).is_none());
        assert!(b.reductions(TmdMode::Tmd).is_some());
    }

    #[test]
    fn sampling_interpolates_and_clamps() {
        let s = [0.0, 1.0, 3.0];
        assert_eq!(sample_at(&s, -1.0), 0.0);
        assert!((sample_at(&s, 1.5 * BATCH_DT) - 2.0).abs() < 1e-9);
        assert_eq!(sample_at(&s, 99.0), 3.0);
        assert_eq!(sample_at(&[], 1.0), 0.0);
    }
}
