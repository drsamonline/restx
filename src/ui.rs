use crate::core::client::{execute_request, HttpResponse};
use crate::core::curl::parse_curl;
use eframe::egui;
use std::sync::mpsc::{self, Receiver};
use std::thread;

const ACCENT_INDIGO: egui::Color32 = egui::Color32::from_rgb(0, 120, 212);
const ACCENT_CYAN: egui::Color32 = egui::Color32::from_rgb(0, 183, 195);
const EMERALD: egui::Color32 = egui::Color32::from_rgb(16, 185, 129);
const AMBER: egui::Color32 = egui::Color32::from_rgb(255, 185, 0);
const ROSE: egui::Color32 = egui::Color32::from_rgb(232, 17, 35);

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReqTab {
    Headers,
    Body,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RespTab {
    Body,
    Waterfall,
    Headers,
}

pub struct RestxApp {
    dark_mode: bool,
    visuals_applied: Option<bool>,
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: String,
    req_tab: ReqTab,
    resp_tab: RespTab,
    loading: bool,
    response: Option<HttpResponse>,
    rx: Option<Receiver<Result<HttpResponse, String>>>,
    status_msg: String,
    status_err: bool,
}

impl RestxApp {
    pub fn new() -> Self {
        Self {
            dark_mode: true,
            visuals_applied: None,
            method: "GET".to_string(),
            url: "https://httpbin.org/get".to_string(),
            headers: vec![("Accept".to_string(), "application/json".to_string())],
            body: String::new(),
            req_tab: ReqTab::Headers,
            resp_tab: RespTab::Body,
            loading: false,
            response: None,
            rx: None,
            status_msg: "Ready â€” enter URL or Import cURL".to_string(),
            status_err: false,
        }
    }

    fn send(&mut self, ctx: &egui::Context) {
        let method = self.method.clone();
        let url = self.url.clone();
        let headers = self.headers.clone();
        let body = self.body.clone();
        let (tx, rx) = mpsc::channel();
        let ctx_clone = ctx.clone();
        self.rx = Some(rx);
        self.loading = true;
        self.status_msg = format!("Sending {method} {url}...");
        self.status_err = false;
        thread::spawn(move || {
            let res = execute_request(&method, &url, &headers, &body);
            let _ = tx.send(res);
            ctx_clone.request_repaint();
        });
    }

    fn import_curl_from_clipboard(&mut self) {
        match arboard::Clipboard::new().and_then(|mut cb| cb.get_text()) {
            Ok(txt) => match parse_curl(&txt) {
                Ok(parsed) => {
                    self.method = parsed.method;
                    self.url = parsed.url;
                    self.headers = if parsed.headers.is_empty() {
                        vec![("Accept".to_string(), "application/json".to_string())]
                    } else {
                        parsed.headers
                    };
                    self.body = parsed.body;
                    self.status_msg = "Imported cURL command from clipboard.".to_string();
                    self.status_err = false;
                }
                Err(e) => {
                    self.status_msg = e;
                    self.status_err = true;
                }
            },
            Err(e) => {
                self.status_msg = format!("Clipboard read failed: {e}");
                self.status_err = true;
            }
        }
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.visuals_applied == Some(self.dark_mode) {
            return;
        }
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let sq = egui::Rounding::same(2.0);
        visuals.window_rounding = sq;
        visuals.widgets.noninteractive.rounding = sq;
        visuals.widgets.inactive.rounding = sq;
        visuals.widgets.hovered.rounding = sq;
        visuals.widgets.active.rounding = sq;
        visuals.widgets.open.rounding = sq;
        if self.dark_mode {
            visuals.panel_fill = egui::Color32::from_rgb(13, 17, 23);
            visuals.extreme_bg_color = egui::Color32::from_rgb(8, 11, 16);
            visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(22, 27, 34);
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(48, 54, 61));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 41, 55);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 65, 81));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 120, 212);
            visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 189, 248));
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 90, 158);
            visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        } else {
            visuals.panel_fill = egui::Color32::from_rgb(243, 243, 243);
            visuals.extreme_bg_color = egui::Color32::WHITE;
            visuals.widgets.noninteractive.bg_fill = egui::Color32::WHITE;
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219));
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(229, 231, 235);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219));
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 120, 212);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
            visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        }
        ctx.set_visuals(visuals);
        let mut style = (*ctx.style()).clone();
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.window_margin = egui::Margin::same(12.0);
        style.spacing.indent = 16.0;
        ctx.set_style(style);
        self.visuals_applied = Some(self.dark_mode);
    }
}

impl eframe::App for RestxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);

        if let Some(rx) = &self.rx {
            if let Ok(res) = rx.try_recv() {
                self.loading = false;
                match res {
                    Ok(resp) => {
                        self.status_msg = format!(
                            "{} {} ({:.1} ms)",
                            resp.status, resp.status_text, resp.timing.total_ms
                        );
                        self.status_err = resp.status >= 400;
                        self.response = Some(resp);
                    }
                    Err(e) => {
                        self.status_msg = e;
                        self.status_err = true;
                    }
                }
                self.rx = None;
            }
        }

        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter)) {
            self.send(ctx);
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("RESTX").strong().color(ACCENT_CYAN));
                ui.separator();
                egui::ComboBox::from_id_salt("method_combo")
                    .selected_text(&self.method)
                    .width(85.0)
                    .show_ui(ui, |ui| {
                        for m in ["GET", "POST", "PUT", "DELETE", "PATCH"] {
                            ui.selectable_value(&mut self.method, m.to_string(), m);
                        }
                    });
                ui.add(egui::TextEdit::singleline(&mut self.url).desired_width(420.0));
                if ui.add(egui::Button::new("Send (Ctrl+Enter)").fill(ACCENT_INDIGO)).clicked() {
                    self.send(ctx);
                }
                if ui.button("Import cURL").clicked() {
                    self.import_curl_from_clipboard();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(if self.dark_mode { "Light" } else { "Dark" }).clicked() {
                        self.dark_mode = !self.dark_mode;
                    }
                });
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if self.loading {
                    ui.spinner();
                    ui.colored_label(AMBER, &self.status_msg);
                } else {
                    let c = if self.status_err { ROSE } else { EMERALD };
                    ui.colored_label(c, &self.status_msg);
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(2, |cols| {
                // Left: Request Headers / Body
                egui::Frame::group(cols[0].style())
                    .inner_margin(egui::Margin::same(10.0))
                    .show(&mut cols[0], |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.req_tab, ReqTab::Headers, "Headers");
                            ui.selectable_value(&mut self.req_tab, ReqTab::Body, "JSON Body");
                        });
                        ui.separator();
                        match self.req_tab {
                            ReqTab::Headers => {
                                let mut del: Option<usize> = None;
                                for (i, (k, v)) in self.headers.iter_mut().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.add(egui::TextEdit::singleline(k).hint_text("Header").desired_width(140.0));
                                        ui.add(egui::TextEdit::singleline(v).hint_text("Value"));
                                        if ui.small_button("X").clicked() {
                                            del = Some(i);
                                        }
                                    });
                                }
                                if let Some(i) = del {
                                    self.headers.remove(i);
                                }
                                if ui.small_button("+ Add Header").clicked() {
                                    self.headers.push((String::new(), String::new()));
                                }
                            }
                            ReqTab::Body => {
                                ui.add(
                                    egui::TextEdit::multiline(&mut self.body)
                                        .code_editor()
                                        .desired_rows(18)
                                        .desired_width(f32::INFINITY),
                                );
                            }
                        }
                    });

                // Right: Response & Waterfall
                egui::Frame::group(cols[1].style())
                    .inner_margin(egui::Margin::same(10.0))
                    .show(&mut cols[1], |ui| {
                        let Some(resp) = &self.response else {
                            ui.label("Send a request to inspect response & latency waterfall.");
                            return;
                        };
                        let status_color = if resp.status < 300 {
                            EMERALD
                        } else if resp.status < 400 {
                            AMBER
                        } else {
                            ROSE
                        };
                        ui.horizontal(|ui| {
                            ui.colored_label(
                                status_color,
                                egui::RichText::new(format!("{} {}", resp.status, resp.status_text)).strong(),
                            );
                            ui.separator();
                            ui.selectable_value(&mut self.resp_tab, RespTab::Body, "Body");
                            ui.selectable_value(&mut self.resp_tab, RespTab::Waterfall, "Timing Waterfall");
                            ui.selectable_value(&mut self.resp_tab, RespTab::Headers, "Headers");
                            if ui.small_button("Copy Body").clicked() {
                                let body_copy = resp.pretty_body.clone();
                                thread::spawn(move || {
                                    if let Ok(mut cb) = arboard::Clipboard::new() {
                                        let _ = cb.set_text(body_copy);
                                    }
                                });
                            }
                        });
                        ui.separator();
                        match self.resp_tab {
                            RespTab::Body => {
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    ui.monospace(&resp.pretty_body);
                                });
                            }
                            RespTab::Waterfall => {
                                let max_ms = resp.timing.total_ms.max(1.0);
                                for (lbl, ms, col) in [
                                    ("DNS Lookup", resp.timing.dns_ms, ACCENT_CYAN),
                                    ("TCP Connect", resp.timing.tcp_ms, ACCENT_INDIGO),
                                    ("TLS Handshake", resp.timing.tls_ms, AMBER),
                                    ("TTFB", resp.timing.ttfb_ms, EMERALD),
                                    ("Transfer", resp.timing.transfer_ms, ROSE),
                                ] {
                                    ui.horizontal(|ui| {
                                        ui.add_sized([110.0, 20.0], egui::Label::new(lbl));
                                        let frac = (ms / max_ms) as f32;
                                        ui.add(egui::ProgressBar::new(frac).fill(col).text(format!("{ms:.1} ms")));
                                    });
                                }
                                ui.add_space(8.0);
                                ui.strong(format!("Total: {:.1} ms", resp.timing.total_ms));
                            }
                            RespTab::Headers => {
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    for (k, v) in &resp.headers {
                                        ui.horizontal(|ui| {
                                            ui.strong(format!("{k}:"));
                                            ui.label(v);
                                        });
                                    }
                                });
                            }
                        }
                    });
            });
        });
    }
}

pub fn run_gui() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RESTX â€” API Client & Latency Profiler")
            .with_inner_size([1120.0, 680.0])
            .with_min_inner_size([860.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "RESTX",
        options,
        Box::new(|_cc| Ok(Box::new(RestxApp::new()))),
    )
}
