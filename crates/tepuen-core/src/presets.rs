use crate::rk4::StructureParams;
use crate::soil::SoilKind;

/// A complete starting point: earthquake, soil and bridge. The control mode is left to the
/// user, so every scenario can be compared with and without a damper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScenarioPreset {
    pub name: &'static str,
    pub rho: f64,
    pub g_gpa: f64,
    pub f0: f64,
    pub mw: f64,
    pub soil: SoilKind,
    pub sand_amp: f64,
    pub clay_amp: f64,
    pub structure: StructureParams,
}

impl std::fmt::Display for ScenarioPreset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

pub const SCENARIO_PRESETS: [ScenarioPreset; 4] = [
    ScenarioPreset {
        name: "Moderado en roca",
        rho: 2700.0,
        g_gpa: 30.0,
        f0: 2.0,
        mw: 5.0,
        soil: SoilKind::Rock,
        sand_amp: 2.0,
        clay_amp: 2.0,
        structure: StructureParams {
            ms: 10_000.0,
            ks: 4_000_000.0,
            xi_s: 0.02,
            mu: 0.05,
            gamma: 1.0,
            xi_d: 0.10,
            alpha: -0.30,
        },
    },
    ScenarioPreset {
        name: "Fuerte en arcilla",
        rho: 2400.0,
        g_gpa: 18.0,
        f0: 2.5,
        mw: 6.5,
        soil: SoilKind::Clay,
        sand_amp: 2.1,
        clay_amp: 2.3,
        structure: StructureParams {
            ms: 12_000.0,
            ks: 3_600_000.0,
            xi_s: 0.02,
            mu: 0.06,
            gamma: 0.96,
            xi_d: 0.14,
            alpha: -0.35,
        },
    },
    ScenarioPreset {
        name: "Fuerte en arena",
        rho: 2500.0,
        g_gpa: 22.0,
        f0: 3.0,
        mw: 6.0,
        soil: SoilKind::Sand,
        sand_amp: 2.2,
        clay_amp: 2.0,
        structure: StructureParams {
            ms: 10_000.0,
            ks: 4_000_000.0,
            xi_s: 0.02,
            mu: 0.05,
            gamma: 0.98,
            xi_d: 0.12,
            alpha: -0.30,
        },
    },
    ScenarioPreset {
        name: "Mayor, en resonancia",
        rho: 2200.0,
        g_gpa: 12.0,
        f0: 3.2,
        mw: 7.5,
        soil: SoilKind::Clay,
        sand_amp: 2.4,
        clay_amp: 2.5,
        structure: StructureParams {
            ms: 10_000.0,
            ks: 4_000_000.0,
            xi_s: 0.015,
            mu: 0.08,
            gamma: 0.95,
            xi_d: 0.18,
            alpha: -0.45,
        },
    },
];
