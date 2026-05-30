pub mod data;
pub mod eqsvg;

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppState;
use data::TOPICS;

pub struct EquationsPlugin;

impl Plugin for EquationsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EquationsUiState>()
            .init_resource::<eqsvg::EqTextures>()
            .add_systems(
                EguiPrimaryContextPass,
                equations_ui.run_if(in_state(AppState::EquationsReference)),
            );
    }
}

#[derive(Resource, Default)]
pub struct EquationsUiState {
    pub search: String,
    pub active_topic: Option<&'static str>,
    pub expanded_card: Option<(usize, usize, usize)>,
}

fn topic_color(id: &str) -> egui::Color32 {
    match id {
        "kinematics"   => egui::Color32::from_rgb(79,  156, 249),
        "force"        => egui::Color32::from_rgb(249, 123, 79),
        "energy"       => egui::Color32::from_rgb(72,  199, 142),
        "momentum"     => egui::Color32::from_rgb(255, 204, 77),
        "rotation"     => egui::Color32::from_rgb(171, 89,  236),
        "oscillations" => egui::Color32::from_rgb(239, 96,  152),
        "gravity"      => egui::Color32::from_rgb(96,  196, 222),
        "em_fields"    => egui::Color32::from_rgb(255, 166, 77),
        "circuits"     => egui::Color32::from_rgb(100, 200, 200),
        "magnetism"    => egui::Color32::from_rgb(149, 175, 255),
        "induction"    => egui::Color32::from_rgb(230, 120, 120),
        _              => egui::Color32::from_rgb(150, 150, 180),
    }
}

pub fn equations_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<EquationsUiState>,
    mut tex_cache: ResMut<eqsvg::EqTextures>,
    mut next_app_state: ResMut<NextState<AppState>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;

    // Pre-rasterize every equation that has a pre-rendered SVG (cached after the
    // first frame). Done up front so the render closures below only read the
    // cache, avoiding a mutable borrow inside egui's nested UI closures.
    for topic in TOPICS {
        for group in topic.groups {
            for eq in group.equations {
                eqsvg::texture(ctx, &mut tex_cache, eq.latex);
            }
        }
    }
    let tex_cache = &*tex_cache;

    // Keyboard shortcuts — [S] focuses the search box, [X] clears it. Guarded so
    // they don't fire while the user is already typing in the search field.
    let focus_search = !ctx.wants_keyboard_input() && crate::shortcuts::typed(ctx, "s");
    let clear_search = !ctx.wants_keyboard_input() && crate::shortcuts::typed(ctx, "x");

    let mut style = (*ctx.style()).clone();
    style.visuals.window_fill         = egui::Color32::from_rgb(13,  13,  20);
    style.visuals.panel_fill          = egui::Color32::from_rgb(13,  13,  20);
    style.visuals.faint_bg_color      = egui::Color32::from_rgb(20,  20,  32);
    style.visuals.override_text_color = Some(egui::Color32::from_rgb(230, 228, 255));
    style.spacing.item_spacing        = egui::vec2(8.0, 6.0);
    style.spacing.button_padding      = egui::vec2(10.0, 5.0);
    ctx.set_style(style);

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("<- Menu").clicked() {
                next_app_state.set(AppState::MainMenu);
            }
            ui.add_space(12.0);
            ui.heading(
                egui::RichText::new("AP Physics C -- Equation Reference")
                    .size(20.0)
                    .color(egui::Color32::from_rgb(200, 190, 255)),
            );
        });
        ui.add_space(8.0);

        // Search bar
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("[S]").size(13.0).color(egui::Color32::from_rgb(130, 120, 200)));
            let resp = ui.add(
                egui::TextEdit::singleline(&mut state.search)
                    .hint_text("Search equations, descriptions, variables...")
                    .desired_width(f32::INFINITY),
            );
            if focus_search { resp.request_focus(); }
            let clear_clicked = !state.search.is_empty() && ui.small_button("[X]").clicked();
            if clear_search || clear_clicked {
                state.search.clear();
            }
        });
        ui.add_space(8.0);

        // Topic tabs
        egui::ScrollArea::horizontal()
            .id_salt("topic_tabs")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let all_selected = state.active_topic.is_none();
                    let all_btn = egui::Button::new(egui::RichText::new("All Topics").size(13.0))
                        .fill(if all_selected {
                            egui::Color32::from_rgb(24, 95, 165)
                        } else {
                            egui::Color32::from_rgb(25, 25, 40)
                        });
                    if ui.add(all_btn).clicked() {
                        state.active_topic = None;
                    }
                    for topic in TOPICS {
                        let selected = state.active_topic == Some(topic.id);
                        let col = topic_color(topic.id);
                        let btn = egui::Button::new(egui::RichText::new(topic.label).size(13.0))
                            .fill(if selected { col.gamma_multiply(0.5) } else { egui::Color32::from_rgb(25, 25, 40) });
                        if ui.add(btn).clicked() {
                            state.active_topic = Some(topic.id);
                        }
                    }
                });
            });
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);

        let q = state.search.to_lowercase();
        let active_id = state.active_topic;
        let mut expanded = state.expanded_card;

        egui::ScrollArea::vertical()
            .id_salt("eq_scroll")
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                let mut any_shown = false;

                for (ti, topic) in TOPICS.iter().enumerate() {
                    if let Some(id) = active_id {
                        if topic.id != id { continue; }
                    }

                    let filtered_groups: Vec<(usize, &data::EqGroup)> = topic
                        .groups.iter().enumerate()
                        .filter(|(_, g)| g.equations.iter().any(|eq| {
                            q.is_empty()
                                || eq.formula.to_lowercase().contains(&q)
                                || eq.description.to_lowercase().contains(&q)
                                || eq.vars.to_lowercase().contains(&q)
                        }))
                        .map(|(gi, g)| (gi, g))
                        .collect();

                    if filtered_groups.is_empty() { continue; }
                    any_shown = true;

                    let col = topic_color(topic.id);

                    // Topic header row — label + optional "Simulate" button
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("* ").color(col).size(16.0));
                        ui.label(
                            egui::RichText::new(topic.label)
                                .size(16.0).strong()
                                .color(egui::Color32::from_rgb(220, 218, 255)),
                        );
                        ui.label(
                            egui::RichText::new(format!("-- {}", topic.description))
                                .size(13.0)
                                .color(egui::Color32::from_rgb(100, 95, 130)),
                        );
                    });
                    ui.add_space(6.0);

                    for (gi, group) in &filtered_groups {
                        ui.label(
                            egui::RichText::new(group.name)
                                .size(12.0)
                                .color(egui::Color32::from_rgb(110, 100, 150))
                                .italics(),
                        );
                        ui.add_space(2.0);

                        let available = ui.available_width();
                        let col_w = (available - 12.0) / 2.0;

                        let filtered_eqs: Vec<(usize, &data::Equation)> = group.equations.iter()
                            .enumerate()
                            .filter(|(_, eq)| {
                                q.is_empty()
                                    || eq.formula.to_lowercase().contains(&q)
                                    || eq.description.to_lowercase().contains(&q)
                                    || eq.vars.to_lowercase().contains(&q)
                            })
                            .collect();

                        let mut idx = 0;
                        while idx < filtered_eqs.len() {
                            ui.horizontal_top(|ui| {
                                for _ in 0..2 {
                                    if idx >= filtered_eqs.len() { break; }
                                    let (ei, eq) = filtered_eqs[idx];
                                    idx += 1;

                                    let card_key = (ti, *gi, ei);
                                    let is_open = expanded == Some(card_key);

                                    let card_bg = if is_open {
                                        egui::Color32::from_rgb(28, 25, 48)
                                    } else {
                                        egui::Color32::from_rgb(18, 16, 32)
                                    };

                                    let (rect, resp) = ui.allocate_exact_size(
                                        egui::vec2(col_w, if is_open { 138.0 } else { 96.0 }),
                                        egui::Sense::click(),
                                    );

                                    ui.painter().rect_filled(rect, 6.0, card_bg);
                                    ui.painter().rect_filled(
                                        egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 3.0)),
                                        egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 },
                                        col,
                                    );

                                    let inner = rect.shrink2(egui::vec2(10.0, 8.0));
                                    let mut child = ui.new_child(
                                        egui::UiBuilder::new()
                                            .max_rect(inner)
                                            .layout(egui::Layout::top_down(egui::Align::LEFT)),
                                    );

                                    child.add_space(3.0);
                                    // Pre-rendered LaTeX image if available, else plaintext.
                                    if let Some(tex) = tex_cache.get(eq.latex) {
                                        let mut disp = eqsvg::display_size(&tex);
                                        // Shrink to fit the card width if a long equation overflows.
                                        let avail = child.available_width();
                                        if avail > 1.0 && disp.x > avail {
                                            disp *= avail / disp.x;
                                        }
                                        child.add(egui::Image::from_texture(
                                            egui::load::SizedTexture::new(tex.id(), disp),
                                        ));
                                    } else {
                                        child.label(
                                            egui::RichText::new(eq.formula)
                                                .size(15.0).strong()
                                                .color(egui::Color32::from_rgb(240, 236, 255))
                                                .monospace(),
                                        );
                                    }
                                    child.add_space(4.0);
                                    child.label(
                                        egui::RichText::new(eq.description)
                                            .size(11.5)
                                            .color(egui::Color32::from_rgb(100, 95, 130)),
                                    );

                                    if is_open && !eq.vars.is_empty() {
                                        child.add_space(4.0);
                                        child.label(
                                            egui::RichText::new(eq.vars).size(11.0).color(col).italics(),
                                        );
                                    }

                                    if resp.hovered() {
                                        ui.ctx().output_mut(|o| { o.cursor_icon = egui::CursorIcon::PointingHand; });
                                    }
                                    if resp.clicked() {
                                        expanded = if is_open { None } else { Some(card_key) };
                                    }
                                }
                            });
                            ui.add_space(6.0);
                        }
                        ui.add_space(8.0);
                    }
                    ui.add_space(12.0);
                }

                if !any_shown {
                    ui.add_space(60.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(format!("No equations match \"{}\"", state.search))
                                .size(16.0).color(egui::Color32::from_rgb(100, 95, 130)),
                        );
                    });
                }
            });

        state.expanded_card = expanded;
    });

    Ok(())
}
