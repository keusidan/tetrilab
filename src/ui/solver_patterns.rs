use eframe::egui::{self, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::app::TetriLab;
use crate::i18n::{Text, tr};
use crate::model::Cell;
#[derive(Default)]
struct PatternNode {
    operation: String,
    count: usize,
    terminal: bool,
    children: Vec<PatternNode>,
}

impl PatternNode {
    fn add_pattern(&mut self, pattern: &str) {
        self.count += 1;
        let mut node = self;
        for operation in pattern
            .split(';')
            .map(str::trim)
            .filter(|part| !part.is_empty())
        {
            let index = node
                .children
                .iter()
                .position(|child| child.operation == operation)
                .unwrap_or_else(|| {
                    node.children.push(PatternNode {
                        operation: operation.to_owned(),
                        ..Self::default()
                    });
                    node.children.len() - 1
                });
            node = &mut node.children[index];
            node.count += 1;
        }
        node.terminal = true;
    }
}

impl TetriLab {
    pub(super) fn solver_patterns_window(&mut self, ctx: &egui::Context) {
        if !self.solver_patterns_open {
            return;
        }

        let language = self.settings.language;
        let patterns = self.solver_result_patterns.clone();
        let builder = egui::ViewportBuilder::default()
            .with_title(tr(language, Text::SolverPatterns))
            .with_inner_size([760.0, 560.0])
            .with_min_inner_size([520.0, 360.0]);
        let close_requested = ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("tetrilab_solver_patterns"),
            builder,
            |viewport_ctx, _class| {
                let close = viewport_ctx.input(|input| input.viewport().close_requested());
                egui::CentralPanel::default().show(viewport_ctx, |ui| {
                    if patterns.is_empty() {
                        ui.label(tr(language, Text::NoSolverPatterns));
                        return;
                    }

                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "{}: {}",
                            tr(language, Text::Patterns),
                            patterns.len()
                        ));
                        if ui.button(tr(language, Text::CopyAllPatterns)).clicked() {
                            ui.ctx().copy_text(patterns.join("\n"));
                        }
                    });
                    ui.separator();

                    let mut root = PatternNode::default();
                    for pattern in &patterns {
                        root.add_pattern(pattern);
                    }
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut path = Vec::new();
                            draw_pattern_tree(ui, &root, &mut path, &patterns, self, language, 0);
                        });
                });
                close
            },
        );
        if close_requested {
            self.solver_patterns_open = false;
        }
    }

    pub(super) fn solver_pattern_view_window(&mut self, ctx: &egui::Context) {
        if !self.solver_pattern_view_open {
            return;
        }

        let Some(index) = self.solver_pattern_view_index else {
            self.solver_pattern_view_open = false;
            return;
        };
        let Some(pattern) = self.solver_result_patterns.get(index).cloned() else {
            self.solver_pattern_view_open = false;
            return;
        };

        let language = self.settings.language;
        let operations = pattern
            .split(';')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        let states = self.solver_pattern_states(&pattern);
        self.solver_pattern_view_step = self
            .solver_pattern_view_step
            .min(states.len().saturating_sub(1));

        let builder = egui::ViewportBuilder::default()
            .with_title(tr(language, Text::PatternViewer))
            .with_inner_size([430.0, 720.0])
            .with_min_inner_size([360.0, 520.0]);
        let close_requested = ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("tetrilab_solver_pattern_view"),
            builder,
            |viewport_ctx, _class| {
                let close = viewport_ctx.input(|input| input.viewport().close_requested());
                egui::CentralPanel::default().show(viewport_ctx, |ui| {
                    ui.label(format!(
                        "{} {} / {}",
                        tr(language, Text::Patterns),
                        index + 1,
                        self.solver_result_patterns.len()
                    ));
                    ui.monospace(&pattern);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                self.solver_pattern_view_step > 0,
                                egui::Button::new(tr(language, Text::Previous)),
                            )
                            .clicked()
                        {
                            self.solver_pattern_view_step -= 1;
                        }
                        ui.label(format!(
                            "{} {} / {}",
                            tr(language, Text::Step),
                            self.solver_pattern_view_step,
                            operations.len()
                        ));
                        if ui
                            .add_enabled(
                                self.solver_pattern_view_step < operations.len(),
                                egui::Button::new(tr(language, Text::NextStep)),
                            )
                            .clicked()
                        {
                            self.solver_pattern_view_step += 1;
                        }
                    });
                    if let Some(operation) = self
                        .solver_pattern_view_step
                        .checked_sub(1)
                        .and_then(|step| operations.get(step))
                    {
                        ui.label(operation_label(operation));
                        ui.monospace(*operation);
                    } else {
                        ui.label(tr(language, Text::InitialBoard));
                    }
                    ui.separator();
                    draw_pattern_board(ui, self, &states[self.solver_pattern_view_step]);
                });
                close
            },
        );
        if close_requested {
            self.solver_pattern_view_open = false;
        }
    }
}

fn draw_pattern_tree(
    ui: &mut Ui,
    node: &PatternNode,
    path: &mut Vec<String>,
    patterns: &[String],
    app: &mut TetriLab,
    language: crate::model::Language,
    depth: usize,
) {
    for child in &node.children {
        path.push(child.operation.clone());
        let label = format!("{} ({})", operation_label(&child.operation), child.count);
        ui.push_id(path.join(";"), |ui| {
            egui::CollapsingHeader::new(label)
                .default_open(depth == 0)
                .show(ui, |ui| {
                    if child.terminal {
                        let pattern = path.join(";");
                        ui.horizontal(|ui| {
                            ui.label(tr(language, Text::Complete));
                            if ui.small_button(tr(language, Text::CopyPattern)).clicked() {
                                ui.ctx().copy_text(pattern.clone());
                            }
                            if ui.small_button(tr(language, Text::ViewGui)).clicked() {
                                app.solver_pattern_view_index =
                                    patterns.iter().position(|candidate| candidate == &pattern);
                                app.solver_pattern_view_step = 0;
                                app.solver_pattern_view_open = true;
                            }
                        });
                    }
                    draw_pattern_tree(ui, child, path, patterns, app, language, depth + 1);
                });
        });
        path.pop();
    }
}

fn operation_label(operation: &str) -> String {
    let mut fields = operation.split(',');
    let piece = fields.next().unwrap_or("?");
    let rotation = match fields.next().unwrap_or("?") {
        "0" => "Spawn",
        "R" => "Right",
        "L" => "Left",
        "2" => "Reverse",
        value => value,
    };
    let x = fields.next().unwrap_or("?");
    let y = fields.next().unwrap_or("?");
    format!("{piece} {rotation}  x={x}, y={y}")
}

fn draw_pattern_board(ui: &mut Ui, app: &TetriLab, board: &[Cell]) {
    let cell = (ui.available_width() / app.width as f32).clamp(14.0, 28.0);
    let size = vec2(app.width as f32 * cell, app.height as f32 * cell);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::from_rgb(18, 20, 24));
    for y in 0..app.height {
        for x in 0..app.width {
            let cell_rect = Rect::from_min_size(
                pos2(rect.left() + x as f32 * cell, rect.top() + y as f32 * cell),
                vec2(cell, cell),
            );
            painter.rect_stroke(cell_rect, 0.0, Stroke::new(1.0_f32, Color32::from_gray(42)));
            let value = board[y * app.width + x];
            if value != Cell::Empty {
                app.draw_cell_mino(&painter, cell_rect.shrink(1.5), value, false);
            }
        }
    }
}
