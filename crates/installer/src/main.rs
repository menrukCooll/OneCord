#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ops;

use eframe::egui;
use image::codecs::gif::GifDecoder;
use image::AnimationDecoder;
use onecord_core::discovery::PhoenixInstallation;
use onecord_sdk::settings::InstallIntegrationMode;
use onecord_sdk::theme::{BannerStyleMode, BannerTokens, INSTALLER_PALETTE};
use std::env;
use std::io::Cursor;
use std::time::{Duration, Instant};

fn run_cli(args: &[String]) -> bool {
    let Some(flag) = args.get(1).map(|s| s.as_str()) else { return false; };
    let installs = ops::find_all();
    let mode = if args.iter().any(|a| a == "--ifeo") {
        InstallIntegrationMode::IfeoAdmin
    } else {
        InstallIntegrationMode::UserShimVencordStyle
    };
    let report = match flag {
        "--install" => installs.first().map(|t| ops::install(t, mode)).unwrap_or(ops::ActionReport {
            ok: false, message: "Discord Phoenix не найден.".into(),
        }),
        "--repair" => installs.first().map(|t| ops::repair(t, mode)).unwrap_or(ops::ActionReport {
            ok: false, message: "Discord Phoenix не найден.".into(),
        }),
        "--uninstall" => ops::uninstall(installs.first()),
        "--update" => ops::check_updates(),
        _ => return false,
    };
    println!("{}", report.message);
    if !report.ok { std::process::exit(1); }
    true
}

struct GifFramePair {
    mono: egui::TextureHandle,
    color: egui::TextureHandle,
    delay: Duration,
}

fn decode_niko_gif_frames(ctx: &egui::Context, bytes: &[u8]) -> Vec<GifFramePair> {
    let Ok(decoder) = GifDecoder::new(Cursor::new(bytes)) else { return Vec::new(); };
    let Ok(frames) = decoder.into_frames().collect_frames() else { return Vec::new(); };
    let mut out = Vec::with_capacity(frames.len());
    for (idx, frame) in frames.into_iter().enumerate() {
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = if den == 0 { 120 } else { (num / den).max(50) } as u64;
        let rgba = frame.into_buffer();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let raw = rgba.into_raw();
        let mut mono_raw = raw.clone();
        for px in mono_raw.chunks_exact_mut(4) {
            let luma = (0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32) as u8;
            px[0] = luma; px[1] = luma; px[2] = luma;
        }
        let color = ctx.load_texture(format!("niko-c-{idx}"), egui::ColorImage::from_rgba_unmultiplied(size, &raw), egui::TextureOptions::NEAREST);
        let mono = ctx.load_texture(format!("niko-m-{idx}"), egui::ColorImage::from_rgba_unmultiplied(size, &mono_raw), egui::TextureOptions::NEAREST);
        out.push(GifFramePair { mono, color, delay: Duration::from_millis(ms) });
    }
    out
}

struct InstallerApp {
    installs: Vec<PhoenixInstallation>,
    selected_idx: usize,
    mode: InstallIntegrationMode,
    banner_style: BannerStyleMode,
    status_line: String,
    gif_frames: Vec<GifFramePair>,
    frame_idx: usize,
    last_tick: Instant,
}

impl InstallerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let installs = ops::find_all();
        let status_line = installs.first()
            .map(|f| format!("Найден Discord Phoenix {} ({})", f.build_version, f.build_dir.display()))
            .unwrap_or_else(|| "Discord Phoenix не найден в %LOCALAPPDATA%\\Discord\\phoenix-*".into());
        let gif_frames = decode_niko_gif_frames(&cc.egui_ctx, ops::NIKO_GIF_BYTES);
        Self {
            installs, selected_idx: 0, mode: InstallIntegrationMode::UserShimVencordStyle,
            banner_style: BannerStyleMode::Monochrome, status_line, gif_frames,
            frame_idx: 0, last_tick: Instant::now(),
        }
    }
}

fn rgb(c: [u8; 3]) -> egui::Color32 { egui::Color32::from_rgb(c[0], c[1], c[2]) }

impl eframe::App for InstallerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.gif_frames.is_empty() {
            let delay = self.gif_frames[self.frame_idx].delay;
            if self.last_tick.elapsed() >= delay {
                self.frame_idx = (self.frame_idx + 1) % self.gif_frames.len();
                self.last_tick = Instant::now();
            }
            ctx.request_repaint_after(Duration::from_millis(60));
        }

        // Окно установщика и обновления: всегда строго чёрно-белый стиль
        let p = INSTALLER_PALETTE;
        let banner = BannerTokens::resolve(self.banner_style);

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = rgb(p.bg_window);
        visuals.window_fill = rgb(p.bg_surface);
        visuals.widgets.inactive.bg_fill = rgb(p.bg_button);
        visuals.widgets.inactive.fg_stroke.color = rgb(p.text_primary);
        visuals.widgets.hovered.bg_fill = rgb(p.bg_button_hover);
        visuals.selection.bg_fill = rgb(p.primary_btn_bg);
        visuals.selection.stroke.color = rgb(p.primary_btn_fg);
        ctx.set_visuals(visuals);

        egui::CentralPanel::default().show(ctx, |ui| {
            // Баннер: клик по Niko перекрашивает ТОЛЬКО сам баннер
            egui::Frame::none()
                .fill(rgb(banner.bg_start))
                .rounding(10.0)
                .inner_margin(egui::Margin::symmetric(18.0, 14.0))
                .stroke(egui::Stroke::new(1.0, rgb(banner.border)))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("OneCord").size(26.0).strong().color(rgb(banner.title_fg)));
                            ui.label(egui::RichText::new(format!("Установщик Discord Phoenix • v{}", onecord_sdk::APP_VERSION)).size(12.0).color(rgb(p.text_muted)));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(frame) = self.gif_frames.get(self.frame_idx) {
                                let tex = if banner.mascot_colored { &frame.color } else { &frame.mono };
                                if ui.add(egui::ImageButton::new((tex.id(), egui::vec2(48.0, 62.0))).frame(false))
                                    .on_hover_text("Нажми: Ч/Б <-> OneShot (только баннер)").clicked() {
                                    self.banner_style = self.banner_style.toggle();
                                }
                            }
                        });
                    });
                });

            ui.add_space(14.0);
            ui.label(egui::RichText::new("Выберите установку Discord Phoenix:").strong().color(rgb(p.text_primary)));
            ui.add_space(6.0);
            if self.installs.is_empty() {
                ui.label(egui::RichText::new("Установки phoenix-* не найдены").color(rgb(p.text_muted)));
            } else {
                for (i, inst) in self.installs.iter().enumerate() {
                    ui.radio_value(&mut self.selected_idx, i, format!("Discord Phoenix {} ({})", inst.build_version, inst.build_dir.display()));
                }
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label("Режим:");
                ui.radio_value(&mut self.mode, InstallIntegrationMode::UserShimVencordStyle, "Без админа (как Vencord)");
                ui.radio_value(&mut self.mode, InstallIntegrationMode::IfeoAdmin, "IFEO (нужен админ)");
            });

            ui.add_space(14.0);
            ui.columns(4, |cols| {
                let install_btn = egui::Button::new(egui::RichText::new("Установить").strong().color(rgb(p.primary_btn_fg))).fill(rgb(p.primary_btn_bg));
                if cols[0].add_sized([115.0, 38.0], install_btn).clicked() {
                    if let Some(t) = self.installs.get(self.selected_idx) { self.status_line = ops::install(t, self.mode).message; }
                }
                if cols[1].add_sized([115.0, 38.0], egui::Button::new("Удалить")).clicked() {
                    self.status_line = ops::uninstall(self.installs.get(self.selected_idx)).message;
                }
                if cols[2].add_sized([115.0, 38.0], egui::Button::new("Восстановить")).clicked() {
                    if let Some(t) = self.installs.get(self.selected_idx) { self.status_line = ops::repair(t, self.mode).message; }
                }
                if cols[3].add_sized([115.0, 38.0], egui::Button::new("Обновить")).clicked() {
                    self.status_line = ops::check_updates().message;
                }
            });

            ui.add_space(14.0);
            egui::Frame::none().fill(rgb(p.bg_surface)).rounding(8.0).inner_margin(10.0).show(ui, |ui| {
                ui.label(egui::RichText::new(&self.status_line).size(12.5).color(rgb(p.text_muted)));
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = env::args().collect();
    if run_cli(&args) { return Ok(()); }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 360.0]).with_resizable(false).with_title("OneCord Installer"),
        ..Default::default()
    };
    eframe::run_native("OneCord Installer", options, Box::new(|cc| Ok(Box::new(InstallerApp::new(cc)))))
}
