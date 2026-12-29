mod canvas;
mod theme;
mod views;
mod widgets;

use std::time::Instant;

use iced::widget::{button, column, container, row, space, text};
use iced::{Alignment, Element, Fill, Length, Padding, Size, Subscription, Theme, window};
use puentes_core::{
    BatchComparison, BodyWaveParams, LiveSimulator, SCENARIO_PRESETS, SoilKind, StructureParams,
    StudyRecorder, TmdMode, VarGroup, VarKey, calc_body_waves, export::ExportSnapshot,
    magnitude_to_amplitude, run_batch_comparison, soil_amp_factor,
};

use crate::theme::{AppTheme, pill_button_style, tab_button_style, topbar_style};
use crate::widgets::MONO;

pub fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .subscription(App::subscription)
        .theme(App::theme)
        .window(window::Settings {
            size: Size::new(1420.0, 900.0),
            min_size: Some(Size::new(1080.0, 720.0)),
            ..window::Settings::default()
        })
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    BridgeAndControl,
    BodyWavesAndEarth,
    SoilsAndSurface,
    ComparisonAndExport,
}

impl ActiveTab {
    const ALL: [ActiveTab; 4] = [
        ActiveTab::BridgeAndControl,
        ActiveTab::BodyWavesAndEarth,
        ActiveTab::SoilsAndSurface,
        ActiveTab::ComparisonAndExport,
    ];

    fn label(self) -> &'static str {
        match self {
            ActiveTab::BridgeAndControl => "Puente y NS-TMD",
            ActiveTab::BodyWavesAndEarth => "Ondas P/S y Tierra",
            ActiveTab::SoilsAndSurface => "Suelos: Love y Rayleigh",
            ActiveTab::ComparisonAndExport => "Comparativa y Exportar",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceWaveTab {
    Love,
    Rayleigh,
}

pub struct App {
    pub theme: AppTheme,
    pub tab: ActiveTab,
    pub surface_wave_tab: SurfaceWaveTab,
    pub running: bool,
    pub speed: f64,
    last_frame: Option<Instant>,

    // Seismic medium & magnitude
    pub rho: f64,
    pub g_gpa: f64,
    pub f0: f64,
    pub seismic_mw: f64,

    // Site soil & amplification
    pub soil: SoilKind,
    pub sand_amp: f64,
    pub clay_amp: f64,

    // Earth cross-section controls
    pub epic_x: f64,
    pub bridge_x: f64,
    pub hypo_depth: f64,
    pub selected_layer: usize,

    // Bridge + TMD / NS-TMD
    pub tmd_mode: TmdMode,
    pub structure: StructureParams,

    // View zoom levels
    pub zoom_body_x: f64,
    pub zoom_body_t: f64,
    pub zoom_layer_x: f64,
    pub zoom_soil_x: f64,
    pub batch_show_accel: bool,

    // Simulation engines
    pub live: LiveSimulator,
    pub batch: BatchComparison,

    // Study & Export
    pub recorder: StudyRecorder,
    pub study_name_input: String,
    pub trial_label_input: String,
    pub export_status: Option<(bool, String)>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick(Instant),
    SelectTab(ActiveTab),
    ToggleTheme,
    ToggleRun,
    SetSpeed(f64),
    ReplayPulse,
    ResetAll,
    ApplyScenario(usize),

    // Seismic parameters
    SetRho(f64),
    SetG(f64),
    SetF0(f64),
    SetMw(f64),

    // Soil & Earth
    SetSoil(SoilKind),
    SetSandAmp(f64),
    SetClayAmp(f64),
    SetEpicX(f64),
    SetBridgeX(f64),
    SetHypoDepth(f64),
    SelectEarthLayer(usize),
    SetSurfaceWaveTab(SurfaceWaveTab),

    // Structure & TMD/NS-TMD
    SetTmdMode(TmdMode),
    SetMs(f64),
    SetKs(f64),
    SetXiS(f64),
    SetMu(f64),
    SetGamma(f64),
    SetXiD(f64),
    SetAlpha(f64),

    // Zoom & chart modes
    SetZoomBodyX(f64),
    SetZoomBodyT(f64),
    SetZoomLayerX(f64),
    SetZoomSoilX(f64),
    SetBatchShowAccel(bool),

    // Study & Export
    SetStudyNameInput(String),
    StartStudy,
    CloseStudy,
    ToggleExportVar(VarKey),
    SelectVarGroup(VarGroup, bool),
    SetTrialLabelInput(String),
    RecordTrial,
    RemoveTrial(usize),
    ExportXlsx,
    ExportCsv,
}

impl App {
    fn new() -> Self {
        let structure = StructureParams::default();
        let rho = 2700.0;
        let g_gpa = 30.0;
        let f0 = 2.0;
        let seismic_mw = 5.0;
        let soil = SoilKind::Rock;
        let soil_amp = soil_amp_factor(soil, None);
        let batch = run_batch_comparison(&structure, f0, seismic_mw, soil_amp);

        Self {
            theme: AppTheme::Light,
            tab: ActiveTab::BridgeAndControl,
            surface_wave_tab: SurfaceWaveTab::Love,
            running: true,
            speed: 1.0,
            last_frame: None,
            rho,
            g_gpa,
            f0,
            seismic_mw,
            soil,
            sand_amp: 2.0,
            clay_amp: 2.0,
            epic_x: 35.0,
            bridge_x: 62.0,
            hypo_depth: 18.0,
            selected_layer: 1,
            tmd_mode: TmdMode::NsTmd,
            structure,
            zoom_body_x: 1.0,
            zoom_body_t: 1.0,
            zoom_layer_x: 1.0,
            zoom_soil_x: 1.0,
            batch_show_accel: false,
            live: LiveSimulator::new(),
            batch,
            recorder: StudyRecorder::default(),
            study_name_input: String::new(),
            trial_label_input: String::new(),
            export_status: None,
        }
    }

    fn title(&self) -> String {
        format!(
            "Puentes · Simulador Sísmico Nativo — {}",
            self.tab.label()
        )
    }

    fn theme(&self) -> Theme {
        self.theme.to_iced_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.running {
            window::frames().map(Message::Tick)
        } else {
            Subscription::none()
        }
    }

    pub fn body_wave(&self) -> BodyWaveParams {
        let a_ref = magnitude_to_amplitude(self.seismic_mw);
        calc_body_waves(self.rho, self.g_gpa * 1e9, self.f0, a_ref)
    }

    pub fn effective_soil_amp(&self) -> f64 {
        let manual = match self.soil {
            SoilKind::Sand => Some(self.sand_amp),
            SoilKind::Clay => Some(self.clay_amp),
            SoilKind::Rock => None,
        };
        soil_amp_factor(self.soil, manual)
    }

    fn recompute_batch(&mut self) {
        let amp = self.effective_soil_amp();
        self.batch = run_batch_comparison(&self.structure, self.f0, self.seismic_mw, amp);
    }

    pub fn current_export_snapshot(&self) -> ExportSnapshot {
        let body = self.body_wave();
        let active_traj = self.batch.trajectory(self.tmd_mode);
        let (rd_x, rd_a) = match self.batch.reductions(self.tmd_mode) {
            Some((rx, ra)) => (Some(rx), Some(ra)),
            None => (None, None),
        };
        ExportSnapshot {
            mw: self.seismic_mw,
            f0: self.f0,
            rho: self.rho,
            g_gpa: self.g_gpa,
            a_ref: body.a,
            soil: self.soil,
            amp_factor: self.effective_soil_amp(),
            body,
            structure: self.structure,
            mode: self.tmd_mode,
            max_g: self.live.max_ground,
            max_xs: self.live.max_struct,
            max_xd: self.live.max_tmd,
            rd_x,
            rd_a,
            max_xs_none: self.batch.none.max_xs,
            max_xs_act: active_traj.max_xs,
            max_as_none: self.batch.none.max_as,
            max_as_act: active_traj.max_as,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Tick(now) => {
                let dt_real = self
                    .last_frame
                    .map(|prev| now.saturating_duration_since(prev).as_secs_f64())
                    .unwrap_or(1.0 / 60.0)
                    .min(0.05);
                self.last_frame = Some(now);

                let body = self.body_wave();
                let amp = self.effective_soil_amp();
                // Smooth visual time pace matching original (0.8x base * user speed)
                let dt_sim = dt_real * 0.8 * self.speed;
                self.live.advance(
                    dt_sim,
                    &self.structure,
                    self.tmd_mode,
                    self.f0,
                    self.seismic_mw,
                    amp,
                    body.omega,
                    body.a,
                );
            }
            Message::SelectTab(tab) => self.tab = tab,
            Message::ToggleTheme => self.theme = self.theme.toggle(),
            Message::ToggleRun => {
                self.running = !self.running;
                self.last_frame = None;
            }
            Message::SetSpeed(sp) => self.speed = sp,
            Message::ReplayPulse => {
                self.live.replay_seismic_event();
                self.last_frame = None;
            }
            Message::ResetAll => {
                let theme = self.theme;
                let tab = self.tab;
                *self = Self::new();
                self.theme = theme;
                self.tab = tab;
            }
            Message::ApplyScenario(idx) => {
                if let Some(sc) = SCENARIO_PRESETS.get(idx) {
                    self.rho = sc.rho;
                    self.g_gpa = sc.g_gpa;
                    self.f0 = sc.f0;
                    self.seismic_mw = sc.mw;
                    self.soil = sc.soil;
                    self.sand_amp = sc.sand_amp;
                    self.clay_amp = sc.clay_amp;
                    self.tmd_mode = sc.mode;
                    self.structure = sc.structure;
                    self.recompute_batch();
                    self.live.replay_seismic_event();
                }
            }

            // Seismic parameters
            Message::SetRho(v) => self.rho = v,
            Message::SetG(v) => self.g_gpa = v,
            Message::SetF0(v) => {
                self.f0 = v;
                self.live.clear_body_history();
                self.recompute_batch();
            }
            Message::SetMw(v) => {
                self.seismic_mw = v;
                self.recompute_batch();
            }

            // Soil & Earth
            Message::SetSoil(s) => {
                self.soil = s;
                self.recompute_batch();
            }
            Message::SetSandAmp(v) => {
                self.sand_amp = v;
                self.recompute_batch();
            }
            Message::SetClayAmp(v) => {
                self.clay_amp = v;
                self.recompute_batch();
            }
            Message::SetEpicX(v) => self.epic_x = v,
            Message::SetBridgeX(v) => self.bridge_x = v,
            Message::SetHypoDepth(v) => self.hypo_depth = v,
            Message::SelectEarthLayer(idx) => {
                if idx > 0 && idx < puentes_core::EARTH_LAYERS.len() {
                    self.selected_layer = idx;
                }
            }
            Message::SetSurfaceWaveTab(t) => self.surface_wave_tab = t,

            // Structure & control
            Message::SetTmdMode(m) => {
                if self.tmd_mode != m {
                    self.tmd_mode = m;
                    self.live.reset_structural_state();
                }
            }
            Message::SetMs(v) => {
                self.structure.ms = v;
                self.recompute_batch();
            }
            Message::SetKs(v) => {
                self.structure.ks = v;
                self.recompute_batch();
            }
            Message::SetXiS(v) => {
                self.structure.xi_s = v;
                self.recompute_batch();
            }
            Message::SetMu(v) => {
                self.structure.mu = v;
                self.recompute_batch();
            }
            Message::SetGamma(v) => {
                self.structure.gamma = v;
                self.recompute_batch();
            }
            Message::SetXiD(v) => {
                self.structure.xi_d = v;
                self.recompute_batch();
            }
            Message::SetAlpha(v) => {
                self.structure.alpha = v;
                self.recompute_batch();
            }

            // Zoom & chart options
            Message::SetZoomBodyX(z) => self.zoom_body_x = z,
            Message::SetZoomBodyT(z) => self.zoom_body_t = z,
            Message::SetZoomLayerX(z) => self.zoom_layer_x = z,
            Message::SetZoomSoilX(z) => self.zoom_soil_x = z,
            Message::SetBatchShowAccel(b) => self.batch_show_accel = b,

            // Study & Export
            Message::SetStudyNameInput(s) => self.study_name_input = s,
            Message::StartStudy => {
                if self.recorder.start_study(self.study_name_input.clone()) {
                    self.export_status = None;
                }
            }
            Message::CloseStudy => {
                self.recorder.close_study();
                self.study_name_input.clear();
                self.trial_label_input.clear();
                self.export_status = None;
            }
            Message::ToggleExportVar(k) => self.recorder.selection.toggle(k),
            Message::SelectVarGroup(g, en) => self.recorder.selection.select_group(g, en),
            Message::SetTrialLabelInput(s) => self.trial_label_input = s,
            Message::RecordTrial => {
                let snap = self.current_export_snapshot();
                if self.recorder.record_trial(&self.trial_label_input, &snap) {
                    self.trial_label_input.clear();
                    self.export_status = None;
                }
            }
            Message::RemoveTrial(idx) => self.recorder.remove_trial(idx),
            Message::ExportXlsx => {
                let suggested = self.recorder.suggested_filename("xlsx");
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&suggested)
                    .add_filter("Libro de Excel", &["xlsx"])
                    .save_file()
                {
                    match self.recorder.export_xlsx(&path, Some(&self.batch)) {
                        Ok(()) => {
                            self.export_status = Some((
                                false,
                                format!("Exportado correctamente: {}", path.display()),
                            ));
                        }
                        Err(e) => {
                            self.export_status = Some((true, e.to_string()));
                        }
                    }
                }
            }
            Message::ExportCsv => {
                let suggested = self.recorder.suggested_filename("csv");
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&suggested)
                    .add_filter("Archivo CSV", &["csv"])
                    .save_file()
                {
                    match self.recorder.export_csv(&path) {
                        Ok(()) => {
                            self.export_status = Some((
                                false,
                                format!("CSV exportado: {}", path.display()),
                            ));
                        }
                        Err(e) => {
                            self.export_status = Some((true, e.to_string()));
                        }
                    }
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let p = self.theme.palette();

        // Top navigation & simulation transport bar
        let mut tabs_row = row![].spacing(4);
        for t in ActiveTab::ALL {
            let active = self.tab == t;
            tabs_row = tabs_row.push(
                button(text(t.label()).size(12))
                    .padding(Padding::from([6, 12]))
                    .style(tab_button_style(p, active))
                    .on_press(Message::SelectTab(t)),
            );
        }

        let mut speeds = row![].spacing(3).align_y(Alignment::Center);
        for sp in [0.5_f64, 1.0, 2.0] {
            let active = (self.speed - sp).abs() < 1e-6;
            speeds = speeds.push(
                button(text(format!("{sp}×")).size(10).font(MONO))
                    .padding(Padding::from([4, 7]))
                    .style(pill_button_style(p, active, p.structure))
                    .on_press(Message::SetSpeed(sp)),
            );
        }

        let topbar = container(
            row![
                column![
                    text("PUENTES · SIMULADOR SÍSMICO").size(13).font(MONO).color(p.ink),
                    text("Propagación de ondas · Puente atirantado · NS-TMD")
                        .size(10)
                        .color(p.ink_dim),
                ]
                .spacing(1),
                space::horizontal().width(Length::Fixed(18.0)),
                tabs_row,
                space::horizontal(),
                speeds,
                button(
                    text(if self.running { "Pausar" } else { "Reanudar" })
                        .size(11)
                        .font(MONO),
                )
                .padding(Padding::from([5, 10]))
                .style(pill_button_style(
                    p,
                    self.running,
                    if self.running { p.ok } else { p.ink_muted }
                ))
                .on_press(Message::ToggleRun),
                button(text("Reiniciar").size(11).font(MONO))
                    .padding(Padding::from([5, 9]))
                    .style(pill_button_style(p, false, p.ink_muted))
                    .on_press(Message::ResetAll),
                button(
                    text(format!("Tema: {}", self.theme.label()))
                        .size(11)
                        .font(MONO),
                )
                .padding(Padding::from([5, 10]))
                .style(pill_button_style(p, false, p.structure))
                .on_press(Message::ToggleTheme),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .padding(Padding::from([8, 14])),
        )
        .width(Fill)
        .style(move |_| topbar_style(p));

        let main_view: Element<'_, Message> = match self.tab {
            ActiveTab::BridgeAndControl => views::bridge_view::view(self),
            ActiveTab::BodyWavesAndEarth => views::body_waves_view::view(self),
            ActiveTab::SoilsAndSurface => views::soil_waves_view::view(self),
            ActiveTab::ComparisonAndExport => views::export_view::view(self),
        };

        let body = row![views::sidebar::view(self), main_view].height(Fill);

        column![topbar, body].height(Fill).width(Fill).into()
    }
}
