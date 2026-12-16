#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ops;

use eframe::egui;
use image::codecs::gif::GifDecoder;
use image::AnimationDecoder;
use onecord_core::discovery::PhoenixInstallation;
use onecord_sdk::i18n::{AppLanguage, InstallerStrings};
use onecord_sdk::settings::InstallIntegrationMode;
use onecord_sdk::theme::{BannerStyleMode, BannerTokens, INSTALLER_PALETTE};
use std::env;
use std::io::Cursor;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

fn parse_cli_language(args: &[String]) -> Option<AppLanguage> {
    let mut i = 1;
    while i < args.len() {
        if let Some(val) = args[i].strip_prefix("--lang=") {
            return AppLanguage::parse(val);
        }
        if args[i] == "--lang" {
            if let Some(next) = args.get(i + 1) {
                return AppLanguage::parse(next);
            }
        }
        i += 1;
    }
    None
}

fn run_cli(args: &[String]) -> bool {
    let cli_lang = parse_cli_language(args);
    let (saved_lang, _) = ops::load_language_state();
    let lang = cli_lang.unwrap_or(saved_lang);
    if let Some(explicit) = cli_lang {
        ops::save_language(explicit);
    }

    let action = args
        .iter()
        .skip(1)
        .find(|a| matches!(a.as_str(), "--install" | "--repair" | "--uninstall" | "--update"));
    let Some(flag) = action.map(|s| s.as_str()) else {
        return false;
    };

    let t = InstallerStrings::for_lang(lang);
    let installs = ops::find_all();
    let mode = if args.iter().any(|a| a == "--ifeo") {
        InstallIntegrationMode::IfeoAdmin
    } else {
        InstallIntegrationMode::UserShimVencordStyle
    };

    let report = match flag {
        "--install" => installs
            .first()
            .map(|target| ops::install(target, mode, lang))
            .unwrap_or(ops::ActionReport {
                ok: false,
                message: t.err_no_phoenix.into(),
            }),
        "--repair" => installs
            .first()
            .map(|target| ops::repair(target, mode, lang))
            .unwrap_or(ops::ActionReport {
                ok: false,
                message: t.err_no_phoenix.into(),
            }),
        "--uninstall" => ops::uninstall(installs.first(), lang),
        "--update" => ops::check_updates(lang),
        _ => return false,
    };
    println!("{}", report.message);
    if !report.ok {
        std::process::exit(1);
    }
    true
}

struct GifFramePair {
    mono: egui::TextureHandle,
    color: egui::TextureHandle,
    delay: Duration,
}

fn decode_niko_gif_frames(ctx: &egui::Context, bytes: &[u8]) -> Vec<GifFramePair> {
    let Ok(decoder) = GifDecoder::new(Cursor::new(bytes)) else {
        return Vec::new();
    };
    let Ok(frames) = decoder.into_frames().collect_frames() else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(frames.len());
    for (idx, frame) in frames.into_iter().enumerate() {
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = if den == 0 { 120 } else { (num / den).max(50) } as u64;
        let rgba = frame.into_buffer();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let raw = rgba.into_raw();
        let mut mono_raw = raw.clone();
        for px in mono_raw.chunks_exact_mut(4) {
            let luma =
                (0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32) as u8;
            px[0] = luma;
            px[1] = luma;
            px[2] = luma;
        }
        let color = ctx.load_texture(
            format!("niko-c-{idx}"),
            egui::ColorImage::from_rgba_unmultiplied(size, &raw),
            egui::TextureOptions::NEAREST,
        );
        let mono = ctx.load_texture(
            format!("niko-m-{idx}"),
            egui::ColorImage::from_rgba_unmultiplied(size, &mono_raw),
            egui::TextureOptions::NEAREST,
        );
        out.push(GifFramePair {
            mono,
            color,
            delay: Duration::from_millis(ms),
        });
    }
    out
}

fn rgb(c: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(c[0], c[1], c[2])
}

fn apply_monochrome_visuals(ctx: &egui::Context) {
    let p = INSTALLER_PALETTE;
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = rgb(p.bg_window);
    visuals.window_fill = rgb(p.bg_surface);
    visuals.widgets.inactive.bg_fill = rgb(p.bg_button);
    visuals.widgets.inactive.fg_stroke.color = rgb(p.text_primary);
    visuals.widgets.hovered.bg_fill = rgb(p.bg_button_hover);
    visuals.selection.bg_fill = rgb(p.primary_btn_bg);
    visuals.selection.stroke.color = rgb(p.primary_btn_fg);
    ctx.set_visuals(visuals);
}

#[derive(Clone, Copy)]
enum BusyKind {
    Install,
    Uninstall,
    Repair,
    Update,
}

enum StatusState {
    Default,
    Busy(BusyKind),
    Report(String),
}

struct InstallerApp {
    installs: Vec<PhoenixInstallation>,
    selected_idx: usize,
    mode: InstallIntegrationMode,
    language: AppLanguage,
    show_language_picker: bool,
    banner_style: BannerStyleMode,
    status: StatusState,
    gif_frames: Vec<GifFramePair>,
    frame_idx: usize,
    last_tick: Instant,
    busy_rx: Option<Receiver<ops::ActionReport>>,
}

impl InstallerApp {
    fn new(cc: &eframe::CreationContext<'_>, cli_lang: Option<AppLanguage>) -> Self {
        apply_monochrome_visuals(&cc.egui_ctx);
        let (saved_lang, already_selected) = ops::load_language_state();
        let (language, show_language_picker) = match cli_lang {
            Some(explicit) => {
                ops::save_language(explicit);
                (explicit, false)
            }
            None => (saved_lang, !already_selected),
        };

        let installs = ops::find_all();
        let gif_frames = decode_niko_gif_frames(&cc.egui_ctx, ops::NIKO_GIF_BYTES);
        Self {
            installs,
            selected_idx: 0,
            mode: InstallIntegrationMode::UserShimVencordStyle,
            language,
            show_language_picker,
            banner_style: BannerStyleMode::Monochrome,
            status: StatusState::Default,
            gif_frames,
            frame_idx: 0,
            last_tick: Instant::now(),
            busy_rx: None,
        }
    }

    fn set_language(&mut self, lang: AppLanguage) {
        self.language = lang;
        self.show_language_picker = false;
        ops::save_language(lang);
        if matches!(self.status, StatusState::Report(_)) {
            self.status = StatusState::Default;
        }
    }

    fn resolved_status_text(&self) -> String {
        let t = InstallerStrings::for_lang(self.language);
        match &self.status {
            StatusState::Default => self
                .installs
                .get(self.selected_idx)
                .or_else(|| self.installs.first())
                .map(|f| {
                    let state = if f.is_installed {
                        t.status_installed
                    } else {
                        t.status_ready
                    };
                    format!("{} {} • {}", t.status_found_prefix, f.build_version, state)
                })
                .unwrap_or_else(|| t.not_found_status.into()),
            StatusState::Busy(kind) => match kind {
                BusyKind::Install => t.busy_install.into(),
                BusyKind::Uninstall => t.busy_uninstall.into(),
                BusyKind::Repair => t.busy_repair.into(),
                BusyKind::Update => t.busy_update.into(),
            },
            StatusState::Report(msg) => msg.clone(),
        }
    }

    fn spawn_action<F>(&mut self, kind: BusyKind, job: F)
    where
        F: FnOnce() -> ops::ActionReport + Send + 'static,
    {
        if self.busy_rx.is_some() {
            return;
        }
        self.status = StatusState::Busy(kind);
        let (tx, rx) = mpsc::channel();
        self.busy_rx = Some(rx);
        thread::spawn(move || {
            let report = job();
            let _ = tx.send(report);
        });
    }

    fn render_banner(&mut self, ui: &mut egui::Ui) {
        let p = INSTALLER_PALETTE;
        let t = InstallerStrings::for_lang(self.language);
        let banner = BannerTokens::resolve(self.banner_style);

        egui::Frame::none()
            .fill(rgb(banner.bg_start))
            .rounding(10.0)
            .inner_margin(egui::Margin::symmetric(18.0, 14.0))
            .stroke(egui::Stroke::new(1.0, rgb(banner.border)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("OneCord")
                                .size(26.0)
                                .strong()
                                .color(rgb(banner.title_fg)),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{}{} • NoTrack",
                                t.subtitle_prefix,
                                onecord_sdk::APP_VERSION
                            ))
                            .size(12.0)
                            .color(rgb(p.text_muted)),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(frame) = self.gif_frames.get(self.frame_idx) {
                            let tex = if banner.mascot_colored {
                                &frame.color
                            } else {
                                &frame.mono
                            };
                            if ui
                                .add(
                                    egui::ImageButton::new((tex.id(), egui::vec2(46.0, 60.0)))
                                        .frame(false),
                                )
                                .on_hover_text(t.niko_hover)
                                .clicked()
                            {
                                self.banner_style = self.banner_style.toggle();
                            }
                        }
                    });
                });
            });
    }
}

impl eframe::App for InstallerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.busy_rx {
            if let Ok(report) = rx.try_recv() {
                self.status = StatusState::Report(report.message);
                self.busy_rx = None;
                self.installs = ops::find_all();
                if self.selected_idx >= self.installs.len() {
                    self.selected_idx = 0;
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }

        if !self.gif_frames.is_empty() {
            let delay = self.gif_frames[self.frame_idx].delay;
            if self.last_tick.elapsed() >= delay {
                self.frame_idx = (self.frame_idx + 1) % self.gif_frames.len();
                self.last_tick = Instant::now();
            }
            ctx.request_repaint_after(Duration::from_millis(60));
        }

        let p = INSTALLER_PALETTE;
        let t = InstallerStrings::for_lang(self.language);
        let is_busy = self.busy_rx.is_some();

        egui::CentralPanel::default().show(ctx, |ui| {
            self.render_banner(ui);

            if self.show_language_picker {
                ui.add_space(28.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new(t.welcome_title)
                            .size(18.0)
                            .strong()
                            .color(rgb(p.text_primary)),
                    );
                    ui.add_space(18.0);
                    ui.horizontal(|ui| {
                        ui.add_space(110.0);
                        let ru_btn = egui::Button::new(
                            egui::RichText::new("Русский")
                                .size(15.0)
                                .strong()
                                .color(rgb(p.primary_btn_fg)),
                        )
                        .fill(rgb(p.primary_btn_bg));
                        if ui.add_sized([160.0, 44.0], ru_btn).clicked() {
                            self.set_language(AppLanguage::Ru);
                        }
                        ui.add_space(16.0);
                        let en_btn = egui::Button::new(
                            egui::RichText::new("English")
                                .size(15.0)
                                .strong()
                                .color(rgb(p.text_primary)),
                        )
                        .fill(rgb(p.bg_button));
                        if ui.add_sized([160.0, 44.0], en_btn).clicked() {
                            self.set_language(AppLanguage::En);
                        }
                    });
                    ui.add_space(18.0);
                    ui.label(
                        egui::RichText::new(t.welcome_hint)
                            .size(12.0)
                            .color(rgb(p.text_muted)),
                    );
                });
                return;
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(t.select_install)
                        .strong()
                        .color(rgb(p.text_primary)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for lang in [AppLanguage::En, AppLanguage::Ru] {
                        let active = self.language == lang;
                        let btn = egui::Button::new(
                            egui::RichText::new(lang.short_label())
                                .size(11.5)
                                .strong()
                                .color(rgb(if active {
                                    p.primary_btn_fg
                                } else {
                                    p.text_primary
                                })),
                        )
                        .fill(rgb(if active {
                            p.primary_btn_bg
                        } else {
                            p.bg_button
                        }));
                        if ui.add_sized([36.0, 24.0], btn).clicked() && !active {
                            self.set_language(lang);
                        }
                    }
                    ui.label(
                        egui::RichText::new(t.language_label)
                            .size(12.0)
                            .color(rgb(p.text_muted)),
                    );
                });
            });

            ui.add_space(6.0);
            if self.installs.is_empty() {
                ui.label(egui::RichText::new(t.not_found_list).color(rgb(p.text_muted)));
            } else {
                for (i, inst) in self.installs.iter().enumerate() {
                    let badge = if inst.is_installed {
                        t.badge_installed
                    } else {
                        t.badge_clean
                    };
                    ui.radio_value(
                        &mut self.selected_idx,
                        i,
                        format!(
                            "Discord Phoenix {} {} — {}",
                            inst.build_version,
                            badge,
                            inst.build_dir.display()
                        ),
                    );
                }
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(t.mode_label);
                ui.radio_value(
                    &mut self.mode,
                    InstallIntegrationMode::UserShimVencordStyle,
                    t.mode_no_admin,
                );
                ui.radio_value(&mut self.mode, InstallIntegrationMode::IfeoAdmin, t.mode_ifeo);
            });

            ui.add_space(14.0);
            ui.add_enabled_ui(!is_busy, |ui| {
                ui.columns(4, |cols| {
                    let install_btn = egui::Button::new(
                        egui::RichText::new(t.btn_install)
                            .strong()
                            .color(rgb(p.primary_btn_fg)),
                    )
                    .fill(rgb(p.primary_btn_bg));
                    if cols[0].add_sized([120.0, 38.0], install_btn).clicked() {
                        if let Some(target) = self.installs.get(self.selected_idx).cloned() {
                            let mode = self.mode;
                            let lang = self.language;
                            self.spawn_action(BusyKind::Install, move || {
                                ops::install(&target, mode, lang)
                            });
                        }
                    }
                    if cols[1]
                        .add_sized([120.0, 38.0], egui::Button::new(t.btn_uninstall))
                        .clicked()
                    {
                        let sel = self.installs.get(self.selected_idx).cloned();
                        let lang = self.language;
                        self.spawn_action(BusyKind::Uninstall, move || {
                            ops::uninstall(sel.as_ref(), lang)
                        });
                    }
                    if cols[2]
                        .add_sized([120.0, 38.0], egui::Button::new(t.btn_repair))
                        .clicked()
                    {
                        if let Some(target) = self.installs.get(self.selected_idx).cloned() {
                            let mode = self.mode;
                            let lang = self.language;
                            self.spawn_action(BusyKind::Repair, move || {
                                ops::repair(&target, mode, lang)
                            });
                        }
                    }
                    if cols[3]
                        .add_sized([120.0, 38.0], egui::Button::new(t.btn_update))
                        .clicked()
                    {
                        let lang = self.language;
                        self.spawn_action(BusyKind::Update, move || ops::check_updates(lang));
                    }
                });
            });

            ui.add_space(14.0);
            let status_text = self.resolved_status_text();
            egui::Frame::none()
                .fill(rgb(p.bg_surface))
                .rounding(8.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if is_busy {
                            ui.spinner();
                        }
                        ui.label(
                            egui::RichText::new(status_text)
                                .size(12.5)
                                .color(rgb(p.text_muted)),
                        );
                    });
                });
        });
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = env::args().collect();
    if run_cli(&args) {
        return Ok(());
    }
    let cli_lang = parse_cli_language(&args);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([580.0, 370.0])
            .with_resizable(false)
            .with_title("OneCord Installer"),
        ..Default::default()
    };
    eframe::run_native(
        "OneCord Installer",
        options,
        Box::new(move |cc| Ok(Box::new(InstallerApp::new(cc, cli_lang)))),
    )
}
