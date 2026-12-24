//! What is painted behind the whole window: the playing cover, blurred, or
//! light moving in its colours. The panels over it turn into glass, no
//! clearer than their words can stand.

use std::f32::consts::{PI, TAU};
use std::time::Duration;

use egui::{Color32, Context, Mesh, Painter, Pos2, Rect, TextureId, Vec2, pos2, vec2};

use crate::app::App;
use crate::customize::{BackdropKind, Customization};
use crate::images::{LyricsBackdrop, READABLE, Tones, share_kept};
use crate::theme::{Glass, Palette, luma};

/// Seconds a new song's colours take to replace the last song's.
const FADE: f64 = 0.9;
/// How far from the page's own colour, in brightness from 0 to 1, whatever
/// shows through may take it before words on it get hard to read.
const REACH_DARK: f32 = READABLE;
const REACH_LIGHT: f32 = 0.28;
/// How much of what shows through the page also shows through the panels.
const PANEL_SHARE: f32 = 0.72;
/// The brightest a picture behind the full-screen words may be.
const FULLSCREEN_LIGHT: f32 = 0.30;
/// Frames a second while it moves, at most.
const RATE: u32 = 30;

#[derive(Default)]
pub struct Backdrop {
    art: LyricsBackdrop,
    shown: Option<egui::TextureHandle>,
    before: Option<egui::TextureHandle>,
    tones: Tones,
    tones_before: Tones,
    /// When `shown` took over, in egui's time.
    changed: f64,
    /// Seconds it has moved for. It stands still while nothing plays.
    phase: f64,
    last: Option<f64>,
    beat: f32,
    loudest: f32,
}

/// All one frame of a backdrop is painted from.
#[derive(Clone, Copy)]
struct Light {
    texture: Option<(TextureId, Vec2)>,
    before: Option<(TextureId, Vec2)>,
    /// From the last song's picture, at 0, to this one's, at 1.
    fade: f32,
    colors: [Color32; 4],
    /// How bright the cover is, from 0 to 1. The page over it is as clear as
    /// that allows.
    bright: f32,
    phase: f32,
    beat: f32,
    dark: bool,
}

/// Paints the backdrop chosen, and says how clear the panels over it are.
pub fn show(app: &mut App, ui: &egui::Ui) {
    let ctx = ui.ctx().clone();
    let choices = app.settings.customize.clone();
    let rect = ctx.viewport_rect();
    let palette = app.palette;
    if choices.backdrop == BackdropKind::Off {
        if app.backdrop.last.is_some() {
            app.backdrop = Backdrop::default();
        }
        if choices.floating {
            ui.painter().rect_filled(rect, 0.0, under(&palette));
        }
        Glass {
            floating: choices.floating,
            ..Glass::default()
        }
        .store(&ctx);
        return;
    }
    let light = step(app, &ctx, &choices);
    ui.painter().rect_filled(rect, 0.0, palette.window);
    paint(ui.painter(), rect, choices.backdrop, &light);
    let clear = clearness(&choices, &palette, app.backdrop.eased_tones(light.fade))
        * (1.0 + light.beat * 0.22);
    Glass {
        page: 1.0 - clear.min(0.95),
        panel: 1.0 - (clear * PANEL_SHARE).min(0.95),
        floating: choices.floating,
    }
    .store(&ctx);
}

/// The colour between floating panels when nothing is painted there.
fn under(palette: &Palette) -> Color32 {
    let shade = if palette.dark { 0.45 } else { 0.07 };
    super::blend(palette.window, Color32::BLACK, shade)
}

/// The black laid over the backdrop behind full-screen words, or `None` when
/// no backdrop is chosen.
pub fn fullscreen_veil(app: &App) -> Option<[Color32; 2]> {
    let choices = &app.settings.customize;
    if choices.backdrop == BackdropKind::Off {
        return None;
    }
    let bright = app.backdrop.tones.bright.max(0.01);
    let keep = (FULLSCREEN_LIGHT / bright).min(0.9);
    Some([keep, keep * 0.72].map(|keep| Color32::from_black_alpha(((1.0 - keep) * 255.0) as u8)))
}

/// How clear the page is, from 0 to 1: as clear as chosen, or less where the
/// picture would drown the words.
fn clearness(choices: &Customization, palette: &Palette, tones: Tones) -> f32 {
    let chosen = f32::from(choices.backdrop_show.min(100)) / 100.0;
    let page = luma(palette.window);
    let away = (tones.bright - page).abs().max((tones.dim - page).abs());
    let reach = if palette.dark {
        REACH_DARK
    } else {
        REACH_LIGHT
    };
    chosen * (reach / away.max(0.01)).min(1.0)
}

impl Backdrop {
    #[cfg(test)]
    pub fn started(&self) -> bool {
        self.last.is_some()
    }

    fn eased_tones(&self, fade: f32) -> Tones {
        self.tones_before.toward(self.tones, fade)
    }
}

/// Moves the backdrop on by one frame, and asks for the next while it moves.
fn step(app: &mut App, ctx: &Context, choices: &Customization) -> Light {
    let now = ctx.input(|input| input.time);
    let playing = app.now_playing();
    let art = playing
        .as_ref()
        .and_then(|now| now.art_small.clone().or(now.art_url.clone()));
    let rate = app.visualiser_fps();
    let still = crate::motion::reduced(ctx);
    let sounding = playing.as_ref().is_some_and(|now| now.playing);
    let moving = !still && sounding && rate.is_some() && choices.drift;
    let pulsing =
        !still && rate.is_some() && choices.beat && app.visualizer_sounding(playing.as_ref());
    let level = if pulsing { bass(app) } else { 0.0 };

    let mut state = std::mem::take(&mut app.backdrop);
    let passed = state.last.map_or(0.0, |last| (now - last).clamp(0.0, 0.1));
    state.last = Some(now);
    if moving {
        state.phase += passed;
    }
    // Quick to rise, slow to settle, against the loudest bass of late.
    state.loudest = (state.loudest * 0.995).max(level).max(0.02);
    let target = if pulsing { level / state.loudest } else { 0.0 };
    let pull = if target > state.beat { 0.55 } else { 0.14 };
    state.beat += (target - state.beat) * pull;
    if state.beat < 0.004 {
        state.beat = 0.0;
    }

    let blur = f32::from(choices.backdrop_blur.min(100)) / 100.0;
    let texture = state
        .art
        .vivid(
            ctx,
            app.backend.art(),
            art.as_deref(),
            blur,
            app.palette.dark,
        )
        .cloned();
    let same = |a: &Option<egui::TextureHandle>, b: &Option<egui::TextureHandle>| {
        a.as_ref().map(egui::TextureHandle::id) == b.as_ref().map(egui::TextureHandle::id)
    };
    if !same(&texture, &state.shown) {
        state.before = std::mem::replace(&mut state.shown, texture);
        state.tones_before = state.tones;
        state.tones = if state.shown.is_some() {
            state.art.tones()
        } else {
            Tones::of(app.palette.accent)
        };
        state.changed = now;
    }
    let fade = if still {
        1.0
    } else {
        ((now - state.changed) / FADE).clamp(0.0, 1.0) as f32
    };
    let fade = fade * fade * (3.0 - 2.0 * fade);
    if fade >= 1.0 {
        state.before = None;
    } else {
        ctx.request_repaint();
    }
    if moving || pulsing || state.beat > 0.0 {
        // Half the visualizer's rate, which already allows for a window out
        // of focus and for saving energy.
        let rate = match rate.unwrap_or(0) {
            0 => RATE,
            rate => (rate / 2).clamp(10, RATE),
        };
        ctx.request_repaint_after(Duration::from_secs_f64(1.0 / f64::from(rate)));
    }
    let picture = |texture: &Option<egui::TextureHandle>| {
        texture
            .as_ref()
            .map(|texture| (texture.id(), texture.resolution_vec2()))
    };
    let tones = state.eased_tones(fade);
    let light = Light {
        texture: picture(&state.shown),
        before: picture(&state.before),
        fade,
        colors: tones.colors,
        bright: tones.bright,
        phase: state.phase as f32,
        beat: state.beat,
        dark: app.palette.dark,
    };
    app.backdrop = state;
    light
}

/// How strong the bass is in the sound heard now.
fn bass(app: &App) -> f32 {
    let samples = app.winamp.tap.window(1024, app.visualizer_lag());
    let mut low = 0.0;
    let mut sum = 0.0;
    for sample in &samples {
        low += (sample - low) * 0.02;
        sum += low * low;
    }
    (sum / samples.len().max(1) as f32).sqrt()
}

/// A small sample of `kind`, for the Customize panel, in a picture with
/// corners as round as `round`.
pub fn preview(app: &App, painter: &Painter, rect: Rect, kind: BackdropKind, round: f32) {
    let state = &app.backdrop;
    let tones = if state.shown.is_some() {
        state.tones
    } else {
        Tones::sample()
    };
    let light = Light {
        texture: state
            .shown
            .as_ref()
            .map(|texture| (texture.id(), texture.resolution_vec2())),
        before: None,
        fade: 1.0,
        colors: tones.colors,
        bright: tones.bright,
        phase: state.phase as f32,
        beat: 0.0,
        dark: true,
    };
    let layer = painter.layer_id();
    let first = painter
        .ctx()
        .graphics_mut(|all| all.entry(layer).next_idx());
    paint(painter, rect, kind, &light);
    if round < 0.5 {
        return;
    }
    // A clip has square corners only, so the meshes are cut to round ones.
    let outline = rounded_outline(rect, round);
    painter.ctx().graphics_mut(|all| {
        let shapes = all.entry(layer);
        for at in first.0..shapes.next_idx().0 {
            shapes.mutate_shape(egui::layers::ShapeIdx(at), |shape| {
                if let egui::Shape::Mesh(mesh) = &mut shape.shape {
                    *mesh = std::sync::Arc::new(cut(mesh, &outline));
                }
            });
        }
    });
}

/// The corners of `rect` rounded, as points clockwise around it.
fn rounded_outline(rect: Rect, round: f32) -> Vec<Pos2> {
    const STEPS: usize = 6;
    let round = round.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let inner = rect.shrink(round);
    let corners = [
        inner.left_top(),
        inner.right_top(),
        inner.right_bottom(),
        inner.left_bottom(),
    ];
    let mut points = Vec::with_capacity(4 * (STEPS + 1));
    for (index, corner) in corners.into_iter().enumerate() {
        for step in 0..=STEPS {
            let turn = PI + (index as f32 + step as f32 / STEPS as f32) * PI / 2.0;
            points.push(corner + Vec2::angled(turn) * round);
        }
    }
    points
}

/// The part of `mesh` within `outline`, a convex shape's points clockwise.
fn cut(mesh: &Mesh, outline: &[Pos2]) -> Mesh {
    let bounds = Rect::from_points(outline);
    let mut kept = Mesh::with_texture(mesh.texture_id);
    let mut shape = Vec::new();
    let mut before = Vec::new();
    for triangle in mesh.indices.chunks_exact(3) {
        shape.clear();
        shape.extend(triangle.iter().map(|at| mesh.vertices[*at as usize]));
        if !Rect::from_points(&[shape[0].pos, shape[1].pos, shape[2].pos]).intersects(bounds) {
            continue;
        }
        // Each edge cuts off what lies outside it.
        for (index, from) in outline.iter().enumerate() {
            let along = outline[(index + 1) % outline.len()] - *from;
            let inside = |at: Pos2| along.x * (at.y - from.y) - along.y * (at.x - from.x);
            if shape.iter().all(|vertex| inside(vertex.pos) >= 0.0) {
                continue;
            }
            std::mem::swap(&mut shape, &mut before);
            shape.clear();
            for (at, here) in before.iter().enumerate() {
                let next = before[(at + 1) % before.len()];
                let (a, b) = (inside(here.pos), inside(next.pos));
                if a >= 0.0 {
                    shape.push(*here);
                }
                if (a >= 0.0) != (b >= 0.0) {
                    let share = a / (a - b);
                    shape.push(egui::epaint::Vertex {
                        pos: here.pos.lerp(next.pos, share),
                        uv: here.uv.lerp(next.uv, share),
                        color: here.color.lerp_to_gamma(next.color, share),
                    });
                }
            }
            if shape.len() < 3 {
                break;
            }
        }
        if shape.len() < 3 {
            continue;
        }
        let first = kept.vertices.len() as u32;
        kept.vertices.extend_from_slice(&shape);
        for at in 2..shape.len() as u32 {
            kept.add_triangle(first, first + at - 1, first + at);
        }
    }
    kept
}

fn paint(painter: &Painter, rect: Rect, kind: BackdropKind, light: &Light) {
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    match kind {
        BackdropKind::Off => {}
        BackdropKind::Cover => cover(&painter, rect, light),
        BackdropKind::Living => living(&painter, rect, light),
        BackdropKind::Glow => glow(&painter, rect, light, 1.0),
        BackdropKind::Aurora => aurora(&painter, rect, light),
        BackdropKind::Bubbles => {
            glow(&painter, rect, light, 0.55);
            bubbles(&painter, rect, light);
        }
    }
}

/// Both songs' pictures while one fades into the other, with how much of each.
fn pictures(light: &Light) -> impl Iterator<Item = (TextureId, Vec2, f32)> {
    let before = light.before.map(|(id, size)| (id, size, 1.0));
    let shown = light.texture.map(|(id, size)| {
        let alpha = if light.before.is_some() || light.fade < 1.0 {
            light.fade
        } else {
            1.0
        };
        (id, size, alpha)
    });
    before.into_iter().chain(shown)
}

fn white(alpha: f32) -> Color32 {
    Color32::from_white_alpha((alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The part of a picture that fills `view`, `zoom` times closer, moved by
/// `shift` of its size.
fn crop(view: Vec2, image: Vec2, zoom: f32, shift: Vec2) -> Rect {
    let ratio = (view.x / view.y.max(1.0)) / (image.x / image.y.max(1.0));
    let size = if ratio > 1.0 {
        vec2(1.0, 1.0 / ratio)
    } else {
        vec2(ratio, 1.0)
    } / zoom.max(1.0);
    Rect::from_center_size(pos2(0.5, 0.5) + shift, size)
}

/// The cover over the whole window, slowly wandering.
fn cover(painter: &Painter, rect: Rect, light: &Light) {
    if light.texture.is_none() && light.before.is_none() {
        aurora(painter, rect, light);
        return;
    }
    let t = light.phase;
    let zoom = 1.22 + 0.07 * (t * 0.10).sin() + light.beat * 0.05;
    let shift = vec2((t * 0.063).sin() * 0.06, (t * 0.081).cos() * 0.05);
    for (texture, size, alpha) in pictures(light) {
        let uv = crop(rect.size(), size, zoom, shift);
        painter.image(texture, rect, uv, white(alpha));
    }
}

/// Apple Music's way: pieces of the blurred cover turning over one another.
fn living(painter: &Painter, rect: Rect, light: &Light) {
    if light.texture.is_none() && light.before.is_none() {
        aurora(painter, rect, light);
        return;
    }
    let t = light.phase;
    let (w, h) = (rect.width(), rect.height());
    let side = w.max(h);
    for (texture, size, alpha) in pictures(light) {
        let uv = crop(rect.size(), size, 1.7, Vec2::ZERO);
        painter.image(texture, rect, uv, white(alpha));
        for index in 0..5 {
            let i = index as f32;
            let turn = if index % 2 == 0 { 1.0 } else { -1.0 };
            let center = rect.center()
                + vec2(
                    (t * (0.17 + 0.03 * i) * turn + i * 1.26).cos() * w * 0.36,
                    (t * (0.13 + 0.04 * i) + i * 2.17).sin() * h * 0.36,
                );
            let radius =
                side * (0.36 + 0.06 * (t * 0.21 + i * 1.7).sin()) * (1.0 + light.beat * 0.16);
            let angle = t * (0.10 + 0.035 * i) * turn + i * TAU / 5.0;
            let from = pos2(
                0.5 + 0.24 * (i * TAU / 5.0 + 0.6).cos(),
                0.5 + 0.24 * (i * TAU / 5.0 + 0.6).sin(),
            );
            painter.add(disc(
                texture,
                center,
                radius,
                |at| from + Vec2::angled(angle + at.angle()) * at.length() * 0.3,
                |edge| white(alpha * 0.92 * soft(edge)),
            ));
        }
    }
}

/// From 1 in the middle of a disc to 0 at its edge, gently at both ends.
fn soft(edge: f32) -> f32 {
    let inside = 1.0 - edge.clamp(0.0, 1.0);
    inside * inside * (3.0 - 2.0 * inside)
}

/// A round mesh: `uv` places a point of the unit disc in the picture and
/// `color` shades it by its distance from the middle.
fn disc(
    texture: TextureId,
    center: Pos2,
    radius: f32,
    uv: impl Fn(Vec2) -> Pos2,
    color: impl Fn(f32) -> Color32,
) -> Mesh {
    const AROUND: u32 = 40;
    const RINGS: [f32; 5] = [0.25, 0.5, 0.72, 0.88, 1.0];
    let mut mesh = Mesh::with_texture(texture);
    let mut vertex = |at: Vec2| {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: center + at * radius,
            uv: uv(at),
            color: color(at.length()),
        });
    };
    vertex(Vec2::ZERO);
    for ring in RINGS {
        for step in 0..AROUND {
            vertex(Vec2::angled(step as f32 / AROUND as f32 * TAU) * ring);
        }
    }
    for step in 0..AROUND {
        let next = (step + 1) % AROUND;
        mesh.add_triangle(0, 1 + step, 1 + next);
        for ring in 1..RINGS.len() as u32 {
            let (inner, outer) = (1 + (ring - 1) * AROUND, 1 + ring * AROUND);
            mesh.add_triangle(inner + step, outer + step, outer + next);
            mesh.add_triangle(inner + step, outer + next, inner + next);
        }
    }
    mesh
}

/// The cover's light falling in from the top, and a little from below.
fn glow(painter: &Painter, rect: Rect, light: &Light, strength: f32) {
    let t = light.phase;
    let reach = 0.78 + 0.05 * (t * 0.19).sin() + light.beat * 0.12;
    let fall = [
        (0.0, 0.95),
        (0.22, 0.66),
        (0.5, 0.27),
        (0.76, 0.07),
        (1.0, 0.0),
    ];
    let strips = |texture: TextureId, tint: &dyn Fn(f32, f32) -> (Pos2, Color32)| {
        for (from, height) in [(rect.top(), reach), (rect.bottom(), -0.34)] {
            let share = if height > 0.0 { 1.0 } else { 0.5 };
            let mut mesh = Mesh::with_texture(texture);
            for (row, (at, alpha)) in fall.into_iter().enumerate() {
                for (column, across) in [0.0, 0.33, 0.67, 1.0].into_iter().enumerate() {
                    let (uv, color) = tint(across, at);
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos: pos2(
                            rect.left() + rect.width() * across,
                            from + rect.height() * height * at,
                        ),
                        uv,
                        color: color.gamma_multiply(alpha * share * strength),
                    });
                    if row > 0 && column > 0 {
                        let here = (row * 4 + column) as u32;
                        mesh.add_triangle(here, here - 1, here - 5);
                        mesh.add_triangle(here, here - 5, here - 4);
                    }
                }
            }
            painter.add(mesh);
        }
    };
    let sway = (t * 0.11).sin() * 0.12;
    if light.texture.is_none() && light.before.is_none() {
        strips(TextureId::default(), &|across, _| {
            (
                egui::epaint::WHITE_UV,
                spread(&light.colors, across + sway * 0.5),
            )
        });
        return;
    }
    for (texture, _, alpha) in pictures(light) {
        strips(texture, &|across, at| {
            (
                pos2(0.14 + across * 0.72 + sway, 0.2 + at * 0.6),
                white(alpha),
            )
        });
    }
}

/// A colour `at` a place from 0 to 1 along `colors`.
fn spread(colors: &[Color32; 4], at: f32) -> Color32 {
    let place = at.clamp(0.0, 1.0) * 3.0;
    let index = (place as usize).min(2);
    colors[index].lerp_to_gamma(colors[index + 1], place - index as f32)
}

/// From 0 up to 1 and back as `at` grows by 1, so colours meet with no edge.
fn there_and_back(at: f32) -> f32 {
    1.0 - (at.rem_euclid(1.0) * 2.0 - 1.0).abs()
}

/// How strong a curtain is from its top to its foot, by the distance from its
/// middle in units of its rise. Finer than its corners need, so that light
/// held back where curtains cross is held back there only.
const FOLDS: [(f32, f32); 9] = [
    (-1.0, 0.0),
    (-0.5, 0.5),
    (0.0, 1.0),
    (0.3, 0.79),
    (0.6, 0.59),
    (0.9, 0.38),
    (1.4, 0.25),
    (1.9, 0.13),
    (2.4, 0.0),
];

/// [`FOLDS`] at any place.
fn fold(at: f32) -> f32 {
    for pair in FOLDS.windows(2) {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        if (from..=to).contains(&at) {
            return a + (b - a) * (at - from) / (to - from);
        }
    }
    0.0
}

/// Curtains of light in the cover's colours.
fn aurora(painter: &Painter, rect: Rect, light: &Light) {
    const STEPS: usize = 56;
    const RIBBONS: usize = 4;
    let t = light.phase;
    let (w, h) = (rect.width(), rect.height());
    let readable = light.bright.max(REACH_DARK);
    let mut meshes: [Mesh; RIBBONS] = std::array::from_fn(|_| Mesh::default());
    for step in 0..=STEPS {
        let x = step as f32 / STEPS as f32;
        let ribbons: [(f32, f32, Color32); RIBBONS] = std::array::from_fn(|ribbon| {
            let i = ribbon as f32;
            let middle = h * (0.16 + 0.17 * i)
                + (x * 3.1 + t * 0.21 + i * 1.3).sin() * h * 0.10
                + (x * 7.3 - t * 0.16 + i * 2.1).sin() * h * 0.035;
            let rise =
                h * (0.13 + 0.04 * (x * 2.3 + t * 0.12 + i).sin()) * (1.0 + light.beat * 0.4);
            let shine = 0.62 + 0.38 * (x * 5.2 + t * 0.27 + i * 1.7).sin();
            let color = spread(
                &light.colors,
                there_and_back(x * 0.45 + i * 0.22 + 0.1 * (t * 0.07).sin()),
            )
            .gamma_multiply((shine * (0.95 + light.beat * 0.3)).min(1.0));
            (middle, rise, color)
        });
        let left = rect.left() + w * x;
        for (mesh, (middle, rise, color)) in meshes.iter_mut().zip(ribbons) {
            let base = mesh.vertices.len() as u32;
            for (place, strength) in FOLDS {
                let y = middle + rise * place;
                // Light adds up on a dark page, and would vanish on a light
                // one. Where curtains cross it could add up to white, under
                // words that are white too.
                let color = if light.dark {
                    let sum: f32 = ribbons
                        .iter()
                        .map(|(middle, rise, color)| luma(*color) * fold((y - middle) / rise))
                        .sum();
                    color
                        .gamma_multiply(strength * share_kept(sum, readable * 0.77, readable * 1.1))
                        .additive()
                } else {
                    color.gamma_multiply(strength)
                };
                mesh.colored_vertex(pos2(left, rect.top() + y), color);
            }
            if step > 0 {
                let folds = FOLDS.len() as u32;
                for row in 0..folds - 1 {
                    let here = base + row;
                    mesh.add_triangle(here - folds, here, here + 1);
                    mesh.add_triangle(here - folds, here + 1, here + 1 - folds);
                }
            }
        }
    }
    for mesh in meshes {
        painter.add(mesh);
    }
}

/// Soft discs of light rising through the window.
fn bubbles(painter: &Painter, rect: Rect, light: &Light) {
    const COUNT: usize = 28;
    let t = light.phase;
    let scale = rect.width().min(rect.height()) / 900.0;
    for index in 0..COUNT {
        // Spread evenly but without a pattern the eye can find.
        let i = index as f32;
        let (a, b, c) = (
            (i * 0.618_034 + 0.13).fract(),
            (i * 0.754_878 + 0.41).fract(),
            (i * 0.569_840 + 0.77).fract(),
        );
        let height = (b + t * (0.006 + 0.012 * c)).fract();
        let center = pos2(
            rect.left() + rect.width() * a + (t * 0.23 + i).sin() * 26.0 * scale,
            rect.bottom() - rect.height() * (height * 1.2 - 0.1),
        );
        let radius = (26.0 + 92.0 * c * c) * scale * (1.0 + light.beat * 0.25);
        let alpha = (height * PI).sin() * (0.24 + 0.28 * (1.0 - c)) * (1.0 + light.beat * 0.5);
        let color = spread(&light.colors, (a + 0.3 * b).fract()).gamma_multiply(alpha);
        painter.add(disc(
            TextureId::default(),
            center,
            radius,
            |_| egui::epaint::WHITE_UV,
            |edge| {
                color.gamma_multiply(if edge > 0.95 {
                    0.0
                } else {
                    0.55 + 0.45 * edge * edge
                })
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices(show: u8) -> Customization {
        Customization {
            backdrop: BackdropKind::Cover,
            backdrop_show: show,
            ..Default::default()
        }
    }

    #[test]
    fn a_picture_is_cut_to_round_corners() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(100.0, 60.0));
        let mut picture = Mesh::default();
        // Bigger than the outline on every side.
        picture.add_colored_rect(rect.expand(15.0), Color32::WHITE);
        let area = |mesh: &Mesh| -> f32 {
            let triangles = mesh.indices.chunks_exact(3);
            triangles
                .map(|at| {
                    let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[at[i] as usize].pos);
                    ((b - a).x * (c - a).y - (b - a).y * (c - a).x).abs() / 2.0
                })
                .sum()
        };
        let cut_out = cut(&picture, &rounded_outline(rect, 10.0));
        let inside = rect.expand(0.01);
        assert!(cut_out.vertices.iter().all(|at| inside.contains(at.pos)));
        // The corners take away 4 - pi of a square as wide as they are round.
        let expected = 100.0 * 60.0 - (4.0 - PI) * 100.0;
        assert!(
            (area(&cut_out) - expected).abs() < 6.0,
            "{}",
            area(&cut_out)
        );
        // What lies wholly inside stays as it is, and outside nothing does.
        let mut small = Mesh::default();
        small.add_colored_rect(rect.shrink(20.0), Color32::RED);
        let kept = cut(&small, &rounded_outline(rect, 10.0));
        assert!((area(&kept) - area(&small)).abs() < 0.01);
        let mut away = Mesh::default();
        away.add_colored_rect(rect.translate(vec2(300.0, 0.0)), Color32::RED);
        assert!(cut(&away, &rounded_outline(rect, 10.0)).is_empty());
    }

    #[test]
    fn a_bright_cover_is_held_back_and_a_dark_one_is_not() {
        let black = Palette {
            window: Color32::BLACK,
            ..Palette::dark()
        };
        let tones = |bright| Tones {
            bright,
            dim: 0.0,
            ..Tones::default()
        };
        assert!((clearness(&choices(100), &black, tones(0.2)) - 1.0).abs() < 0.001);
        let white = clearness(&choices(100), &black, tones(1.0));
        assert!((white - REACH_DARK).abs() < 0.001, "{white}");
        assert_eq!(clearness(&choices(0), &black, tones(0.2)), 0.0);
    }

    #[test]
    fn a_light_theme_is_held_back_by_a_dark_cover() {
        let tones = Tones {
            bright: 0.3,
            dim: 0.0,
            ..Tones::default()
        };
        let clear = clearness(&choices(100), &Palette::light(), tones);
        assert!(clear < 0.4, "{clear}");
    }

    /// A mostly black cover with some white in it gives white curtains, which
    /// used to add up to a white page under white words.
    #[test]
    fn crossing_curtains_stay_dark_enough_to_read_on() {
        let ctx = Context::default();
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(1320.0, 742.0));
        // The brightest place of the page, from what the meshes add up to.
        let brightest = |bright: f32, gray: u8, phase: f32| {
            let light = Light {
                texture: None,
                before: None,
                fade: 1.0,
                colors: [Color32::from_gray(gray); 4],
                bright,
                phase,
                beat: 1.0,
                dark: true,
            };
            let mut meshes = Vec::new();
            let mut output = ctx.run_ui(Default::default(), |ui| {
                aurora(ui.painter(), rect, &light);
                ui.ctx().graphics_mut(|graphics| {
                    for shape in graphics.entry(ui.layer_id()).all_entries() {
                        if let egui::Shape::Mesh(mesh) = &shape.shape {
                            meshes.push(mesh.clone());
                        }
                    }
                });
            });
            output.textures_delta.clear();
            assert_eq!(meshes.len(), 4);
            let mut sums = vec![0.0_f32; 60 * 40];
            for triangle in meshes
                .iter()
                .flat_map(|mesh| mesh.indices.chunks_exact(3).map(move |at| (mesh, at)))
            {
                let (mesh, at) = triangle;
                let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[at[i] as usize]);
                let cross =
                    |p: Pos2, q: Pos2, r: Pos2| (q - p).x * (r - p).y - (q - p).y * (r - p).x;
                let area = cross(a.pos, b.pos, c.pos);
                if area.abs() < 0.001 {
                    continue;
                }
                let around = Rect::from_points(&[a.pos, b.pos, c.pos]);
                for (index, sum) in sums.iter_mut().enumerate() {
                    let at = pos2(
                        ((index % 60) as f32 + 0.37) * rect.width() / 60.0,
                        ((index / 60) as f32 + 0.41) * rect.height() / 40.0,
                    );
                    if !around.contains(at) {
                        continue;
                    }
                    let shares = [
                        cross(at, b.pos, c.pos) / area,
                        cross(a.pos, at, c.pos) / area,
                        cross(a.pos, b.pos, at) / area,
                    ];
                    if shares.iter().all(|share| *share >= 0.0) {
                        for (share, vertex) in shares.into_iter().zip([a, b, c]) {
                            *sum += share * luma(vertex.color);
                        }
                    }
                }
            }
            sums.into_iter().fold(0.0, f32::max)
        };
        for phase in [0.0, 5.0, 11.0, 17.0, 26.0, 40.0, 63.0, 90.0] {
            // Bright all over, the page over it is far less clear instead.
            assert!(brightest(1.0, 200, phase) > 0.7);
            // A little past the limit, on the straight lines between points.
            let most = brightest(0.2, 200, phase);
            assert!(most < REACH_DARK * 1.2, "{most} at {phase}");
            // Curtains that never get too bright are left as they are.
            assert_eq!(brightest(1.0, 28, phase), brightest(0.2, 28, phase));
        }
    }

    #[test]
    fn every_backdrop_paints_with_and_without_a_cover() {
        let ctx = Context::default();
        let texture = ctx.load_texture(
            "cover",
            egui::ColorImage::filled([4, 4], Color32::RED),
            Default::default(),
        );
        for texture in [None, Some((texture.id(), vec2(4.0, 4.0)))] {
            let light = Light {
                texture,
                before: texture,
                fade: 0.5,
                colors: Tones::sample().colors,
                bright: Tones::sample().bright,
                phase: 12.0,
                beat: 0.5,
                dark: true,
            };
            for kind in BackdropKind::ALL {
                let mut painted = 0;
                let mut output = ctx.run_ui(Default::default(), |ui| {
                    let rect = Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0));
                    paint(ui.painter(), rect, kind, &light);
                    painted = ui
                        .ctx()
                        .graphics_mut(|graphics| graphics.entry(ui.layer_id()).next_idx().0);
                });
                output.textures_delta.clear();
                assert_eq!(painted > 0, kind != BackdropKind::Off, "{kind:?}");
            }
        }
    }
}
