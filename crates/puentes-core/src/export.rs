use std::collections::BTreeSet;
use std::fmt;
use std::fs::File;
use std::io::Write;
use std::path::Path;

use chrono::Local;
use rust_xlsxwriter::{Color, Format, Workbook, XlsxError};

use crate::rk4::{BatchComparison, StructureParams, TmdMode};
use crate::soil::SoilKind;
use crate::waves::BodyWaveParams;

/// All 33 exportable variables across the 6 original domain groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VarKey {
    // Entrada sísmica
    Mw,
    F0,
    Rho,
    GGpa,
    ARef,
    // Tipo de suelo y onda
    SoilName,
    AmpFactor,
    WaveV,
    WaveT,
    WaveLambda,
    // Estructura (SDOF)
    Ms,
    KsMn,
    XiSPct,
    OmegaS,
    Cs,
    // Sistema de control
    TmdMode,
    MuPct,
    Gamma,
    XiDPct,
    Alpha,
    OmegaD,
    Md,
    KdKn,
    KnKn,
    Cd,
    StabLimit,
    StabMargin,
    // Salidas — sismógrafo
    MaxG,
    MaxXs,
    MaxXd,
    // Salidas — reducción batch
    RdX,
    RdA,
    MaxXsNone,
    MaxXsAct,
    MaxAsNone,
    MaxAsAct,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarGroup {
    SeismicInput,
    SoilAndWave,
    Structure,
    ControlSystem,
    SeismographOutputs,
    BatchReductionOutputs,
}

impl VarGroup {
    pub const ALL: [VarGroup; 6] = [
        VarGroup::SeismicInput,
        VarGroup::SoilAndWave,
        VarGroup::Structure,
        VarGroup::ControlSystem,
        VarGroup::SeismographOutputs,
        VarGroup::BatchReductionOutputs,
    ];

    pub fn title(self) -> &'static str {
        match self {
            VarGroup::SeismicInput => "Entrada sísmica",
            VarGroup::SoilAndWave => "Tipo de suelo y onda",
            VarGroup::Structure => "Estructura (SDOF)",
            VarGroup::ControlSystem => "Sistema de control",
            VarGroup::SeismographOutputs => "Salidas — Sismógrafo en vivo",
            VarGroup::BatchReductionOutputs => "Salidas — Reducción comparativa",
        }
    }

    pub fn vars(self) -> &'static [VarKey] {
        use VarKey::*;
        match self {
            VarGroup::SeismicInput => &[Mw, F0, Rho, GGpa, ARef],
            VarGroup::SoilAndWave => &[SoilName, AmpFactor, WaveV, WaveT, WaveLambda],
            VarGroup::Structure => &[Ms, KsMn, XiSPct, OmegaS, Cs],
            VarGroup::ControlSystem => &[
                TmdMode, MuPct, Gamma, XiDPct, Alpha, OmegaD, Md, KdKn, KnKn, Cd, StabLimit,
                StabMargin,
            ],
            VarGroup::SeismographOutputs => &[MaxG, MaxXs, MaxXd],
            VarGroup::BatchReductionOutputs => {
                &[RdX, RdA, MaxXsNone, MaxXsAct, MaxAsNone, MaxAsAct]
            }
        }
    }
}

impl VarKey {
    pub fn label(self) -> &'static str {
        match self {
            VarKey::Mw => "Magnitud Mw",
            VarKey::F0 => "Frecuencia f₀",
            VarKey::Rho => "Densidad ρ",
            VarKey::GGpa => "Rigidez G",
            VarKey::ARef => "Amplitud Brune A_ref",
            VarKey::SoilName => "Nombre del suelo",
            VarKey::AmpFactor => "Factor amplificación",
            VarKey::WaveV => "Vel. propagación v",
            VarKey::WaveT => "Período onda T",
            VarKey::WaveLambda => "Long. de onda λ",
            VarKey::Ms => "Masa ms",
            VarKey::KsMn => "Rigidez ks",
            VarKey::XiSPct => "Amort. ξs",
            VarKey::OmegaS => "Frec. natural ωs",
            VarKey::Cs => "Coef. amort. cs",
            VarKey::TmdMode => "Modo de control",
            VarKey::MuPct => "Relación masa μ",
            VarKey::Gamma => "Relación frec. γ",
            VarKey::XiDPct => "Amort. TMD ξd",
            VarKey::Alpha => "Rigidez neg. α",
            VarKey::OmegaD => "Frec. TMD ωd",
            VarKey::Md => "Masa TMD md",
            VarKey::KdKn => "Rigidez kd",
            VarKey::KnKn => "Rigidez neg. kn",
            VarKey::Cd => "Coef. amort. cd",
            VarKey::StabLimit => "Límite estab. α_lím",
            VarKey::StabMargin => "Margen estab.",
            VarKey::MaxG => "Pico ẍg (acel. suelo)",
            VarKey::MaxXs => "Pico xs (desp. puente)",
            VarKey::MaxXd => "Pico xd (desp. TMD)",
            VarKey::RdX => "Reducción desp. Δxs",
            VarKey::RdA => "Reducción acel. Δas",
            VarKey::MaxXsNone => "max|xs| Sin TMD",
            VarKey::MaxXsAct => "max|xs| modo activo",
            VarKey::MaxAsNone => "max|as| Sin TMD",
            VarKey::MaxAsAct => "max|as| modo activo",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            VarKey::Mw | VarKey::SoilName | VarKey::TmdMode | VarKey::Gamma | VarKey::StabLimit
            | VarKey::StabMargin => "—",
            VarKey::F0 => "Hz",
            VarKey::Rho => "kg/m³",
            VarKey::GGpa => "GPa",
            VarKey::ARef | VarKey::WaveLambda | VarKey::MaxXs | VarKey::MaxXd
            | VarKey::MaxXsNone | VarKey::MaxXsAct => "m",
            VarKey::AmpFactor => "×",
            VarKey::WaveV => "m/s",
            VarKey::WaveT => "s",
            VarKey::Ms | VarKey::Md => "kg",
            VarKey::KsMn => "MN/m",
            VarKey::XiSPct | VarKey::MuPct | VarKey::XiDPct | VarKey::RdX | VarKey::RdA => "%",
            VarKey::OmegaS | VarKey::OmegaD => "rad/s",
            VarKey::Cs | VarKey::Cd => "N·s/m",
            VarKey::Alpha => "—",
            VarKey::KdKn | VarKey::KnKn => "kN/m",
            VarKey::MaxG | VarKey::MaxAsNone | VarKey::MaxAsAct => "m/s²",
        }
    }

    pub fn column_header(self) -> String {
        format!("{} [{}]", self.label(), self.unit())
    }
}

/// Typed value stored in a trial snapshot.
#[derive(Debug, Clone)]
pub enum CellValue {
    Number(f64),
    Text(String),
}

impl CellValue {
    pub fn display_compact(&self) -> String {
        match self {
            CellValue::Number(v) => {
                if v.abs() >= 1e-3 && v.abs() < 1e5 || *v == 0.0 {
                    format!("{v:.4}")
                } else {
                    format!("{v:.3e}")
                }
            }
            CellValue::Text(s) => s.clone(),
        }
    }
}

/// Snapshot of live simulation state used to evaluate any `VarKey`.
#[derive(Debug, Clone)]
pub struct ExportSnapshot {
    pub mw: f64,
    pub f0: f64,
    pub rho: f64,
    pub g_gpa: f64,
    pub a_ref: f64,
    pub soil: SoilKind,
    pub amp_factor: f64,
    pub body: BodyWaveParams,
    pub structure: StructureParams,
    pub mode: TmdMode,
    pub max_g: f64,
    pub max_xs: f64,
    pub max_xd: f64,
    pub rd_x: Option<f64>,
    pub rd_a: Option<f64>,
    pub max_xs_none: f64,
    pub max_xs_act: f64,
    pub max_as_none: f64,
    pub max_as_act: f64,
}

impl ExportSnapshot {
    pub fn value_of(&self, key: VarKey) -> CellValue {
        let s = &self.structure;
        let stab = s.stability();
        match key {
            VarKey::Mw => CellValue::Number(self.mw),
            VarKey::F0 => CellValue::Number(self.f0),
            VarKey::Rho => CellValue::Number(self.rho),
            VarKey::GGpa => CellValue::Number(self.g_gpa),
            VarKey::ARef => CellValue::Number(self.a_ref),
            VarKey::SoilName => CellValue::Text(self.soil.meta().name.to_string()),
            VarKey::AmpFactor => CellValue::Number(self.amp_factor),
            VarKey::WaveV => CellValue::Number(self.body.v),
            VarKey::WaveT => CellValue::Number(self.body.period),
            VarKey::WaveLambda => CellValue::Number(self.body.lambda),
            VarKey::Ms => CellValue::Number(s.ms),
            VarKey::KsMn => CellValue::Number(s.ks / 1e6),
            VarKey::XiSPct => CellValue::Number(s.xi_s * 100.0),
            VarKey::OmegaS => CellValue::Number(s.omega_s()),
            VarKey::Cs => CellValue::Number(s.cs()),
            VarKey::TmdMode => CellValue::Text(self.mode.label().to_string()),
            VarKey::MuPct => CellValue::Number(s.mu * 100.0),
            VarKey::Gamma => CellValue::Number(s.gamma),
            VarKey::XiDPct => CellValue::Number(s.xi_d * 100.0),
            VarKey::Alpha => CellValue::Number(s.alpha),
            VarKey::OmegaD => CellValue::Number(s.omega_d()),
            VarKey::Md => CellValue::Number(s.md()),
            VarKey::KdKn => CellValue::Number(s.kd() / 1e3),
            VarKey::KnKn => CellValue::Number(s.kn() / 1e3),
            VarKey::Cd => CellValue::Number(s.cd()),
            VarKey::StabLimit => CellValue::Number(stab.limit),
            VarKey::StabMargin => CellValue::Number(stab.margin),
            VarKey::MaxG => CellValue::Number(self.max_g),
            VarKey::MaxXs => CellValue::Number(self.max_xs),
            VarKey::MaxXd => CellValue::Number(self.max_xd),
            VarKey::RdX => match self.rd_x {
                Some(v) => CellValue::Number(v),
                None => CellValue::Text("N/A (Sin control)".to_string()),
            },
            VarKey::RdA => match self.rd_a {
                Some(v) => CellValue::Number(v),
                None => CellValue::Text("N/A (Sin control)".to_string()),
            },
            VarKey::MaxXsNone => CellValue::Number(self.max_xs_none),
            VarKey::MaxXsAct => CellValue::Number(self.max_xs_act),
            VarKey::MaxAsNone => CellValue::Number(self.max_as_none),
            VarKey::MaxAsAct => CellValue::Number(self.max_as_act),
        }
    }
}

/// Set of currently selected export variables.
#[derive(Debug, Clone)]
pub struct VarSelection {
    selected: BTreeSet<VarKey>,
}

impl Default for VarSelection {
    fn default() -> Self {
        use VarKey::*;
        let defaults = [
            Mw, F0, ARef, SoilName, AmpFactor, Ms, KsMn, XiSPct, OmegaS, Cs, TmdMode, MuPct,
            Gamma, XiDPct, Alpha, MaxG, MaxXs, MaxXd, RdX, RdA,
        ];
        Self {
            selected: defaults.into_iter().collect(),
        }
    }
}

impl VarSelection {
    pub fn contains(&self, key: VarKey) -> bool {
        self.selected.contains(&key)
    }

    pub fn toggle(&mut self, key: VarKey) {
        if !self.selected.remove(&key) {
            self.selected.insert(key);
        }
    }

    pub fn select_group(&mut self, group: VarGroup, enabled: bool) {
        for &k in group.vars() {
            if enabled {
                self.selected.insert(k);
            } else {
                self.selected.remove(&k);
            }
        }
    }

    pub fn count(&self) -> usize {
        self.selected.len()
    }

    pub fn ordered_keys(&self) -> Vec<VarKey> {
        let mut out = Vec::with_capacity(self.selected.len());
        for g in VarGroup::ALL {
            for &k in g.vars() {
                if self.selected.contains(&k) {
                    out.push(k);
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct TrialRecord {
    pub label: String,
    pub timestamp: String,
    pub columns: Vec<(VarKey, CellValue)>,
}

#[derive(Debug, Clone)]
pub struct StudyRecorder {
    pub study_name: String,
    pub active: bool,
    pub selection: VarSelection,
    pub trials: Vec<TrialRecord>,
}

impl Default for StudyRecorder {
    fn default() -> Self {
        Self {
            study_name: String::new(),
            active: false,
            selection: VarSelection::default(),
            trials: Vec::new(),
        }
    }
}

impl StudyRecorder {
    pub fn start_study(&mut self, name: String) -> bool {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return false;
        }
        self.study_name = trimmed.to_string();
        self.active = true;
        true
    }

    pub fn close_study(&mut self) {
        self.active = false;
        self.study_name.clear();
        self.trials.clear();
    }

    pub fn record_trial(&mut self, custom_label: &str, snapshot: &ExportSnapshot) -> bool {
        if !self.active || self.selection.count() == 0 {
            return false;
        }
        let label = if custom_label.trim().is_empty() {
            format!("Prueba {}", self.trials.len() + 1)
        } else {
            custom_label.trim().to_string()
        };
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let columns = self
            .selection
            .ordered_keys()
            .into_iter()
            .map(|k| (k, snapshot.value_of(k)))
            .collect();
        self.trials.push(TrialRecord {
            label,
            timestamp,
            columns,
        });
        true
    }

    pub fn remove_trial(&mut self, index: usize) {
        if index < self.trials.len() {
            self.trials.remove(index);
        }
    }

    pub fn suggested_filename(&self, ext: &str) -> String {
        let slug: String = self
            .study_name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let base = if slug.trim_matches('_').is_empty() {
            "estudio_sismico".to_string()
        } else {
            slug
        };
        format!("{base}.{ext}")
    }

    /// Exports the study into a clean 3-sheet Excel `.xlsx` workbook:
    /// - `Estudio`: metadata
    /// - `Datos`: recorded trials with styled header and auto-fit columns
    /// - `Series_Batch`: full 3-mode RK4 time-series comparison (optional)
    pub fn export_xlsx(
        &self,
        path: &Path,
        batch: Option<&BatchComparison>,
    ) -> Result<(), ExportError> {
        if self.trials.is_empty() {
            return Err(ExportError::NoTrials);
        }

        let mut workbook = Workbook::new();
        let header_fmt = Format::new()
            .set_bold()
            .set_background_color(Color::RGB(0x1E293B))
            .set_font_color(Color::White);
        let key_fmt = Format::new().set_bold();

        // Sheet 1: Estudio
        {
            let ws = workbook.add_worksheet();
            ws.set_name("Estudio")?;
            ws.write_string_with_format(0, 0, "Campo", &header_fmt)?;
            ws.write_string_with_format(0, 1, "Valor", &header_fmt)?;

            let meta = [
                ("Nombre del estudio", self.study_name.clone()),
                (
                    "Fecha de exportación",
                    Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                ),
                ("Total de pruebas", self.trials.len().to_string()),
                (
                    "Simulador",
                    "Puentes · Simulador Sísmico Nativo (Rust)".to_string(),
                ),
            ];
            for (i, (k, v)) in meta.iter().enumerate() {
                let row = (i + 1) as u32;
                ws.write_string_with_format(row, 0, *k, &key_fmt)?;
                ws.write_string(row, 1, v)?;
            }
            ws.set_column_width(0, 26.0)?;
            ws.set_column_width(1, 44.0)?;
        }

        // Sheet 2: Datos
        {
            let ws = workbook.add_worksheet();
            ws.set_name("Datos")?;

            // Collect union of all columns present across trials in canonical order.
            let mut present_keys = Vec::new();
            for g in VarGroup::ALL {
                for &k in g.vars() {
                    if self
                        .trials
                        .iter()
                        .any(|t| t.columns.iter().any(|(ck, _)| *ck == k))
                    {
                        present_keys.push(k);
                    }
                }
            }

            ws.write_string_with_format(0, 0, "Prueba", &header_fmt)?;
            ws.write_string_with_format(0, 1, "Timestamp", &header_fmt)?;
            ws.set_column_width(0, 20.0)?;
            ws.set_column_width(1, 21.0)?;

            for (idx, key) in present_keys.iter().enumerate() {
                let col = (idx + 2) as u16;
                let hdr = key.column_header();
                ws.write_string_with_format(0, col, &hdr, &header_fmt)?;
                ws.set_column_width(col, (hdr.len() as f64 + 4.0).max(16.0))?;
            }

            for (r_idx, trial) in self.trials.iter().enumerate() {
                let row = (r_idx + 1) as u32;
                ws.write_string(row, 0, &trial.label)?;
                ws.write_string(row, 1, &trial.timestamp)?;

                for (c_idx, key) in present_keys.iter().enumerate() {
                    let col = (c_idx + 2) as u16;
                    if let Some((_, val)) = trial.columns.iter().find(|(ck, _)| ck == key) {
                        match val {
                            CellValue::Number(n) => {
                                ws.write_number(row, col, *n)?;
                            }
                            CellValue::Text(s) => {
                                ws.write_string(row, col, s)?;
                            }
                        }
                    } else {
                        ws.write_string(row, col, "—")?;
                    }
                }
            }
        }

        // Sheet 3: Series_Batch (optional full 3-way RK4 comparison)
        if let Some(b) = batch {
            let ws = workbook.add_worksheet();
            ws.set_name("Series_Batch")?;
            let headers = [
                "t [s]",
                "a_g [m/s²]",
                "xs Sin control [m]",
                "xs TMD [m]",
                "xs NS-TMD [m]",
                "xd TMD [m]",
                "xd NS-TMD [m]",
            ];
            for (c, h) in headers.iter().enumerate() {
                ws.write_string_with_format(0, c as u16, *h, &header_fmt)?;
                ws.set_column_width(c as u16, 18.0)?;
            }
            // Subsample every 2nd point (10 ms) to keep workbook snappy and compact (~1200 rows).
            let mut row = 1u32;
            for i in (0..b.accel.len()).step_by(2) {
                ws.write_number(row, 0, b.none.t[i])?;
                ws.write_number(row, 1, b.accel[i])?;
                ws.write_number(row, 2, b.none.xs[i])?;
                ws.write_number(row, 3, b.tmd.xs[i])?;
                ws.write_number(row, 4, b.nstmd.xs[i])?;
                ws.write_number(row, 5, b.tmd.xd[i])?;
                ws.write_number(row, 6, b.nstmd.xd[i])?;
                row += 1;
            }
        }

        workbook.save(path)?;
        Ok(())
    }

    /// Exports recorded trials as RFC 4180 UTF-8 CSV.
    pub fn export_csv(&self, path: &Path) -> Result<(), ExportError> {
        if self.trials.is_empty() {
            return Err(ExportError::NoTrials);
        }
        let mut present_keys = Vec::new();
        for g in VarGroup::ALL {
            for &k in g.vars() {
                if self
                    .trials
                    .iter()
                    .any(|t| t.columns.iter().any(|(ck, _)| *ck == k))
                {
                    present_keys.push(k);
                }
            }
        }

        let mut file = File::create(path)?;
        let mut header = vec!["Prueba".to_string(), "Timestamp".to_string()];
        header.extend(present_keys.iter().map(|k| k.column_header()));
        writeln!(file, "{}", csv_row(&header))?;

        for trial in &self.trials {
            let mut row = vec![trial.label.clone(), trial.timestamp.clone()];
            for key in &present_keys {
                let cell = trial
                    .columns
                    .iter()
                    .find(|(ck, _)| ck == key)
                    .map(|(_, v)| match v {
                        CellValue::Number(n) => format!("{n:.6e}"),
                        CellValue::Text(s) => s.clone(),
                    })
                    .unwrap_or_else(|| String::new());
                row.push(cell);
            }
            writeln!(file, "{}", csv_row(&row))?;
        }
        Ok(())
    }
}

fn csv_row(fields: &[String]) -> String {
    fields
        .iter()
        .map(|f| {
            if f.contains(',') || f.contains('"') || f.contains('\n') {
                format!("\"{}\"", f.replace('"', "\"\""))
            } else {
                f.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

#[derive(Debug)]
pub enum ExportError {
    NoTrials,
    Xlsx(XlsxError),
    Io(std::io::Error),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExportError::NoTrials => write!(f, "No hay pruebas registradas para exportar."),
            ExportError::Xlsx(e) => write!(f, "Error generando Excel: {e}"),
            ExportError::Io(e) => write!(f, "Error de archivo: {e}"),
        }
    }
}

impl std::error::Error for ExportError {}

impl From<XlsxError> for ExportError {
    fn from(e: XlsxError) -> Self {
        ExportError::Xlsx(e)
    }
}

impl From<std::io::Error> for ExportError {
    fn from(e: std::io::Error) -> Self {
        ExportError::Io(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rk4::run_batch_comparison;
    use crate::waves::{calc_body_waves, magnitude_to_amplitude};

    #[test]
    fn exports_xlsx_and_csv() {
        let structure = StructureParams::default();
        let batch = run_batch_comparison(&structure, 2.0, 5.5, 2.0);
        let a_ref = magnitude_to_amplitude(5.5);
        let body = calc_body_waves(2700.0, 30e9, 2.0, a_ref);
        let (rd_x, rd_a) = batch.reductions(TmdMode::NsTmd).unwrap();

        let snap = ExportSnapshot {
            mw: 5.5,
            f0: 2.0,
            rho: 2700.0,
            g_gpa: 30.0,
            a_ref,
            soil: SoilKind::Clay,
            amp_factor: 2.0,
            body,
            structure,
            mode: TmdMode::NsTmd,
            max_g: 0.4,
            max_xs: batch.nstmd.max_xs,
            max_xd: batch.nstmd.max_xd,
            rd_x: Some(rd_x),
            rd_a: Some(rd_a),
            max_xs_none: batch.none.max_xs,
            max_xs_act: batch.nstmd.max_xs,
            max_as_none: batch.none.max_as,
            max_as_act: batch.nstmd.max_as,
        };

        let mut rec = StudyRecorder::default();
        assert!(rec.start_study("Estudio Prueba".to_string()));
        assert!(rec.record_trial("Arcilla NS-TMD", &snap));

        let tmp = std::env::temp_dir();
        let xlsx_path = tmp.join("puentes_test_export.xlsx");
        let csv_path = tmp.join("puentes_test_export.csv");
        rec.export_xlsx(&xlsx_path, Some(&batch)).unwrap();
        rec.export_csv(&csv_path).unwrap();

        assert!(std::fs::metadata(&xlsx_path).unwrap().len() > 2000);
        assert!(std::fs::read_to_string(&csv_path).unwrap().contains("Arcilla NS-TMD"));

        let _ = std::fs::remove_file(&xlsx_path);
        let _ = std::fs::remove_file(&csv_path);
    }
}
