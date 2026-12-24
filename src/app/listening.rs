//! Keeps the listening log: time heard here, plays Spotify reports from
//! other devices, and what friends were seen playing.

use std::sync::Arc;

use super::*;
use crate::stats::{Day, Period, Summary};

/// Listening goes into the log in steps of at least this much.
const LOG_STEP: Duration = Duration::from_secs(5);
/// The most one step may add. A longer one means the computer slept.
const LOG_STEP_MAX: Duration = Duration::from_secs(120);
/// How often Spotify is asked what other devices played. It lists only the
/// last fifty plays, about two and a half hours of songs.
const REPORTS_EVERY: Duration = Duration::from_secs(60 * 60);
/// Opening the page asks again after this long.
const REPORTS_FRESH: Duration = Duration::from_secs(60);
/// How often friends are looked at while their panel is closed.
pub(super) const FRIENDS_SAMPLE: Duration = Duration::from_secs(120);
/// How often what was counted is written down. The app may be ended without
/// a word, when the sound output changes for one.
const SAVE_EVERY: Duration = Duration::from_secs(2 * 60);

/// What the listening page shows, kept until the log or the day changes.
#[derive(Clone)]
pub struct StatsView {
    revision: u64,
    pub period: Period,
    pub today: Day,
    pub summary: Arc<Summary>,
    /// What was heard in the stretch before, as far along as this one.
    pub before_ms: u64,
}

/// Podcasts are listened to as well, but they are not anyone's top song.
fn is_song(uri: &str) -> bool {
    uri.starts_with("spotify:track:") || uri.starts_with("spotify:local:")
}

impl Listening {
    /// All the time heard so far.
    pub(super) fn heard(&self) -> Duration {
        self.listened
            + self
                .playing_since
                .map(|since| since.elapsed())
                .unwrap_or_default()
    }
}

impl App {
    /// Logs what the current song added since the last step. `all` leaves
    /// no rest behind, when it pauses or ends.
    pub(super) fn log_listening(&mut self, now: Option<&NowPlaying>, all: bool) {
        let Some(listening) = &mut self.listening else {
            return;
        };
        let heard = listening.heard();
        let step = heard.saturating_sub(listening.logged);
        let rest = all && !listening.logged.is_zero();
        if (step < LOG_STEP && !rest) || !is_song(&listening.uri) {
            return;
        }
        // The log counts whole milliseconds; the rest waits for the next step.
        let rest = Duration::from_nanos(u64::from(step.subsec_nanos() % 1_000_000));
        listening.logged = heard.saturating_sub(rest);
        let track = match now {
            Some(now) => crate::history::played_track(now),
            // The log knows the song from the steps before.
            None => crate::api::models::Track {
                uri: listening.uri.clone(),
                ..Default::default()
            },
        };
        let ms = u64::try_from(step.min(LOG_STEP_MAX).as_millis()).unwrap_or(0);
        self.stats.hear(
            &track,
            ms,
            jiff::Timestamp::now(),
            &jiff::tz::TimeZone::system(),
        );
        if all {
            self.save_stats();
        } else {
            self.save_stats_if_due();
        }
    }

    /// The song is over: its last seconds go into the log.
    pub(super) fn finish_listening(&mut self) {
        if self.listening.is_some() {
            self.log_listening(None, true);
            self.listening = None;
            self.save_stats();
        }
    }

    pub(super) fn count_play(&mut self, track: &crate::api::models::Track) {
        if is_song(&track.uri) {
            self.stats
                .count(track, jiff::Timestamp::now(), &jiff::tz::TimeZone::system());
        }
        self.save_stats();
    }

    pub(super) fn save_stats(&mut self) {
        self.stats_saved_at = Some(Instant::now());
        self.stats.save(&self.files, &self.dirs.listening_file());
    }

    /// Asks Spotify what was played on other devices.
    pub(super) fn refresh_reports(&mut self) {
        self.stats_reports_at = Some(Instant::now());
        self.backend.api(ApiRequest::RecentlyPlayed {
            who: RecentsFor::Stats,
            generation: 0,
            before: None,
            limit: RECENTS_PAGE,
        });
    }

    /// The listening page is opened.
    pub(super) fn load_stats(&mut self, force: bool) {
        if force
            || self
                .stats_reports_at
                .is_none_or(|at| at.elapsed() >= REPORTS_FRESH)
        {
            self.refresh_reports();
        }
    }

    pub(super) fn refresh_reports_if_due(&mut self, ctx: &egui::Context) {
        match self.stats_reports_at.map(|at| at.elapsed()) {
            Some(elapsed) if elapsed < REPORTS_EVERY => {
                ctx.request_repaint_after(REPORTS_EVERY - elapsed);
            }
            _ => self.refresh_reports(),
        }
    }

    pub(super) fn absorb_reports(&mut self, plays: &[crate::api::models::PlayHistory]) {
        let songs: Vec<crate::api::models::PlayHistory> = plays
            .iter()
            .filter(|play| is_song(&play.track.uri))
            .cloned()
            .collect();
        self.stats.absorb(&songs, &jiff::tz::TimeZone::system());
    }

    /// Adds one look at the friends feed to their week.
    pub(super) fn log_friends(&mut self, friends: &[crate::session_reads::FriendActivity]) {
        self.stats.see_friends(
            friends,
            jiff::Timestamp::now(),
            &jiff::tz::TimeZone::system(),
        );
        self.save_stats_if_due();
    }

    fn save_stats_if_due(&mut self) {
        if self
            .stats_saved_at
            .is_none_or(|at| at.elapsed() >= SAVE_EVERY)
        {
            self.save_stats();
        }
    }

    pub(super) fn match_phone(&mut self, minutes: &[(String, u64)]) {
        let week = crate::stats::week_of(crate::stats::today());
        for (uri, minutes) in minutes {
            self.stats
                .match_phone(week, uri, *minutes, jiff::Timestamp::now());
        }
        self.save_stats();
    }

    /// Reads the minutes off the phone for the dialog that is open.
    pub(super) fn read_phone(&mut self) {
        let Some(Dialog::MatchPhone { reading, error, .. }) = &mut self.dialog else {
            return;
        };
        if reading.is_some() {
            return;
        }
        self.phone_reads += 1;
        *reading = Some(self.phone_reads);
        *error = None;
        self.backend.send(Command::ReadPhone(self.phone_reads));
    }

    /// An answer to a dialog closed since is dropped.
    pub(super) fn receive_phone_minutes(
        &mut self,
        request: u64,
        result: Result<Vec<(String, u64)>, String>,
    ) {
        let Some(Dialog::MatchPhone { reading, error, .. }) = &mut self.dialog else {
            return;
        };
        if *reading != Some(request) {
            return;
        }
        *reading = None;
        match result {
            Ok(minutes) if minutes.iter().any(|(name, _)| name == crate::stats::YOU) => {
                let week = crate::stats::week_of(crate::stats::today());
                self.stats
                    .match_names(week, &minutes, jiff::Timestamp::now());
                self.save_stats();
                self.dialog = None;
                self.toast("Matched to your phone");
            }
            Ok(_) => {
                *error = Some("Set Spotify on your phone to English, then try again.".into());
            }
            Err(reason) => *error = Some(reason),
        }
    }

    /// What the listening page shows, worked out again only when something
    /// was heard since.
    pub fn stats_view(&mut self) -> StatsView {
        let today = crate::stats::today();
        let period = self.stats_period;
        let revision = self.stats.revision();
        if let Some(view) = &self.stats_view
            && (view.revision, view.period, view.today) == (revision, period, today)
        {
            return view.clone();
        }
        let (from, to) = period.days(today);
        let before = period.before(today);
        let view = StatsView {
            revision,
            period,
            today,
            summary: Arc::new(self.stats.summary(from, to)),
            before_ms: self.stats.total(before.0, before.1),
        };
        self.stats_view = Some(view.clone());
        view
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::headless_app;
    use super::*;
    use crate::player::{LocalState, Playback};

    fn playing(app: &mut App, playback: Playback) {
        app.handle_local(LocalState {
            connected: true,
            playback,
            track_sequence: 1,
            track: Some(crate::player::LocalTrack {
                uri: "spotify:track:song".into(),
                title: "Song".into(),
                duration_ms: 200_000,
                ..Default::default()
            }),
            ..Default::default()
        });
        app.note_listening();
    }

    fn temporary(name: &str) -> App {
        let mut app = headless_app();
        app.remote = None;
        app.selected_device = None;
        app.dirs.state =
            std::env::temp_dir().join(format!("spotifast-{name}-{}", std::process::id()));
        app.stats = Default::default();
        app
    }

    fn heard(app: &App) -> u64 {
        let today = crate::stats::today();
        app.stats.total(today - 1, today) / 1000
    }

    #[test]
    fn only_time_spent_playing_is_logged() {
        let mut app = temporary("listening-log");
        playing(&mut app, Playback::Playing);
        assert_eq!(heard(&app), 0);
        let ago = |seconds| Some(Instant::now() - Duration::from_secs(seconds));
        app.listening.as_mut().unwrap().playing_since = ago(40);
        app.note_listening();
        assert_eq!(heard(&app), 40);
        assert_eq!(app.stats_view().summary.songs[0].plays, 1);
        app.note_listening();
        assert_eq!(heard(&app), 40, "nothing is logged twice");
        // Pausing logs the rest, however short.
        app.listening.as_mut().unwrap().playing_since = ago(43);
        playing(&mut app, Playback::Paused);
        assert_eq!(heard(&app), 43);
        app.note_listening();
        assert_eq!(heard(&app), 43);
        // The computer slept with the song on.
        playing(&mut app, Playback::Playing);
        app.listening.as_mut().unwrap().playing_since = ago(7_000);
        app.note_listening();
        assert_eq!(heard(&app), 43 + LOG_STEP_MAX.as_secs());
        app.backend.shutdown();
        let _ = std::fs::remove_dir_all(&app.dirs.state);
    }

    #[test]
    fn clearing_the_history_clears_the_listening_too() {
        let mut app = temporary("listening-clear");
        app.stats.hear(
            &crate::api::models::Track {
                uri: "spotify:track:song".into(),
                ..Default::default()
            },
            60_000,
            jiff::Timestamp::now(),
            &jiff::tz::TimeZone::system(),
        );
        assert_eq!(heard(&app), 60);
        app.apply(Action::ClearPlayHistory, &egui::Context::default());
        assert_eq!(heard(&app), 0);
        app.backend.shutdown();
        let _ = std::fs::remove_dir_all(&app.dirs.state);
    }

    #[test]
    fn minutes_read_off_the_phone_reach_the_board() {
        let mut app = temporary("listening-phone");
        let week = crate::stats::week_of(crate::stats::today());
        let open = || Dialog::MatchPhone {
            rows: Vec::new(),
            reading: None,
            error: None,
        };
        let shown = |you: &str| Ok(vec![(you.to_string(), 906), ("Ana".to_string(), 502)]);
        app.dialog = Some(open());
        app.read_phone();
        let first = app.phone_reads;
        app.read_phone();
        assert_eq!(app.phone_reads, first, "one read at a time");
        app.receive_phone_minutes(first, Err("Unlock your phone.".into()));
        assert!(matches!(
            &app.dialog,
            Some(Dialog::MatchPhone {
                reading: None,
                error: Some(_),
                ..
            })
        ));
        // A closed window wants nothing of an answer still on its way.
        app.read_phone();
        app.dialog = None;
        app.receive_phone_minutes(app.phone_reads, shown("You"));
        app.dialog = Some(open());
        app.receive_phone_minutes(app.phone_reads, shown("You"));
        assert_eq!(app.stats.matched_at(week), None);
        // A phone in another language doesn't say which line is whose.
        app.read_phone();
        app.receive_phone_minutes(app.phone_reads, shown("Tu"));
        assert_eq!(app.stats.matched_at(week), None);
        app.read_phone();
        app.receive_phone_minutes(app.phone_reads, shown("You"));
        assert!(app.dialog.is_none());
        let board = app.stats.leaderboard(week);
        assert_eq!((board[0].me, board[0].ms), (true, 906 * 60_000));
        assert_eq!((board[1].name.as_str(), board[1].ms), ("Ana", 502 * 60_000));
        app.backend.shutdown();
        let _ = std::fs::remove_dir_all(&app.dirs.state);
    }

    #[test]
    fn friends_seen_reach_the_board() {
        let mut app = temporary("listening-friends");
        let friend = crate::session_reads::FriendActivity {
            user_uri: "spotify:user:ana".into(),
            user_name: "Ana".into(),
            image_url: None,
            timestamp_ms: 0,
            playing: true,
            track_uri: "spotify:track:a".into(),
            track_name: "A".into(),
            artist_uri: None,
            artist_name: String::new(),
            album_uri: None,
            cover_url: None,
            context_uri: None,
            context_name: None,
        };
        app.receive_friends(app.friends_generation, Ok(vec![friend]));
        let week = crate::stats::week_of(crate::stats::today());
        let names: Vec<String> = app
            .stats
            .leaderboard(week)
            .into_iter()
            .map(|standing| standing.uri)
            .collect();
        assert_eq!(names, [crate::stats::ME, "spotify:user:ana"]);
        app.apply(Action::SignOut, &egui::Context::default());
        assert_eq!(app.stats.leaderboard(week).len(), 1);
        app.backend.shutdown();
        let _ = std::fs::remove_dir_all(&app.dirs.state);
    }
}
