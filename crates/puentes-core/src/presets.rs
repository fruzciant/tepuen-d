use crate::rk4::{StructureParams, TmdMode};
use crate::soil::SoilKind;

/// Richter magnitude quick-select presets matching the original simulator.
#[derive(Debug, Clone, Copy)]
pub struct RichterPreset {
    pub label: &'static str,
    pub mw: f64,
    pub desc: &'static str,
}

pub const RICHTER_PRESETS: [RichterPreset; 5] = [
    RichterPreset {
        label: "Micro (Mw 2.0)",
        mw: 2.0,
        desc: "Imperceptible",
    },
    RichterPreset {
        label: "Menor (Mw 3.5)",
        mw: 3.5,
        desc: "Perceptible leve",
    },
    RichterPreset {
        label: "Moderado (Mw 5.0)",
        mw: 5.0,
        desc: "Daños menores",
    },
    RichterPreset {
        label: "Fuerte (Mw 6.5)",
        mw: 6.5,
        desc: "Daños moderados",
    },
    RichterPreset {
        label: "Mayor (Mw 7.5)",
        mw: 7.5,
        desc: "Daños severos",
    },
];

/// Complete engineering scenarios for rapid comparative exploration.
#[derive(Debug, Clone, Copy)]
pub struct ScenarioPreset {
    pub name: &'static str,
    pub subtitle: &'static str,
    pub rho: f64,
    pub g_gpa: f64,
    pub f0: f64,
    pub mw: f64,
    pub soil: SoilKind,
    pub sand_amp: f64,
    pub clay_amp: f64,
    pub mode: TmdMode,
    pub structure: StructureParams,
}

pub const SCENARIO_PRESETS: [ScenarioPreset; 4] = [
    ScenarioPreset {
        name: "Base en Roca",
        subtitle: "Mw 5.0 · Sin control",
        rho: 2700.0,
        g_gpa: 30.0,
        f0: 2.0,
        mw: 5.0,
        soil: SoilKind::Rock,
        sand_amp: 2.0,
        clay_amp: 2.0,
        mode: TmdMode::None,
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
        name: "Arcilla + NS-TMD",
        subtitle: "Mw 6.5 · ×2.3 · α = -0.35",
        rho: 2400.0,
        g_gpa: 18.0,
        f0: 2.5,
        mw: 6.5,
        soil: SoilKind::Clay,
        sand_amp: 2.1,
        clay_amp: 2.3,
        mode: TmdMode::NsTmd,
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
        name: "Arena + TMD Clásico",
        subtitle: "Mw 6.0 · ×2.2 · μ = 5%",
        rho: 2500.0,
        g_gpa: 22.0,
        f0: 3.0,
        mw: 6.0,
        soil: SoilKind::Sand,
        sand_amp: 2.2,
        clay_amp: 2.0,
        mode: TmdMode::Tmd,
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
        name: "Sismo Severo · Resonancia",
        subtitle: "Mw 7.5 · Arcilla ×2.5 · NS-TMD",
        rho: 2200.0,
        g_gpa: 12.0,
        f0: 3.2,
        mw: 7.5,
        soil: SoilKind::Clay,
        sand_amp: 2.4,
        clay_amp: 2.5,
        mode: TmdMode::NsTmd,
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
