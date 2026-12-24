//! What was listened to, day by day, for the listening page and the friends
//! leaderboard.
//!
//! Spotify shows its own weekly minutes only in its phone app, so they are
//! counted here: every second heard while
//! the app is open, whichever device plays it, plus the plays Spotify reports
//! from elsewhere in `/me/player/recently-played`. Friends' minutes come from
//! the live activity feed, looked at again and again while the app is open.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::{Timestamp, ToSpan, civil, tz::TimeZone};
use serde::{Deserialize, Serialize};

use crate::api::models::{PlayHistory, Track};

/// How many days are kept: enough for the last four weeks and the four
/// before them.
const KEPT_DAYS: i32 = 63;
/// How many stretches of listening here are remembered, to recognise them
/// when Spotify reports them later. Spotify lists the last fifty plays.
const KEPT_SPANS: usize = 400;
/// How many of Spotify's reports are remembered, so none counts twice.
const KEPT_REPORTS: usize = 400;
/// How far, in seconds, a report may lie from the listening it describes.
const SAME_PLAY: i64 = 60;
/// A pause longer than this, in seconds, starts a new stretch of listening.
const SPAN_GAP: i64 = 15 * 60;
/// Spotify reports a play once it lasted this long.
const REPORTED_AFTER_MS: u64 = 30_000;
/// Two looks at the friends feed further apart than this say nothing about
/// the time between them.
const FRIENDS_GAP_MS: i64 = 5 * 60_000;
/// Someone said to be playing a song this long after it began is not: their
/// app went away without saying so.
const FRIENDS_STALE_MS: i64 = 30 * 60_000;

const MINUTES_IN_WEEK: u64 = 7 * 24 * 60;

/// Whether the feed's word that `friend` is playing can be believed.
pub fn is_playing(friend: &crate::session_reads::FriendActivity, now: Timestamp) -> bool {
    friend.playing && now.as_millisecond() - friend.timestamp_ms < FRIENDS_STALE_MS
}

/// A day, counted from 1 January 1970. That day was a Thursday.
pub type Day = i32;

pub fn day_of(date: civil::Date) -> Day {
    date.since(civil::date(1970, 1, 1))
        .map_or(0, |span| span.get_days())
}

pub fn date_of(day: Day) -> civil::Date {
    civil::date(1970, 1, 1)
        .checked_add(day.days())
        .unwrap_or(civil::date(1970, 1, 1))
}

/// The Monday of the week `day` is in.
pub fn week_of(day: Day) -> Day {
    day - (day + 3).rem_euclid(7)
}

pub fn today() -> Day {
    day_of(jiff::Zoned::now().date())
}

/// What the page needs to show a song after it left every other list.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Song {
    pub name: String,
    pub artist: String,
    pub artist_id: Option<String>,
    pub album_id: Option<String>,
    pub cover: Option<String>,
}

impl Song {
    fn of(track: &Track) -> Self {
        let artist = track.artists.first();
        let album = track.album.as_ref();
        Self {
            name: track.name.clone(),
            artist: artist.map(|artist| artist.name.clone()).unwrap_or_default(),
            artist_id: artist.and_then(|artist| artist.id.clone()).or_else(|| {
                artist?
                    .uri
                    .as_deref()?
                    .strip_prefix("spotify:artist:")
                    .map(str::to_string)
            }),
            album_id: album
                .map(|album| album.id.clone())
                .filter(|id| !id.is_empty()),
            cover: album
                .and_then(|album| crate::api::models::pick_image(&album.images, 128))
                .map(str::to_string),
        }
    }
}

/// One song's listening on one day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Heard {
    /// Time heard with the app open.
    pub ms: u64,
    /// Time Spotify reported from elsewhere.
    pub away_ms: u64,
    pub plays: u32,
}

impl Heard {
    fn total(&self) -> u64 {
        self.ms + self.away_ms
    }

    fn add(&mut self, other: &Heard) {
        self.ms += other.ms;
        self.away_ms += other.away_ms;
        self.plays += other.plays;
    }
}

/// A stretch of listening here, in seconds since 1970.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Span {
    uri: String,
    from: i64,
    to: i64,
}

/// One listener's week on the leaderboard.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Listener {
    pub name: String,
    pub image: Option<String>,
    /// Counted here.
    pub ms: u64,
    pub phone: Option<Phone>,
}

impl Listener {
    /// What the phone said and what was counted since, or all counted.
    fn total(&self) -> u64 {
        self.phone.map_or(self.ms, |phone| {
            phone.ms + self.ms.saturating_sub(phone.counted)
        })
    }
}

/// The minutes Spotify's phone app showed for someone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Phone {
    pub ms: u64,
    /// What was counted here by then.
    pub counted: u64,
    /// When, in seconds since 1970.
    pub at: i64,
}

/// How much of a week the friends were watched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Watched {
    /// The first look, in seconds since 1970.
    pub from: i64,
    pub ms: u64,
}

/// The board's own key for the account using the app.
pub const ME: &str = "me";
/// What the phone calls the account using it.
pub const YOU: &str = "You";

/// The key of someone the phone named before the friends feed did.
fn named(name: &str) -> String {
    format!("name:{name}")
}

/// The last look at one friend.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    playing: bool,
    song: String,
    timestamp_ms: i64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Log {
    songs: HashMap<String, Song>,
    days: BTreeMap<Day, HashMap<String, Heard>>,
    spans: VecDeque<Span>,
    /// Spotify's reports already counted, by time and song.
    reports: BTreeSet<(i64, String)>,
    /// When the history was cleared, in seconds since 1970. Spotify still
    /// lists the plays from before it.
    cleared_at: Option<i64>,
    /// Listeners by the Monday their week starts on.
    board: BTreeMap<Day, HashMap<String, Listener>>,
    watched: BTreeMap<Day, Watched>,
    /// Whether an older player's plays were added. See [`Self::add_older`].
    older_added: bool,
    #[serde(skip)]
    looks: HashMap<String, Look>,
    #[serde(skip)]
    looked_at_ms: Option<i64>,
    /// Rises with every change, so a page can keep what it worked out.
    #[serde(skip)]
    revision: u64,
    #[serde(skip)]
    dirty: bool,
    #[serde(skip)]
    failed: Arc<AtomicBool>,
}

impl Log {
    /// Reads the log. Without one it starts from the plays already written
    /// down, so the first week does not begin empty.
    pub fn load(path: &Path, history: &[PlayHistory], zone: &TimeZone) -> Self {
        let read = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Self>(&text).ok());
        read.unwrap_or_else(|| {
            let mut log = Self::default();
            log.start_from(history, zone);
            log
        })
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn save(&mut self, files: &fastframe_file::Writer, path: &Path) {
        let failed = self.failed.swap(false, Ordering::SeqCst);
        if !std::mem::take(&mut self.dirty) && !failed {
            return;
        }
        match serde_json::to_string(self) {
            Ok(text) => {
                let failed = self.failed.clone();
                files.write_or(path, text, fastframe_file::Access::Private, move || {
                    failed.store(true, Ordering::SeqCst)
                });
            }
            Err(error) => {
                self.dirty = true;
                log::warn!("could not write the listening log: {error}");
            }
        }
    }

    /// Forgets everything heard. The friends' weeks stay: they are not part
    /// of this account's history.
    pub fn clear(&mut self) {
        self.songs.clear();
        self.days.clear();
        self.spans.clear();
        self.cleared_at = Some(Timestamp::now().as_second());
        self.changed();
    }

    /// Keeps what is known about a song. Its name or cover may only arrive
    /// once it is already playing.
    fn know(&mut self, track: &Track) {
        let song = self.songs.entry(track.uri.clone()).or_default();
        if (song.name.is_empty() || song.cover.is_none()) && !track.name.is_empty() {
            *song = Song::of(track);
        }
    }

    fn changed(&mut self) {
        self.dirty = true;
        self.revision += 1;
    }

    fn heard(&mut self, day: Day, uri: &str) -> &mut Heard {
        self.days
            .entry(day)
            .or_default()
            .entry(uri.to_string())
            .or_default()
    }

    /// Drops days and weeks too old to be shown, and the songs only they had.
    fn prune(&mut self, today: Day) {
        let oldest = today - KEPT_DAYS;
        if self.days.keys().next().is_none_or(|day| *day >= oldest) {
            return;
        }
        self.days = self.days.split_off(&oldest);
        self.board = self.board.split_off(&week_of(oldest));
        self.watched = self.watched.split_off(&week_of(oldest));
        let kept: HashSet<&String> = self.days.values().flat_map(HashMap::keys).collect();
        let songs = std::mem::take(&mut self.songs);
        self.songs = songs
            .into_iter()
            .filter(|(uri, _)| kept.contains(uri))
            .collect();
    }

    /// Adds `ms` of listening to `track` that ended at `now`.
    pub fn hear(&mut self, track: &Track, ms: u64, now: Timestamp, zone: &TimeZone) {
        if ms == 0 || track.uri.is_empty() {
            return;
        }
        let day = day_of(now.to_zoned(zone.clone()).date());
        self.prune(day);
        self.know(track);
        self.heard(day, &track.uri).ms += ms;
        let to = now.as_second();
        let from = to - i64::try_from(ms / 1000).unwrap_or(0);
        match self.spans.back_mut() {
            Some(span) if span.uri == track.uri && from - span.to <= SPAN_GAP => span.to = to,
            _ => {
                self.spans.push_back(Span {
                    uri: track.uri.clone(),
                    from,
                    to,
                });
                while self.spans.len() > KEPT_SPANS {
                    self.spans.pop_front();
                }
            }
        }
        // On the board everyone is measured the same way: only while the
        // friends feed is being watched. Counting on from the phone's own
        // minutes, everything counts.
        let now_ms = now.as_millisecond();
        if self
            .looked_at_ms
            .is_some_and(|at| (0..=FRIENDS_GAP_MS).contains(&(now_ms - at)))
            || self.my_phone(week_of(day)).is_some()
        {
            self.listener(week_of(day), ME).ms += ms;
        }
        self.changed();
    }

    /// Counts a play of `track`, once enough of it was heard.
    pub fn count(&mut self, track: &Track, now: Timestamp, zone: &TimeZone) {
        let day = day_of(now.to_zoned(zone.clone()).date());
        self.know(track);
        self.heard(day, &track.uri).plays += 1;
        self.changed();
    }

    /// Whether listening here already covers a play reported at `at`.
    /// Spotify dates a play when it ends, so a report may follow by up to
    /// the song's length.
    fn covered(&self, uri: &str, at: i64, duration_ms: u32) -> bool {
        let lag = i64::from(duration_ms / 1000) + SAME_PLAY;
        self.spans
            .iter()
            .any(|span| span.uri == uri && (span.from - SAME_PLAY..=span.to + lag).contains(&at))
    }

    /// Takes in the plays Spotify reports, leaving out those heard here and
    /// those taken in before.
    pub fn absorb(&mut self, plays: &[PlayHistory], zone: &TimeZone) {
        let mut plays: Vec<(i64, &Track)> = plays
            .iter()
            .filter_map(|play| Some((seconds(play)?, &play.track)))
            .filter(|(_, track)| !track.uri.is_empty())
            .collect();
        plays.sort_by_key(|(at, _)| *at);
        // Once reports were forgotten, anything older may have been counted.
        let floor = (self.reports.len() >= KEPT_REPORTS)
            .then(|| self.reports.first().map(|(at, _)| *at))
            .flatten();
        let mut changed = false;
        for (at, track) in plays {
            let key = (at, track.uri.clone());
            if floor.is_some_and(|floor| at < floor)
                || self.cleared_at.is_some_and(|cleared| at <= cleared)
                || self.reports.contains(&key)
            {
                continue;
            }
            let before = self.reports.range(..key.clone()).next_back().map(|r| r.0);
            self.reports.insert(key);
            changed = true;
            if self.covered(&track.uri, at, track.duration_ms) {
                continue;
            }
            // A song cannot have been heard for longer than the time since
            // the play before it ended.
            let gap = before
                .and_then(|before| u64::try_from(at - before).ok())
                .map_or(u64::MAX, |gap| gap.saturating_mul(1000));
            let duration = u64::from(track.duration_ms);
            let ms = duration.min(gap.max(REPORTED_AFTER_MS));
            let Ok(time) = Timestamp::from_second(at) else {
                continue;
            };
            let day = day_of(time.to_zoned(zone.clone()).date());
            if day < today() - KEPT_DAYS {
                continue;
            }
            self.know(track);
            let heard = self.heard(day, &track.uri);
            heard.away_ms += ms;
            heard.plays += 1;
            let week = week_of(day);
            if self.my_phone(week).is_some_and(|phone| at > phone.at) {
                self.listener(week, ME).ms += ms;
            }
        }
        while self.reports.len() > KEPT_REPORTS {
            self.reports.pop_first();
        }
        if changed {
            self.changed();
        }
    }

    /// Counts the plays written down before there was a log. How long each
    /// lasted is not known, so it is taken to have run until the next one,
    /// or to its end.
    fn start_from(&mut self, history: &[PlayHistory], zone: &TimeZone) {
        for (track, to, ms) in timed(history) {
            if let Ok(at) = Timestamp::from_second(to) {
                self.hear(track, ms, at, zone);
                self.count(track, at, zone);
            }
        }
    }

    /// Adds the plays another player wrote down before this one was used,
    /// once. Those from after this log began are in it already.
    pub fn add_older(&mut self, history: &[PlayHistory], zone: &TimeZone) {
        if self.older_added || history.is_empty() {
            return;
        }
        self.older_added = true;
        let began = self
            .spans
            .iter()
            .map(|span| span.from)
            .chain(self.reports.first().map(|(at, _)| *at))
            .min()
            .unwrap_or(i64::MAX);
        let oldest = today() - KEPT_DAYS;
        for (track, to, ms) in timed(history) {
            let Ok(at) = Timestamp::from_second(to) else {
                continue;
            };
            let day = day_of(at.to_zoned(zone.clone()).date());
            if to + SAME_PLAY >= began || day < oldest {
                continue;
            }
            self.know(track);
            let heard = self.heard(day, &track.uri);
            heard.ms += ms;
            heard.plays += 1;
        }
        self.changed();
    }

    fn listener(&mut self, week: Day, key: &str) -> &mut Listener {
        self.board
            .entry(week)
            .or_default()
            .entry(key.to_string())
            .or_default()
    }

    /// Takes in one look at the friends feed. Someone playing at this look
    /// and the last one listened all the time between them; someone playing
    /// at only one of the two, or who changed songs in between, is given
    /// half of it, which evens out over a week.
    pub fn see_friends(
        &mut self,
        friends: &[crate::session_reads::FriendActivity],
        now: Timestamp,
        zone: &TimeZone,
    ) {
        let now_ms = now.as_millisecond();
        let week = week_of(day_of(now.to_zoned(zone.clone()).date()));
        let since = self
            .looked_at_ms
            .map(|at| now_ms - at)
            .filter(|gap| (0..=FRIENDS_GAP_MS).contains(gap))
            .and_then(|gap| u64::try_from(gap).ok());
        let watched = self.watched.entry(week).or_insert(Watched {
            from: now.as_second(),
            ms: 0,
        });
        watched.ms += since.unwrap_or(0);
        for friend in friends {
            let look = Look {
                playing: is_playing(friend, now),
                song: friend.track_uri.clone(),
                timestamp_ms: friend.timestamp_ms,
            };
            let before = self.looks.insert(friend.user_uri.clone(), look.clone());
            let ms = match (since, before) {
                (Some(gap), Some(before)) if before.playing && look.playing => gap,
                (Some(gap), Some(before)) if before.playing || look.playing || before != look => {
                    gap / 2
                }
                _ => 0,
            };
            if let Some(board) = self.board.get_mut(&week)
                && !board.contains_key(&friend.user_uri)
                && let Some(listener) = board.remove(&named(&friend.user_name))
            {
                board.insert(friend.user_uri.clone(), listener);
            }
            let listener = self.listener(week, &friend.user_uri);
            listener.name = friend.user_name.clone();
            listener.image = friend.image_url.clone();
            listener.ms += ms;
        }
        self.looked_at_ms = Some(now_ms);
        self.changed();
    }

    /// Another account's friends are not this one's.
    pub fn forget_friends(&mut self) {
        self.looks.clear();
        self.looked_at_ms = None;
        self.watched.clear();
        if !self.board.is_empty() {
            self.board.clear();
            self.changed();
        }
    }

    fn my_phone(&self, week: Day) -> Option<Phone> {
        self.board.get(&week)?.get(ME)?.phone
    }

    /// Takes over the minutes Spotify's phone app shows for a listener, to
    /// count on from there.
    pub fn match_phone(&mut self, week: Day, key: &str, minutes: u64, now: Timestamp) {
        let listener = self.listener(week, key);
        listener.phone = Some(Phone {
            ms: minutes.min(MINUTES_IN_WEEK) * 60_000,
            counted: listener.ms,
            at: now.as_second(),
        });
        self.changed();
    }

    /// The same for everyone the phone lists, by the names it shows.
    pub fn match_names(&mut self, week: Day, minutes: &[(String, u64)], now: Timestamp) {
        let mut taken: HashSet<String> = HashSet::new();
        for (name, minutes) in minutes {
            let known = self
                .board
                .get(&week)
                .into_iter()
                .flatten()
                .find(|(key, listener)| {
                    listener.name == *name && *key != ME && !taken.contains(*key)
                })
                .map(|(key, _)| key.clone());
            let key = match known {
                _ if name == YOU && !taken.contains(ME) => ME.to_string(),
                Some(key) => key,
                None => {
                    let key = named(name);
                    self.listener(week, &key).name = name.clone();
                    key
                }
            };
            self.match_phone(week, &key, *minutes, now);
            taken.insert(key);
        }
    }

    /// When the week was last matched to the phone, in seconds since 1970.
    pub fn matched_at(&self, week: Day) -> Option<i64> {
        self.board
            .get(&week)?
            .values()
            .filter_map(|listener| Some(listener.phone?.at))
            .max()
    }

    /// The account's own week by the phone's count.
    pub fn my_phone_total(&self, week: Day) -> Option<u64> {
        self.my_phone(week)?;
        Some(self.board.get(&week)?.get(ME)?.total())
    }

    /// Since when, and for how long, the week's listeners were watched.
    pub fn watched(&self, week: Day) -> Option<Watched> {
        self.watched.get(&week).copied()
    }

    /// The week's listeners, most minutes first, `me` among them.
    pub fn leaderboard(&self, week: Day) -> Vec<Standing> {
        let mut standings: Vec<Standing> = self
            .board
            .get(&week)
            .into_iter()
            .flatten()
            .map(|(key, listener)| Standing {
                me: key == ME,
                uri: key.clone(),
                name: listener.name.clone(),
                image: listener.image.clone(),
                ms: listener.total(),
            })
            .collect();
        if !standings.iter().any(|standing| standing.me) {
            standings.push(Standing {
                me: true,
                uri: ME.into(),
                ..Standing::default()
            });
        }
        standings.sort_by(|a, b| {
            b.ms.cmp(&a.ms)
                .then(b.me.cmp(&a.me))
                .then_with(|| a.name.cmp(&b.name))
        });
        standings
    }

    /// Everything heard from `from` up to and including `to`.
    pub fn summary(&self, from: Day, to: Day) -> Summary {
        let mut songs: HashMap<&str, Heard> = HashMap::new();
        let mut days = Vec::new();
        for day in from..=to {
            let mut total = 0;
            for (uri, heard) in self.days.get(&day).into_iter().flatten() {
                songs.entry(uri).or_default().add(heard);
                total += heard.total();
            }
            days.push((day, total));
        }
        let mut artists: HashMap<&str, TopArtist> = HashMap::new();
        let mut top: Vec<TopSong> = Vec::new();
        for (uri, heard) in songs {
            // One whose name never came still counts in the minutes.
            let Some(song) = self.songs.get(uri).filter(|song| !song.name.is_empty()) else {
                continue;
            };
            if !song.artist.is_empty() {
                let key = song.artist_id.as_deref().unwrap_or(&song.artist);
                let artist = artists.entry(key).or_insert_with(|| TopArtist {
                    id: song.artist_id.clone(),
                    name: song.artist.clone(),
                    ..TopArtist::default()
                });
                artist.ms += heard.total();
                artist.plays += heard.plays;
                artist.songs += 1;
                if artist.cover.is_none() || heard.total() > artist.cover_ms {
                    artist.cover = song.cover.clone().or(artist.cover.take());
                    artist.cover_ms = heard.total();
                }
            }
            top.push(TopSong {
                uri: uri.to_string(),
                song: song.clone(),
                ms: heard.total(),
                plays: heard.plays,
            });
        }
        top.sort_by(|a, b| {
            (b.plays, b.ms)
                .cmp(&(a.plays, a.ms))
                .then_with(|| a.uri.cmp(&b.uri))
        });
        let mut artists: Vec<TopArtist> = artists.into_values().collect();
        artists.sort_by(|a, b| b.ms.cmp(&a.ms).then_with(|| a.name.cmp(&b.name)));
        Summary {
            ms: days.iter().map(|(_, ms)| ms).sum(),
            days,
            songs: top,
            artists,
        }
    }

    /// Everything heard from `from` up to and including `to`, in ms.
    pub fn total(&self, from: Day, to: Day) -> u64 {
        self.days
            .range(from..=to)
            .flat_map(|(_, songs)| songs.values())
            .map(Heard::total)
            .sum()
    }

    /// The first day with anything on it.
    pub fn first_day(&self) -> Option<Day> {
        self.days.keys().next().copied()
    }
}

/// The plays of a history, oldest first: the song, when it stopped in
/// seconds since 1970, and for how many ms it ran.
fn timed(history: &[PlayHistory]) -> Vec<(&Track, i64, u64)> {
    let mut plays: Vec<(i64, &Track)> = history
        .iter()
        .filter_map(|play| Some((seconds(play)?, &play.track)))
        .collect();
    plays.sort_by_key(|(at, _)| *at);
    plays
        .iter()
        .enumerate()
        .map(|(index, (counted, track))| {
            // A play is written down half a minute in.
            let from = counted - 30;
            let until = plays.get(index + 1).map_or(i64::MAX, |next| next.0 - 30);
            let ms = u64::from(track.duration_ms).min(
                u64::try_from(until.saturating_sub(from)).map_or(0, |s| s.saturating_mul(1000)),
            );
            (*track, from + i64::try_from(ms / 1000).unwrap_or(0), ms)
        })
        .collect()
}

fn seconds(play: &PlayHistory) -> Option<i64> {
    play.played_at
        .as_deref()?
        .parse::<Timestamp>()
        .ok()
        .map(|at| at.as_second())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Standing {
    pub me: bool,
    pub uri: String,
    pub name: String,
    pub image: Option<String>,
    pub ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TopSong {
    pub uri: String,
    pub song: Song,
    pub ms: u64,
    pub plays: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TopArtist {
    pub id: Option<String>,
    pub name: String,
    /// The cover of their most heard song, for want of a picture.
    pub cover: Option<String>,
    cover_ms: u64,
    pub ms: u64,
    pub plays: u32,
    pub songs: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub ms: u64,
    /// Each day of the stretch and what was heard on it.
    pub days: Vec<(Day, u64)>,
    /// Most played first.
    pub songs: Vec<TopSong>,
    /// Most heard first.
    pub artists: Vec<TopArtist>,
}

/// The stretch of time the page shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period {
    #[default]
    ThisWeek,
    LastWeek,
    FourWeeks,
}

impl Period {
    pub const ALL: [Self; 3] = [Self::ThisWeek, Self::LastWeek, Self::FourWeeks];

    pub fn label(self) -> &'static str {
        match self {
            Self::ThisWeek => "This week",
            Self::LastWeek => "Last week",
            Self::FourWeeks => "Last 4 weeks",
        }
    }

    /// The first and last day of the stretch, given today.
    pub fn days(self, today: Day) -> (Day, Day) {
        let monday = week_of(today);
        match self {
            Self::ThisWeek => (monday, monday + 6),
            Self::LastWeek => (monday - 7, monday - 1),
            Self::FourWeeks => (today - 27, today),
        }
    }

    /// The stretch to compare it with: as long, and as far along. A week
    /// that is not over yet is compared with the same days of the last one.
    pub fn before(self, today: Day) -> (Day, Day) {
        let (from, to) = self.days(today);
        let length = to - from + 1;
        (from - length, to.min(today) - length)
    }
}

/// Minutes as people say them: "48 min", "5 h 12 min".
pub fn spoken(ms: u64) -> String {
    let minutes = ms / 60_000;
    match (minutes / 60, minutes % 60) {
        (0, 0) if ms > 0 => "under 1 min".into(),
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::models::ArtistRef;
    use crate::session_reads::FriendActivity;

    fn track(name: &str, artist: &str, seconds: u32) -> Track {
        Track {
            uri: format!("spotify:track:{name}"),
            name: name.into(),
            duration_ms: seconds * 1000,
            artists: vec![ArtistRef {
                id: Some(artist.to_lowercase()),
                name: artist.into(),
                uri: None,
            }],
            ..Track::default()
        }
    }

    fn at(offset: i64) -> Timestamp {
        // Midday today, so a test never straddles midnight.
        let noon = i64::from(today()) * 86_400 + 43_200;
        Timestamp::from_second(noon + offset).unwrap()
    }

    fn report(track: &Track, offset: i64) -> PlayHistory {
        PlayHistory {
            track: track.clone(),
            played_at: Some(at(offset).to_string()),
            context: None,
        }
    }

    fn friend(name: &str, playing: bool, song: &str) -> FriendActivity {
        FriendActivity {
            user_uri: format!("spotify:user:{name}"),
            user_name: name.into(),
            image_url: None,
            timestamp_ms: at(0).as_millisecond(),
            playing,
            track_uri: song.into(),
            track_name: song.into(),
            artist_uri: None,
            artist_name: String::new(),
            album_uri: None,
            cover_url: None,
            context_uri: None,
            context_name: None,
        }
    }

    #[test]
    fn weeks_start_on_monday() {
        let monday = day_of(civil::date(2026, 12, 21));
        for day in 21..=27 {
            assert_eq!(week_of(day_of(civil::date(2026, 12, day))), monday);
        }
        assert_eq!(week_of(monday - 1), monday - 7);
        assert_eq!(date_of(monday), civil::date(2026, 12, 21));
    }

    #[test]
    fn a_week_in_progress_is_compared_with_the_same_days_of_the_last() {
        let wednesday = day_of(civil::date(2026, 12, 23));
        let monday = wednesday - 2;
        assert_eq!(
            Period::ThisWeek.before(wednesday),
            (monday - 7, wednesday - 7)
        );
        assert_eq!(
            Period::LastWeek.before(wednesday),
            (monday - 14, monday - 8)
        );
        assert_eq!(
            Period::FourWeeks.before(wednesday),
            (wednesday - 55, wednesday - 28)
        );
        assert!(
            -Period::FourWeeks.before(wednesday).0 + wednesday < KEPT_DAYS,
            "both stretches are kept"
        );
    }

    #[test]
    fn minutes_songs_and_artists_add_up() {
        let zone = TimeZone::UTC;
        let (long, short) = (track("long", "Ana", 240), track("short", "Ben", 120));
        let mut log = Log::default();
        for minute in 0..4 {
            log.hear(&long, 60_000, at(minute * 60), &zone);
        }
        log.count(&long, at(30), &zone);
        for play in 0..2 {
            log.hear(&short, 90_000, at(1000 + play * 100), &zone);
            log.count(&short, at(1000 + play * 100), &zone);
        }
        let summary = log.summary(today(), today());
        assert_eq!(summary.ms, 7 * 60_000);
        assert_eq!(summary.days, [(today(), 7 * 60_000)]);
        assert_eq!(summary.songs[0].song.name, "short", "played most often");
        assert_eq!(summary.songs[0].plays, 2);
        assert_eq!(summary.artists[0].name, "Ana", "heard the longest");
        assert_eq!(log.total(today() - 7, today() - 1), 0);
    }

    #[test]
    fn a_play_heard_here_and_reported_by_spotify_counts_once() {
        let zone = TimeZone::UTC;
        let song = track("here", "Ana", 200);
        let away = track("phone", "Ben", 180);
        let mut log = Log::default();
        log.hear(&song, 200_000, at(200), &zone);
        log.count(&song, at(30), &zone);
        let reports = [report(&song, 201), report(&away, 5_000)];
        log.absorb(&reports, &zone);
        log.absorb(&reports, &zone);
        let summary = log.summary(today(), today());
        assert_eq!(summary.ms, 380_000);
        assert!(summary.songs.iter().all(|song| song.plays == 1));
    }

    #[test]
    fn a_song_is_listed_once_its_name_is_known() {
        let zone = TimeZone::UTC;
        let song = track("late", "Ana", 200);
        let bare = Track {
            uri: song.uri.clone(),
            ..Track::default()
        };
        let mut log = Log::default();
        log.hear(&bare, 6_000, at(6), &zone);
        let summary = log.summary(today(), today());
        assert_eq!((summary.ms, summary.songs.len()), (6_000, 0));
        log.hear(&song, 5_000, at(11), &zone);
        log.hear(&bare, 1_000, at(12), &zone);
        let summary = log.summary(today(), today());
        assert_eq!(summary.songs[0].song.name, "late");
        assert_eq!(summary.songs[0].ms, 12_000);
    }

    #[test]
    fn plays_from_before_clearing_stay_forgotten() {
        let zone = TimeZone::UTC;
        let song = track("phone", "Ben", 180);
        let mut log = Log::default();
        log.clear();
        let now = Timestamp::now();
        let played = |seconds: i64| PlayHistory {
            track: song.clone(),
            played_at: Some(
                Timestamp::from_second(now.as_second() + seconds)
                    .unwrap()
                    .to_string(),
            ),
            context: None,
        };
        log.absorb(&[played(-600)], &zone);
        assert_eq!(log.total(today() - 1, today() + 1), 0);
        log.absorb(&[played(600), played(-600)], &zone);
        assert_eq!(log.total(today() - 1, today() + 1), 180_000);
    }

    #[test]
    fn a_reported_play_lasts_no_longer_than_the_time_it_had() {
        let zone = TimeZone::UTC;
        let (first, skipped) = (track("first", "Ana", 200), track("skipped", "Ana", 300));
        let mut log = Log::default();
        // Newest first, as Spotify lists them. The second ended 45 seconds
        // after the first, so it was cut short.
        log.absorb(&[report(&skipped, 45), report(&first, 0)], &zone);
        assert_eq!(log.total(today(), today()), 245_000);
    }

    #[test]
    fn the_first_log_starts_from_the_plays_already_written_down() {
        let zone = TimeZone::UTC;
        let song = track("old", "Ana", 200);
        let history = [report(&song, 130), report(&song, 30)];
        let missing = std::env::temp_dir().join("spotifast-no-such-listening-log.json");
        let mut log = Log::load(&missing, &history, &zone);
        // The first ran for 100 seconds until the second began.
        assert_eq!(log.total(today(), today()), 300_000);
        log.absorb(&[report(&song, 300)], &zone);
        assert_eq!(log.total(today(), today()), 300_000, "the same play");
    }

    #[test]
    fn friends_and_me_are_measured_over_the_same_time() {
        let zone = TimeZone::UTC;
        let song = track("mine", "Ana", 600);
        let mut log = Log::default();
        log.hear(&song, 60_000, at(0), &zone);
        assert_eq!(
            log.leaderboard(week_of(today()))[0].ms,
            0,
            "nobody was watching the friends then"
        );
        log.see_friends(
            &[friend("ben", true, "a"), friend("cleo", false, "b")],
            at(10),
            &zone,
        );
        log.hear(&song, 60_000, at(70), &zone);
        // Ben kept playing; Cleo finished a song in between.
        log.see_friends(
            &[friend("ben", true, "a"), friend("cleo", false, "c")],
            at(130),
            &zone,
        );
        let board = log.leaderboard(week_of(today()));
        let ranks: Vec<(&str, u64)> = board
            .iter()
            .map(|row| (row.uri.as_str(), row.ms / 1000))
            .collect();
        assert_eq!(
            ranks,
            [
                ("spotify:user:ben", 120),
                (ME, 60),
                ("spotify:user:cleo", 60)
            ]
        );
        // After an hour away nothing is known about the time in between.
        log.see_friends(&[friend("ben", true, "a")], at(3_800), &zone);
        assert_eq!(log.leaderboard(week_of(today()))[0].ms, 120_000);
    }

    #[test]
    fn the_phones_minutes_are_counted_on_from() {
        let zone = TimeZone::UTC;
        let (song, away) = (track("mine", "Ana", 600), track("phone", "Ben", 180));
        let week = week_of(today());
        let mut log = Log::default();
        log.see_friends(&[friend("ben", true, "a")], at(0), &zone);
        log.see_friends(&[friend("ben", true, "a")], at(120), &zone);
        assert_eq!(
            (log.matched_at(week), log.my_phone_total(week)),
            (None, None)
        );
        log.match_phone(week, "spotify:user:ben", 317, at(120));
        log.match_phone(week, ME, 854, at(120));
        log.see_friends(&[friend("ben", true, "a")], at(180), &zone);
        // Long after the last look, the account's own time still counts.
        log.hear(&song, 120_000, at(1_000), &zone);
        // So does what other devices play from then on, but not before.
        log.absorb(&[report(&away, 60), report(&away, 5_000)], &zone);
        let board: Vec<(String, u64)> = log
            .leaderboard(week)
            .into_iter()
            .map(|row| (row.uri, row.ms / 60_000))
            .collect();
        assert_eq!(
            board,
            [(ME.to_string(), 859), ("spotify:user:ben".into(), 318)]
        );
        assert_eq!(log.my_phone_total(week), Some(859 * 60_000));
        assert_eq!(log.matched_at(week), Some(at(120).as_second()));
        // Matching again starts over from the new number.
        log.match_phone(week, ME, 900, at(6_000));
        assert_eq!(log.my_phone_total(week), Some(900 * 60_000));
        // A log from before there was a phone to match still reads.
        let old = r#"{"board":{"0":{"me":{"name":"","image":null,"ms":60000}}}}"#;
        let old: Log = serde_json::from_str(old).unwrap();
        assert_eq!(old.leaderboard(0)[0].ms, 60_000);
    }

    #[test]
    fn the_phones_names_find_their_listeners() {
        let zone = TimeZone::UTC;
        let week = week_of(today());
        let mut log = Log::default();
        log.see_friends(&[friend("ben", false, "a")], at(0), &zone);
        let shown = |name: &str, minutes| (name.to_string(), minutes);
        let minutes = [shown(YOU, 854), shown("ben", 382), shown("cat", 169)];
        log.match_names(week, &minutes, at(10));
        let board = |log: &Log| -> Vec<(String, u64)> {
            log.leaderboard(week)
                .into_iter()
                .map(|row| (row.uri, row.ms / 60_000))
                .collect()
        };
        assert_eq!(
            board(&log),
            [
                shown(ME, 854),
                shown("spotify:user:ben", 382),
                shown("name:cat", 169)
            ]
        );
        // The feed names the last one later; it stays one listener.
        log.see_friends(&[friend("cat", false, "a")], at(20), &zone);
        assert_eq!(board(&log)[2], shown("spotify:user:cat", 169));
        assert_eq!(board(&log).len(), 3);
    }

    /// An app that went away without a word leaves its last song playing.
    #[test]
    fn a_friend_left_playing_is_not_counted_for_ever() {
        let zone = TimeZone::UTC;
        let mut log = Log::default();
        for minute in 0..=120 {
            log.see_friends(&[friend("ben", true, "a")], at(minute * 60), &zone);
        }
        let week = week_of(today());
        let ben = &log.leaderboard(week)[0];
        assert_eq!((ben.name.as_str(), ben.ms / 60_000), ("ben", 29));
        let watched = log.watched(week).unwrap();
        assert_eq!((watched.from, watched.ms), (at(0).as_second(), 7_200_000));
        assert_eq!(log.watched(week - 7), None);
        log.forget_friends();
        assert_eq!(log.watched(week), None);
    }

    /// The plays of the player used before fill the days before this log,
    /// once, and leave alone what it counted itself.
    #[test]
    fn an_older_history_fills_the_days_before() {
        let zone = TimeZone::UTC;
        let song = track("old", "Ana", 200);
        let mut log = Log::default();
        log.hear(&song, 200_000, at(200), &zone);
        log.count(&song, at(200), &zone);
        let day = 86_400;
        let older = [
            report(&song, 100),
            report(&song, 60 - day),
            report(&song, 30 - day),
        ];
        for _ in 0..2 {
            log.add_older(&older, &zone);
            assert_eq!(log.total(today(), today()), 200_000, "today is as it was");
            assert_eq!(log.total(today() - 1, today() - 1), 230_000);
        }
        let summary = log.summary(today() - 1, today());
        assert_eq!((summary.songs[0].plays, summary.songs[0].ms), (3, 430_000));
        // Being read again does not add them a second time.
        let text = serde_json::to_string(&log).unwrap();
        let mut read: Log = serde_json::from_str(&text).unwrap();
        read.add_older(&older, &zone);
        assert_eq!(read.total(today() - 1, today()), 430_000);
    }

    #[test]
    fn old_days_are_dropped_with_the_songs_only_they_had() {
        let zone = TimeZone::UTC;
        let mut log = Log::default();
        let old = at(-i64::from(KEPT_DAYS + 1) * 86_400);
        log.hear(&track("old", "Ana", 60), 60_000, old, &zone);
        log.hear(&track("new", "Ana", 60), 60_000, at(0), &zone);
        assert_eq!(log.first_day(), Some(today()));
        assert_eq!(log.songs.len(), 1);
    }

    #[test]
    fn the_log_survives_being_written_and_read() {
        let zone = TimeZone::UTC;
        let mut log = Log::default();
        log.hear(&track("song", "Ana", 60), 60_000, at(0), &zone);
        log.absorb(&[report(&track("phone", "Ben", 60), 900)], &zone);
        log.see_friends(&[friend("ben", true, "a")], at(10), &zone);
        let text = serde_json::to_string(&log).unwrap();
        let read: Log = serde_json::from_str(&text).unwrap();
        assert_eq!(
            read.summary(today(), today()),
            log.summary(today(), today())
        );
        assert_eq!(read.reports, log.reports);
        assert_eq!(read.board, log.board);
    }

    #[test]
    fn time_reads_the_way_people_say_it() {
        assert_eq!(spoken(0), "0 min");
        assert_eq!(spoken(20_000), "under 1 min");
        assert_eq!(spoken(48 * 60_000), "48 min");
        assert_eq!(spoken(120 * 60_000), "2 h");
        assert_eq!(spoken(312 * 60_000), "5 h 12 min");
    }
}
