//! The Now playing panel: the song's cover, its words, its artist, who made
//! it, and what comes next, on cards in the light of the cover.

use egui::{Color32, Frame, Margin, Sense, UiBuilder, pos2, vec2};

use crate::api::models::pick_image;
use crate::app::{App, NowPlaying};
use crate::i18n::{gettext, ngettext};
use crate::model::{Action, Loadable, Page};
use crate::session_reads::{ArtistAbout, Credit};
use crate::theme::{self, Icon, Palette};
use crate::util;

use super::widgets;

const CARD_GAP: f32 = 12.0;
const CARD_PADDING: i8 = 14;
/// The part of the words the Lyrics card shows, and how they are set.
const LYRICS_HEIGHT: f32 = 176.0;
const LINE_SIZE: f32 = 17.0;
const LINE_GAP: f32 = 9.0;
/// How long the words take to move on and to light up.
const LINE_SECONDS: f32 = 0.3;
/// The rows of the biography a card has room for.
const BIOGRAPHY_ROWS: usize = 4;
/// How many of the people behind a song are listed at first.
const CREDITS: usize = 5;
/// How many of the songs to come are listed.
const UP_NEXT: usize = 3;

pub fn side_panel(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let fit = super::yielding_panel(
        ui,
        "now-playing-panel",
        theme::SIDE_PANEL_MIN_WIDTH..=560.0,
        app.settings.queue_width,
        ui.available_width() - super::topbar::least_width(ui.ctx()),
    );
    let glass = theme::Glass::of(ui.ctx());
    let panel = egui::Panel::right("now-playing-panel")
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
        let close = heading(
            ui,
            &palette,
            &gettext(locale, "Now playing"),
            theme::bold(16.0),
            Icon::X,
            &gettext(locale, "Close"),
        );
        if close {
            app.actions.push(Action::ToggleNowPlayingPanel);
        }
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .id_salt("now-playing-panel-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| contents(app, ui));
    });
    // It shares the Queue panel's width, as Listening activity does.
    let width = response.response.rect.width();
    if (width - app.settings.queue_width).abs() > 1.0
        && super::panel_width_chosen(ui, "now-playing-panel", &fit)
    {
        app.settings.queue_width = width;
        app.actions.push(Action::SettingsChanged);
    }
}

/// A title with a button at the far end. Says whether it was pressed.
fn heading(
    ui: &mut egui::Ui,
    palette: &Palette,
    title: &str,
    font: egui::FontId,
    icon: Icon,
    label: &str,
) -> bool {
    let mut pressed = false;
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| theme::text(ui, title, font, palette.text),
        |ui| {
            pressed = theme::icon_button(ui, icon, 16.0, palette.secondary, palette.text, label)
                .clicked();
        },
    );
    pressed
}

fn contents(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let Some(now) = app.now_playing() else {
        widgets::empty_state(
            ui,
            &palette,
            Icon::Music,
            &gettext(locale, "Nothing playing"),
            &gettext(locale, "Pick a song, album, or playlist"),
        );
        return;
    };
    // The cover's own colour, also where the accent keeps to the theme's.
    let tint = app.tint_for(now.art_small.as_deref().or(now.art_url.as_deref()));
    let bright = eased(ui.ctx(), "bright", lit(&palette, tint, 1.0));
    let calm = eased(ui.ctx(), "calm", lit(&palette, tint, 0.45));
    song(app, ui, &now);
    ui.add_space(16.0);
    lyrics(app, ui, &now, bright);
    let facts = app
        .song_facts
        .as_ref()
        .filter(|(song, _)| *song == now.uri)
        .map(|(_, found)| found.clone());
    match facts {
        Some(Loadable::Loaded(facts)) => {
            about(app, ui, &now, &facts.artist, calm);
            credits(app, ui, &facts.credits, calm);
        }
        Some(Loadable::Loading) => widgets::loading_row(ui, &palette, locale),
        _ => {}
    }
    up_next(app, ui, calm);
}

/// A card's fill in the light of the cover, `share` of it: deep enough on a
/// dark theme and pale enough on a light one for the words on it.
fn lit(palette: &Palette, tint: Option<Color32>, share: f32) -> Color32 {
    const DEEP: f32 = 62.0;
    const PALE: f32 = 226.0;
    let plain = Color32::from_gray(if palette.dark { 26 } else { 238 });
    let Some(tint) = tint else {
        return plain;
    };
    let light =
        0.299 * f32::from(tint.r()) + 0.587 * f32::from(tint.g()) + 0.114 * f32::from(tint.b());
    let held = if palette.dark {
        let keep = (DEEP / light.max(1.0)).min(1.0);
        [tint.r(), tint.g(), tint.b()].map(|part| f32::from(part) * keep)
    } else {
        let lift = ((PALE - light) / (255.0 - light).max(1.0)).clamp(0.0, 1.0);
        [tint.r(), tint.g(), tint.b()].map(|part| {
            let part = f32::from(part);
            part + (255.0 - part) * lift
        })
    };
    let [r, g, b] = held.map(|part| part.round().clamp(0.0, 255.0) as u8);
    super::blend(plain, Color32::from_rgb(r, g, b), share)
}

/// `color` as it takes over from the last song's.
fn eased(ctx: &egui::Context, key: &str, color: Color32) -> Color32 {
    let seconds = crate::motion::seconds(ctx, 0.35);
    let [r, g, b] = [color.r(), color.g(), color.b()];
    let part = |index: usize, value: u8| {
        let id = egui::Id::unique(("now-playing-card", key)).with(index);
        ctx.animate_value_with_time(id, f32::from(value), seconds)
            .round() as u8
    };
    Color32::from_rgb(part(0, r), part(1, g), part(2, b))
}

fn card<R>(ui: &mut egui::Ui, fill: Color32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let inner = Frame::new()
        .fill(fill)
        .corner_radius(theme::corner(10))
        .inner_margin(Margin::same(CARD_PADDING))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner;
    ui.add_space(CARD_GAP);
    inner
}

/// The cover, the title and the artists, each opening its page, and the heart.
fn song(app: &mut App, ui: &mut egui::Ui, now: &NowPlaying) {
    let palette = app.palette;
    let page = match (&now.album_id, &now.show_id) {
        (Some(id), _) => Some(Page::Album(id.clone())),
        (None, Some(id)) => Some(Page::Show(id.clone())),
        (None, None) => None,
    };
    let side = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(side), Sense::click());
    widgets::playing_cover(
        ui,
        &palette,
        app.backend.art(),
        "now-playing-panel",
        app.small_art(now, side),
        rect,
        10.0,
    );
    let mut open = response.clicked().then(|| page.clone()).flatten();
    if page.is_some() {
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    ui.add_space(12.0);
    let mut heart = false;
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| {
            if theme::link(ui, &now.title, theme::bold(20.0), palette.text).clicked() {
                open = page.clone();
            }
        },
        |ui| {
            if now.is_episode {
                return;
            }
            let saved = app.heart(&now.uri).unwrap_or(false);
            let (icon, color, hover, mut label) = if saved {
                (
                    Icon::HeartFilled,
                    palette.accent,
                    palette.accent_hover,
                    gettext(app.locale, "Remove from Liked Songs"),
                )
            } else {
                (
                    Icon::Heart,
                    palette.secondary,
                    palette.text,
                    gettext(app.locale, "Save to Liked Songs"),
                )
            };
            if let Some(playlist) = app.heart_playlist(&now.uri) {
                label = widgets::heart_playlist_label(&playlist).into();
            }
            heart = theme::icon_button(ui, icon, 20.0, color, hover, &label).clicked();
        },
    );
    if heart {
        app.actions.push(Action::ToggleHeart(now.uri.clone()));
    }
    let font = theme::regular(14.0);
    if now.artists.is_empty() {
        theme::text(ui, &now.subtitle, font, palette.secondary);
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, artist) in now.artists.iter().enumerate() {
                if index > 0 {
                    theme::text(ui, ", ", font.clone(), palette.secondary);
                }
                match &artist.id {
                    Some(id) => {
                        if theme::link(ui, &artist.name, font.clone(), palette.secondary).clicked()
                        {
                            open = Some(Page::Artist(id.clone()));
                        }
                    }
                    None => {
                        theme::text(ui, &artist.name, font.clone(), palette.secondary);
                    }
                }
            }
        });
    }
    if let Some(page) = open {
        app.actions.push(Action::Open(page));
    }
}

/// A few lines of the words, the one being sung brighter and followed along.
fn lyrics(app: &mut App, ui: &mut egui::Ui, now: &NowPlaying, fill: Color32) {
    let palette = app.palette;
    let locale = app.locale;
    let words = match &app.lyrics {
        Loadable::Loaded(Some(words))
            if !words.instrumental
                && !words.lines.is_empty()
                && app.lyrics_uri.as_deref() == Some(now.uri.as_str()) =>
        {
            words
        }
        _ => return,
    };
    let all = card(ui, fill, |ui| {
        let all = heading(
            ui,
            &palette,
            &gettext(locale, "Lyrics"),
            theme::semibold(14.0),
            Icon::Expand,
            "Show all lyrics",
        );
        ui.add_space(6.0);
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), LYRICS_HEIGHT), Sense::hover());
        if !ui.is_rect_visible(rect) {
            return all;
        }
        let ctx = ui.ctx().clone();
        let seconds = crate::motion::seconds(&ctx, LINE_SECONDS);
        let id = egui::Id::unique(("now-playing-words", &now.uri));
        let active = words.active_line(now.position_ms);
        let mut bottom = 0.0;
        let mut before = 0.0;
        let mut target = 0.0;
        let mut lines = Vec::with_capacity(words.lines.len());
        for (index, line) in words.lines.iter().enumerate() {
            // A timed line with no words is the band playing on.
            let text = if line.text.is_empty() && words.synced {
                "\u{266a}"
            } else {
                &line.text
            };
            let galley = crate::bidi::layout(
                ui.painter(),
                text,
                theme::bold(LINE_SIZE),
                palette.text,
                rect.width(),
                usize::MAX,
                None,
            );
            let top = bottom;
            bottom += galley.size().y + LINE_GAP;
            // The line sung before stays above the one being sung.
            if active == Some(index) {
                target = before;
            }
            before = top;
            lines.push((top, galley));
        }
        // Words without timing go by the clock.
        if !words.synced && now.duration_ms > 0 {
            let played = now.position_ms as f32 / now.duration_ms as f32;
            target = bottom * played - rect.height() / 3.0;
        }
        // Wake for the next line, as the Lyrics panel does.
        if now.playing
            && words.synced
            && let Some(next) = words
                .lines
                .iter()
                .filter_map(|line| line.at_ms)
                .find(|at| *at > now.position_ms)
        {
            let wait = u64::from(next - now.position_ms);
            ctx.request_repaint_after(std::time::Duration::from_millis(wait));
        }
        let target = target.min(bottom - LINE_GAP - rect.height()).max(0.0);
        let scrolled = ctx.animate_value_with_time(id, target, seconds);
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        for (index, (top, galley)) in lines.into_iter().enumerate() {
            let height = galley.size().y;
            let top = rect.top() + top - scrolled;
            let inside = (top + height - rect.top()).min(rect.bottom() - top) / height.max(1.0);
            if inside <= 0.0 {
                continue;
            }
            let sung = ctx.animate_bool_with_time(id.with(index), active == Some(index), seconds);
            // Lines fade as they pass the card's edges.
            let shown = (0.55 + 0.45 * sung) * inside.min(1.0).powi(2);
            let left = if crate::bidi::is_rtl(galley.text()) {
                rect.right() - galley.size().x
            } else {
                rect.left()
            };
            painter.galley_with_override_text_color(
                pos2(left, top),
                galley,
                palette.text.gamma_multiply(shown),
            );
        }
        all
    });
    if all {
        app.actions.push(Action::ToggleLyricsPanel);
    }
}

/// The artist's picture, listeners and biography. The card opens their page.
fn about(app: &mut App, ui: &mut egui::Ui, now: &NowPlaying, about: &ArtistAbout, fill: Color32) {
    let Some(id) = now.artists.first().and_then(|artist| artist.id.clone()) else {
        return;
    };
    if about.biography.is_empty() && about.picture.is_empty() && about.monthly_listeners.is_none() {
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    let response = card(ui, fill, |ui| {
        let sensed = UiBuilder::new().sense(Sense::click());
        ui.scope_builder(sensed, |ui| {
            theme::text(ui, "About the artist", theme::semibold(14.0), palette.text);
            ui.add_space(6.0);
            let width = ui.available_width();
            if let Some(url) = pick_image(&about.picture, app.art_px(width)) {
                let height = (width * 0.62).min(260.0);
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                widgets::paint_picture(ui, &palette, url, rect, 8.0, app.backend.art());
                ui.add_space(6.0);
            }
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    theme::text(ui, &about.name, theme::bold(17.0), palette.text);
                    if about.verified {
                        theme::icon(ui, Icon::BadgeCheck, 16.0, palette.accent)
                            .on_hover_text("Verified by Spotify");
                    }
                },
                |ui| super::artist::follow_button(app, ui, &format!("spotify:artist:{id}")),
            );
            if let Some(count) = about.monthly_listeners {
                theme::text(
                    ui,
                    monthly_listeners(locale, count),
                    theme::regular(13.0),
                    palette.secondary,
                );
            }
            if !about.biography.is_empty() {
                ui.add_space(4.0);
                biography(ui, &palette, &about.biography, BIOGRAPHY_ROWS);
            }
        })
        .response
    });
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Open {}", about.name))
    });
    theme::focus_ring(ui, &response);
    if response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        app.actions.push(Action::Open(Page::Artist(id)));
    }
}

/// "776,200 monthly listeners".
pub(super) fn monthly_listeners(locale: crate::i18n::Locale, count: u64) -> String {
    ngettext(
        locale,
        // Translators: {count} is the number of people who listened
        // to an artist in the last 28 days, as Spotify counts them.
        "{count} monthly listener",
        "{count} monthly listeners",
        u32::try_from(count).unwrap_or(u32::MAX),
    )
    .replace("{count}", &util::format_count(count))
}

/// The biography on at most `rows` rows. Says whether that was all of it.
pub(super) fn biography(ui: &mut egui::Ui, palette: &Palette, text: &str, rows: usize) -> bool {
    let galley = crate::bidi::layout(
        ui.painter(),
        text,
        theme::regular(13.0),
        palette.secondary,
        ui.available_width(),
        rows,
        Some('…'),
    );
    let whole = !galley.elided;
    ui.add(
        egui::Label::new(galley)
            .selectable(false)
            .sense(Sense::hover()),
    );
    whole
}

/// Who made the song, and as what.
fn credits(app: &mut App, ui: &mut egui::Ui, credits: &[Credit], fill: Color32) {
    if credits.is_empty() {
        return;
    }
    let palette = app.palette;
    let all_id = egui::Id::unique("now-playing-all-credits");
    let mut all = ui
        .data(|data| data.get_temp::<bool>(all_id))
        .unwrap_or(false);
    card(ui, fill, |ui| {
        theme::text(ui, "Credits", theme::semibold(14.0), palette.text);
        ui.add_space(2.0);
        let shown = if all { credits.len() } else { CREDITS };
        for credit in credits.iter().take(shown) {
            ui.add_space(4.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            match &credit.artist_id {
                Some(id) => {
                    if theme::link(ui, &credit.name, theme::medium(14.0), palette.text).clicked() {
                        app.actions.push(Action::Open(Page::Artist(id.clone())));
                    }
                }
                None => {
                    theme::text(ui, &credit.name, theme::medium(14.0), palette.text);
                }
            }
            if !credit.roles.is_empty() {
                theme::text(
                    ui,
                    credit.roles.join(" • "),
                    theme::regular(12.5),
                    palette.secondary,
                );
            }
        }
        if credits.len() > CREDITS {
            ui.add_space(6.0);
            let label = if all { "Show less" } else { "Show all" };
            if theme::link(ui, label, theme::semibold(13.0), palette.secondary).clicked() {
                all = !all;
                ui.data_mut(|data| data.insert_temp(all_id, all));
            }
        }
    });
}

/// The next few songs, as the queue lists them.
fn up_next(app: &mut App, ui: &mut egui::Ui, fill: Color32) {
    let count = app.queue.get().map_or(0, |queue| queue.queue.len());
    if count == 0 {
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    let queue = card(ui, fill, |ui| {
        let queue = heading(
            ui,
            &palette,
            "Up next",
            theme::semibold(14.0),
            Icon::ListVideo,
            &gettext(locale, "Open the queue"),
        );
        for index in 0..count.min(UP_NEXT) {
            super::queue::queue_row(app, ui, index, true, 0.0);
        }
        queue
    });
    if queue {
        app.actions.push(Action::ToggleQueuePanel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(color: Color32) -> f32 {
        0.299 * f32::from(color.r()) + 0.587 * f32::from(color.g()) + 0.114 * f32::from(color.b())
    }

    #[test]
    fn cards_stay_readable_in_the_light_of_any_cover() {
        for tint in [
            Color32::WHITE,
            Color32::BLACK,
            Color32::from_rgb(255, 230, 0),
            Color32::from_rgb(200, 0, 0),
            Color32::from_rgb(20, 40, 160),
        ] {
            for share in [0.45, 1.0] {
                let dark = lit(&Palette::dark(), Some(tint), share);
                assert!(light(dark) < 70.0, "{tint:?} makes {dark:?}");
                let pale = lit(&Palette::light(), Some(tint), share);
                assert!(light(pale) > 215.0, "{tint:?} makes {pale:?}");
            }
        }
    }
}
