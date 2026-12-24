//! Whether the desktop asks for less motion: Windows' "Animation effects",
//! macOS's "Reduce motion" and GNOME's "Animations". When it does, the
//! interface shows where each animation ends at once: egui's own easing and
//! scrolling to a place, the reveal of a new theme, the fades that follow
//! the song, the lyrics, and rows making room for a drag.

use std::time::{Duration, Instant};

/// How long an answer is trusted before the system is asked again.
const RECHECK: Duration = Duration::from_secs(1);

/// egui's easing time for hover, expansion and similar state changes.
pub const ANIMATION_TIME: f32 = 0.12;

/// The system's preference, asked at most once a second.
#[derive(Default)]
pub struct Motion {
    reduced: bool,
    checked: Option<Instant>,
    /// What the Linux desktop portal said at the last check.
    desktop: Option<bool>,
}

impl Motion {
    /// Whether less motion is asked for, as of the last check.
    pub fn reduced(&self) -> bool {
        self.reduced
    }

    /// Asks the system again when the last answer is a second old, and
    /// answers whether the preference changed. `desktop_animations` is what
    /// the Linux desktop portal last said about animations, if anything.
    /// The portal wakes the app when that changes, and nothing asks again
    /// a second later, so a new answer from it applies at once.
    pub fn refresh(&mut self, now: Instant, desktop_animations: Option<bool>) -> bool {
        if desktop_animations == self.desktop
            && self
                .checked
                .is_some_and(|checked| now.duration_since(checked) < RECHECK)
        {
            return false;
        }
        self.checked = Some(now);
        self.desktop = desktop_animations;
        self.set(system_reduced(desktop_animations))
    }

    /// Takes `reduced` as the preference, and answers whether it changed.
    pub fn set(&mut self, reduced: bool) -> bool {
        let changed = self.reduced != reduced;
        self.reduced = reduced;
        changed
    }
}

/// Sets egui's easing and scrolling for `reduced`, none when less motion is
/// asked for, and keeps it for the views' own animations to read.
pub fn apply(ctx: &egui::Context, reduced: bool) {
    let time = if reduced { 0.0 } else { ANIMATION_TIME };
    let scroll = if reduced {
        egui::style::ScrollAnimation::none()
    } else {
        egui::style::ScrollAnimation::default()
    };
    ctx.all_styles_mut(|style| {
        style.animation_time = time;
        style.scroll_animation = scroll;
    });
    ctx.data_mut(|data| data.insert_temp(reduced_id(), reduced));
}

fn reduced_id() -> egui::Id {
    egui::Id::unique("spotifast-reduced-motion")
}

/// Whether less motion is asked for, as last applied to `ctx`.
pub fn reduced(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp(reduced_id()))
        .unwrap_or(false)
}

/// How long an animation of `seconds` takes: none when less motion is asked
/// for, so it shows where it ends at once.
pub fn seconds(ctx: &egui::Context, seconds: f32) -> f32 {
    if reduced(ctx) { 0.0 } else { seconds }
}

/// How a value springs: how hard it is pulled to its place, and how much it
/// is held back on the way there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    stiffness: f32,
    damping: f32,
}

/// A touch too far, then settles: covers.
pub const SOFT: Spring = Spring::new(210.0, 19.0);
/// There almost at once: a button under the finger.
pub const QUICK: Spring = Spring::new(1100.0, 56.0);
/// Swings a little before it rests: a button let go.
pub const LIVELY: Spring = Spring::new(420.0, 17.0);
/// Fast at first, with hardly a swing: windows, panels and covers that fly.
pub const CALM: Spring = Spring::new(300.0, 28.0);

impl Spring {
    const fn new(stiffness: f32, damping: f32) -> Self {
        Self { stiffness, damping }
    }
}

/// A value that springs to `target`: it speeds up, goes a touch too far and
/// settles. At once when less motion is asked for.
pub fn spring(ctx: &egui::Context, id: egui::Id, target: f32) -> f32 {
    spring_by(ctx, id, target, SOFT)
}

/// [`spring`], pulled as `how` says.
pub fn spring_by(ctx: &egui::Context, id: egui::Id, target: f32, how: Spring) -> f32 {
    let start = if target == 1.0 { 0.0 } else { target };
    spring_from(ctx, id, start, target, how)
}

/// [`spring_by`], from `start` when it is first asked for.
pub fn spring_from(ctx: &egui::Context, id: egui::Id, start: f32, target: f32, how: Spring) -> f32 {
    if reduced(ctx) {
        return target;
    }
    let time = ctx.input(|input| input.time);
    let Some((mut value, mut speed, last)) = ctx.data(|data| data.get_temp::<(f32, f32, f64)>(id))
    else {
        // What rests at zero is not remembered, so a page of covers holds
        // nothing for those nobody points at.
        if target == 0.0 {
            return 0.0;
        }
        ctx.data_mut(|data| data.insert_temp(id, (start, 0.0_f32, time)));
        ctx.request_repaint();
        return start;
    };
    let mut left = ((time - last) as f32).clamp(0.0, 0.1);
    while left > 0.0 {
        let step = left.min(1.0 / 120.0);
        speed += ((target - value) * how.stiffness - speed * how.damping) * step;
        value += speed * step;
        left -= step;
    }
    if (target - value).abs() < 0.001 && speed.abs() < 0.01 {
        if target == 0.0 {
            ctx.data_mut(|data| data.remove::<(f32, f32, f64)>(id));
        } else {
            ctx.data_mut(|data| data.insert_temp(id, (target, 0.0_f32, time)));
        }
        return target;
    }
    ctx.data_mut(|data| data.insert_temp(id, (value, speed, time)));
    ctx.request_repaint();
    value
}

/// Paints with `paint`, then grows what it painted `scale` times about
/// `center`. Nothing is laid out or loaded at another size for it.
pub fn scaled(ui: &egui::Ui, center: egui::Pos2, scale: f32, paint: impl FnOnce()) {
    let layer = ui.layer_id();
    let here = || {
        ui.ctx()
            .graphics_mut(|graphics| graphics.entry(layer).next_idx())
    };
    let start = here();
    paint();
    if (scale - 1.0).abs() < 0.0005 {
        return;
    }
    let end = here();
    let grow = egui::emath::TSTransform::new(center.to_vec2() * (1.0 - scale), scale);
    ui.ctx().graphics_mut(|graphics| {
        graphics.entry(layer).transform_range(start, end, grow);
    });
}

fn springs_id() -> egui::Id {
    egui::Id::unique("spotifast-springs")
}

/// Keeps whether buttons, menus and windows spring, for the views to read.
pub fn set_springs(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|data| data.insert_temp(springs_id(), on));
}

/// Whether buttons, menus and windows spring: the person's choice, and
/// never while less motion is asked for.
pub fn springs(ctx: &egui::Context) -> bool {
    ctx.data(|data| data.get_temp(springs_id()))
        .unwrap_or(false)
        && !reduced(ctx)
}

/// A place in what is being painted. What comes after it is drawn at its own
/// size and moved once it is known how far, so nothing is laid out twice.
/// Nowhere when nothing springs.
#[derive(Clone, Copy)]
pub struct Mark(Option<(egui::LayerId, usize)>);

/// Marks the place `ui` has painted up to.
pub fn mark(ui: &egui::Ui) -> Mark {
    let ctx = ui.ctx();
    if !springs(ctx) {
        return Mark(None);
    }
    let layer = ui.layer_id();
    Mark(Some((layer, painted_in(ctx, layer))))
}

fn painted_in(ctx: &egui::Context, layer: egui::LayerId) -> usize {
    ctx.graphics(|graphics| graphics.get(layer).map_or(0, |list| list.next_idx().0))
}

impl Mark {
    /// Moves what was painted since. Text and edges are placed on the pixels
    /// first, so they do not tremble on the way.
    fn moves(self, ctx: &egui::Context, how: egui::emath::TSTransform) {
        use egui::layers::ShapeIdx;
        let Some((layer, start)) = self.0 else {
            return;
        };
        ctx.graphics_mut(|graphics| {
            let list = graphics.entry(layer);
            let end = list.next_idx();
            list.transform_after_rounding_range(ShapeIdx(start), end, how);
        });
    }

    /// Grows what was painted since `scale` times about `center`.
    pub fn grow(self, ctx: &egui::Context, center: egui::Pos2, scale: f32) {
        if (scale - 1.0).abs() >= 0.0005 {
            self.moves(ctx, about(center, scale));
        }
    }

    /// Shifts what was painted since by `by`, and cuts it off at `within`,
    /// which stays where it is.
    pub fn shift(self, ctx: &egui::Context, by: egui::Vec2, within: egui::Rect) {
        use egui::layers::ShapeIdx;
        let Some((layer, start)) = self.0 else {
            return;
        };
        if by.length_sq() < 0.0025 {
            return;
        }
        let how = egui::emath::TSTransform::from_translation(by);
        ctx.graphics_mut(|graphics| {
            let list = graphics.entry(layer);
            for index in start..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(index), |shape| {
                    shape.clip_rect = shape.clip_rect.translate(by).intersect(within);
                    shape.transform_after_tessellation = how * shape.transform_after_tessellation;
                });
            }
        });
    }

    /// Shows what was painted in `to` on its way there from `from`, `share`
    /// of the way.
    pub fn fly(self, ctx: &egui::Context, from: egui::Rect, to: egui::Rect, share: f32) {
        if (share - 1.0).abs() < 0.0005 || to.width() <= 0.0 {
            return;
        }
        let small = from.width() / to.width();
        let scale = (small + (1.0 - small) * share).max(0.0);
        let center = from.center() + (to.center() - from.center()) * share;
        self.moves(
            ctx,
            egui::emath::TSTransform::new(center.to_vec2() - to.center().to_vec2() * scale, scale),
        );
    }
}

fn about(center: egui::Pos2, scale: f32) -> egui::emath::TSTransform {
    egui::emath::TSTransform::new(center.to_vec2() * (1.0 - scale), scale)
}

/// Sinks the button painted since `mark` by `depth` of its size while it is
/// held down, and lets it swing back when it is let go.
pub fn sink(ui: &egui::Ui, mark: Mark, response: &egui::Response, depth: f32) {
    if mark.0.is_none() {
        return;
    }
    let ctx = ui.ctx();
    let id = response.id.with("sinks");
    if response.clicked() {
        // A click shorter than a frame still shows.
        let time = ctx.input(|input| input.time);
        ctx.data_mut(|data| {
            let state = data.get_temp_mut_or_insert_with(id, || (0.0_f32, 0.0_f32, time));
            state.0 = state.0.max(0.7);
        });
    }
    let (target, how) = if response.is_pointer_button_down_on() {
        (1.0, QUICK)
    } else {
        (0.0, LIVELY)
    };
    let sunk = spring_by(ctx, id, target, how);
    mark.grow(ctx, response.rect.center(), 1.0 - depth * sunk);
}

/// Makes the button of `response` jump up instead of only swinging back: a
/// heart that was just given. [`sink`] draws it.
pub fn pop(ctx: &egui::Context, response: &egui::Response) {
    if springs(ctx) {
        let time = ctx.input(|input| input.time);
        let id = response.id.with("sinks");
        ctx.data_mut(|data| {
            data.get_temp_mut_or_insert_with(id, || (0.0_f32, 0.0_f32, time))
                .1 = -55.0;
            data.insert_temp(response.id.with("bursts"), time);
        });
    }
}

/// The ring and the sparks around a button that [`pop`]ped.
pub fn burst(ui: &egui::Ui, response: &egui::Response, radius: f32, color: egui::Color32) {
    const LASTS: f64 = 0.5;
    const SPARKS: usize = 8;
    let ctx = ui.ctx();
    if !springs(ctx) {
        return;
    }
    let id = response.id.with("bursts");
    let Some(since) = ctx.data(|data| data.get_temp::<f64>(id)) else {
        return;
    };
    let share = ((ctx.input(|input| input.time) - since) / LASTS) as f32;
    if share >= 1.0 {
        ctx.data_mut(|data| data.remove::<f64>(id));
        return;
    }
    ctx.request_repaint();
    let out = 1.0 - (1.0 - share).powi(3);
    let center = response.rect.center();
    let painter = ui.painter();
    painter.circle_stroke(
        center,
        radius * (0.5 + 0.7 * out),
        egui::Stroke::new(
            radius * 0.3 * (1.0 - out),
            color.gamma_multiply(0.8 * (1.0 - share)),
        ),
    );
    for spark in 0..SPARKS {
        let at = (spark as f32 + 0.5) / SPARKS as f32 * std::f32::consts::TAU;
        painter.circle_filled(
            center + egui::Vec2::angled(at) * radius * (0.7 + 0.8 * out),
            radius * 0.12 * (1.0 - share),
            color,
        );
    }
}

/// Throws the button painted since `mark` `way` and back when it is clicked.
pub fn nudge(ui: &egui::Ui, mark: Mark, response: &egui::Response, way: egui::Vec2) {
    if mark.0.is_none() {
        return;
    }
    let ctx = ui.ctx();
    let id = response.id.with("nudged");
    if response.clicked() {
        let time = ctx.input(|input| input.time);
        ctx.data_mut(|data| data.insert_temp(id, (0.0_f32, 35.0_f32, time)));
    }
    let out = spring_by(ctx, id, 0.0, LIVELY);
    mark.shift(ctx, way * out, egui::Rect::EVERYTHING);
}

/// What was shown before `shown` took its place, and how far `shown` has
/// come since, from 0 to 1. Nothing once it is there.
pub fn swap<T>(ctx: &egui::Context, id: egui::Id, shown: T) -> Option<(T, f32)>
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    const LASTS: f64 = 0.26;
    if !springs(ctx) {
        return None;
    }
    let time = ctx.input(|input| input.time);
    let (before, since) = ctx.data_mut(|data| {
        let state = data.get_temp_mut_or_insert_with(id, || (shown, shown, f64::NEG_INFINITY));
        if state.0 != shown {
            *state = (shown, state.0, time);
        }
        (state.1, state.2)
    });
    let share = (time - since) / LASTS;
    (share < 1.0).then(|| {
        ctx.request_repaint();
        (before, share.max(0.0) as f32)
    })
}

/// How far `shown` has come since it took the place of something else, from
/// 0 to 1. What was there from the start has already come.
pub fn fresh(ctx: &egui::Context, id: egui::Id, shown: &str, seconds: f64) -> f32 {
    if !springs(ctx) {
        return 1.0;
    }
    let time = ctx.input(|input| input.time);
    let since = ctx.data_mut(|data| {
        let state = data.get_temp_mut_or_insert_with(id, || (shown.to_owned(), f64::NEG_INFINITY));
        if state.0 != shown {
            *state = (shown.to_owned(), time);
        }
        state.1
    });
    let share = ((time - since) / seconds).clamp(0.0, 1.0) as f32;
    if share < 1.0 {
        ctx.request_repaint();
    }
    share
}

/// `share` that slows down as it arrives.
pub fn slowing(share: f32) -> f32 {
    1.0 - (1.0 - share.clamp(0.0, 1.0)).powi(3)
}

/// `share` that goes a touch too far and comes back.
pub fn past(share: f32) -> f32 {
    let left = share.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * left.powi(3) + 1.7 * left.powi(2)
}

/// Puts a spring at rest at `value`, whatever it was doing.
pub fn rest(ctx: &egui::Context, id: egui::Id, value: f32) {
    if value == 0.0 {
        return forget(ctx, id);
    }
    let time = ctx.input(|input| input.time);
    ctx.data_mut(|data| data.insert_temp(id, (value, 0.0_f32, time)));
}

/// How long a slot machine's reels spin: the first to stop, and the last,
/// however many there are.
const REELS_STOP: (f32, f32) = (0.45, 0.85);
/// About how fast they turn, in digits a second.
const REEL_SPEED: f32 = 28.0;
/// How long a reel takes to stop, a touch too far and back.
const REEL_BRAKES: f32 = 0.2;

/// One reel of a slot machine, out of `count`.
#[derive(Clone, Copy, Debug)]
pub struct Reel {
    from: f32,
    to: f32,
    stops: f32,
}

impl Reel {
    /// The reel `index` places from the left, which stops at `digit`. They
    /// stop one after the other, from the left.
    pub fn new(index: usize, count: usize, digit: u32) -> Self {
        let share = index as f32 / count.saturating_sub(1).max(1) as f32;
        let stops = egui::lerp(REELS_STOP.0..=REELS_STOP.1, share);
        // Not side by side at first, so they do not turn as one.
        let from = (index * 7 % 10) as f32;
        let digit = digit as f32;
        let turns = ((from + stops * REEL_SPEED - digit) / 10.0).round();
        Self {
            from,
            to: turns * 10.0 + digit,
            stops,
        }
    }

    /// Where it is after `time` seconds, in digits.
    pub fn at(self, time: f32) -> f32 {
        // `past` starts this many times faster than it goes on average, so
        // the reel meets it at the speed it turns with.
        const HURRY: f32 = 4.7;
        let turning = self.stops - REEL_BRAKES;
        let speed = (self.to - self.from) / (turning + REEL_BRAKES / HURRY);
        if time < turning {
            return self.from + speed * time.max(0.0);
        }
        let left = speed * REEL_BRAKES / HURRY;
        self.to - left * (1.0 - past(self.braked(time)))
    }

    /// How much of its stop is done, 0 to 1.
    pub fn braked(self, time: f32) -> f32 {
        ((time - self.stops) / REEL_BRAKES + 1.0).clamp(0.0, 1.0)
    }
}

/// How long the reels of `id` have been spinning, and nothing once the last
/// one stopped. They spin each time they come into view: when they were not
/// there the frame before.
pub fn reels(ctx: &egui::Context, id: egui::Id) -> Option<f32> {
    let (now, pass) = (ctx.input(|input| input.time), ctx.cumulative_pass_nr());
    let since = ctx.data_mut(|data| {
        let state = data.get_temp_mut_or_insert_with(id, || (now, pass));
        if state.1 + 1 < pass {
            state.0 = now;
        }
        state.1 = pass;
        state.0
    });
    let spun = (now - since) as f32;
    if spun >= REELS_STOP.1 {
        return None;
    }
    ctx.request_repaint();
    Some(spun)
}

/// How far something that was just opened has come, about 0 to 1. What is
/// already open when the window appears does not arrive.
pub fn arrival(ctx: &egui::Context, id: egui::Id) -> f32 {
    if !springs(ctx) {
        return 1.0;
    }
    if ctx.cumulative_pass_nr() < 4
        && ctx
            .data(|data| data.get_temp::<(f32, f32, f64)>(id))
            .is_none()
    {
        let time = ctx.input(|input| input.time);
        ctx.data_mut(|data| data.insert_temp(id, (1.0_f32, 0.0_f32, time)));
        return 1.0;
    }
    spring_by(ctx, id, 1.0, CALM)
}

/// Lets the next [`arrival`] of `id` start over, once it is closed.
pub fn forget(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|data| data.remove::<(f32, f32, f64)>(id));
}

/// A menu or window that is open, and the point it grew out of.
type Popped = Vec<(egui::LayerId, egui::Pos2)>;

/// Lets every menu, picker and dialog drawn this frame grow out of the
/// place that was clicked, a dialog out of the middle of the window. Those
/// of `except` see to it themselves. Called once everything is drawn.
pub fn pop_open(ctx: &egui::Context, except: &[egui::Id]) {
    const SMALL: f32 = 0.86;
    let state = egui::Id::unique("spotifast-popped");
    if !springs(ctx) {
        return;
    }
    let screen = ctx.content_rect();
    let open: Vec<(egui::LayerId, egui::Rect)> = ctx.memory(|memory| {
        memory
            .layer_ids()
            .filter(|layer| {
                layer.order == egui::Order::Foreground
                    && !except.contains(&layer.id)
                    && memory.areas().is_visible(layer)
            })
            .filter_map(|layer| Some((layer, memory.area_rect(layer.id)?)))
            .collect()
    });
    let known = ctx.data(|data| data.get_temp::<Popped>(state));
    if open.is_empty() && known.is_none() {
        return;
    }
    let mut known = known.unwrap_or_default();
    known.retain(|(layer, _)| {
        let still = open.iter().any(|(open, _)| open == layer);
        if !still {
            forget(ctx, layer.id.with("pops"));
        }
        still
    });
    let pointer = ctx.pointer_latest_pos();
    for (layer, rect) in &open {
        // A dialog's layer covers the window; its first shape is the dimmed
        // page, which stays.
        let dialog = rect.contains_rect(screen);
        let from = if dialog {
            screen.center()
        } else if let Some((_, from)) = known.iter().find(|(known, _)| known == layer) {
            *from
        } else {
            let from = pointer.map_or(rect.center_top(), |at| rect.clamp(at));
            known.push((*layer, from));
            from
        };
        if dialog && !known.iter().any(|(known, _)| known == layer) {
            known.push((*layer, from));
        }
        let share = spring_by(ctx, layer.id.with("pops"), 1.0, CALM);
        Mark(Some((*layer, usize::from(dialog)))).grow(ctx, from, SMALL + (1.0 - SMALL) * share);
    }
    ctx.data_mut(|data| {
        if known.is_empty() {
            data.remove::<Popped>(state);
        } else {
            data.insert_temp(state, known);
        }
    });
}

/// A scroll to a place over `seconds`, or at once when less motion is asked
/// for.
pub fn scroll(ctx: &egui::Context, seconds: f32) -> egui::style::ScrollAnimation {
    if reduced(ctx) {
        egui::style::ScrollAnimation::none()
    } else {
        egui::style::ScrollAnimation::duration(seconds)
    }
}

#[cfg(windows)]
fn system_reduced(_desktop_animations: Option<bool>) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut enabled: windows_sys::core::BOOL = 1;
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut windows_sys::core::BOOL).cast(),
            0,
        )
    };
    read != 0 && enabled == 0
}

#[cfg(target_os = "macos")]
fn system_reduced(_desktop_animations: Option<bool>) -> bool {
    objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn system_reduced(desktop_animations: Option<bool>) -> bool {
    desktop_animations == Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_is_asked_at_most_once_a_second() {
        let mut motion = Motion::default();
        let start = Instant::now();
        motion.refresh(start, None);
        motion.set(true);
        assert!(!motion.refresh(start + Duration::from_millis(500), None));
        assert!(motion.reduced(), "a fresh answer is kept");
    }

    #[test]
    fn a_change_is_reported_once() {
        let mut motion = Motion::default();
        assert!(motion.set(true));
        assert!(!motion.set(true));
        assert!(motion.set(false));
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn linux_follows_the_desktops_animations_setting() {
        assert!(system_reduced(Some(false)));
        assert!(!system_reduced(Some(true)));
        assert!(!system_reduced(None));
    }

    /// The portal wakes the app once when its switch changes; that answer
    /// applies then, even within a second of the last check.
    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn a_portal_change_applies_within_the_second() {
        let mut motion = Motion::default();
        let start = Instant::now();
        assert!(!motion.refresh(start, Some(true)));
        assert!(motion.refresh(start + Duration::from_millis(100), Some(false)));
        assert!(motion.reduced());
        assert!(
            !motion.refresh(start + Duration::from_millis(200), Some(false)),
            "an unchanged answer waits out the second"
        );
        assert!(motion.refresh(start + Duration::from_millis(300), Some(true)));
        assert!(!motion.reduced());
    }

    #[test]
    fn reduced_motion_turns_egui_easing_off() {
        let ctx = egui::Context::default();
        apply(&ctx, true);
        assert_eq!(ctx.global_style().animation_time, 0.0);
        assert_eq!(
            ctx.global_style().scroll_animation,
            egui::style::ScrollAnimation::none()
        );
        apply(&ctx, false);
        assert_eq!(ctx.global_style().animation_time, ANIMATION_TIME);
        assert_eq!(
            ctx.global_style().scroll_animation,
            egui::style::ScrollAnimation::default()
        );
    }

    /// Runs `body` `frames` times, 60 a second, and answers with the last.
    fn after<T>(ctx: &egui::Context, frames: u32, mut body: impl FnMut(&egui::Context) -> T) -> T {
        let mut last = None;
        for _ in 0..frames {
            let time = ctx.input(|input| input.time) + 1.0 / 60.0;
            let input = egui::RawInput {
                time: Some(time),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| last = Some(body(ui.ctx())));
            output.textures_delta.clear();
        }
        last.expect("a frame")
    }

    /// Every reel ends on its digit, one after the other from the left, all
    /// in under a second, and none jumps on its way.
    #[test]
    fn reels_stop_on_their_digits_one_by_one() {
        for count in 1..=6 {
            let mut before = 0.0;
            for index in 0..count {
                for digit in 0..10 {
                    let reel = Reel::new(index, count, digit);
                    assert!(reel.stops <= REELS_STOP.1 && reel.stops < 1.0);
                    assert_eq!(reel.at(0.0), reel.from);
                    assert_eq!(reel.at(reel.stops), reel.to);
                    assert_eq!(reel.at(9.0).rem_euclid(10.0), digit as f32);
                    let mut last = reel.at(0.0);
                    let mut far = last;
                    for step in 1..=1000 {
                        let at = reel.at(step as f32 / 1000.0);
                        assert!((at - last).abs() < 0.12, "{index} of {count}: {last} {at}");
                        last = at;
                        far = far.max(at);
                    }
                    let over = far - reel.to;
                    assert!((0.1..0.3).contains(&over), "a touch too far: {over}");
                }
                let stops = Reel::new(index, count, 0).stops;
                assert!(stops > before, "one after the other");
                before = stops;
            }
        }
    }

    /// They spin when they come into view, rest while they stay there, and
    /// spin again the next time.
    #[test]
    fn reels_spin_each_time_they_come_into_view() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("reels");
        assert_eq!(after(&ctx, 1, |ctx| reels(ctx, id)), Some(0.0));
        assert!(after(&ctx, 40, |ctx| reels(ctx, id)).is_some());
        assert_eq!(after(&ctx, 20, |ctx| reels(ctx, id)), None);
        assert_eq!(after(&ctx, 60, |ctx| reels(ctx, id)), None);
        after(&ctx, 2, |_| ());
        assert_eq!(after(&ctx, 1, |ctx| reels(ctx, id)), Some(0.0));
    }

    /// A spring goes past its place, comes to rest exactly there, and one
    /// that rests at zero is not kept.
    #[test]
    fn a_spring_swings_and_rests_exactly() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("spring");
        let mut most = 0.0_f32;
        let rest = after(&ctx, 120, |ctx| {
            let value = spring_by(ctx, id, 1.0, LIVELY);
            most = most.max(value);
            value
        });
        assert!(most > 1.05, "it swings: {most}");
        assert_eq!(rest, 1.0);
        assert_eq!(after(&ctx, 120, |ctx| spring_by(ctx, id, 0.0, LIVELY)), 0.0);
        assert!(
            ctx.data(|data| data.get_temp::<(f32, f32, f64)>(id))
                .is_none()
        );
    }

    /// An icon grows out of the one before it, once.
    #[test]
    fn what_changes_comes_out_of_what_was_there() {
        let ctx = egui::Context::default();
        set_springs(&ctx, true);
        let id = egui::Id::unique("swap");
        assert_eq!(after(&ctx, 1, |ctx| swap(ctx, id, 1)), None);
        let (before, share) = after(&ctx, 5, |ctx| swap(ctx, id, 2)).expect("on its way");
        assert_eq!(before, 1);
        assert!(share > 0.0 && share < 1.0);
        assert_eq!(after(&ctx, 30, |ctx| swap(ctx, id, 2)), None);
        assert_eq!(after(&ctx, 1, |ctx| fresh(ctx, id, "a", 0.4)), 1.0);
        assert!(after(&ctx, 3, |ctx| fresh(ctx, id, "b", 0.4)) < 0.5);
        assert_eq!(after(&ctx, 40, |ctx| fresh(ctx, id, "b", 0.4)), 1.0);
    }

    /// The easings start at nothing and end in place.
    #[test]
    fn the_easings_end_in_place() {
        for ease in [slowing, past] {
            assert!(ease(0.0).abs() < 1e-5);
            assert_eq!(ease(1.0), 1.0);
        }
        assert!(past(0.7) > 1.0, "a touch too far");
    }

    /// The views' own animations read the same preference: none with less
    /// motion, their own length otherwise.
    #[test]
    fn the_views_own_animations_follow_the_preference() {
        let ctx = egui::Context::default();
        assert_eq!(seconds(&ctx, 0.3), 0.3, "motion until told otherwise");
        apply(&ctx, true);
        assert_eq!(seconds(&ctx, 0.3), 0.0);
        assert_eq!(scroll(&ctx, 0.45), egui::style::ScrollAnimation::none());
        apply(&ctx, false);
        assert_eq!(seconds(&ctx, 0.3), 0.3);
        assert_eq!(
            scroll(&ctx, 0.45),
            egui::style::ScrollAnimation::duration(0.45)
        );
    }
}
