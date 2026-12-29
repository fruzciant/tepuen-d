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

/// All 36 exportable variables across the 6 original domain groups.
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
            VarGroup::SoilAndWave => "Suelo y onda",
            VarGroup::Structure => "Puente",
            VarGroup::ControlSystem => "Amortiguador",
            VarGroup::SeismographOutputs => "Picos del sismo",
            VarGroup::BatchReductionOutputs => "Reducción frente a sin control",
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
            VarKey::Mw => "Magnitud",
            VarKey::F0 => "Frecuencia",
            VarKey::Rho => "Densidad",
            VarKey::GGpa => "Rigidez del medio",
            VarKey::ARef => "Amplitud de referencia",
            VarKey::SoilName => "Suelo",
            VarKey::AmpFactor => "Amplificación",
            VarKey::WaveV => "Velocidad de onda",
            VarKey::WaveT => "Período",
            VarKey::WaveLambda => "Longitud de onda",
            VarKey::Ms => "Masa del puente",
            VarKey::KsMn => "Rigidez del puente",
            VarKey::XiSPct => "Amortiguamiento propio",
            VarKey::OmegaS => "Frecuencia natural",
            VarKey::Cs => "Coeficiente propio",
            VarKey::TmdMode => "Control",
            VarKey::MuPct => "Relación de masas",
            VarKey::Gamma => "Sintonía",
            VarKey::XiDPct => "Amortiguamiento del TMD",
            VarKey::Alpha => "Rigidez negativa α",
            VarKey::OmegaD => "Frecuencia del TMD",
            VarKey::Md => "Masa del TMD",
            VarKey::KdKn => "Rigidez del TMD",
            VarKey::KnKn => "Rigidez negativa",
            VarKey::Cd => "Coeficiente del TMD",
            VarKey::StabLimit => "Límite de estabilidad",
            VarKey::StabMargin => "Margen de estabilidad",
            VarKey::MaxG => "Aceleración del suelo",
            VarKey::MaxXs => "Desplazamiento del puente",
            VarKey::MaxXd => "Desplazamiento de la masa",
            VarKey::RdX => "Reducción de movimiento",
            VarKey::RdA => "Reducción de aceleración",
            VarKey::MaxXsNone => "Desplazamiento sin control",
            VarKey::MaxXsAct => "Desplazamiento con control",
            VarKey::MaxAsNone => "Aceleración sin control",
            VarKey::MaxAsAct => "Aceleración con control",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            VarKey::Mw
            | VarKey::SoilName
            | VarKey::TmdMode
            | VarKey::Gamma
            | VarKey::StabLimit
            | VarKey::StabMargin
            | VarKey::Alpha => "",
            VarKey::F0 => "Hz",
            VarKey::Rho => "kg/m³",
            VarKey::GGpa => "GPa",
            VarKey::ARef
            | VarKey::WaveLambda
            | VarKey::MaxXs
            | VarKey::MaxXd
            | VarKey::MaxXsNone
            | VarKey::MaxXsAct => "m",
            VarKey::AmpFactor => "×",
            VarKey::WaveV => "m/s",
            VarKey::WaveT => "s",
            VarKey::Ms | VarKey::Md => "kg",
            VarKey::KsMn => "MN/m",
            VarKey::XiSPct | VarKey::MuPct | VarKey::XiDPct | VarKey::RdX | VarKey::RdA => "%",
            VarKey::OmegaS | VarKey::OmegaD => "rad/s",
            VarKey::Cs | VarKey::Cd => "N·s/m",
            VarKey::KdKn | VarKey::KnKn => "kN/m",
            VarKey::MaxG | VarKey::MaxAsNone | VarKey::MaxAsAct => "m/s²",
        }
    }

    pub fn column_header(self) -> String {
        match self.unit() {
            "" => self.label().to_string(),
            unit => format!("{} [{unit}]", self.label()),
        }
    }
}

/// Typed value stored in a trial snapshot.
#[derive(Debug, Clone)]
pub enum CellValue {
    Number(f64),
    Text(String),
}

/// Peak results of the full simulation, independent of the playback position.
#[derive(Debug, Clone, Copy)]
pub struct Peaks {
    pub ground: f64,
    pub xs_none: f64,
    pub as_none: f64,
    /// `(xs, xd, as)` of the selected mode, or `None` if it is unstable.
    pub active: Option<(f64, f64, f64)>,
    pub reductions: Option<(f64, f64)>,
}

impl Peaks {
    pub fn from_batch(batch: &BatchComparison, mode: TmdMode) -> Self {
        Self {
            ground: batch.max_ground,
            xs_none: batch.none.max_xs,
            as_none: batch.none.max_as,
            active: batch
                .trajectory(mode)
                .map(|t| (t.max_xs, t.max_xd, t.max_as)),
            reductions: batch.reductions(mode),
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
    pub peaks: Peaks,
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
            VarKey::MaxG => CellValue::Number(self.peaks.ground),
            VarKey::MaxXs | VarKey::MaxXsAct => self.active_peak(|p| p.0),
            // Without a damper there is no secondary mass to report.
            VarKey::MaxXd if self.mode == TmdMode::None => CellValue::Text("No aplica".into()),
            VarKey::MaxXd => self.active_peak(|p| p.1),
            VarKey::RdX => self.reduction(|r| r.0),
            VarKey::RdA => self.reduction(|r| r.1),
            VarKey::MaxXsNone => CellValue::Number(self.peaks.xs_none),
            VarKey::MaxAsNone => CellValue::Number(self.peaks.as_none),
            VarKey::MaxAsAct => self.active_peak(|p| p.2),
        }
    }
}

impl ExportSnapshot {
    fn active_peak(&self, pick: impl Fn((f64, f64, f64)) -> f64) -> CellValue {
        match self.peaks.active {
            Some(p) => CellValue::Number(pick(p)),
            None => CellValue::Text("Inestable".into()),
        }
    }

    fn reduction(&self, pick: impl Fn((f64, f64)) -> f64) -> CellValue {
        match self.peaks.reductions {
            Some(r) => CellValue::Number(pick(r)),
            None if self.mode == TmdMode::None => CellValue::Text("No aplica".into()),
            None => CellValue::Text("Inestable".into()),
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
            Mw, F0, ARef, SoilName, AmpFactor, Ms, KsMn, XiSPct, OmegaS, Cs, TmdMode, MuPct, Gamma,
            XiDPct, Alpha, MaxG, MaxXs, MaxXd, RdX, RdA,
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

/// A recorded configuration. It keeps every variable, so the selection can change afterwards.
#[derive(Debug, Clone)]
pub struct TrialRecord {
    pub label: String,
    pub timestamp: String,
    pub snapshot: ExportSnapshot,
}

#[derive(Debug, Clone, Default)]
pub struct StudyRecorder {
    pub study_name: String,
    pub selection: VarSelection,
    pub trials: Vec<TrialRecord>,
}

impl StudyRecorder {
    pub fn next_label(&self) -> String {
        let n = (self.trials.len() + 1..)
            .find(|n| {
                let label = format!("Prueba {n}");
                self.trials.iter().all(|t| t.label != label)
            })
            .unwrap_or_default();
        format!("Prueba {n}")
    }

    pub fn record_trial(&mut self, custom_label: &str, snapshot: ExportSnapshot) {
        let label = match custom_label.trim() {
            "" => self.next_label(),
            custom => custom.to_string(),
        };
        self.trials.push(TrialRecord {
            label,
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            snapshot,
        });
    }

    pub fn suggested_filename(&self, ext: &str) -> String {
        let slug: String = self
            .study_name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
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
    /// - `Datos`: the selected variables of every trial
    /// - `Serie actual`: time series of the configuration open when exporting (optional)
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
                    concat!("Puentes ", env!("CARGO_PKG_VERSION")).to_string(),
                ),
                (
                    "Hoja «Serie actual»",
                    "Configuración abierta al exportar, no una prueba registrada".to_string(),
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

            let keys = self.selection.ordered_keys();

            ws.write_string_with_format(0, 0, "Prueba", &header_fmt)?;
            ws.write_string_with_format(0, 1, "Fecha", &header_fmt)?;
            ws.set_column_width(0, 20.0)?;
            ws.set_column_width(1, 21.0)?;

            for (idx, key) in keys.iter().enumerate() {
                let col = (idx + 2) as u16;
                let hdr = key.column_header();
                ws.write_string_with_format(0, col, &hdr, &header_fmt)?;
                ws.set_column_width(col, (hdr.chars().count() as f64 + 4.0).max(16.0))?;
            }

            for (r_idx, trial) in self.trials.iter().enumerate() {
                let row = (r_idx + 1) as u32;
                ws.write_string(row, 0, &trial.label)?;
                ws.write_string(row, 1, &trial.timestamp)?;

                for (c_idx, key) in keys.iter().enumerate() {
                    let col = (c_idx + 2) as u16;
                    match trial.snapshot.value_of(*key) {
                        CellValue::Number(n) => ws.write_number(row, col, n)?,
                        CellValue::Text(s) => ws.write_string(row, col, s)?,
                    };
                }
            }
        }

        // Sheet 3: series of the open configuration
        if let Some(b) = batch {
            let ws = workbook.add_worksheet();
            ws.set_name("Serie actual")?;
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
            for (row, i) in (1u32..).zip((0..b.accel.len()).step_by(2)) {
                ws.write_number(row, 0, b.none.t[i])?;
                ws.write_number(row, 1, b.accel[i])?;
                ws.write_number(row, 2, b.none.xs[i])?;
                ws.write_number(row, 3, b.tmd.xs[i])?;
                ws.write_number(row, 5, b.tmd.xd[i])?;
                if let Some(ns) = &b.nstmd {
                    ws.write_number(row, 4, ns.xs[i])?;
                    ws.write_number(row, 6, ns.xd[i])?;
                } else {
                    ws.write_string(row, 4, "Inestable")?;
                    ws.write_string(row, 6, "Inestable")?;
                }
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
        let keys = self.selection.ordered_keys();
        let mut file = File::create(path)?;
        // The byte order mark is what makes Excel read the accents correctly.
        write!(file, "\u{feff}")?;
        let mut header = vec!["Prueba".to_string(), "Fecha".to_string()];
        header.extend(keys.iter().map(|k| k.column_header()));
        writeln!(file, "{}", csv_row(&header))?;

        for trial in &self.trials {
            let mut row = vec![trial.label.clone(), trial.timestamp.clone()];
            row.extend(keys.iter().map(|k| match trial.snapshot.value_of(*k) {
                CellValue::Number(n) => format!("{n:.6e}"),
                CellValue::Text(s) => s,
            }));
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
            peaks: Peaks::from_batch(&batch, TmdMode::NsTmd),
        };

        let mut rec = StudyRecorder {
            study_name: "Estudio Prueba".to_string(),
            ..Default::default()
        };
        rec.record_trial("Arcilla NS-TMD", snap.clone());
        rec.record_trial("", snap);
        // Changing the selection afterwards applies to trials already recorded.
        rec.selection.toggle(VarKey::Cd);

        let tmp = std::env::temp_dir();
        let xlsx_path = tmp.join("puentes_test_export.xlsx");
        let csv_path = tmp.join("puentes_test_export.csv");
        rec.export_xlsx(&xlsx_path, Some(&batch)).unwrap();
        rec.export_csv(&csv_path).unwrap();

        assert!(std::fs::metadata(&xlsx_path).unwrap().len() > 2000);
        let csv = std::fs::read_to_string(&csv_path).unwrap();
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("Coeficiente del TMD"));
        assert!(lines[1].starts_with("Arcilla NS-TMD,"));
        assert!(lines[2].starts_with("Prueba 2,"));
        assert!(
            lines
                .iter()
                .all(|l| l.split(',').count() == rec.selection.count() + 2)
        );

        let _ = std::fs::remove_file(&xlsx_path);
        let _ = std::fs::remove_file(&csv_path);
    }

    #[test]
    fn unstable_configuration_never_exports_numbers() {
        let structure = StructureParams {
            alpha: -0.95,
            mu: 0.20,
            ..Default::default()
        };
        let batch = run_batch_comparison(&structure, 2.0, 6.0, 1.0);
        let snap = ExportSnapshot {
            mw: 6.0,
            f0: 2.0,
            rho: 2700.0,
            g_gpa: 30.0,
            a_ref: 1e-6,
            soil: SoilKind::Rock,
            amp_factor: 1.0,
            body: calc_body_waves(2700.0, 30e9, 2.0, 1e-6),
            structure,
            mode: TmdMode::NsTmd,
            peaks: Peaks::from_batch(&batch, TmdMode::NsTmd),
        };
        for key in [
            VarKey::MaxXs,
            VarKey::MaxXd,
            VarKey::RdX,
            VarKey::RdA,
            VarKey::MaxAsAct,
        ] {
            assert!(matches!(snap.value_of(key), CellValue::Text(t) if t == "Inestable"));
        }
    }
}
