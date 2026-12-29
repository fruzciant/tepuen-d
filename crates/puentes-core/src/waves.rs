use std::f64::consts::PI;

/// Reference displacement amplitude for fixed-scale body wave inspection (1 µm).
pub const FIXED_AMPLITUDE_M: f64 = 1e-6;

/// Body wave physical parameters computed from medium density `rho`,
/// shear modulus `G` (in Pascals), frequency `f0`, and displacement amplitude `a`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyWaveParams {
    pub rho: f64,
    pub g_pa: f64,
    pub f0: f64,
    pub a: f64,
    pub v: f64,
    pub period: f64,
    pub lambda: f64,
    pub omega: f64,
    pub k: f64,
    pub ec: f64,
    pub ep: f64,
    pub em: f64,
    pub intensity: f64,
}

/// Computes shear/body wave propagation parameters:
/// `v = sqrt(G / rho)`, `T = 1 / f0`, `lambda = v / f0`, `omega = 2*pi*f0`, `k = 2*pi / lambda`,
/// `Ec = Ep = 0.5 * rho * omega^2 * A^2`, `Em = Ec + Ep`, `I = 0.5 * rho * v * omega^2 * A^2`.
pub fn calc_body_waves(rho: f64, g_pa: f64, f0: f64, a: f64) -> BodyWaveParams {
    let rho = rho.max(1.0);
    let g_pa = g_pa.max(1.0);
    let f0 = f0.max(0.05);
    let v = (g_pa / rho).sqrt();
    let period = 1.0 / f0;
    let lambda = v / f0;
    let omega = 2.0 * PI * f0;
    let k = 2.0 * PI / lambda;
    let ec = 0.5 * rho * omega * omega * a * a;
    let ep = ec;
    let em = ec + ep;
    let intensity = 0.5 * rho * v * omega * omega * a * a;

    BodyWaveParams {
        rho,
        g_pa,
        f0,
        a,
        v,
        period,
        lambda,
        omega,
        k,
        ec,
        ep,
        em,
        intensity,
    }
}

/// Simplified Brune (1970) magnitude-to-reference-amplitude model:
/// `log10(A) ≈ 1.5 * Mw - 14.6` (peak displacement in meters at ~100 km).
pub fn magnitude_to_amplitude(mw: f64) -> f64 {
    10f64.powf(1.5 * mw - 14.6)
}

/// Geological layer of Earth's interior used in the 2D seismic cross-section.
#[derive(Debug, Clone, Copy)]
pub struct EarthLayer {
    pub id: &'static str,
    pub name: &'static str,
    pub depth_km: (u32, u32),
    pub frac_y: (f32, f32),
    pub rho_min: f64,
    pub rho_max: f64,
    pub temp: &'static str,
    pub pressure: &'static str,
    pub density_label: &'static str,
    pub humidity: &'static str,
    pub v_p_kms: f64,
    pub v_s_kms: Option<f64>,
    pub state: &'static str,
    pub wave_note: &'static str,
    /// Subtle base RGB tint for the layer fill in geological cross-sections.
    pub rgb: (u8, u8, u8),
}

impl EarthLayer {
    pub fn is_atmosphere(&self) -> bool {
        self.id == "atm"
    }

    pub fn mean_rho(&self) -> f64 {
        0.5 * (self.rho_min + self.rho_max)
    }
}

pub const EARTH_LAYERS: [EarthLayer; 8] = [
    EarthLayer {
        id: "atm",
        name: "Atmósfera",
        depth_km: (0, 0),
        frac_y: (0.00, 0.42),
        rho_min: 1.2,
        rho_max: 1.2,
        temp: "15 °C",
        pressure: "0.1 MPa",
        density_label: "1.2 kg/m³",
        humidity: "Variable",
        v_p_kms: 0.34,
        v_s_kms: None,
        state: "Gas",
        wave_note: "Solo ondas P (sonido). Las ondas S no se propagan en fluidos.",
        rgb: (14, 24, 38),
    },
    EarthLayer {
        id: "crust_u",
        name: "Corteza Superior",
        depth_km: (0, 15),
        frac_y: (0.42, 0.50),
        rho_min: 2600.0,
        rho_max: 2800.0,
        temp: "15–300 °C",
        pressure: "0–0.5 GPa",
        density_label: "2600–2800 kg/m³",
        humidity: "Alta (acuíferos)",
        v_p_kms: 5.5,
        v_s_kms: Some(3.2),
        state: "Sólido poroso",
        wave_note: "P y S presentes. Reflexiones en límites sedimentarios.",
        rgb: (47, 82, 51),
    },
    EarthLayer {
        id: "crust_l",
        name: "Corteza Inferior",
        depth_km: (15, 35),
        frac_y: (0.50, 0.57),
        rho_min: 2800.0,
        rho_max: 3000.0,
        temp: "300–600 °C",
        pressure: "0.5–1.2 GPa",
        density_label: "2800–3000 kg/m³",
        humidity: "Baja",
        v_p_kms: 6.5,
        v_s_kms: Some(3.8),
        state: "Sólido denso",
        wave_note: "P y S aceleradas. Discontinuidad de Moho en la base.",
        rgb: (68, 96, 58),
    },
    EarthLayer {
        id: "mantle_u",
        name: "Manto Superior",
        depth_km: (35, 410),
        frac_y: (0.57, 0.67),
        rho_min: 3200.0,
        rho_max: 3500.0,
        temp: "600–1400 °C",
        pressure: "1.2–14 GPa",
        density_label: "3200–3500 kg/m³",
        humidity: "Mínima",
        v_p_kms: 8.0,
        v_s_kms: Some(4.5),
        state: "Sólido / Plástico",
        wave_note: "Refracción brusca al cruzar la discontinuidad de Moho (~8 km/s).",
        rgb: (132, 62, 34),
    },
    EarthLayer {
        id: "mantle_t",
        name: "Zona de Transición",
        depth_km: (410, 660),
        frac_y: (0.67, 0.74),
        rho_min: 3500.0,
        rho_max: 4000.0,
        temp: "1400–1700 °C",
        pressure: "14–24 GPa",
        density_label: "3500–4000 kg/m³",
        humidity: "Trazas minerales",
        v_p_kms: 9.5,
        v_s_kms: Some(5.2),
        state: "Mineral denso",
        wave_note: "Discontinuidades sísmicas por cambio de fase a 410 y 660 km.",
        rgb: (158, 86, 32),
    },
    EarthLayer {
        id: "mantle_l",
        name: "Manto Inferior",
        depth_km: (660, 2890),
        frac_y: (0.74, 0.84),
        rho_min: 4400.0,
        rho_max: 5500.0,
        temp: "1700–3700 °C",
        pressure: "24–136 GPa",
        density_label: "4400–5500 kg/m³",
        humidity: "Sin agua libre",
        v_p_kms: 11.5,
        v_s_kms: Some(6.7),
        state: "Sólido rígido",
        wave_note: "Mayores velocidades de propagación P y S del manto.",
        rgb: (178, 102, 34),
    },
    EarthLayer {
        id: "core_o",
        name: "Núcleo Externo",
        depth_km: (2890, 5150),
        frac_y: (0.84, 0.93),
        rho_min: 9900.0,
        rho_max: 12200.0,
        temp: "3700–5000 °C",
        pressure: "136–330 GPa",
        density_label: "9900–12200 kg/m³",
        humidity: "Sin agua",
        v_p_kms: 8.0,
        v_s_kms: None,
        state: "Líquido (Fe-Ni)",
        wave_note: "Ondas S bloqueadas. Solo P atraviesa (zona de sombra sísmica).",
        rgb: (148, 42, 42),
    },
    EarthLayer {
        id: "core_i",
        name: "Núcleo Interno",
        depth_km: (5150, 6371),
        frac_y: (0.93, 1.00),
        rho_min: 12200.0,
        rho_max: 13100.0,
        temp: "5000–6000 °C",
        pressure: "330–360 GPa",
        density_label: "12200–13100 kg/m³",
        humidity: "Sin agua",
        v_p_kms: 11.0,
        v_s_kms: Some(3.5),
        state: "Sólido (Fe-Ni)",
        wave_note: "Ondas P y S se propagan nuevamente. Alta anisotropía sísmica.",
        rgb: (186, 128, 42),
    },
];

/// Derived P and S wave metrics inside a specific Earth layer.
#[derive(Debug, Clone, Copy)]
pub struct LayerWaveParams {
    pub layer_index: usize,
    pub v_p: f64,
    pub v_s: Option<f64>,
    pub v_primary: f64,
    pub f: f64,
    pub period: f64,
    pub omega: f64,
    pub k_primary: f64,
    pub lambda_primary: f64,
    pub lambda_p: f64,
    pub lambda_s: Option<f64>,
    pub a_max: f64,
    pub ec: f64,
    pub ep: f64,
    pub em: f64,
    pub rho: f64,
    pub a: f64,
}

pub fn calc_layer_params(layer_index: usize, f0: f64, a: f64) -> Option<LayerWaveParams> {
    let layer = EARTH_LAYERS.get(layer_index)?;
    if layer.is_atmosphere() {
        return None;
    }
    let f = f0.max(0.05);
    let rho = layer.mean_rho();
    let v_p = layer.v_p_kms * 1000.0;
    let v_s = layer.v_s_kms.map(|v| v * 1000.0);
    let v_primary = v_s.unwrap_or(v_p);
    let period = 1.0 / f;
    let omega = 2.0 * PI * f;
    let k_primary = omega / v_primary;
    let lambda_primary = v_primary / f;
    let lambda_p = v_p / f;
    let lambda_s = v_s.map(|vs| vs / f);
    let a_max = a * omega * omega;
    let ec = 0.5 * rho * omega * omega * a * a;
    let ep = ec;
    let em = ec + ep;

    Some(LayerWaveParams {
        layer_index,
        v_p,
        v_s,
        v_primary,
        f,
        period,
        omega,
        k_primary,
        lambda_primary,
        lambda_p,
        lambda_s,
        a_max,
        ec,
        ep,
        em,
        rho,
        a,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_wave_formulas_match_reference() {
        let p = calc_body_waves(2700.0, 30e9, 2.0, 1e-6);
        let expected_v = (30e9_f64 / 2700.0).sqrt();
        assert!((p.v - expected_v).abs() < 1e-9);
        assert!((p.period - 0.5).abs() < 1e-12);
        assert!((p.lambda - expected_v / 2.0).abs() < 1e-9);
        assert!((p.ec - p.ep).abs() < 1e-20);
        assert!((p.em - 2.0 * p.ec).abs() < 1e-20);
        assert!((p.intensity - p.ec * p.v).abs() < 1e-12);
    }

    #[test]
    fn brune_magnitude_scaling() {
        let a5 = magnitude_to_amplitude(5.0);
        let a7 = magnitude_to_amplitude(7.0);
        assert!((a7 / a5 - 1000.0).abs() / 1000.0 < 1e-12);
    }

    #[test]
    fn outer_core_blocks_s_waves() {
        let outer = calc_layer_params(6, 2.0, 1e-6).unwrap();
        assert!(outer.v_s.is_none());
        assert!((outer.v_p - 8000.0).abs() < 1e-6);
        assert!(calc_layer_params(0, 2.0, 1e-6).is_none());
    }
}
