//! The Equalizer panel: a round one with bass, mid and treble, and the ten
//! bands behind it.

use egui::{Align2, Color32, Frame, Margin, Mesh, Pos2, Rect, Sense, Stroke, Vec2, vec2};

use crate::app::App;
use crate::eq::{Sound, TONE_DB, TONES};
use crate::i18n::{gettext, pgettext};
use crate::model::Action;
use crate::theme::{self, Icon, Palette};

use super::{settings, widgets};

const ID: &str = "equalizer-panel";
/// Where each tone points, clockwise from the top.
const ANGLES: [f32; 3] = [
    -std::f32::consts::TAU / 3.0,
    0.0,
    std::f32::consts::TAU / 3.0,
];
/// How far out a tone's handle is with the tone all the way down and all the
/// way up, as parts of the disc's radius.
const REACH: [f32; 2] = [0.18, 0.68];
/// How far the shape goes past a handle, and how wide it is between them.
const PAST: f32 = 0.12;
const WAIST: f32 = 0.2;
/// How thin a lobe is.
const LOBE: f32 = 4.8;
/// The corners of what is drawn round.
const STEPS: usize = 180;
const LARGEST: f32 = 150.0;

pub fn side_panel(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let fit = super::yielding_panel(
        ui,
        ID,
        theme::SIDE_PANEL_MIN_WIDTH..=560.0,
        app.settings.queue_width,
        ui.available_width() - super::topbar::least_width(ui.ctx()),
    );
    let glass = theme::Glass::of(ui.ctx());
    let panel = egui::Panel::right(ID)
        .resizable(true)
        .default_size(app.settings.queue_width)
        .size_range(fit.range.clone())
        .show_separator_line(false)
        .frame(
            glass.pane(
                Frame::new()
                    .fill(glass.panel_fill(palette.panel))
                    .inner_margin(Margin::symmetric(12, 12)),
                Margin {
                    left: 0,
                    ..Margin::same(theme::Glass::GAP)
                },
            ),
        );
    let response = panel.show(ui, |ui| {
        // The panel sits where the Queue would, under the same controls.
        let window_controls =
            super::window_controls_reservation(ui.ctx(), true, false, ui.available_width());
        ui.add_space(window_controls.queue_top);
        heading(app, ui);
        ui.add_space(12.0);
        let id = ui.scope_id().with("advanced");
        let mut advanced = ui.data(|data| data.get_temp::<bool>(id).unwrap_or_default());
        if let Some(picked) = super::customize::segments(
            ui,
            &palette,
            ui.scope_id().with("tabs"),
            &[(false, "Simple"), (true, "Advanced")],
            advanced,
            egui::Role::Tab,
            vec2(ui.available_width(), 32.0),
        ) {
            advanced = picked;
            ui.data_mut(|data| data.insert_temp(id, advanced));
        }
        ui.add_space(12.0);
        // The whole of the simple one is in sight where the window lets it.
        let room = ui.available_height();
        egui::ScrollArea::vertical()
            .id_salt(("equalizer-panel-scroll", advanced))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if advanced {
                    bands(app, ui);
                } else {
                    simple(app, ui, room);
                }
                elsewhere(app, ui);
            });
    });
    // It shares the Queue panel's width, as Listening activity does.
    let width = response.response.rect.width();
    if (width - app.settings.queue_width).abs() > 1.0 && super::panel_width_chosen(ui, ID, &fit) {
        app.settings.queue_width = width;
        app.actions.push(Action::SettingsChanged);
    }
}

fn heading(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let title = gettext(app.locale, "Equalizer");
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| theme::text(ui, title.as_ref(), theme::bold(16.0), palette.text),
        |ui| {
            let close = gettext(app.locale, "Close");
            if theme::icon_button(ui, Icon::X, 16.0, palette.secondary, palette.text, &close)
                .clicked()
            {
                app.actions.push(Action::ToggleEqualizerPanel);
            }
            let mut on = app.settings.eq_on;
            if widgets::switch(ui, &palette, &title, &mut on).changed() {
                app.actions.push(Action::ToggleEq);
            }
        },
    );
}

/// Where the music comes from, when that is not this computer.
fn other_place(app: &App) -> Option<String> {
    let now = app.now_playing()?;
    (!now.local && !now.resuming && !app.targets_own_soloist()).then(|| {
        now.device_name
            .unwrap_or_else(|| "another device".to_owned())
    })
}

/// Says why nothing changes while the music comes from somewhere else.
fn elsewhere(app: &App, ui: &mut egui::Ui) {
    let Some(place) = other_place(app) else {
        return;
    };
    ui.add_space(12.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new(format!(
                "Playing on {place}. This equalizer only changes the sound of this computer."
            ))
            .font(theme::regular(12.5))
            .color(app.palette.secondary),
        )
        .wrap(),
    );
}

const PILL: f32 = 40.0;

fn simple(app: &mut App, ui: &mut egui::Ui, room: f32) {
    let sound = app.eq_sound();
    let below = 14.0
        + PILL * 3.0
        + 16.0
        + if other_place(app).is_some() {
            70.0
        } else {
            4.0
        };
    disc(app, ui, sound == Sound::Custom, room - below);
    ui.add_space(14.0);
    let gap = 8.0;
    let whole = ui.available_width();
    let half = ((whole - gap) / 2.0).floor();
    let [balanced, bass, treble, voice, custom] = Sound::ALL;
    ui.spacing_mut().item_spacing = Vec2::splat(gap);
    for row in [&[balanced, bass][..], &[treble, voice], &[custom]] {
        ui.horizontal(|ui| {
            let width = if row.len() == 1 { whole } else { half };
            for each in row {
                if pill(app, ui, *each, *each == sound, width) {
                    app.actions.push(Action::PickEqSound(*each));
                }
            }
        });
    }
}

/// One of the sounds to pick. Says whether it was pressed.
fn pill(app: &App, ui: &mut egui::Ui, sound: Sound, chosen: bool, width: f32) -> bool {
    let palette = app.palette;
    let (rect, response) = ui.allocate_exact_size(vec2(width, PILL), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::RadioButton,
            ui.is_enabled(),
            chosen,
            sound.label(),
        )
    });
    let lit = chosen && app.settings.eq_on;
    let (fill, color) = if lit {
        (palette.accent, palette.on_accent)
    } else if response.hovered() {
        (palette.surface_hover, palette.text)
    } else if chosen {
        (palette.surface_active, palette.text)
    } else {
        (palette.surface, palette.text)
    };
    let round = theme::rounded(PILL / 2.0).min(PILL / 2.0);
    ui.painter().rect_filled(rect, round, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        sound.label(),
        theme::semibold(13.5),
        color,
    );
    theme::focus_ring(ui, &response);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// The point `far` out from `center` at `angle`, clockwise from the top.
fn out(center: Pos2, angle: f32, far: f32) -> Pos2 {
    center + vec2(angle.sin(), -angle.cos()) * far
}

/// How far out a tone's handle is, as a part of the disc's radius.
fn reach(db: f32) -> f32 {
    egui::lerp(
        REACH[0]..=REACH[1],
        ((db + TONE_DB) / (2.0 * TONE_DB)).clamp(0.0, 1.0),
    )
}

/// The tone a point is nearest to, and what it sets it to.
fn at(offset: Vec2, radius: f32) -> (usize, f32) {
    let along = ANGLES.map(|angle| offset.dot(vec2(angle.sin(), -angle.cos())) / radius);
    let tone = (0..3)
        .max_by(|a, b| along[*a].total_cmp(&along[*b]))
        .unwrap_or_default();
    (tone, db_at(along[tone]))
}

fn db_at(along: f32) -> f32 {
    let db = egui::remap_clamp(along, REACH[0]..=REACH[1], -TONE_DB..=TONE_DB);
    // Flat is easy to come back to.
    if db.abs() < 0.4 {
        0.0
    } else {
        (db * 10.0).round() / 10.0
    }
}

/// How far out the shape's edge is at `angle`, with its lobes at `tips`.
fn edge(angle: f32, tips: [f32; 3]) -> f32 {
    let lobes: f32 = ANGLES
        .iter()
        .zip(tips)
        .map(|(lobe, tip)| {
            let near = (1.0 + (angle - lobe).cos()) / 2.0;
            (tip - WAIST) * near.powf(LOBE)
        })
        .sum();
    WAIST + lobes
}

/// Rings of colour about `center`: how far out each is at an angle, and its
/// colour there. The colours run into each other from ring to ring.
fn rings(center: Pos2, count: usize, ring: impl Fn(usize, f32) -> (f32, Color32)) -> Mesh {
    let mut mesh = Mesh::default();
    for step in 0..STEPS {
        let angle = step as f32 / STEPS as f32 * std::f32::consts::TAU;
        for at in 0..count {
            let (far, color) = ring(at, angle);
            mesh.colored_vertex(out(center, angle, far), color);
        }
    }
    let corner = |step: usize, at: usize| ((step % STEPS) * count + at) as u32;
    for step in 0..STEPS {
        for at in 1..count {
            let (a, b) = (corner(step, at - 1), corner(step + 1, at - 1));
            let (c, d) = (corner(step, at), corner(step + 1, at));
            mesh.add_triangle(a, c, b);
            mesh.add_triangle(b, c, d);
        }
    }
    mesh
}

/// The disc with the three tones. With `open` each has a handle to pull.
fn disc(app: &mut App, ui: &mut egui::Ui, open: bool, room: f32) {
    let palette = app.palette;
    let radius = (ui.available_width().min(room) / 2.0 - 6.0).clamp(90.0, LARGEST);
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), radius * 2.0 + 12.0),
        Sense::hover(),
    );
    let center = rect.center();
    let id = response.id.with("pull");
    let pull = ui.interact(
        Rect::from_center_size(center, Vec2::splat(radius * 2.0)),
        id,
        Sense::click_and_drag(),
    );
    let tones = crate::eq::tones(&app.settings.eq_bands_db);
    pull.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, ui.is_enabled(), "Tones");
        info.current_text_value = Some(
            TONES
                .iter()
                .zip(tones)
                .map(|(name, db)| format!("{name} {db:+.1} dB"))
                .collect::<Vec<_>>()
                .join(", "),
        );
        info
    });
    // A pull stays with the tone it began on.
    let mut held = ui.data(|data| data.get_temp::<usize>(id));
    let inside = |at: Pos2| (at - center).length() <= radius;
    if pull.drag_started()
        && let Some(from) = ui.input(|input| input.pointer.press_origin())
        && inside(from)
    {
        held = Some(at(from - center, radius).0);
    }
    if !pull.dragged() {
        held = None;
    }
    let mut shown = tones;
    if let Some(point) = pull.interact_pointer_pos() {
        let change = if pull.double_clicked() {
            Some((at(point - center, radius).0, 0.0))
        } else if let Some(tone) = held {
            let axis = vec2(ANGLES[tone].sin(), -ANGLES[tone].cos());
            Some((tone, db_at((point - center).dot(axis) / radius)))
        } else if pull.clicked() && inside(point) {
            Some(at(point - center, radius))
        } else {
            None
        };
        if let Some((tone, db)) = change {
            shown[tone] = db;
            if (db - tones[tone]).abs() > 0.01 {
                app.actions.push(Action::SetEqTone(tone, db));
            }
        }
    }
    ui.data_mut(|data| match held {
        Some(tone) => {
            data.insert_temp(id, tone);
        }
        None => {
            data.remove::<usize>(id);
        }
    });
    if pull.hovered() || held.is_some() {
        ui.ctx().set_cursor_icon(if held.is_some() {
            egui::CursorIcon::Grabbing
        } else {
            egui::CursorIcon::PointingHand
        });
    }
    let near = pull
        .hover_pos()
        .filter(|point| inside(*point))
        .map(|point| at(point - center, radius).0);
    let ctx = ui.ctx().clone();
    // The shape swings after the handles, which stay under the pointer.
    let soft: [f32; 3] = std::array::from_fn(|tone| {
        crate::motion::spring(&ctx, id.with(("tone", tone)), reach(shown[tone]))
    });
    let quick = crate::motion::seconds(&ctx, 0.18);
    let lit = ctx.animate_bool_with_time(id.with("lit"), app.settings.eq_on, quick);
    let handles = ctx.animate_bool_with_time(id.with("handles"), open, quick);
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    plate(painter, &palette, center, radius);
    let glow = palette
        .dim
        .gamma_multiply(0.6)
        .lerp_to_gamma(palette.accent, lit);
    let tips = soft.map(|far| (far + PAST).clamp(WAIST * 0.6, 0.84));
    let clear = glow.gamma_multiply(0.0);
    // A light around the shape, then the shape, brightest at its edge.
    painter.add(rings(center, 3, |ring, angle| {
        let far = edge(angle, tips) * radius;
        match ring {
            0 => (far, glow.gamma_multiply(0.42)),
            1 => (far + radius * 0.05, glow.gamma_multiply(0.16)),
            _ => (far + radius * 0.17, clear),
        }
    }));
    painter.add(rings(center, 4, |ring, angle| {
        let far = edge(angle, tips) * radius;
        match ring {
            0 => (0.0, glow.gamma_multiply(0.18)),
            1 => (far * 0.55, glow.gamma_multiply(0.5)),
            2 => (far - 1.0, glow),
            _ => (far, clear),
        }
    }));
    // The hole of the record.
    painter.circle(
        center,
        radius * 0.055,
        ground(&palette),
        Stroke::new(1.5, palette.text.gamma_multiply(0.3)),
    );
    for (tone, angle) in ANGLES.into_iter().enumerate() {
        for far in [reach(-TONE_DB), reach(0.0), reach(TONE_DB)] {
            painter.circle_filled(
                out(center, angle, far * radius),
                2.0,
                palette.text.gamma_multiply(0.55),
            );
        }
        let far = if held == Some(tone) {
            reach(shown[tone])
        } else {
            soft[tone]
        };
        let hot = held == Some(tone) || (held.is_none() && near == Some(tone));
        // A handle also shows while the pointer is over its part, so a sound
        // that came ready made can be pulled too.
        let strength = if hot { 1.0 } else { handles };
        if strength > 0.0 {
            let place = out(center, angle, far * radius);
            let size = if hot { 9.0 } else { 7.5 };
            painter.circle_filled(place, size + 2.0, palette.shadow.gamma_multiply(strength));
            painter.circle_filled(place, size, Color32::WHITE.gamma_multiply(strength));
        }
        let label = if hot {
            format!("{} {:+.1}", TONES[tone], shown[tone])
        } else {
            TONES[tone].to_owned()
        };
        let galley = painter.layout_no_wrap(label, theme::semibold(12.5), palette.text);
        // The lower ones stand the right way up, along the rim.
        let turn = if tone == 1 {
            0.0
        } else {
            angle - std::f32::consts::PI * angle.signum()
        };
        let place = out(center, angle, radius * 0.9) - galley.size() / 2.0;
        painter.add(
            egui::epaint::TextShape::new(place, galley, palette.text)
                .with_angle_and_anchor(turn, Align2::CENTER_CENTER),
        );
    }
}

/// What the disc is made of.
fn ground(palette: &Palette) -> Color32 {
    if palette.dark {
        Color32::from_gray(14)
    } else {
        palette.surface
    }
}

/// The disc itself: a record with a light rim.
fn plate(painter: &egui::Painter, palette: &Palette, center: Pos2, radius: f32) {
    let base = ground(palette);
    let light = if palette.dark {
        Color32::from_gray(58)
    } else {
        Color32::WHITE
    };
    painter.circle_filled(center, radius, base);
    painter.add(rings(center, 3, |ring, angle| {
        // Light falls on it from the upper left and the lower right.
        let shine = (0.5 + 0.5 * (2.0 * (angle + std::f32::consts::FRAC_PI_4)).cos()).powi(2);
        let far = [0.12, 0.7, 0.985][ring] * radius;
        (
            far,
            base.lerp_to_gamma(light, shine * [0.1, 0.45, 0.85][ring]),
        )
    }));
    for far in [0.3, 0.43, 0.56, 0.69] {
        painter.circle_stroke(
            center,
            far * radius,
            Stroke::new(1.0, palette.text.gamma_multiply(0.05)),
        );
    }
    painter.circle_stroke(
        center,
        radius - 0.5,
        Stroke::new(1.5, palette.text.gamma_multiply(0.22)),
    );
}

/// The ten bands, their curve and the presets.
fn bands(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    settings::eq_curve(ui, &palette, &crate::app::eq_settings(&app.settings));
    ui.add_space(12.0);
    let on = app.settings.eq_on;
    let count = crate::eq::BANDS.len() + 1;
    let gap = 2.0;
    let each = ((ui.available_width() - gap * (count - 1) as f32) / count as f32).min(40.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let mut preamp = app.settings.eq_preamp_db;
        let label = pgettext(app.locale, "equalizer", "Pre");
        if settings::eq_slider(ui, &palette, &label, &mut preamp, on, each) {
            app.actions.push(Action::SetEqPreamp(preamp));
        }
        for (band, hz) in crate::eq::BANDS.iter().enumerate() {
            let mut gain = app.settings.eq_bands_db[band];
            if settings::eq_slider(ui, &palette, &settings::hertz(*hz), &mut gain, on, each) {
                app.actions.push(Action::SetEqBand(band, gain));
            }
        }
    });
    ui.add_space(14.0);
    theme::text(
        ui,
        gettext(app.locale, "Presets"),
        theme::semibold(13.0),
        palette.text,
    );
    ui.add_space(6.0);
    let current = settings::eq_presets(app, ui);
    ui.add_space(10.0);
    settings::eq_preset_controls(app, ui, current.as_deref());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pull_along_a_tone_sets_it_and_the_shape_reaches_past_its_handle() {
        let radius = 150.0;
        for (tone, angle) in ANGLES.into_iter().enumerate() {
            for db in [-9.0, -3.0, 0.0, 4.5, 9.0] {
                let point = out(Pos2::ZERO, angle, reach(db) * radius).to_vec2();
                let (found, set) = at(point, radius);
                assert_eq!(found, tone);
                assert!((set - db).abs() < 0.06, "{db} came back as {set}");
            }
            assert_eq!(db_at(2.0), TONE_DB, "no further than the end");
            assert_eq!(db_at(-1.0), -TONE_DB);
        }
        let tips = [6.0, 0.0, -9.0].map(|db| reach(db) + PAST);
        for (angle, tip) in ANGLES.into_iter().zip(tips) {
            assert!((edge(angle, tips) - tip).abs() < 0.02);
        }
        // Between two lobes it is narrow.
        let between = edge(std::f32::consts::TAU / 6.0, tips);
        assert!((0.15..0.4).contains(&between), "{between}");
    }
}
