//! The Customize panel: how the app looks, its colours and its layout, each
//! on a tab of its own, changed live beside the page they change.

use egui::{Color32, Frame, Margin, Rect, Role, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::app::App;
use crate::customize::{self, BackdropKind, Customization, TextWeight};
use crate::model::Action;
use crate::settings::{PlayerBarVis, Settings, ThemeChoice};
use crate::theme::{self, Icon, Palette};

use super::widgets::{self, SliderEvent};

/// The room kept for the floating scroll bar beside the groups.
const SCROLL_ROOM: f32 = 10.0;
const GAP: f32 = 8.0;
/// The room under a box or a line of choices.
const BELOW: f32 = 10.0;
const STYLE_HEIGHT: f32 = 44.0;
const STYLE_NAME: f32 = 20.0;
/// Styles stand four to a row where their names have the room.
const FOUR_STYLES: f32 = 300.0;
const CARD_HEIGHT: f32 = 50.0;
const ROW: f32 = 28.0;
const FOOTER: f32 = 40.0;
/// A theme's dot, with the ring around the chosen one.
const DOT: f32 = 30.0;
const DOT_GAP: f32 = 3.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Look,
    Colours,
    Layout,
}

const TABS: [(Tab, &str); 3] = [
    (Tab::Look, "Look"),
    (Tab::Colours, "Colours"),
    (Tab::Layout, "Layout"),
];

fn tab_id() -> egui::Id {
    egui::Id::unique("customize-tab")
}

fn name_id() -> egui::Id {
    egui::Id::unique("customize-theme-name")
}

fn import_id() -> egui::Id {
    egui::Id::unique("customize-import")
}

fn reset_id() -> egui::Id {
    egui::Id::unique("customize-reset")
}

pub fn side_panel(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let fit = super::yielding_panel(
        ui,
        "customize-panel",
        theme::SIDE_PANEL_MIN_WIDTH..=560.0,
        app.settings.queue_width,
        ui.available_width() - super::topbar::least_width(ui.ctx()),
    );
    let glass = theme::Glass::of(ui.ctx());
    let response = egui::Panel::right("customize-panel")
        .resizable(true)
        .default_size(app.settings.queue_width)
        .size_range(fit.range.clone())
        .show_separator_line(false)
        .frame(
            glass.pane(
                Frame::new()
                    .fill(glass.panel_fill(palette.panel))
                    .inner_margin(Margin {
                        left: 14,
                        right: 4,
                        top: 12,
                        bottom: 0,
                    }),
                Margin {
                    left: 0,
                    ..Margin::same(theme::Glass::GAP)
                },
            ),
        )
        .show(ui, |ui| {
            let width = ui.available_width() - SCROLL_ROOM;
            let window_controls = super::window_controls_reservation(ui.ctx(), true, false, width);
            ui.add_space(window_controls.queue_top);
            if header(ui, &palette, width) {
                app.actions.push(Action::ToggleCustomizePanel);
            }
            ui.add_space(6.0);
            let mut tab = ui
                .data(|data| data.get_temp::<Tab>(tab_id()))
                .unwrap_or_default();
            if let Some(picked) = segments(
                ui,
                &palette,
                tab_id(),
                &TABS,
                tab,
                Role::Tab,
                vec2(width, 32.0),
            ) {
                tab = picked;
                ui.data_mut(|data| {
                    data.insert_temp(tab_id(), tab);
                    data.remove::<bool>(reset_id());
                });
            }
            ui.add_space(8.0);
            let custom = customized(&app.settings);
            // With the gap egui leaves above it, or the panel would end
            // lower than the ones beside it.
            let footer = if custom {
                FOOTER + ui.spacing().item_spacing.y
            } else {
                0.0
            };
            egui::ScrollArea::vertical()
                .id_salt(("customize-panel-scroll", tab as u8))
                .max_height((ui.available_height() - footer).max(0.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_max_width(width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    match tab {
                        Tab::Look => look(app, ui),
                        Tab::Colours => colours(app, ui),
                        Tab::Layout => layout(app, ui),
                    }
                });
            if custom {
                reset(app, ui, width);
            }
        });
    let width = response.response.rect.width();
    if (width - app.settings.queue_width).abs() > 1.0
        && super::panel_width_chosen(ui, "customize-panel", &fit)
    {
        app.settings.queue_width = width;
        app.actions.push(Action::SettingsChanged);
    }
}

/// The panel's name and its close button. `true` when that was clicked.
fn header(ui: &mut egui::Ui, palette: &Palette, width: f32) -> bool {
    let mut close = false;
    ui.scope(|ui| {
        ui.set_max_width(width);
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.add_space(2.0);
                theme::text(ui, "Customize", theme::bold(16.0), palette.text);
            },
            |ui| {
                close =
                    theme::icon_button(ui, Icon::X, 18.0, palette.secondary, palette.text, "Close")
                        .clicked();
            },
        );
    });
    close
}

// ---- building blocks ---------------------------------------------------------

/// Choices side by side on one track, the chosen one raised. The raised part
/// slides to the choice clicked.
pub(super) fn segments<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    palette: &Palette,
    id: egui::Id,
    options: &[(T, &str)],
    current: T,
    role: Role,
    size: Vec2,
) -> Option<T> {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let each = rect.width() / options.len().max(1) as f32;
    let round = theme::rounded(9.0).min(size.y / 2.0);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, round, palette.surface);
    if let Some(at) = options.iter().position(|(value, _)| *value == current) {
        let time = crate::motion::seconds(ui.ctx(), 0.16);
        let at = ui
            .ctx()
            .animate_value_with_time(id.with("place"), at as f32, time);
        let raised =
            Rect::from_min_size(rect.min + vec2(at * each, 0.0), vec2(each, rect.height()));
        let round = (round - 3.0).max(0.0);
        painter.rect_filled(raised.shrink(3.0), round, palette.surface_active);
    }
    let mut picked = None;
    for (index, (value, label)) in options.iter().enumerate() {
        let cell = Rect::from_min_size(
            rect.min + vec2(index as f32 * each, 0.0),
            vec2(each, rect.height()),
        );
        let chosen = *value == current;
        let response = ui.interact(cell, id.with(index), Sense::click());
        response.widget_info(|| egui::WidgetInfo::selected(role, ui.is_enabled(), chosen, *label));
        let color = if chosen || response.hovered() {
            palette.text
        } else {
            palette.secondary
        };
        let galley = widgets::one_line(&painter, label, theme::medium(13.0), color, each - 8.0);
        painter.galley(cell.center() - galley.size() / 2.0, galley, color);
        theme::focus_ring(ui, &response);
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
            && !chosen
        {
            picked = Some(*value);
        }
    }
    picked
}

/// A name with its few choices beside it, on a line of its own. The one picked.
fn choice<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    palette: &Palette,
    id: egui::Id,
    label: &str,
    options: &[(T, &str)],
    current: T,
) -> Option<T> {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let track = (rect.width() * 0.76).floor();
    let name = widgets::one_line(
        ui.painter(),
        label,
        theme::semibold(13.0),
        palette.text,
        rect.width() - track - 8.0,
    );
    let at = pos2(rect.left() + 2.0, rect.center().y - name.size().y / 2.0);
    ui.painter().galley(at, name, palette.text);
    let mut line = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(id)
            .max_rect(rect.with_min_x(rect.right() - track)),
    );
    let picked = segments(
        &mut line,
        palette,
        id,
        options,
        current,
        Role::RadioButton,
        vec2(track, ROW),
    );
    ui.add_space(BELOW);
    picked
}

/// What a box of rows is about, above it, with a quiet `note` at the end.
fn caption(ui: &mut egui::Ui, palette: &Palette, label: &str, note: &str) {
    egui::Sides::new().shrink_right().show(
        ui,
        |ui| {
            ui.add_space(2.0);
            theme::text(ui, label, theme::semibold(13.0), palette.text);
        },
        |ui| {
            ui.add_space(2.0);
            if !note.is_empty() {
                theme::text(ui, note, theme::regular(12.5), palette.secondary);
            }
        },
    );
    ui.add_space(4.0);
}

/// Rows that belong together, in one box.
fn group(ui: &mut egui::Ui, palette: &Palette, add: impl FnOnce(&mut Rows<'_>)) {
    Frame::new()
        .fill(palette.surface)
        .corner_radius(theme::corner(10))
        .inner_margin(Margin::symmetric(12, 3))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(&mut Rows {
                ui,
                palette: *palette,
                first: true,
            });
        });
    ui.add_space(BELOW);
}

/// The rows of a [`group`], with a line between each two.
struct Rows<'a> {
    ui: &'a mut egui::Ui,
    palette: Palette,
    first: bool,
}

impl Rows<'_> {
    /// Room for the next row.
    fn place(&mut self, height: f32) -> Rect {
        let width = self.ui.available_width();
        let (rect, _) = self
            .ui
            .allocate_exact_size(vec2(width, height), Sense::hover());
        if !std::mem::take(&mut self.first) {
            self.ui.painter().hline(
                rect.x_range(),
                rect.top(),
                Stroke::new(1.0, self.palette.outline.gamma_multiply(0.7)),
            );
        }
        rect
    }

    /// A name on the left and its control on the right.
    fn row(&mut self, icon: Option<Icon>, label: &str, control: impl FnOnce(&mut egui::Ui)) {
        let rect = self.place(ROW);
        let palette = self.palette;
        let mut row = self.ui.new_child(
            egui::UiBuilder::new()
                .id_salt(label)
                .max_rect(rect)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        control(&mut row);
        row.add_space(4.0);
        row.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            if let Some(icon) = icon {
                theme::icon(ui, icon, 16.0, palette.secondary);
                ui.add_space(2.0);
            }
            theme::text(ui, label, theme::regular(13.0), palette.text);
        });
    }

    /// A switch. `true` when it was flipped.
    fn switch(&mut self, icon: Option<Icon>, label: &str, on: &mut bool) -> bool {
        let palette = self.palette;
        let mut changed = false;
        self.row(icon, label, |ui| {
            changed = widgets::switch(ui, &palette, label, on).changed();
        });
        changed
    }

    /// A slider from 0 to `most` percent. `true` when it was moved.
    fn slider(&mut self, label: &str, value: &mut u16, most: u16, step: u16) -> bool {
        let palette = self.palette;
        let before = *value;
        self.row(None, label, |ui| {
            let width = (ui.available_width() * 0.42).clamp(80.0, 170.0);
            let (at, _) = ui.allocate_exact_size(vec2(38.0, ROW), Sense::hover());
            let id = ui.id().with(label);
            let share = f32::from(*value) / f32::from(most.max(1));
            if let SliderEvent::Dragging(to) | SliderEvent::Committed(to) =
                widgets::thin_slider(ui, &palette, id, label, share, width, None)
            {
                let steps = (to * f32::from(most) / f32::from(step)).round() as u16;
                *value = (steps * step).min(most);
            }
            ui.painter().text(
                at.right_center(),
                egui::Align2::RIGHT_CENTER,
                format!("{value}%"),
                theme::regular(12.5),
                palette.secondary,
            );
        });
        *value != before
    }

    fn percent(&mut self, label: &str, value: &mut u8) -> bool {
        let mut wide = u16::from(*value);
        let changed = self.slider(label, &mut wide, 100, 5);
        *value = wide.min(100) as u8;
        changed
    }

    /// A colour's name and its picker. `true` when it was changed.
    fn colour(&mut self, label: &str, color: &mut Color32) -> bool {
        let palette = self.palette;
        let mut changed = false;
        self.row(None, label, |ui| {
            ui.spacing_mut().interact_size = vec2(34.0, 20.0);
            let swatch = egui::color_picker::color_edit_button_srgba(
                ui,
                color,
                egui::color_picker::Alpha::Opaque,
            )
            .on_hover_text(label);
            // A swatch in the panel's own shade still shows where it is.
            ui.painter().rect_stroke(
                swatch.rect,
                theme::corner(6),
                Stroke::new(1.0, palette.dim),
                StrokeKind::Inside,
            );
            changed = swatch.changed();
        });
        changed
    }

    /// A row that shows or hides the ones after it. Whether they show.
    fn more(&mut self, label: &str) -> bool {
        let rect = self.place(ROW);
        let id = self.ui.id().with(label);
        let mut open = self
            .ui
            .data(|data| data.get_temp::<bool>(id))
            .unwrap_or(false);
        let response = self.ui.interact(rect, id, Sense::click());
        response
            .widget_info(|| egui::WidgetInfo::labeled(Role::Button, self.ui.is_enabled(), label));
        if response.clicked() {
            open = !open;
            self.ui.data_mut(|data| data.insert_temp(id, open));
        }
        let color = if response.hovered() {
            self.palette.text
        } else {
            self.palette.secondary
        };
        let painter = self.ui.painter();
        let galley = widgets::one_line(
            painter,
            label,
            theme::regular(13.0),
            color,
            rect.width() - 28.0,
        );
        painter.galley(
            pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
        let arrow = if open {
            Icon::ChevronUp
        } else {
            Icon::ChevronDown
        };
        let end =
            Rect::from_center_size(pos2(rect.right() - 8.0, rect.center().y), Vec2::splat(16.0));
        theme::paint_icon(self.ui, arrow, end, 16.0, color);
        theme::focus_ring(self.ui, &response);
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
        open
    }
}

// ---- the look ----------------------------------------------------------------

fn look(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    styles(app, ui);
    let choices = &mut app.settings.customize;
    let mut changed = false;
    if choices.backdrop != BackdropKind::Off {
        caption(ui, &palette, "Background", "");
        group(ui, &palette, |rows| {
            changed |= rows.percent("Strength", &mut choices.backdrop_show);
            if choices.backdrop.shows_the_cover() {
                changed |= rows.percent("Blur", &mut choices.backdrop_blur);
            }
            changed |= rows.switch(None, "Moves with the music", &mut choices.drift);
            changed |= rows.switch(None, "Pulses with the bass", &mut choices.beat);
        });
    }
    if let Some(text) = choice(
        ui,
        &palette,
        egui::Id::unique("customize-text"),
        "Text",
        &TextWeight::ALL.map(|text| (text, text.label())),
        choices.text,
    ) {
        choices.text = text;
        changed = true;
    }
    caption(ui, &palette, "Animations", "");
    group(ui, &palette, |rows| {
        changed |= rows.switch(None, "Pages slide in", &mut choices.page_motion);
        changed |= rows.switch(None, "Covers spring", &mut choices.cover_motion);
        changed |= rows.switch(None, "Buttons and menus spring", &mut choices.springs);
        changed |= rows.switch(None, "Spinning record in full screen", &mut choices.record);
    });
    if changed {
        app.actions.push(Action::SettingsChanged);
    }
}

/// The ready-made looks, each drawn in the playing song's colours.
fn styles(app: &mut App, ui: &mut egui::Ui) {
    let current = app.settings.customize.clone();
    let closest = current.closest_style();
    let mut picked = None;
    let room = ui.available_width();
    let columns = if room < FOUR_STYLES { 2 } else { 4 };
    let width = ((room - GAP * (columns - 1) as f32) / columns as f32).floor();
    for line in Customization::styles().chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (name, style) in line {
                let look = current.in_style(style);
                // One already chosen, clicked again, takes back its own
                // sliders and switches.
                if style_card(app, ui, name, &look, *name == closest, width) && look != current {
                    picked = Some(look);
                }
            }
        });
        ui.add_space(6.0);
    }
    ui.add_space(4.0);
    if let Some(look) = picked {
        app.settings.customize = look;
        app.actions.push(Action::SettingsChanged);
    }
}

fn style_card(
    app: &App,
    ui: &mut egui::Ui,
    name: &str,
    look: &Customization,
    chosen: bool,
    width: f32,
) -> bool {
    let base = app.theme_palette;
    let palette = app.palette;
    let (whole, response) =
        ui.allocate_exact_size(vec2(width, STYLE_HEIGHT + STYLE_NAME), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), chosen, name)
    });
    if ui.is_rect_visible(whole) {
        let rect = Rect::from_min_size(whole.min, vec2(width, STYLE_HEIGHT));
        let round = theme::rounded(8.0).min(18.0);
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        // Light painted on white would not be seen.
        let under = if look.backdrop == BackdropKind::Off || base.dark {
            base.window
        } else {
            Color32::from_gray(190)
        };
        painter.rect_filled(rect, round, under);
        super::backdrop::preview(app, &painter, rect, look.backdrop, round);
        // A small window: a sidebar, a page and a player bar.
        let gap = if look.floating { 4.0 } else { 0.0 };
        let corners = f32::from(look.corners) * 0.04;
        let solid = if look.backdrop == BackdropKind::Off {
            1.0
        } else {
            0.5
        };
        let inside = rect.shrink(gap);
        let bar = Rect::from_min_max(pos2(inside.left(), inside.bottom() - 9.0), inside.max);
        let side = Rect::from_min_max(
            inside.min,
            pos2(inside.left() + width * 0.22, bar.top() - gap),
        );
        // Panels that fill the window to its edge are as round as it is.
        let round_u8 = round.round() as u8;
        let (bar_round, side_round) = if look.floating {
            let all = egui::CornerRadius::same(corners.min(5.0).round() as u8);
            (all, all)
        } else {
            (
                egui::CornerRadius {
                    sw: round_u8,
                    se: round_u8,
                    ..egui::CornerRadius::ZERO
                },
                egui::CornerRadius {
                    nw: round_u8,
                    ..egui::CornerRadius::ZERO
                },
            )
        };
        let pane = if look.backdrop == BackdropKind::Off {
            base.surface_hover
        } else {
            base.panel.gamma_multiply(solid)
        };
        painter.rect_filled(bar, bar_round, pane);
        painter.rect_filled(side, side_round, pane);
        let art = Rect::from_min_size(
            pos2(side.right() + gap + 5.0, inside.top() + 6.0),
            Vec2::splat(16.0),
        );
        if look.record {
            painter.circle_filled(art.center(), 8.0, Color32::from_gray(14));
            painter.circle_filled(art.center(), 3.5, base.accent);
        } else {
            painter.rect_filled(art, (corners * 0.6).min(8.0), base.accent);
        }
        for (row, share) in [(2.0, 0.75), (9.0, 0.45)] {
            let left = art.right() + 5.0;
            let line = Rect::from_min_size(
                pos2(left, art.top() + row),
                vec2((rect.right() - 6.0 - left) * share, 3.5),
            );
            painter.rect_filled(line, 2.0, base.text.gamma_multiply(share));
        }
        let ring = palette.text;
        let stroke = if chosen {
            Stroke::new(2.0, ring)
        } else if response.hovered() {
            Stroke::new(1.0, ring)
        } else {
            Stroke::new(1.0, ring.gamma_multiply(0.18))
        };
        painter.rect_stroke(rect, round, stroke, StrokeKind::Inside);
        let (font, color) = if chosen {
            (theme::semibold(12.0), palette.text)
        } else {
            (theme::regular(12.0), palette.secondary)
        };
        // Four to a row, the first word says which one it is.
        let short = match name.split_once(' ') {
            Some((first, _)) if width < 100.0 => first,
            _ => name,
        };
        let galley = widgets::one_line(ui.painter(), short, font, color, width - 4.0);
        ui.painter()
            .galley(pos2(rect.left() + 2.0, rect.bottom() + 3.0), galley, color);
    }
    theme::focus_ring(ui, &response);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(name)
        .clicked()
}

// ---- the colours -------------------------------------------------------------

fn colours(app: &mut App, ui: &mut egui::Ui) {
    let saved = themes(app, ui);
    own_colours(app, ui);
    if !saved {
        save(app, ui);
    }
    import(app, ui);
}

/// The themes as dots in their own colours, under the chosen one's name.
/// Whether what shows is one of them, and not colours still to be saved.
fn themes(app: &mut App, ui: &mut egui::Ui) -> bool {
    let palette = app.palette;
    let own = app.settings.customize.colors;
    let selected = app.settings.custom_theme.clone();
    let mut themes = vec![
        (
            "Dark".to_owned(),
            Palette::dark(),
            selected.is_none() && app.settings.theme == ThemeChoice::Dark,
            Action::SetTheme(ThemeChoice::Dark),
        ),
        (
            "Light".to_owned(),
            Palette::light(),
            selected.is_none() && app.settings.theme == ThemeChoice::Light,
            Action::SetTheme(ThemeChoice::Light),
        ),
    ];
    for theme in app.custom_themes.picker_themes() {
        themes.push((
            fastframe_theme::display_name(&theme.filename).to_owned(),
            theme.palette,
            selected.as_deref() == Some(theme.filename.as_str()),
            Action::SetCustomTheme(theme.filename.clone()),
        ));
    }
    let chosen = match own {
        Some(own) => themes.iter().position(|(_, shown, _, _)| *shown == own),
        None => themes.iter().position(|(_, _, chosen, _)| *chosen),
    };
    let name = match chosen {
        Some(at) => themes[at].0.clone(),
        None if own.is_some() => "Your own colours".to_owned(),
        None => "Follows the system".to_owned(),
    };
    caption(ui, &palette, "Theme", &name);
    let mut picked = None;
    group(ui, &palette, |rows| {
        let ui = &mut *rows.ui;
        let width = ui.available_width();
        let columns = (((width + DOT_GAP) / (DOT + DOT_GAP)).floor() as usize).max(2);
        let gap = (width - DOT * columns as f32) / (columns - 1) as f32;
        ui.add_space(DOT_GAP);
        for (row, dots) in themes.chunks(columns).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (at, (name, shown, _, action)) in dots.iter().enumerate() {
                    let chosen = chosen == Some(row * columns + at);
                    if theme_dot(ui, &palette, shown, name, chosen) {
                        picked = Some(action.clone());
                    }
                }
            });
            ui.add_space(DOT_GAP);
        }
    });
    app.actions.extend(picked);
    own.is_none() || chosen.is_some()
}

fn theme_dot(
    ui: &mut egui::Ui,
    palette: &Palette,
    shown: &Palette,
    name: &str,
    chosen: bool,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(DOT), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), chosen, name)
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let center = rect.center();
        painter.circle(
            center,
            11.5,
            shown.window,
            Stroke::new(1.0, palette.dim.gamma_multiply(0.8)),
        );
        painter.circle_filled(center, 5.0, shown.accent);
        if chosen {
            painter.circle_stroke(center, 14.0, Stroke::new(2.0, palette.text));
        } else if response.hovered() {
            painter.circle_stroke(center, 14.0, Stroke::new(1.0, palette.secondary));
        }
    }
    theme::focus_ring(ui, &response);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(name)
        .clicked()
}

fn own_colours(app: &mut App, ui: &mut egui::Ui) {
    // The theme's own colours, not the glass a backdrop makes of them.
    let shown = app.theme_palette;
    let palette = app.palette;
    let mut edited = shown;
    let mut changed = false;
    let mut from_art = app.settings.accent_from_art;
    let mut art_changed = false;
    caption(ui, &palette, "Change the colours", "");
    group(ui, &palette, |rows| {
        art_changed = rows.switch(None, "Colour from album art", &mut from_art);
        for (label, color, set) in [
            (
                "Background",
                shown.window,
                customize::set_window as fn(&mut Palette, Color32),
            ),
            ("Sidebar and panels", shown.panel, |p, c| p.panel = c),
            ("Cards and fields", shown.surface, customize::set_surface),
            ("Text", shown.text, |p, c| p.text = c),
            ("Quiet text", shown.secondary, customize::set_secondary),
            ("Accent", shown.accent, customize::set_accent),
        ] {
            let mut color = color;
            if rows.colour(label, &mut color) {
                set(&mut edited, color);
                changed = true;
            }
        }
        if rows.more("More colours") {
            for (label, color) in [
                ("Accent, hovered", &mut edited.accent_hover),
                ("Text on accent", &mut edited.on_accent),
                ("Hovered row", &mut edited.surface_hover),
                ("Pressed row", &mut edited.surface_active),
                ("Lines", &mut edited.outline),
                ("Faint text", &mut edited.dim),
                ("Menus and dialogs", &mut edited.overlay),
                ("Warnings", &mut edited.warning),
                ("Errors", &mut edited.danger),
            ] {
                changed |= rows.colour(label, color);
            }
        }
    });
    if art_changed {
        app.settings.accent_from_art = from_art;
    }
    if changed {
        app.settings.customize.colors = Some(edited);
    }
    if changed || art_changed {
        app.actions.push(Action::SettingsChanged);
    }
}

/// Keeps the colours being tried out as a theme, or lets them go.
fn save(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let mut name: String = ui.data(|data| data.get_temp(name_id())).unwrap_or_default();
    caption(ui, &palette, "Keep these colours", "");
    let field = ui.add(
        egui::TextEdit::singleline(&mut name)
            .hint_text("Name your theme")
            .desired_width(f32::INFINITY),
    );
    if field.changed() {
        ui.data_mut(|data| data.insert_temp(name_id(), name.clone()));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let ready = customize::theme_filename(&name).is_some();
        ui.add_enabled_ui(ready, |ui| {
            if theme::soft_button(ui, &palette, Some(Icon::Check), "Save theme", true).clicked() {
                app.actions.push(Action::SaveCustomTheme(name.clone()));
            }
        });
        if theme::soft_button(ui, &palette, None, "Discard", false).clicked() {
            app.settings.customize.colors = None;
            app.actions.push(Action::SettingsChanged);
        }
    });
    ui.add_space(BELOW);
}

/// A theme drawn in its own colours, two to a row.
fn theme_card(ui: &mut egui::Ui, shown: &Palette, name: &str, chosen: bool, ring: Color32) -> bool {
    let width = ((ui.available_width() - GAP) / 2.0).floor();
    let (rect, response) = ui.allocate_exact_size(vec2(width, CARD_HEIGHT), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), chosen, name)
    });
    if ui.is_rect_visible(rect) {
        let corner = theme::corner(theme::RADIUS);
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, corner, shown.window);
        let mut swatch = rect.left_bottom() + vec2(16.0, -14.0);
        for color in [shown.accent, shown.surface_active, shown.secondary] {
            painter.circle_filled(swatch, 5.0, color);
            swatch.x += 15.0;
        }
        let galley = widgets::one_line(
            &painter,
            name,
            theme::medium(12.5),
            shown.text,
            width - 20.0,
        );
        painter.galley(rect.min + vec2(10.0, 8.0), galley, shown.text);
        let stroke = if chosen {
            Stroke::new(2.0, ring)
        } else if response.hovered() {
            Stroke::new(1.0, ring)
        } else {
            Stroke::new(1.0, shown.outline)
        };
        painter.rect_stroke(rect, corner, stroke, StrokeKind::Inside);
    }
    theme::focus_ring(ui, &response);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn import(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    group(ui, &palette, |rows| {
        if !rows.more("Import a Spicetify theme") {
            return;
        }
        let ui = &mut *rows.ui;
        ui.spacing_mut().item_spacing.y = 8.0;
        let mut text: String = ui
            .data(|data| data.get_temp(import_id()))
            .unwrap_or_default();
        theme::text(
            ui,
            "Paste the theme's color.ini here.",
            theme::regular(12.5),
            palette.secondary,
        );
        let field = egui::ScrollArea::vertical()
            .id_salt("customize-import-scroll")
            .max_height(110.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut text)
                        .hint_text("[Base]\ntext = ffffff\nmain = 121212")
                        .desired_rows(4)
                        .desired_width(f32::INFINITY),
                )
            })
            .inner;
        if field.changed() {
            ui.data_mut(|data| data.insert_temp(import_id(), text.clone()));
        }
        let schemes = customize::spicetify_schemes(&text);
        if schemes.is_empty() && !text.trim().is_empty() {
            theme::text(
                ui,
                "No colour scheme found in that text.",
                theme::regular(12.5),
                palette.danger,
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(GAP);
            for scheme in schemes {
                let chosen = app.settings.customize.colors == Some(scheme.palette);
                if theme_card(ui, &scheme.palette, &scheme.name, chosen, palette.text) {
                    app.settings.customize.colors = Some(scheme.palette);
                    app.actions.push(Action::SettingsChanged);
                    ui.data_mut(|data| data.insert_temp(name_id(), scheme.name.clone()));
                }
            }
        });
    });
}

// ---- the layout --------------------------------------------------------------

fn layout(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let settings = &mut app.settings;
    let mut changed = false;
    caption(ui, &palette, "Shape", "");
    group(ui, &palette, |rows| {
        let choices = &mut settings.customize;
        changed |= rows.slider(
            "Rounded corners",
            &mut choices.corners,
            customize::MAX_CORNERS,
            25,
        );
        changed |= rows.switch(None, "Floating panels", &mut choices.floating);
        changed |= rows.switch(None, "Compact sidebar", &mut settings.sidebar_compact);
        changed |= rows.switch(None, "Compact track list", &mut settings.tracklist_compact);
    });
    if let Some(mode) = choice(
        ui,
        &palette,
        egui::Id::unique("customize-visualizer"),
        "Visualizer",
        &[
            (PlayerBarVis::Off, "Off"),
            (PlayerBarVis::Spectrum, "Spectrum"),
            (PlayerBarVis::Waveform, "Waveform"),
        ],
        settings.player_bar_vis,
    ) {
        settings.player_bar_vis = mode;
        changed = true;
    }
    caption(ui, &palette, "Buttons to show", "");
    group(ui, &palette, |rows| {
        let choices = &mut settings.customize;
        for (icon, label, hidden) in [
            (Icon::ListVideo, "Queue", &mut choices.hide_queue),
            (Icon::Mic, "Lyrics", &mut choices.hide_lyrics),
            (
                Icon::CirclePlay,
                "Now playing",
                &mut choices.hide_now_playing,
            ),
            (
                Icon::SlidersVertical,
                "Equalizer",
                &mut choices.hide_equalizer,
            ),
            (
                Icon::Users,
                "Listening activity",
                &mut choices.hide_activity,
            ),
            (
                Icon::Expand,
                "Full screen lyrics",
                &mut choices.hide_full_screen,
            ),
            (Icon::Shrink, "Mini player", &mut choices.hide_mini_player),
        ] {
            let mut shown = !*hidden;
            if rows.switch(Some(icon), label, &mut shown) {
                *hidden = !shown;
                changed = true;
            }
        }
    });
    if changed {
        app.actions.push(Action::SettingsChanged);
    }
}

/// Whether anything on the tabs but the theme picked is not as it comes.
fn customized(settings: &Settings) -> bool {
    let plain = Settings::default();
    settings.customize != plain.customize
        || settings.accent_from_art != plain.accent_from_art
        || settings.sidebar_compact != plain.sidebar_compact
        || settings.tracklist_compact != plain.tracklist_compact
        || settings.player_bar_vis != plain.player_bar_vis
}

/// Brings back the plain look, once it is asked for twice.
fn reset(app: &mut App, ui: &mut egui::Ui, width: f32) {
    let palette = app.palette;
    let sure = ui
        .data(|data| data.get_temp::<bool>(reset_id()))
        .unwrap_or(false);
    let (rect, _) = ui.allocate_exact_size(vec2(width, FOOTER), Sense::hover());
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("customize-reset-row")
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let ui = &mut row;
    if !sure {
        if theme::soft_button(ui, &palette, Some(Icon::Refresh), "Reset everything", false)
            .on_hover_text("Puts all three tabs back to how they came. The theme you picked and your saved themes stay.")
            .clicked()
        {
            ui.data_mut(|data| data.insert_temp(reset_id(), true));
        }
        return;
    }
    if theme::soft_button(ui, &palette, None, "Yes, reset", true).clicked() {
        let plain = Settings::default();
        let settings = &mut app.settings;
        settings.customize = plain.customize;
        settings.accent_from_art = plain.accent_from_art;
        settings.sidebar_compact = plain.sidebar_compact;
        settings.tracklist_compact = plain.tracklist_compact;
        settings.player_bar_vis = plain.player_bar_vis;
        app.actions.push(Action::SettingsChanged);
        ui.data_mut(|data| data.remove::<bool>(reset_id()));
    }
    if theme::soft_button(ui, &palette, None, "Keep it", false).clicked() {
        ui.data_mut(|data| data.remove::<bool>(reset_id()));
    }
}
