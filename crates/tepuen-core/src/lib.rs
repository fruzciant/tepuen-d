pub mod export;
pub mod presets;
pub mod rk4;
pub mod soil;
pub mod waves;

pub use export::{
    CellValue, ExportError, ExportSnapshot, Peaks, StudyRecorder, TrialRecord, VarGroup, VarKey,
    VarSelection,
};
pub use presets::{SCENARIO_PRESETS, ScenarioPreset};
pub use rk4::{
    BATCH_DURATION_S, BatchComparison, BatchTrajectory, MW_RANGE, MW_REGRESSION_MIN,
    SITE_DISTANCE_KM, StabilityResult, StructureParams, TmdMode, peak_rock_accel,
    run_batch_comparison, sample_at, stability_check,
};
pub use soil::{SoilKind, SoilMeta, SoilWaveParams, calc_soil_wave, soil_amp_factor};
pub use waves::{
    BodyWaveParams, EARTH_LAYERS, EarthLayer, LayerWaveParams, calc_body_waves, calc_layer_params,
    magnitude_to_amplitude,
};
