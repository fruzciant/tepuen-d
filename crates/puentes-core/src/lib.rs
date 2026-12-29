pub mod export;
pub mod presets;
pub mod rk4;
pub mod soil;
pub mod waves;

pub use export::{ExportError, StudyRecorder, TrialRecord, VarGroup, VarKey, VarSelection};
pub use presets::{RICHTER_PRESETS, RichterPreset, SCENARIO_PRESETS, ScenarioPreset};
pub use rk4::{
    BatchComparison, BatchTrajectory, LiveSimulator, Sample, StabilityResult, StructureParams,
    TmdMode, build_accelerogram, ground_accel, ricker_wave, run_batch_comparison, run_simulation,
    stability_check,
};
pub use soil::{SoilKind, SoilMeta, SoilWaveParams, calc_soil_wave, soil_amp_factor};
pub use waves::{
    BodyWaveParams, EARTH_LAYERS, EarthLayer, LayerWaveParams, calc_body_waves, calc_layer_params,
    magnitude_to_amplitude,
};
