use std::f64::consts::PI;

/// Site soil classification with physical shear velocity and density.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoilKind {
    Rock,
    Clay,
    Sand,
}

impl SoilKind {
    pub const ALL: [SoilKind; 3] = [SoilKind::Rock, SoilKind::Clay, SoilKind::Sand];

    pub fn meta(self) -> SoilMeta {
        match self {
            SoilKind::Rock => SoilMeta {
                kind: SoilKind::Rock,
                id: "rock",
                name: "Suelo rocoso",
                short_label: "Roca",
                vs: 1200.0,
                rho: 2500.0,
                humidity: 0.02,
                soil_class: "Clase A (NEHRP)",
                description: "Material rígido y compacto. Alta velocidad de propagación y amplificación mínima.",
                notes: "vS > 760 m/s · Base de referencia",
                manual_amp_range: None,
            },
            SoilKind::Clay => SoilMeta {
                kind: SoilKind::Clay,
                id: "clay",
                name: "Suelo arcilloso",
                short_label: "Arcilla",
                vs: 120.0,
                rho: 1500.0,
                humidity: 0.80,
                soil_class: "Clase E (NEHRP)",
                description: "Alta plasticidad y humedad. Baja velocidad de onda y amplificación configurable entre ×2.0 y ×2.5.",
                notes: "vS = 120 m/s · ρ = 1500 kg/m³",
                manual_amp_range: Some((2.0, 2.5)),
            },
            SoilKind::Sand => SoilMeta {
                kind: SoilKind::Sand,
                id: "sand",
                name: "Suelo arenoso",
                short_label: "Arena",
                vs: 150.0,
                rho: 1800.0,
                humidity: 0.35,
                soil_class: "Clase D (NEHRP)",
                description: "Suelo granular de rigidez reducida. Amplificación configurable entre ×2.0 y ×2.4.",
                notes: "vS = 150 m/s · ρ = 1800 kg/m³",
                manual_amp_range: Some((2.0, 2.4)),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SoilMeta {
    pub kind: SoilKind,
    pub id: &'static str,
    pub name: &'static str,
    pub short_label: &'static str,
    pub vs: f64,
    pub rho: f64,
    pub humidity: f64,
    pub soil_class: &'static str,
    pub description: &'static str,
    pub notes: &'static str,
    pub manual_amp_range: Option<(f64, f64)>,
}

/// Computes the seismic amplification factor relative to reference rock:
/// `A2 / A1 = sqrt((rho_rock * vs_rock) / (rho_soil * vs_soil))`,
/// or uses the manual site factor when provided (for Sand/Clay ranges).
pub fn soil_amp_factor(kind: SoilKind, manual_factor: Option<f64>) -> f64 {
    if let Some(f) = manual_factor {
        return f;
    }
    let rock = SoilKind::Rock.meta();
    let soil = kind.meta();
    ((rock.rho * rock.vs) / (soil.rho * soil.vs)).sqrt()
}

/// Love and Rayleigh surface wave properties for a given soil and excitation frequency.
#[derive(Debug, Clone, Copy)]
pub struct SoilWaveParams {
    pub kind: SoilKind,
    pub f: f64,
    pub omega: f64,
    pub period: f64,
    pub amp_factor: f64,
    pub v_love: f64,
    pub lambda_love: f64,
    pub k_love: f64,
    pub amp_love: f64,
    pub ec_love: f64,
    pub ep_love: f64,
    pub em_love: f64,
    pub i_love: f64,
    pub v_rayleigh: f64,
    pub lambda_rayleigh: f64,
    pub k_rayleigh: f64,
    pub amp_rayleigh: f64,
    pub ec_rayleigh: f64,
    pub ep_rayleigh: f64,
    pub em_rayleigh: f64,
    pub i_rayleigh: f64,
}

/// Computes Love (`vL = vs`) and Rayleigh (`vR = 0.919 * vs`, `ampR = 0.71 * ampL`)
/// surface wave quantities for a soil type.
pub fn calc_soil_wave(
    kind: SoilKind,
    f0: f64,
    a_ref: f64,
    manual_amp_factor: Option<f64>,
) -> SoilWaveParams {
    let meta = kind.meta();
    let f = f0.max(0.05);
    let factor = soil_amp_factor(kind, manual_amp_factor);
    let v_love = meta.vs;
    let v_rayleigh = meta.vs * 0.919;
    let amp_love = a_ref * factor;
    let amp_rayleigh = amp_love * 0.71;
    let omega = 2.0 * PI * f;
    let period = 1.0 / f;
    let lambda_love = v_love / f;
    let lambda_rayleigh = v_rayleigh / f;
    let k_love = omega / v_love;
    let k_rayleigh = omega / v_rayleigh;

    let ec_love = 0.5 * meta.rho * omega * omega * amp_love * amp_love;
    let ep_love = ec_love;
    let em_love = ec_love + ep_love;
    let i_love = 0.5 * meta.rho * v_love * omega * omega * amp_love * amp_love;

    let ec_rayleigh = 0.5 * meta.rho * omega * omega * amp_rayleigh * amp_rayleigh;
    let ep_rayleigh = ec_rayleigh;
    let em_rayleigh = ec_rayleigh + ep_rayleigh;
    let i_rayleigh = 0.5 * meta.rho * v_rayleigh * omega * omega * amp_rayleigh * amp_rayleigh;

    SoilWaveParams {
        kind,
        f,
        omega,
        period,
        amp_factor: factor,
        v_love,
        lambda_love,
        k_love,
        amp_love,
        ec_love,
        ep_love,
        em_love,
        i_love,
        v_rayleigh,
        lambda_rayleigh,
        k_rayleigh,
        amp_rayleigh,
        ec_rayleigh,
        ep_rayleigh,
        em_rayleigh,
        i_rayleigh,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rock_amp_factor_is_unity() {
        assert!((soil_amp_factor(SoilKind::Rock, None) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn clay_manual_vs_physical_amp() {
        let manual = calc_soil_wave(SoilKind::Clay, 2.0, 1e-6, Some(2.3));
        assert!((manual.amp_love - 2.3e-6).abs() < 1e-15);
        assert!((manual.amp_rayleigh - 2.3e-6 * 0.71).abs() < 1e-15);
        assert!((manual.v_rayleigh - 120.0 * 0.919).abs() < 1e-12);

        let phys = soil_amp_factor(SoilKind::Clay, None);
        let expected = ((2500.0 * 1200.0) / (1500.0 * 120.0_f64)).sqrt();
        assert!((phys - expected).abs() < 1e-12);
    }
}
