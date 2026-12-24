//! The listening page: the minutes of a week, its top songs and artists,
//! and how the people the account follows compare.

use egui::{Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Rect, Sense, pos2, vec2};

use crate::api::models::pick_image;
use crate::app::{App, StatsView};
use crate::model::{Action, Dialog, Page, PhoneRow};
use crate::stats::{self, Day, Period, Standing, spoken};
use crate::theme::{self, Icon, Palette};

use super::widgets;

/// Two cards stand side by side from this width on.
const PAIR_FROM: f32 = 760.0;
const GAP: f32 = 16.0;
const PADDING: i8 = 18;
/// Both cards of the first row are at least this tall.
const HERO_HEIGHT: f32 = 324.0;
const CHART_HEIGHT: f32 = 176.0;
/// How many songs and artists are listed.
const LISTED: usize = 5;
/// How many listeners the board shows.
const BOARD: usize = 5;
const ROW: f32 = 54.0;

type Part = fn(&mut App, &mut egui::Ui, &StatsView);

pub fn page(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let view = app.stats_view();
    let (from, to) = view.period.days(view.today);
    ui.add_space(12.0);
    theme::text(ui, "Your listening", theme::bold(30.0), palette.text);
    ui.add_space(4.0);
    theme::text(
        ui,
        between(from, to),
        theme::regular(13.5),
        palette.secondary,
    );
    ui.add_space(14.0);
    let options = Period::ALL.map(|period| (period, period.label()));
    if let Some(period) = widgets::chips(ui, &palette, &options, view.period) {
        app.actions.push(Action::SetStatsPeriod(period));
    }
    ui.add_space(GAP);
    pair(app, ui, &view, [minutes, leaderboard], HERO_HEIGHT);
    ui.add_space(GAP);
    if view.summary.songs.is_empty() {
        widgets::empty_state(
            ui,
            &palette,
            Icon::Music,
            "Nothing heard yet",
            "Play something and your top songs and artists show up here.",
        );
    } else {
        pair(app, ui, &view, [songs, artists], 0.0);
    }
    ui.add_space(14.0);
    let mut note = String::from(
        "Counts what plays while Spotifast is open, plus the songs Spotify reports from your \
         other devices. It lists only the last 50 of those.",
    );
    if let Some(first) = app.stats.first_day().filter(|first| *first > from) {
        note.push_str(&format!(" Counting began on {}.", long_date(first)));
    }
    wrapped(ui, &note, theme::regular(12.0), palette.secondary);
}

/// Two cards beside each other, or below each other in a narrow page.
fn pair(app: &mut App, ui: &mut egui::Ui, view: &StatsView, parts: [Part; 2], height: f32) {
    let width = ui.available_width();
    if width < PAIR_FROM {
        for (index, part) in parts.into_iter().enumerate() {
            if index > 0 {
                ui.add_space(GAP);
            }
            card(app, ui, view, part, 0.0);
        }
        return;
    }
    let side = ((width - GAP) / 2.0).floor();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for part in parts {
            ui.allocate_ui_with_layout(vec2(side, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(side);
                card(app, ui, view, part, height);
            });
        }
    });
}

fn card(app: &mut App, ui: &mut egui::Ui, view: &StatsView, part: Part, height: f32) {
    let palette = app.palette;
    Frame::new()
        .fill(palette.surface)
        .corner_radius(theme::corner(12))
        .inner_margin(Margin::same(PADDING))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height((height - 2.0 * f32::from(PADDING)).max(0.0));
            ui.spacing_mut().item_spacing.y = 4.0;
            part(app, ui, view);
        });
}

fn wrapped(ui: &mut egui::Ui, text: &str, font: egui::FontId, color: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(color)).wrap());
}

fn long_date(day: Day) -> String {
    stats::date_of(day).strftime("%-d %B").to_string()
}

/// "21 to 27 December", or with both months when they differ.
fn between(from: Day, to: Day) -> String {
    let (first, last) = (stats::date_of(from), stats::date_of(to));
    if first.month() == last.month() {
        format!("{} to {}", first.day(), long_date(to))
    } else {
        format!("{} to {}", long_date(from), long_date(to))
    }
}

/// "1,234", so a big week reads at a glance.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// How this stretch compares with the one before, once there is one.
fn change(ms: u64, before: u64, period: Period) -> Option<String> {
    if before < 60_000 {
        return None;
    }
    let than = match period {
        Period::ThisWeek => "the same days last week",
        Period::LastWeek => "the week before",
        Period::FourWeeks => "the 4 weeks before",
    };
    let ratio = ms as f64 / before as f64;
    if ratio >= 3.0 {
        return Some(format!("{ratio:.0} times as much as {than}"));
    }
    let percent = ((ratio - 1.0) * 100.0).round() as i64;
    Some(match percent {
        0 => format!("About the same as {than}"),
        1.. => format!("{percent}% more than {than}"),
        _ => format!("{}% less than {than}", -percent),
    })
}

fn minutes(app: &mut App, ui: &mut egui::Ui, view: &StatsView) {
    let palette = app.palette;
    let ms = view.summary.ms;
    theme::text(ui, "Minutes listened", theme::semibold(14.0), palette.text);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        widgets::rolling(
            ui,
            view.period.label(),
            &grouped(ms / 60_000),
            theme::bold(44.0),
            palette.text,
        );
        if ms >= 60 * 60_000 {
            theme::text(ui, spoken(ms), theme::regular(14.0), palette.secondary);
        }
    });
    let line = change(ms, view.before_ms, view.period).unwrap_or_else(|| {
        format!(
            "{}, {}",
            plural(view.summary.songs.len(), "song", "songs"),
            plural(view.summary.artists.len(), "artist", "artists"),
        )
    });
    // Spotify's own count of the same week, once it was typed in.
    let phone = match view.period {
        Period::ThisWeek => Some(view.today),
        Period::LastWeek => Some(view.today - 7),
        Period::FourWeeks => None,
    }
    .and_then(|day| app.stats.my_phone_total(stats::week_of(day)));
    let line = match phone {
        Some(phone) => format!(
            "{line} \u{b7} {} min on your phone",
            grouped(phone / 60_000)
        ),
        None => line,
    };
    theme::text(ui, line, theme::regular(13.0), palette.secondary);
    ui.add_space(10.0);
    day_bars(ui, &palette, &view.summary.days, view.today);
}

/// One bar for each day, the longest with its time above it.
fn day_bars(ui: &mut egui::Ui, palette: &Palette, days: &[(Day, u64)], today: Day) {
    const LABELS: f32 = 20.0;
    const VALUE: f32 = 18.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), CHART_HEIGHT), Sense::hover());
    let total: u64 = days.iter().map(|(_, ms)| ms).sum();
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Image,
            true,
            format!("Listening by day, {} in all", spoken(total)),
        )
    });
    if days.is_empty() || !ui.is_rect_visible(rect) {
        return;
    }
    let base = rect.bottom() - LABELS;
    let room = base - rect.top() - VALUE;
    let slot = rect.width() / days.len() as f32;
    let width = (slot * 0.6).clamp(3.0, 28.0);
    let most = days.iter().map(|(_, ms)| *ms).max().unwrap_or(0);
    let peak = days.iter().position(|(_, ms)| *ms == most && most > 0);
    let hovered = response
        .hover_pos()
        .map(|at| (((at.x - rect.left()) / slot) as usize).min(days.len() - 1));
    let painter = ui.painter();
    let round = theme::rounded(4.0).min(width / 2.0) as u8;
    for (index, (day, ms)) in days.iter().enumerate() {
        let x = rect.left() + slot * (index as f32 + 0.5);
        let share = if most == 0 {
            0.0
        } else {
            *ms as f32 / most as f32
        };
        // Switching weeks glides from one shape to the other.
        let share = ui.ctx().animate_value_with_time(
            response.id.with((days.len(), index)),
            share,
            crate::motion::seconds(ui.ctx(), 0.3),
        );
        let height = if *ms > 0 {
            (share * room).max(3.0)
        } else {
            share * room
        };
        if height > 0.5 {
            let bar = Rect::from_min_max(
                pos2(x - width / 2.0, base - height),
                pos2(x + width / 2.0, base),
            );
            let corners = CornerRadius {
                nw: round,
                ne: round,
                sw: 0,
                se: 0,
            };
            let color = if hovered == Some(index) {
                palette.accent_hover
            } else {
                palette.accent
            };
            painter.rect_filled(bar, corners, color);
        }
        if *ms > 0 && (hovered == Some(index) || (hovered.is_none() && peak == Some(index))) {
            let galley =
                painter.layout_no_wrap(spoken(*ms), theme::medium(11.5), palette.secondary);
            // Kept inside the card at either end.
            let half = galley.size().x / 2.0;
            let left = (x - half).clamp(rect.left(), (rect.right() - 2.0 * half).max(rect.left()));
            painter.galley(
                pos2(left, base - height - galley.size().y - 2.0),
                galley,
                palette.secondary,
            );
        }
        let date = stats::date_of(*day);
        let label = if days.len() <= 7 {
            Some(date.strftime("%a").to_string())
        } else {
            (stats::week_of(*day) == *day).then(|| date.strftime("%-d %b").to_string())
        };
        if let Some(label) = label {
            let (font, color) = if *day == today {
                (theme::semibold(11.5), palette.text)
            } else {
                (theme::regular(11.5), palette.secondary)
            };
            painter.text(
                pos2(x, rect.bottom()),
                Align2::CENTER_BOTTOM,
                label,
                font,
                color,
            );
        }
    }
    painter.hline(
        rect.x_range(),
        base,
        egui::Stroke::new(1.0, palette.outline),
    );
    if let Some((day, ms)) = hovered.and_then(|index| days.get(index)) {
        let text = format!(
            "{}: {}",
            stats::date_of(*day).strftime("%A %-d %B"),
            spoken(*ms)
        );
        response.on_hover_text_at_pointer(text);
    }
}

fn leaderboard(app: &mut App, ui: &mut egui::Ui, view: &StatsView) {
    let palette = app.palette;
    let monday = stats::week_of(view.today);
    let (title, week) = match view.period {
        Period::LastWeek => ("Top listeners last week", monday - 7),
        _ => ("Top listeners this week", monday),
    };
    let standings = app.stats.leaderboard(week);
    let current = week == monday;
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        theme::text(ui, title, theme::semibold(14.0), palette.text);
        if current && standings.len() > 1 {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::soft_button(ui, &palette, None, "Match your phone", false).clicked() {
                    app.actions.push(Action::ShowDialog(Dialog::MatchPhone {
                        rows: phone_rows(&standings),
                        reading: None,
                        error: None,
                    }));
                    app.actions.push(Action::ReadPhone);
                }
            });
        }
    });
    ui.add_space(4.0);
    if standings.len() == 1 && !app.local_ready {
        wrapped(
            ui,
            "See who listens the most: you, or the people you follow on Spotify. Connect \
             Spotify once and their time starts counting.",
            theme::regular(13.0),
            palette.secondary,
        );
        ui.add_space(10.0);
        super::settings::spotify_access_control(app, ui);
        return;
    }
    let most = standings.first().map_or(1, |standing| standing.ms.max(1));
    for (index, standing) in standings.iter().enumerate().take(BOARD) {
        listener(app, ui, index + 1, standing, most, current);
    }
    // Outside the top five the account still sees where it stands.
    if let Some((index, me)) = standings
        .iter()
        .enumerate()
        .skip(BOARD)
        .find(|(_, standing)| standing.me)
    {
        listener(app, ui, index + 1, me, most, current);
    }
    ui.add_space(4.0);
    let note = if standings.len() == 1 {
        "Nobody else yet. People you follow show up once they share their listening activity \
         in Spotify's settings."
            .to_string()
    } else {
        counted_since(app.stats.watched(week), app.stats.matched_at(week))
    };
    wrapped(ui, &note, theme::regular(12.0), palette.secondary);
}

fn phone_rows(standings: &[Standing]) -> Vec<PhoneRow> {
    standings
        .iter()
        .map(|standing| PhoneRow {
            uri: standing.uri.clone(),
            name: if standing.me {
                "You".to_string()
            } else {
                standing.name.clone()
            },
            now: grouped(standing.ms / 60_000),
            minutes: String::new(),
        })
        .collect()
}

/// Why the board's times are what they are.
fn counted_since(watched: Option<stats::Watched>, matched_at: Option<i64>) -> String {
    let when = |at: i64| {
        let at = jiff::Timestamp::from_second(at).ok()?;
        let at = at.to_zoned(jiff::tz::TimeZone::system());
        Some(at.strftime("%A at %H:%M").to_string())
    };
    if let Some(at) = matched_at.and_then(when) {
        return format!(
            "Matched to your phone on {at}, and counted on from there while Spotifast is open. \
             If they drift apart, match them again."
        );
    }
    let began = watched
        .and_then(|watched| when(watched.from))
        .map(|at| format!("Everyone started at 0 on {at}. "))
        .unwrap_or_default();
    format!(
        "{began}Spotify shows the full minutes only on your phone. Match them here to count on \
         from there."
    )
}

/// What a listener is up to: the song playing now, or when the last one was.
fn doing(app: &App, standing: &Standing) -> Option<(String, bool)> {
    if standing.me {
        return app
            .now_playing()
            .filter(|now| now.playing)
            .map(|now| (now.title, true));
    }
    let now = jiff::Timestamp::now();
    let friend = app
        .friends
        .get()?
        .iter()
        .find(|friend| friend.user_uri == standing.uri)?;
    Some(if stats::is_playing(friend, now) {
        (friend.track_name.clone(), true)
    } else {
        (
            super::friends::when(app.locale, friend.timestamp_ms, now),
            false,
        )
    })
}

/// A listener's place, name and time, with a bar against the first place.
fn listener(
    app: &App,
    ui: &mut egui::Ui,
    rank: usize,
    standing: &Standing,
    most: u64,
    current: bool,
) {
    const AVATAR: f32 = 30.0;
    const HEIGHT: f32 = 38.0;
    let palette = app.palette;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let name = if standing.me {
        "You"
    } else {
        standing.name.as_str()
    };
    // Whole minutes, as the phone shows them.
    let time = format!("{} min", grouped(standing.ms / 60_000));
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{rank}. {name}, {time}"))
    });
    let doing = current.then(|| doing(app, standing)).flatten();
    if !ui.is_rect_visible(rect) {
        return;
    }
    if standing.me {
        // Found at a glance in any theme, grey ones included.
        ui.painter().rect_filled(
            rect.expand2(vec2(8.0, 0.0)),
            theme::corner(8),
            palette.surface_active,
        );
    }
    let ink = if standing.me {
        palette.text
    } else {
        palette.secondary
    };
    ui.painter().text(
        pos2(rect.left() + 8.0, rect.center().y),
        Align2::CENTER_CENTER,
        rank.to_string(),
        theme::semibold(13.0),
        ink,
    );
    let avatar = Rect::from_center_size(
        pos2(rect.left() + 24.0 + AVATAR / 2.0, rect.center().y),
        vec2(AVATAR, AVATAR),
    );
    let mine = app
        .user
        .as_ref()
        .and_then(|user| pick_image(&user.images, app.art_px(AVATAR)));
    let image = if standing.me {
        mine
    } else {
        standing.image.as_deref()
    };
    widgets::paint_cover(
        ui,
        &palette,
        image,
        avatar,
        AVATAR / 2.0,
        Icon::User,
        Some(app.backend.art()),
    );
    let left = avatar.right() + 10.0;
    let painter = ui.painter();
    let time = painter.layout_no_wrap(time, theme::medium(12.5), ink);
    let time_width = time.size().x;
    painter.galley(pos2(rect.right() - time_width, rect.top() + 4.0), time, ink);
    let name_width = line(
        ui,
        name,
        theme::semibold(13.0),
        palette.text,
        pos2(left, rect.top() + 3.0),
        rect.right() - time_width - 10.0 - left,
    );
    if let Some((what, live)) = doing.filter(|(what, _)| !what.is_empty()) {
        let mut at = left + name_width.min(rect.right() - time_width - 10.0 - left) + 10.0;
        if live {
            let sign = Rect::from_center_size(pos2(at + 5.0, rect.top() + 12.0), vec2(10.0, 10.0));
            theme::paint_icon(ui, Icon::Volume2, sign, 11.0, palette.accent);
            at += 16.0;
        }
        line(
            ui,
            &what,
            theme::regular(12.0),
            ink,
            pos2(at, rect.top() + 4.0),
            rect.right() - time_width - 12.0 - at,
        );
    }
    // The bar keeps to one colour each: the accent is always the account.
    let track = Rect::from_min_max(
        pos2(left, rect.bottom() - 10.0),
        pos2(rect.right(), rect.bottom() - 5.0),
    );
    let round = theme::rounded(2.5) as u8;
    painter.rect_filled(
        track,
        round,
        if standing.me {
            palette.outline
        } else {
            palette.surface_active
        },
    );
    let share = ui.ctx().animate_value_with_time(
        egui::Id::unique(("listener", &standing.uri)),
        (standing.ms as f32 / most as f32).clamp(0.0, 1.0),
        crate::motion::seconds(ui.ctx(), 0.4),
    );
    if standing.ms > 0 {
        let color = if standing.me {
            palette.mark()
        } else {
            palette.secondary
        };
        let width = (track.width() * share).max(5.0);
        painter.rect_filled(
            Rect::from_min_size(track.min, vec2(width, track.height())),
            round,
            color,
        );
    }
}

/// One cut line of text, painted at `at`.
fn line(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    at: egui::Pos2,
    width: f32,
) -> f32 {
    let galley = crate::bidi::layout(
        ui.painter(),
        text,
        font,
        color,
        width.max(0.0),
        1,
        Some(crate::bidi::ELLIPSIS),
    );
    let shown = galley.size().x;
    ui.painter().galley(at, galley, color);
    shown
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// What one row of a list shows.
struct Entry<'a> {
    rank: usize,
    image: Option<&'a str>,
    round: bool,
    title: &'a str,
    under: String,
    value: String,
    value_under: String,
    /// What a click does, for a screen reader.
    label: String,
    icon: Icon,
}

/// A row with a picture, two lines, and its count at the end. The play sign
/// shows on hover where a click plays.
fn entry(app: &App, ui: &mut egui::Ui, entry: &Entry<'_>) -> egui::Response {
    const PICTURE: f32 = 40.0;
    let palette = app.palette;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), &entry.label)
    });
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let lit = response.hovered() || response.has_focus();
    if lit {
        ui.painter().rect_filled(
            rect.expand2(vec2(8.0, 0.0)),
            theme::corner(8),
            palette.surface_hover,
        );
    }
    ui.painter().text(
        pos2(rect.left() + 9.0, rect.center().y),
        Align2::CENTER_CENTER,
        entry.rank.to_string(),
        theme::semibold(13.0),
        palette.secondary,
    );
    let picture = Rect::from_center_size(
        pos2(rect.left() + 28.0 + PICTURE / 2.0, rect.center().y),
        vec2(PICTURE, PICTURE),
    );
    let radius = if entry.round {
        PICTURE / 2.0
    } else {
        theme::rounded(4.0)
    };
    let fallback = if entry.round { Icon::User } else { Icon::Music };
    widgets::paint_cover(
        ui,
        &palette,
        entry.image,
        picture,
        radius,
        fallback,
        Some(app.backend.art()),
    );
    if lit && !entry.round {
        ui.painter()
            .rect_filled(picture, radius as u8, Color32::from_black_alpha(140));
        theme::paint_icon(ui, entry.icon, picture, 16.0, Color32::WHITE);
    }
    let painter = ui.painter();
    let value = painter.layout_no_wrap(entry.value.clone(), theme::semibold(13.0), palette.text);
    let under = painter.layout_no_wrap(
        entry.value_under.clone(),
        theme::regular(12.0),
        palette.secondary,
    );
    let end = value.size().x.max(under.size().x);
    let (top, below) = (rect.center().y - 18.0, rect.center().y + 2.0);
    painter.galley(
        pos2(rect.right() - value.size().x, top),
        value,
        palette.text,
    );
    painter.galley(
        pos2(rect.right() - under.size().x, below),
        under,
        palette.secondary,
    );
    let left = picture.right() + 12.0;
    let width = rect.right() - end - 12.0 - left;
    line(
        ui,
        entry.title,
        theme::semibold(13.5),
        palette.text,
        pos2(left, top),
        width,
    );
    line(
        ui,
        &entry.under,
        theme::regular(12.5),
        palette.secondary,
        pos2(left, below),
        width,
    );
    theme::focus_ring(ui, &response);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn songs(app: &mut App, ui: &mut egui::Ui, view: &StatsView) {
    let palette = app.palette;
    let songs = &view.summary.songs;
    let uris = || songs.iter().map(|song| song.uri.clone()).collect();
    let mut play = None;
    ui.horizontal(|ui| {
        theme::text(ui, "Top songs", theme::semibold(14.0), palette.text);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::soft_button(ui, &palette, Some(Icon::PlayFilled), "Play", false).clicked() {
                play = Some(0);
            }
        });
    });
    for (index, song) in songs.iter().enumerate().take(LISTED) {
        let shown = Entry {
            rank: index + 1,
            image: song.song.cover.as_deref(),
            round: false,
            title: &song.song.name,
            under: song.song.artist.clone(),
            value: plural(song.plays as usize, "play", "plays"),
            value_under: spoken(song.ms),
            label: format!("Play {}", song.song.name),
            icon: Icon::PlayFilled,
        };
        if entry(app, ui, &shown).clicked() {
            play = u32::try_from(index).ok();
        }
    }
    if let Some(index) = play {
        app.actions.push(Action::PlayUris {
            uris: uris(),
            index,
        });
    }
}

fn artists(app: &mut App, ui: &mut egui::Ui, view: &StatsView) {
    let palette = app.palette;
    ui.horizontal(|ui| {
        // As tall as the songs' title row, so both lists line up.
        ui.set_min_height(28.0);
        theme::text(ui, "Top artists", theme::semibold(14.0), palette.text);
    });
    let mut open = None;
    for (index, artist) in view.summary.artists.iter().enumerate().take(LISTED) {
        let picture = artist
            .id
            .as_deref()
            .and_then(|id| app.known_artist(id))
            .and_then(|known| pick_image(&known.images, app.art_px(40.0)));
        let shown = Entry {
            rank: index + 1,
            image: picture.or(artist.cover.as_deref()),
            round: true,
            title: &artist.name,
            under: plural(artist.songs, "song", "songs"),
            value: spoken(artist.ms),
            value_under: plural(artist.plays as usize, "play", "plays"),
            label: format!("Open {}", artist.name),
            icon: Icon::User,
        };
        if entry(app, ui, &shown).clicked() {
            open = artist.id.clone();
        }
    }
    if let Some(id) = open {
        app.actions.push(Action::Open(Page::Artist(id)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_name_each_month_once() {
        let day = |month, day| stats::day_of(jiff::civil::date(2026, month, day));
        assert_eq!(between(day(12, 21), day(12, 27)), "21 to 27 December");
        assert_eq!(
            between(day(11, 30), day(12, 6)),
            "30 November to 6 December"
        );
    }

    #[test]
    fn a_change_is_told_only_against_something() {
        let hour = 60 * 60_000;
        assert_eq!(change(hour, 0, Period::ThisWeek), None);
        assert_eq!(
            change(3 * hour, 2 * hour, Period::ThisWeek).unwrap(),
            "50% more than the same days last week"
        );
        assert_eq!(
            change(hour, 2 * hour, Period::LastWeek).unwrap(),
            "50% less than the week before"
        );
        assert_eq!(
            change(8 * hour, 2 * hour, Period::FourWeeks).unwrap(),
            "4 times as much as the 4 weeks before"
        );
        assert_eq!(grouped(1_234_567), "1,234,567");
        assert_eq!(grouped(999), "999");
    }

    #[test]
    fn the_board_says_since_when_it_counts() {
        let from = jiff::Timestamp::now().as_second();
        let watched = Some(stats::Watched { from, ms: 0 });
        let said = counted_since(watched, None);
        assert!(said.starts_with("Everyone started at 0 on "), "{said}");
        let said = counted_since(watched, Some(from));
        assert!(said.starts_with("Matched to your phone on "), "{said}");
        assert!(counted_since(None, None).starts_with("Spotify shows the full"));
    }
}
