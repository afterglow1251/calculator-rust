//! A small desktop calculator built with egui.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // no console window in release

use eframe::egui;
use egui::{Color32, Rounding, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "−",
            Op::Mul => "×",
            Op::Div => "÷",
        }
    }

    fn apply(self, a: f64, b: f64) -> Result<f64, String> {
        match self {
            Op::Add => Ok(a + b),
            Op::Sub => Ok(a - b),
            Op::Mul => Ok(a * b),
            Op::Div => {
                if b == 0.0 {
                    Err("Cannot divide by zero".to_string())
                } else {
                    Ok(a / b)
                }
            }
        }
    }
}

/// Format a float for the display: shortest round-trip, no trailing `.0`.
fn fmt(v: f64) -> String {
    if v == 0.0 {
        // Normalise -0.0 to 0.
        "0".to_owned()
    } else if v.is_finite() {
        format!("{v}")
    } else {
        "Error".to_owned()
    }
}

struct App {
    /// Text currently shown on the display.
    display: String,
    /// The left-hand operand captured when an operator was pressed.
    stored: Option<f64>,
    /// The operator awaiting its second operand.
    pending: Option<Op>,
    /// Whether the next digit starts a fresh number.
    fresh: bool,
    /// Whether the display is currently showing an error.
    error: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            display: "0".to_owned(),
            stored: None,
            pending: None,
            fresh: true,
            error: false,
        }
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        Self::default()
    }

    fn clear(&mut self) {
        *self = Self::default();
    }

    fn input_digit(&mut self, d: u8) {
        if self.error {
            self.clear();
        }
        if self.fresh {
            self.display = d.to_string();
            self.fresh = false;
        } else if self.display == "0" {
            self.display = d.to_string();
        } else {
            self.display.push((b'0' + d) as char);
        }
    }

    fn input_dot(&mut self) {
        if self.error {
            self.clear();
        }
        if self.fresh {
            self.display = "0.".to_owned();
            self.fresh = false;
        } else if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    fn current(&self) -> f64 {
        self.display.parse().unwrap_or(0.0)
    }

    fn toggle_sign(&mut self) {
        if self.error {
            return;
        }
        let v = -self.current();
        self.display = fmt(v);
    }

    fn percent(&mut self) {
        if self.error {
            return;
        }
        let v = self.current() / 100.0;
        self.display = fmt(v);
    }

    fn set_op(&mut self, op: Op) {
        if self.error {
            return;
        }
        // Chain: if there is already a pending op and the user typed a second
        // operand, evaluate it first so `1 + 2 + 3` works as expected.
        if let (Some(prev), Some(lhs)) = (self.pending, self.stored) {
            if !self.fresh {
                match prev.apply(lhs, self.current()) {
                    Ok(r) => {
                        self.display = fmt(r);
                        self.stored = Some(r);
                    }
                    Err(e) => return self.fail(e),
                }
            }
        } else {
            self.stored = Some(self.current());
        }
        self.pending = Some(op);
        self.fresh = true;
    }

    fn equals(&mut self) {
        if self.error {
            return;
        }
        if let (Some(op), Some(lhs)) = (self.pending, self.stored) {
            match op.apply(lhs, self.current()) {
                Ok(r) => self.display = fmt(r),
                Err(e) => return self.fail(e),
            }
        }
        self.pending = None;
        self.stored = None;
        self.fresh = true;
    }

    fn backspace(&mut self) {
        if self.error {
            return self.clear();
        }
        if self.fresh {
            return;
        }
        self.display.pop();
        if self.display.is_empty() || self.display == "-" {
            self.display = "0".to_owned();
            self.fresh = true;
        }
    }

    fn fail(&mut self, msg: String) {
        self.display = msg;
        self.error = true;
        self.pending = None;
        self.stored = None;
        self.fresh = true;
    }
}

// ---------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------

const BG: Color32 = Color32::from_rgb(28, 28, 30);
const DISPLAY_BG: Color32 = Color32::from_rgb(20, 20, 22);
const NUM: Color32 = Color32::from_rgb(58, 58, 62);
const NUM_HOVER: Color32 = Color32::from_rgb(74, 74, 80);
const FUNC: Color32 = Color32::from_rgb(96, 96, 102);
const FUNC_HOVER: Color32 = Color32::from_rgb(116, 116, 124);
const ACCENT: Color32 = Color32::from_rgb(255, 149, 0);
const ACCENT_HOVER: Color32 = Color32::from_rgb(255, 172, 51);

#[derive(Clone, Copy)]
enum Kind {
    Num,
    Func,
    Accent,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_keyboard(ctx);

        let frame = egui::Frame::none()
            .fill(BG)
            .inner_margin(egui::Margin::same(16.0));

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            let gap = 10.0;
            ui.spacing_mut().item_spacing = Vec2::splat(gap);

            // ----- Display ------------------------------------------------
            let disp_h = 96.0;
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), disp_h), egui::Sense::hover());
            ui.painter().rect_filled(rect, Rounding::same(16.0), DISPLAY_BG);

            let text_color = if self.error {
                Color32::from_rgb(255, 130, 130)
            } else {
                Color32::WHITE
            };
            let font = if self.error {
                egui::FontId::proportional(22.0)
            } else {
                egui::FontId::proportional(40.0)
            };
            // A single line showing the whole expression as it is typed.
            ui.painter().text(
                rect.right_center() - egui::vec2(18.0, 0.0),
                egui::Align2::RIGHT_CENTER,
                self.line(),
                font,
                text_color,
            );

            ui.add_space(4.0);

            // ----- Button grid --------------------------------------------
            // Derive cell size from BOTH the remaining width and height so all
            // five rows always fit inside the window (no clipped bottom row).
            let cols = 4.0;
            let rows_n = 5.0;
            let cell_w = ((ui.available_width() - gap * (cols - 1.0)) / cols).floor();
            let cell_h = ((ui.available_height() - gap * (rows_n - 1.0)) / rows_n).floor();
            let size = Vec2::new(cell_w, cell_h.max(1.0));
            let wide = Vec2::new(cell_w * 2.0 + gap, size.y);

            let sign_label = "±";
            let rows: [&[(&str, Kind)]; 5] = [
                &[("C", Kind::Func), (sign_label, Kind::Func), ("%", Kind::Func), ("÷", Kind::Accent)],
                &[("7", Kind::Num), ("8", Kind::Num), ("9", Kind::Num), ("×", Kind::Accent)],
                &[("4", Kind::Num), ("5", Kind::Num), ("6", Kind::Num), ("−", Kind::Accent)],
                &[("1", Kind::Num), ("2", Kind::Num), ("3", Kind::Num), ("+", Kind::Accent)],
                &[("0", Kind::Num), (".", Kind::Num), ("=", Kind::Accent)],
            ];

            for row in rows {
                ui.horizontal(|ui| {
                    for &(label, kind) in row {
                        let btn_size = if label == "0" { wide } else { size };
                        let active = self.op_for_label(label) == self.pending && self.pending.is_some();
                        if self.key_button(ui, label, kind, btn_size, active) {
                            self.on_press(label);
                        }
                    }
                });
            }
        });
    }
}

impl App {
    /// The single-line string shown on the display: the whole expression as
    /// it is being typed (`7 ×`, `7 × 8`), the plain number, or an error.
    fn line(&self) -> String {
        if self.error {
            return self.display.clone();
        }
        match (self.stored, self.pending) {
            (Some(lhs), Some(op)) if self.fresh => format!("{} {}", fmt(lhs), op.symbol()),
            (Some(lhs), Some(op)) => format!("{} {} {}", fmt(lhs), op.symbol(), self.display),
            _ => self.display.clone(),
        }
    }

    /// Map an operator button label back to its `Op`, if any.
    fn op_for_label(&self, label: &str) -> Option<Op> {
        match label {
            "+" => Some(Op::Add),
            "−" => Some(Op::Sub),
            "×" => Some(Op::Mul),
            "÷" => Some(Op::Div),
            _ => None,
        }
    }

    fn on_press(&mut self, label: &str) {
        match label {
            "C" => self.clear(),
            "±" => self.toggle_sign(),
            "%" => self.percent(),
            "." => self.input_dot(),
            "=" => self.equals(),
            "+" => self.set_op(Op::Add),
            "−" => self.set_op(Op::Sub),
            "×" => self.set_op(Op::Mul),
            "÷" => self.set_op(Op::Div),
            d => {
                if let Ok(n) = d.parse::<u8>() {
                    self.input_digit(n);
                }
            }
        }
    }

    fn key_button(&self, ui: &mut egui::Ui, label: &str, kind: Kind, size: Vec2, active: bool) -> bool {
        let (fill, hover, text) = match kind {
            Kind::Num => (NUM, NUM_HOVER, Color32::WHITE),
            Kind::Func => (FUNC, FUNC_HOVER, Color32::WHITE),
            // An active operator inverts (white fill / orange text) like a real calculator.
            Kind::Accent if active => (Color32::WHITE, Color32::from_gray(235), ACCENT),
            Kind::Accent => (ACCENT, ACCENT_HOVER, Color32::WHITE),
        };

        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        let bg = if resp.is_pointer_button_down_on() {
            hover
        } else if resp.hovered() {
            hover
        } else {
            fill
        };
        ui.painter().rect_filled(rect, Rounding::same(14.0), bg);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(26.0),
            text,
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.clicked()
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            match ev {
                egui::Event::Text(t) => {
                    for c in t.chars() {
                        match c {
                            '0'..='9' => self.input_digit(c as u8 - b'0'),
                            '.' | ',' => self.input_dot(),
                            '+' => self.set_op(Op::Add),
                            '-' => self.set_op(Op::Sub),
                            '*' => self.set_op(Op::Mul),
                            '/' => self.set_op(Op::Div),
                            '%' => self.percent(),
                            '=' => self.equals(),
                            _ => {}
                        }
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    ..
                } => match key {
                    egui::Key::Enter => self.equals(),
                    egui::Key::Backspace => self.backspace(),
                    egui::Key::Escape => self.clear(),
                    _ => {}
                },
                _ => {}
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([340.0, 480.0])
            .with_min_inner_size([300.0, 440.0])
            .with_title("Calculator"),
        ..Default::default()
    };

    eframe::run_native(
        "Calculator",
        native_options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
