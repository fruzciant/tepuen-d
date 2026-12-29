#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod canvas;
mod playback;
mod shell;
mod theme;
mod views;
mod widgets;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::futures::Stream;
use iced::futures::channel::mpsc;
use iced::keyboard::{self, Key, key::Named};
use iced::widget::canvas::Cache;
use iced::widget::operation::AbsoluteOffset;
use iced::widget::{column, container, row};
use iced::{Element, Fill, Size, Subscription, Task, window};
use tepuen_core::{
    BatchComparison, ExportSnapshot, Peaks, SCENARIO_PRESETS, ScenarioPreset, SoilKind,
    StructureParams, StudyRecorder, TmdMode, TrialRecord, VarGroup, VarKey, calc_body_waves,
    magnitude_to_amplitude, run_batch_comparison, soil_amp_factor,
};

use crate::playback::Playback;
use crate::shell::inspector::Knob;
use crate::theme::{AppTheme, Tokens};
use crate::views::soils::Surface;
use crate::views::study::{BODY_SCROLL, HEAD_SCROLL};
use crate::views::waves::Tab;

/// Leaves OpenGL out of the graphics options.
///
/// iced draws no canvas shapes through it, so the bridge and the curves would be missing, and it
/// crashes when an X11 window opens while the same user has a Wayland session. Without Vulkan,
/// DirectX 12 or Metal, iced falls back to its software renderer, which draws everything.
fn avoid_opengl() {
    if std::env::var_os("WGPU_BACKEND").is_none() {
        // SAFETY: first call in `main`, before any other thread exists.
        unsafe { std::env::set_var("WGPU_BACKEND", "vulkan,dx12,metal") };
    }
}

fn main() -> iced::Result {
    avoid_opengl();

    iced::application(App::new, App::update, App::view)
        .title("Tepuen-D")
        .subscription(App::subscription)
        .theme(|app: &App| app.theme.iced())
        .scale_factor(|app: &App| if app.presenting { 1.35 } else { 1.0 })
        .font(include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf").as_slice())
        .font(include_bytes!("../assets/fonts/IBMPlexSans-Medium.ttf").as_slice())
        .font(include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf").as_slice())
        .default_font(theme::SANS)
        .antialiasing(true)
        .window(window::Settings {
            size: Size::new(1420.0, 900.0),
            min_size: Some(Size::new(1100.0, 700.0)),
            icon: window::icon::from_rgba(
                include_bytes!("../assets/icon-64.rgba").to_vec(),
                64,
                64,
            )
            .ok(),
            // Matches the .desktop file, so the dock shows the right name and icon.
            #[cfg(target_os = "linux")]
            platform_specific: window::settings::PlatformSpecific {
                application_id: "io.github.fruzciant.tepuen-d".into(),
                ..Default::default()
            },
            ..window::Settings::default()
        })
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Bridge,
    Waves,
    Soils,
    Compare,
    Study,
}

impl Section {
    pub const ALL: [Section; 5] = [
        Section::Bridge,
        Section::Waves,
        Section::Soils,
        Section::Compare,
        Section::Study,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Section::Bridge => "Puente",
            Section::Waves => "Ondas",
            Section::Soils => "Suelos",
            Section::Compare => "Comparar",
            Section::Study => "Estudio",
        }
    }
}

pub struct App {
    pub theme: AppTheme,
    pub section: Section,
    pub presenting: bool,
    pub advanced: bool,
    pub playback: Playback,

    pub rho: f64,
    pub g_gpa: f64,
    pub f0: f64,
    pub mw: f64,
    pub soil: SoilKind,
    pub sand_amp: f64,
    pub clay_amp: f64,
    pub mode: TmdMode,
    pub structure: StructureParams,

    /// Index into `EARTH_LAYERS`.
    pub layer: usize,
    pub tab: Tab,
    pub surface: Surface,

    pub study: StudyRecorder,
    pub trial_name: String,
    pub variables: bool,
    pub notice: Option<Notice>,
    study_scroll: f32,

    /// Drawing without a GPU, where every frame is paid by the processor.
    software: bool,
    /// Flips on every action to force a full repaint, see [`App::tokens`].
    flip: bool,
    pub batch: BatchComparison,
    pub scene_cache: Cache,
    pub trace_cache: Cache,
    pub overlay_cache: Cache,
    pub earth_cache: Cache,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Excel,
    Csv,
}

/// What the study section has to tell after an action.
pub enum Notice {
    Saved(PathBuf),
    Failed(String),
    Removed(usize, Box<TrialRecord>),
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick(Instant),
    Renderer(String),
    Open(Section),
    ToggleTheme,
    Present(bool),
    ToggleAdvanced,
    TogglePlay,
    Seek(f64),
    Nudge(f64),
    SetSpeed(f64),
    ApplyScenario(ScenarioPreset),
    SetMw(f64),
    SetF0(f64),
    SetSoil(SoilKind),
    SetAmplification(SoilKind, f64),
    SetMode(TmdMode),
    Tune(Knob, f64),
    SetDensity(f64),
    SetRigidity(f64),
    SelectLayer(usize),
    SetTab(Tab),
    SetSurface(Surface),
    NameStudy(String),
    NameTrial(String),
    Record,
    RemoveTrial(usize),
    UndoRemove,
    ToggleVariables,
    ToggleVar(VarKey),
    SelectGroup(VarGroup, bool),
    ScrollStudy(&'static str, f32),
    Export(Format),
    Save(Format, Option<PathBuf>),
}

impl App {
    fn new() -> (Self, Task<Message>) {
        let s = SCENARIO_PRESETS[0];
        let app = Self {
            theme: AppTheme::Light,
            section: Section::Bridge,
            presenting: false,
            advanced: false,
            playback: Playback::new(),
            rho: s.rho,
            g_gpa: s.g_gpa,
            f0: s.f0,
            mw: s.mw,
            soil: s.soil,
            sand_amp: s.sand_amp,
            clay_amp: s.clay_amp,
            mode: TmdMode::NsTmd,
            structure: s.structure,
            layer: 1,
            tab: Tab::Particles,
            surface: Surface::Love,
            study: StudyRecorder::default(),
            trial_name: String::new(),
            variables: false,
            notice: None,
            study_scroll: 0.0,
            software: false,
            flip: false,
            batch: run_batch_comparison(&s.structure, s.f0, s.mw, soil_amp_factor(s.soil, None)),
            scene_cache: Cache::new(),
            trace_cache: Cache::new(),
            overlay_cache: Cache::new(),
            earth_cache: Cache::new(),
        };
        let renderer =
            iced::system::information().map(|info| Message::Renderer(info.graphics_backend));
        (app, renderer)
    }

    pub fn tokens(&self) -> Tokens {
        let mut t = self.theme.tokens();
        // The software renderer repaints only what it believes changed and loses pieces of text.
        // An invisible change in the surfaces makes it repaint everything after each action.
        if self.software && self.flip {
            t.bg.a = 0.999;
            t.stage.a = 0.999;
        }
        t
    }

    pub fn amplification(&self) -> f64 {
        self.amplification_of(self.soil)
    }

    pub fn amplification_of(&self, soil: SoilKind) -> f64 {
        let manual = match soil {
            SoilKind::Rock => None,
            SoilKind::Clay => Some(self.clay_amp),
            SoilKind::Sand => Some(self.sand_amp),
        };
        soil_amp_factor(soil, manual)
    }

    /// How many times slower than reality the steady waves are shown, so the eye can follow.
    pub fn slowdown(&self) -> f64 {
        (self.f0 / 0.8).max(1.0)
    }

    /// Cycles of the steady waves completed so far.
    pub fn cycles(&self) -> f64 {
        self.playback.clock * self.f0 / self.slowdown()
    }

    pub fn snapshot(&self) -> ExportSnapshot {
        let a_ref = magnitude_to_amplitude(self.mw);
        ExportSnapshot {
            mw: self.mw,
            f0: self.f0,
            rho: self.rho,
            g_gpa: self.g_gpa,
            a_ref,
            soil: self.soil,
            amp_factor: self.amplification(),
            body: calc_body_waves(self.rho, self.g_gpa * 1e9, self.f0, a_ref),
            structure: self.structure,
            mode: self.mode,
            peaks: Peaks::from_batch(&self.batch, self.mode),
        }
    }

    /// The preset that matches the current parameters, if any.
    pub fn scenario(&self) -> Option<ScenarioPreset> {
        SCENARIO_PRESETS.into_iter().find(|s| {
            let amp = match s.soil {
                SoilKind::Rock => true,
                SoilKind::Clay => s.clay_amp == self.clay_amp,
                SoilKind::Sand => s.sand_amp == self.sand_amp,
            };
            amp && s.soil == self.soil
                && s.mw == self.mw
                && s.f0 == self.f0
                && s.structure == self.structure
        })
    }

    fn redraw(&self) {
        self.scene_cache.clear();
        self.trace_cache.clear();
        self.overlay_cache.clear();
        self.earth_cache.clear();
    }

    fn recompute(&mut self) {
        self.batch = run_batch_comparison(&self.structure, self.f0, self.mw, self.amplification());
        self.redraw();
    }

    fn subscription(&self) -> Subscription<Message> {
        let keys = keyboard::listen().filter_map(|event| {
            let keyboard::Event::KeyPressed { key, .. } = event else {
                return None;
            };
            match key.as_ref() {
                Key::Named(Named::Space) | Key::Character(" ") => Some(Message::TogglePlay),
                Key::Named(Named::ArrowLeft) => Some(Message::Nudge(-0.05)),
                Key::Named(Named::ArrowRight) => Some(Message::Nudge(0.05)),
                Key::Named(Named::F5) => Some(Message::Present(true)),
                Key::Named(Named::Escape) => Some(Message::Present(false)),
                Key::Character(c) => {
                    let i = c.parse::<usize>().ok()?.checked_sub(1)?;
                    Section::ALL.get(i).copied().map(Message::Open)
                }
                _ => None,
            }
        });
        // Nothing is redrawn while paused, so an idle window costs nothing.
        let still = match self.section {
            Section::Study => true,
            Section::Waves => !self.tab.moves(),
            _ => false,
        };
        if still || !self.playback.playing {
            return keys;
        }
        let ticks = if self.software {
            Subscription::run(slow_frames)
        } else {
            window::frames()
        };
        Subscription::batch([keys, ticks.map(Message::Tick)])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        if !matches!(message, Message::Tick(_)) {
            self.flip = !self.flip;
        }
        match message {
            Message::Renderer(name) => self.software = name == "tiny-skia",
            Message::Tick(now) => self.playback.tick(now),
            Message::Open(section) => self.section = section,
            Message::ToggleTheme => {
                self.theme = self.theme.toggle();
                self.redraw();
            }
            Message::Present(on) => {
                self.presenting = on;
                self.redraw();
            }
            Message::ToggleAdvanced => self.advanced = !self.advanced,
            Message::TogglePlay => self.playback.toggle(),
            Message::Seek(t) => self.playback.seek(t),
            Message::Nudge(dt) => self.playback.nudge(dt),
            Message::SetSpeed(s) => self.playback.speed = s,
            Message::ApplyScenario(s) => {
                self.rho = s.rho;
                self.g_gpa = s.g_gpa;
                self.f0 = s.f0;
                self.mw = s.mw;
                self.soil = s.soil;
                self.sand_amp = s.sand_amp;
                self.clay_amp = s.clay_amp;
                self.structure = s.structure;
                self.playback.restart();
                self.recompute();
            }
            Message::SetMw(v) => {
                self.mw = v;
                self.recompute();
            }
            Message::SetF0(v) => {
                self.f0 = v;
                self.recompute();
            }
            Message::SetSoil(s) => {
                self.soil = s;
                self.recompute();
            }
            Message::SetAmplification(soil, v) => {
                match soil {
                    SoilKind::Rock => {}
                    SoilKind::Clay => self.clay_amp = v,
                    SoilKind::Sand => self.sand_amp = v,
                }
                self.recompute();
            }
            Message::SetMode(m) => {
                self.mode = m;
                self.redraw();
            }
            Message::Tune(knob, v) => {
                let s = &mut self.structure;
                *match knob {
                    Knob::Mass => &mut s.ms,
                    Knob::Stiffness => &mut s.ks,
                    Knob::Damping => &mut s.xi_s,
                    Knob::MassRatio => &mut s.mu,
                    Knob::Tuning => &mut s.gamma,
                    Knob::DamperDamping => &mut s.xi_d,
                    Knob::Alpha => &mut s.alpha,
                } = v;
                self.recompute();
            }
            Message::SetDensity(v) => self.rho = v,
            Message::SetRigidity(v) => self.g_gpa = v,
            Message::SelectLayer(i) => {
                self.layer = i;
                self.earth_cache.clear();
            }
            Message::SetTab(tab) => self.tab = tab,
            Message::SetSurface(s) => self.surface = s,
            Message::NameStudy(name) => self.study.study_name = name,
            Message::NameTrial(name) => self.trial_name = name,
            Message::Record => {
                let name = std::mem::take(&mut self.trial_name);
                self.study.record_trial(&name, self.snapshot());
                self.notice = None;
                return scroll_to(HEAD_SCROLL, f32::MAX);
            }
            Message::RemoveTrial(i) => {
                let trial = self.study.trials.remove(i);
                self.notice = Some(Notice::Removed(i, Box::new(trial)));
            }
            Message::UndoRemove => {
                if let Some(Notice::Removed(i, trial)) = self.notice.take() {
                    let i = i.min(self.study.trials.len());
                    self.study.trials.insert(i, *trial);
                }
            }
            Message::ToggleVariables => self.variables = !self.variables,
            Message::ToggleVar(key) => self.study.selection.toggle(key),
            Message::SelectGroup(group, on) => self.study.selection.select_group(group, on),
            Message::ScrollStudy(from, x) => {
                // Header and body scroll as one. The echo of the other half stops here.
                if (x - self.study_scroll).abs() > 0.5 {
                    self.study_scroll = x;
                    let other = if from == HEAD_SCROLL {
                        BODY_SCROLL
                    } else {
                        HEAD_SCROLL
                    };
                    return scroll_to(other, x);
                }
            }
            Message::Export(format) => {
                let (kind, ext) = match format {
                    Format::Excel => ("Libro de Excel", "xlsx"),
                    Format::Csv => ("Valores separados por comas", "csv"),
                };
                let dialog = rfd::AsyncFileDialog::new()
                    .set_title("Exportar estudio")
                    .add_filter(kind, &[ext])
                    .set_file_name(self.study.suggested_filename(ext));
                return Task::perform(dialog.save_file(), move |file| {
                    Message::Save(format, file.map(|f| f.path().to_path_buf()))
                });
            }
            Message::Save(format, path) => {
                let Some(path) = path else {
                    return Task::none();
                };
                let saved = match format {
                    Format::Excel => self.study.export_xlsx(&path, Some(&self.batch)),
                    Format::Csv => self.study.export_csv(&path),
                };
                self.notice = Some(match saved {
                    Ok(()) => Notice::Saved(path),
                    Err(e) => Notice::Failed(e.to_string()),
                });
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let t = self.tokens();
        let content = match self.section {
            Section::Bridge => views::bridge::view(self),
            Section::Waves => views::waves::view(self),
            Section::Soils => views::soils::view(self),
            Section::Compare => views::compare::view(self),
            Section::Study => views::study::view(self),
        };
        let stage = container(column![content, shell::timeline::view(self)])
            .width(Fill)
            .height(Fill)
            .style(theme::fill(t.stage));
        if self.presenting {
            stage.into()
        } else {
            row![shell::nav::view(self), stage, shell::inspector::view(self)].into()
        }
    }
}

fn scroll_to(id: &'static str, x: f32) -> Task<Message> {
    iced::widget::operation::scroll_to(id, AbsoluteOffset { x, y: 0.0 })
}

/// 20 frames per second, enough to follow the motion without keeping a core busy.
fn slow_frames() -> impl Stream<Item = Instant> {
    let (mut sender, receiver) = mpsc::channel(1);
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(50));
            if let Err(e) = sender.try_send(Instant::now())
                && e.is_disconnected()
            {
                break;
            }
        }
    });
    receiver
}
