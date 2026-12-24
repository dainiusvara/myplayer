//! Shuffle that starts anew with every play, and smart shuffle.
//!
//! Soloist keeps one shuffled order for a playlist, whichever of its songs is
//! played. So once a song picked to play has started, shuffle is turned off
//! and on again, which draws a new order, until its first songs are neither
//! heard a moment ago nor all by one artist.
//!
//! Smart shuffle also puts in a song that is not in the playlist after one,
//! two or three of the listener's own, at random. It is an ordinary "Add to
//! queue" near the end of a song: Spotify keeps queued songs when something
//! else is played, and one added early would come first after every play.
//!
//! The heart of a song put in this way saves it to the playlist that plays,
//! where the account may add to it. Every other song's saves to Liked Songs.

use std::collections::VecDeque;

use super::*;

/// The listener's own songs between two suggestions, drawn from these.
const GAPS: [u32; 6] = [1, 1, 2, 2, 2, 3];
/// How many songs back an artist is kept from returning.
const ARTIST_REST: usize = 3;
/// How many songs back are remembered.
const SONG_REST: usize = 300;
/// How many of the songs heard last a new order may not begin with.
const JUST_HEARD: usize = 10;
/// How far off a reported position may be when a song has just started.
const START_SLACK: Duration = Duration::from_secs(1);
/// How often Soloist is asked whether what was picked has started, and for
/// how long. It answers on this computer.
const START_LOOK_EVERY: Duration = Duration::from_millis(500);
const START_PATIENCE: Duration = Duration::from_secs(10);
/// How long a new order may take, before Soloist's answers count again.
const RESHUFFLE_PATIENCE: Duration = Duration::from_secs(10);
/// How long before a song ends the suggestion after it is queued.
const SUGGEST_BEFORE: Duration = Duration::from_secs(20);
/// The rows of a playlist loaded to know its songs by, at most.
const ROWS_LOADED: usize = 3000;
/// How many artists similar songs are looked for by, in one go.
const SEEDS: usize = 3;
/// How many suggested songs are remembered, so none returns too soon.
const REMEMBERED: usize = 200;
/// How long suggestions may take before the listener is told.
const PATIENCE: Duration = Duration::from_secs(30);

struct Asked {
    generation: u64,
    at: Instant,
}

/// A song that has played, for keeping it and its artists apart.
struct Heard {
    uri: String,
    artists: Vec<String>,
}

/// A song smart shuffle put in the queue.
#[derive(Default)]
struct Suggested {
    uri: String,
    /// What played when it was chosen: the playlist its heart saves to.
    context: Option<String>,
    /// Whether the listener wants it in that playlist, as the heart shows.
    wanted: bool,
    /// Whether it is there, as far as Spotify has answered.
    kept: bool,
    /// The playlist turned out to have it as one of its own songs.
    own: bool,
}

impl Suggested {
    fn is_for(&self, playlist_id: &str, uri: &str) -> bool {
        self.uri == uri
            && self
                .context
                .as_deref()
                .and_then(|context| context.strip_prefix("spotify:playlist:"))
                == Some(playlist_id)
    }
}

/// A suggested song on its way into or out of a playlist.
struct Keeping {
    playlist_id: String,
    uri: String,
    add: bool,
    at: Instant,
}

/// The playlist a song's heart saves to instead of Liked Songs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeartPlaylist {
    pub id: String,
    pub name: String,
    /// Whether the song is in it, which fills the heart.
    pub holds: bool,
}

#[derive(Default)]
pub(super) struct SmartShuffle {
    pub(super) on: bool,
    /// What was picked to play and has no order of its own yet: when, and
    /// how far into its song it starts.
    fresh: Option<(Instant, u32)>,
    /// When a new order was asked for, until it is there.
    reshuffling: Option<Instant>,
    /// What plays, as last counted: the song and the local play it was.
    counted: Option<(String, u64)>,
    /// The context the waiting suggestions were chosen for.
    context: Option<String>,
    own_songs: u32,
    /// The own songs before the next suggestion; 0 until one is drawn.
    gap: u32,
    /// What played lately, newest first.
    heard: VecDeque<Heard>,
    waiting: VecDeque<Track>,
    asked: Option<Asked>,
    /// Songs already suggested, oldest first.
    suggested: VecDeque<Suggested>,
    /// The change Spotify has yet to answer. The next waits for it, so a
    /// song pressed twice does not end up where it is not wanted.
    keeping: Option<Keeping>,
    /// The listener has been told that no suggestions are coming.
    told: bool,
}

impl SmartShuffle {
    /// The mode the last run was left in.
    pub(super) fn restored(on: bool) -> Self {
        Self {
            on,
            ..Self::default()
        }
    }
}

/// What the shuffle button is set to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShuffleMode {
    Off,
    On,
    Smart,
}

impl App {
    /// The mode every shuffle button shows, and steps on from.
    pub fn shuffle_mode(&self) -> ShuffleMode {
        let shuffle = self
            .now_playing()
            .map_or(self.shuffle_wanted, |now| now.shuffle);
        match (shuffle, self.smart.on) {
            (false, _) => ShuffleMode::Off,
            (true, false) => ShuffleMode::On,
            (true, true) => ShuffleMode::Smart,
        }
    }

    /// Whether the shuffle that plays is smart shuffle.
    pub fn smart_shuffle(&self) -> bool {
        self.smart.on
    }

    /// Whether smart shuffle put this song in the queue.
    pub fn smart_suggestion(&self, uri: &str) -> bool {
        self.smart.suggested.iter().any(|known| known.uri == uri)
    }

    /// The playlist the heart of `uri` saves to: the one that plays, for a
    /// song smart shuffle put into it. `None` for its own songs, and where
    /// the account may not add any.
    pub fn heart_playlist(&self, uri: &str) -> Option<HeartPlaylist> {
        let context = self.playing_context_uri()?;
        let id = context.strip_prefix("spotify:playlist:")?;
        let song = self
            .smart
            .suggested
            .iter()
            .find(|song| song.is_for(id, uri))?;
        // One on its way in is listed already, and is not one of its own.
        let on_its_way = |keeping: &Keeping| keeping.playlist_id == id && keeping.uri == uri;
        let changed =
            song.wanted || song.kept || self.smart.keeping.as_ref().is_some_and(on_its_way);
        if song.own || (!changed && self.playlist_holds(id, uri)) {
            return None;
        }
        Some(HeartPlaylist {
            id: id.to_owned(),
            name: self.editable_playlist(id)?.name.clone(),
            holds: song.wanted,
        })
    }

    /// Shows the playing song as one smart shuffle put in, for the demo.
    #[cfg(feature = "demo")]
    pub fn suppose_suggested(&mut self) {
        if let Some(now) = self.now_playing() {
            self.smart.on = true;
            self.smart.suggested.push_back(Suggested {
                uri: now.uri,
                context: self.playing_context_uri(),
                ..Suggested::default()
            });
        }
    }

    /// Whether the heart of the playing song, or of one in its queue, is
    /// filled.
    pub fn heart(&self, uri: &str) -> Option<bool> {
        self.heart_playlist(uri)
            .map(|playlist| playlist.holds)
            .or_else(|| self.is_saved(uri))
    }

    /// Whether the rows known of a playlist have the song.
    fn playlist_holds(&self, id: &str, uri: &str) -> bool {
        self.playlist_pages.get(id).is_some_and(|page| {
            page.local_additions.contains(uri)
                || page
                    .items
                    .items
                    .iter()
                    .any(|row| row.playable().is_some_and(|item| item.uri() == uri))
        })
    }

    fn suggested_for(&mut self, playlist_id: &str, uri: &str) -> Option<&mut Suggested> {
        self.smart
            .suggested
            .iter_mut()
            .find(|song| song.is_for(playlist_id, uri))
    }

    /// The heart of the playing song, or of one in its queue, was pressed.
    pub(super) fn toggle_heart(&mut self, uri: String, ctx: &egui::Context) {
        let Some(playlist) = self.heart_playlist(&uri) else {
            self.apply(Action::ToggleSaved(uri), ctx);
            return;
        };
        if let Some(song) = self.suggested_for(&playlist.id, &uri) {
            song.wanted = !playlist.holds;
        }
        self.settle_hearts();
    }

    /// Asks Spotify for the next change a heart is waiting for.
    fn settle_hearts(&mut self) {
        let waiting = self.smart.keeping.as_ref();
        if waiting.is_some_and(|keeping| keeping.at.elapsed() < PATIENCE) {
            return;
        }
        let next = self.smart.suggested.iter().find_map(|song| {
            let id = song.context.as_deref()?.strip_prefix("spotify:playlist:")?;
            (song.wanted != song.kept && !song.own).then(|| (id.to_owned(), song.uri.clone()))
        });
        let Some((id, uri)) = next else {
            return;
        };
        let name = self
            .editable_playlist(&id)
            .map(|playlist| playlist.name.clone());
        let item = self.known_song(&uri);
        let Some(song) = self.suggested_for(&id, &uri) else {
            return;
        };
        if !song.wanted {
            self.remove_from_playlist(id, vec![uri], Vec::new());
            return;
        }
        let (Some(name), Some(item)) = (name, item) else {
            song.wanted = false;
            return;
        };
        match self.local_playlist_duplicates(&id, std::slice::from_ref(&item)) {
            Some(found) if found.is_empty() => {
                self.add_to_playlist_now(id, name, vec![item], None);
            }
            Some(_) => self.already_in_playlist(&id, &name, &uri),
            // Not every song of it is loaded, so Spotify is asked first.
            None => {
                self.smart.keeping = Some(Keeping {
                    playlist_id: id.clone(),
                    uri,
                    add: true,
                    at: Instant::now(),
                });
                self.playlist_busy = true;
                self.backend.api(ApiRequest::CheckPlaylistDuplicates {
                    playlist_id: id,
                    playlist_name: name,
                    items: vec![item],
                    position: None,
                });
            }
        }
    }

    fn already_in_playlist(&mut self, playlist_id: &str, playlist_name: &str, uri: &str) {
        if let Some(song) = self.suggested_for(playlist_id, uri) {
            song.own = true;
            song.wanted = false;
        }
        self.toast(format!("Already in {playlist_name}"));
    }

    /// Takes the answer to whether a playlist has a song its heart is adding.
    /// Says whether that settles it, with nothing left to add.
    pub(super) fn heart_checked(
        &mut self,
        playlist_id: &str,
        playlist_name: &str,
        items: &[PlayableItem],
        found: &[String],
    ) -> bool {
        let [item] = items else {
            return false;
        };
        let asked = self.smart.keeping.as_ref().is_some_and(|keeping| {
            keeping.add && keeping.playlist_id == playlist_id && keeping.uri == item.uri()
        });
        if !asked {
            return false;
        }
        let wanted = self
            .suggested_for(playlist_id, item.uri())
            .is_some_and(|song| song.wanted);
        if wanted && found.is_empty() {
            return false;
        }
        self.smart.keeping = None;
        self.playlist_busy = false;
        if !found.is_empty() {
            self.already_in_playlist(playlist_id, playlist_name, item.uri());
        }
        self.settle_hearts();
        true
    }

    /// Follows songs going into or out of a playlist, wherever that was asked
    /// for, so the heart of a suggested one tells the same.
    pub(super) fn note_playlist_change(&mut self, playlist_id: &str, uris: &[String], add: bool) {
        for uri in uris {
            let held = self.playlist_holds(playlist_id, uri);
            let Some(song) = self.suggested_for(playlist_id, uri) else {
                continue;
            };
            // Another copy of one of its own songs is not the heart's.
            if add && (song.own || (held && !song.kept)) {
                continue;
            }
            song.own = false;
            song.wanted = add;
            self.smart.keeping = Some(Keeping {
                playlist_id: playlist_id.to_owned(),
                uri: uri.clone(),
                add,
                at: Instant::now(),
            });
        }
    }

    /// Spotify answered a change to a playlist's songs.
    pub(super) fn playlist_change_answered(&mut self, playlist_id: &str, done: bool) {
        let Some(keeping) = self
            .smart
            .keeping
            .take_if(|keeping| keeping.playlist_id == playlist_id)
        else {
            return;
        };
        if let Some(song) = self.suggested_for(playlist_id, &keeping.uri) {
            if done {
                song.kept = keeping.add;
            } else {
                song.wanted = song.kept;
            }
        }
        if !done
            && keeping.add
            && let Some(page) = self.playlist_pages.get_mut(playlist_id)
        {
            // Its row was shown before Spotify refused it.
            page.local_additions.retain(|uri| *uri != keeping.uri);
            page.items
                .retain(|row| row.playable().is_none_or(|item| item.uri() != keeping.uri));
        }
        self.settle_hearts();
    }

    /// The shuffle button: off, shuffle, smart shuffle, and off again.
    pub(super) fn cycle_shuffle(&mut self) {
        match self.shuffle_mode() {
            ShuffleMode::Off => {
                self.set_smart_shuffle(false);
                self.set_shuffle(true);
            }
            ShuffleMode::On => self.set_smart_shuffle(true),
            ShuffleMode::Smart => {
                self.set_smart_shuffle(false);
                self.set_shuffle(false);
            }
        }
    }

    fn set_smart_shuffle(&mut self, on: bool) {
        if self.smart.on == on {
            return;
        }
        self.smart = SmartShuffle {
            on,
            fresh: self.smart.fresh,
            reshuffling: self.smart.reshuffling,
            suggested: std::mem::take(&mut self.smart.suggested),
            keeping: self.smart.keeping.take(),
            heard: std::mem::take(&mut self.smart.heard),
            ..SmartShuffle::default()
        };
        self.session_dirty = true;
        // The song playing counts, and its suggestions are asked for now.
        self.follow_smart_shuffle();
    }

    /// Something was picked to play. With shuffle on, what follows it is
    /// drawn anew, also when the very same was played before.
    pub(super) fn draw_anew(&mut self, request: &PlayRequest) {
        self.smart.fresh = (request.uris.len() != 1).then(|| (Instant::now(), request.position_ms));
        if self.targets_own_soloist() {
            // The same song started over is no news to `follow_smart_shuffle`.
            self.queue_recheck_at = Some(Instant::now() + QUEUE_RECHECK * 2);
        }
    }

    /// Asks Soloist for a new order once what was picked to play has started.
    pub(super) fn reshuffle_if_fresh(&mut self) {
        let Some((picked, from_ms)) = self.smart.fresh else {
            return;
        };
        if self.reshuffling() || !self.targets_own_soloist() {
            return;
        }
        let expected = self
            .intent_track
            .as_ref()
            .is_some_and(|intent| self.intent_held(intent));
        let playing = self
            .remote_fresh()
            .is_some_and(|remote| remote.state.is_playing && remote.received_at > picked);
        // Which song an album starts with may not be known. One that has
        // played for longer than since the pick is the song from before.
        let started = self.now_playing_live().filter(|now| {
            let played = Duration::from_millis(now.position_ms.saturating_sub(from_ms).into());
            playing && !expected && played <= picked.elapsed() + START_SLACK
        });
        let Some(now) = started else {
            if picked.elapsed() < START_PATIENCE {
                self.remote_recheck_at = Some(Instant::now() + START_LOOK_EVERY);
            }
            return;
        };
        self.smart.fresh = None;
        if !now.shuffle {
            return;
        }
        let mut heard: Vec<String> = Vec::new();
        let lately = self.smart.heard.iter().map(|heard| &heard.uri);
        let before = self.plays.plays().iter().map(|play| &play.track.uri);
        for uri in lately.chain(before) {
            if heard.len() >= JUST_HEARD {
                break;
            }
            if *uri != now.uri && !heard.contains(uri) {
                heard.push(uri.clone());
            }
        }
        self.smart.reshuffling = Some(Instant::now());
        self.backend.api(ApiRequest::Reshuffle {
            device_id: self.soloist_device_id.clone(),
            heard,
        });
    }

    /// Whether a new order is on its way. Until it is there Soloist reports
    /// shuffle off, and orders that do not stay.
    pub(super) fn reshuffling(&self) -> bool {
        self.smart
            .reshuffling
            .is_some_and(|at| at.elapsed() < RESHUFFLE_PATIENCE)
    }

    /// The new order is there.
    pub(super) fn reshuffled(&mut self, result: Result<(), crate::api::ApiError>) {
        self.smart.reshuffling = None;
        if let Err(error) = &result {
            log::warn!("Soloist drew no new order: {error}");
        }
        if result.is_err() || !self.shuffle_wanted {
            // It may have failed halfway, or shuffle was turned off meanwhile.
            self.set_shuffle(self.shuffle_wanted);
            return;
        }
        self.poll_remote_soon();
        self.refresh_queue(true);
        // Something else was played meanwhile.
        self.reshuffle_if_fresh();
    }

    /// Counts a song that has started. Runs after playback is confirmed; the
    /// same song is counted once.
    pub(super) fn follow_smart_shuffle(&mut self) {
        let Some(now) = self.now_playing_live() else {
            return;
        };
        if now.is_episode {
            return;
        }
        self.reshuffle_if_fresh();
        let sequence = if now.local {
            self.local.track_sequence
        } else {
            0
        };
        let playing = (now.uri.clone(), sequence);
        if self.smart.counted.as_ref() == Some(&playing) {
            return;
        }
        self.smart.counted = Some(playing);
        if self
            .smart
            .heard
            .front()
            .is_none_or(|last| last.uri != now.uri)
        {
            self.smart.heard.push_front(Heard {
                uri: now.uri.clone(),
                artists: now
                    .artists
                    .iter()
                    .map(|artist| artist.name.to_lowercase())
                    .collect(),
            });
            self.smart.heard.truncate(SONG_REST);
        }
        if self.targets_own_soloist() {
            // A skip can miss that the song it went to was the queued one.
            self.consume_manual_queue_head(&now.uri);
            // Soloist says which queued songs it still has: see `settle_queued`.
            self.queue_recheck_at = Some(Instant::now() + QUEUE_RECHECK);
        }
        if !now.shuffle {
            return;
        }

        let context = self.playing_context_uri();
        if context != self.smart.context {
            self.smart.context = context;
            self.smart.waiting.clear();
            self.smart.asked = None;
            self.smart.own_songs = 0;
        }
        if self.smart.on {
            self.load_own_songs();
            if self.smart_suggestion(&now.uri) {
                self.smart.own_songs = 0;
            } else {
                self.smart.own_songs += 1;
            }
            if self.smart.waiting.is_empty() {
                self.ask_for_suggestions(&now.uri);
            }
        }
    }

    /// Queues a suggestion that is due when the song is about to end.
    pub(super) fn suggest_in_time(&mut self, ctx: &egui::Context) {
        if !self.smart.on || self.smart.waiting.is_empty() {
            return;
        }
        let Some(now) = self
            .now_playing_live()
            .filter(|now| now.playing && now.shuffle)
        else {
            return;
        };
        let counted = self.smart.counted.as_ref();
        if now.duration_ms == 0 || counted.is_none_or(|(uri, _)| *uri != now.uri) {
            return;
        }
        let left = Duration::from_millis(now.duration_ms.saturating_sub(now.position_ms).into());
        if left > SUGGEST_BEFORE {
            ctx.request_repaint_after(left - SUGGEST_BEFORE);
        } else {
            self.queue_due_suggestion();
        }
    }

    /// The songs of the context that plays, as far as they are loaded, and
    /// how many it has.
    fn own_songs(&self) -> Option<(Vec<&Track>, usize)> {
        let context = self.smart.context.as_deref()?;
        let (rows, total): (Vec<&Track>, Option<u32>) =
            if let Some(id) = context.strip_prefix("spotify:playlist:") {
                let list = &self.playlist_pages.get(id)?.items;
                let rows = list
                    .items
                    .iter()
                    .filter_map(|row| match row.playable()? {
                        PlayableItem::Track(track) => Some(track),
                        PlayableItem::Episode(_) => None,
                    })
                    .collect();
                (rows, list.total)
            } else if context.ends_with(":collection") {
                let list = &self.library.liked;
                (
                    list.items.iter().map(|row| &row.track).collect(),
                    list.total,
                )
            } else {
                return None;
            };
        let total = total.map_or(rows.len(), |total| rows.len().max(total as usize));
        Some((rows, total))
    }

    /// Loads the rest of the playlist that plays, a page with every song, so
    /// none of its own songs is suggested.
    fn load_own_songs(&mut self) {
        let Some((held, total)) = self.own_songs().map(|(rows, total)| (rows.len(), total)) else {
            return;
        };
        if held >= total.min(ROWS_LOADED) {
            return;
        }
        let page = match self.smart.context.as_deref() {
            Some(context) => match context.strip_prefix("spotify:playlist:") {
                Some(id) => Page::Playlist(id.to_owned()),
                None => Page::LikedSongs,
            },
            None => return,
        };
        self.load_more(page);
    }

    /// Whether one of the last `back` songs was by one of `track`'s artists.
    fn heard_artist(&self, track: &Track, back: usize) -> bool {
        self.smart.heard.iter().take(back).any(|heard| {
            track
                .artists
                .iter()
                .any(|artist| heard.artists.contains(&artist.name.to_lowercase()))
        })
    }

    /// The queue draws its songs from the cache.
    fn cache_queued(&mut self, track: &Track) {
        if let Some(id) = track.id.clone() {
            self.track_used.insert(id.clone(), Instant::now());
            self.track_cache.entry(id).or_insert_with(|| track.clone());
        }
    }

    /// Adds the next suggestion once enough of the listener's songs played.
    fn queue_due_suggestion(&mut self) {
        if self.smart.gap == 0 {
            self.smart.gap = GAPS[rand::random_range(0..GAPS.len())];
        }
        // One still queued from before something else was played comes first.
        let queued = self.manual_queue.iter();
        if self.smart.own_songs < self.smart.gap
            || queued.into_iter().any(|uri| self.smart_suggestion(uri))
        {
            return;
        }
        // One by another artist than just played, where there is one.
        let apart = self
            .smart
            .waiting
            .iter()
            .position(|track| !self.heard_artist(track, ARTIST_REST))
            .unwrap_or(0);
        let Some(track) = self.smart.waiting.remove(apart) else {
            return;
        };
        self.smart.own_songs = 0;
        self.smart.gap = 0;
        self.smart.suggested.push_back(Suggested {
            uri: track.uri.clone(),
            context: self.smart.context.clone(),
            ..Suggested::default()
        });
        if self.smart.suggested.len() > REMEMBERED {
            self.smart.suggested.pop_front();
        }
        self.cache_queued(&track);
        log::info!("smart shuffle: queueing {}", track.uri);
        self.queue_one(track.uri, track.name, false);
    }

    /// Asks for songs like what plays: the radio of its playlist or of the
    /// song itself, by turns. Radios need a playback session of Spotifast's
    /// own; without one, similar songs are looked up instead.
    fn ask_for_suggestions(&mut self, playing: &str) {
        if let Some(asked) = &self.smart.asked {
            if asked.at.elapsed() < PATIENCE {
                return;
            }
            self.tell_no_suggestions();
        }
        if !self.local_ready {
            self.look_up_similar_songs();
            return;
        }
        let mut seeds: Vec<String> = self
            .smart
            .context
            .as_deref()
            .into_iter()
            .chain([playing])
            .filter(|uri| util::station_uri(uri).is_some())
            .map(str::to_owned)
            .collect();
        if seeds.is_empty() {
            return;
        }
        let seed = seeds.swap_remove(rand::random_range(0..seeds.len()));
        self.load_generation = self.load_generation.wrapping_add(1);
        self.smart.asked = Some(Asked {
            generation: self.load_generation,
            at: Instant::now(),
        });
        self.backend.send(Command::Radio {
            seed,
            generation: self.load_generation,
        });
    }

    /// Looks for other songs by the artist that plays and by artists of the
    /// playlist, and by artists they made songs with.
    fn look_up_similar_songs(&mut self) {
        let mut artists: Vec<String> = Vec::new();
        let mut known: HashSet<String> = HashSet::new();
        if let Some(now) = self.now_playing_live() {
            artists.extend(now.artists.iter().take(1).map(|artist| artist.name.clone()));
        }
        if let Some((rows, _)) = self.own_songs() {
            for artist in rows.iter().flat_map(|track| &track.artists) {
                known.insert(artist.name.to_lowercase());
            }
            for _ in 0..SEEDS * 4 {
                if rows.is_empty() || artists.len() >= SEEDS {
                    break;
                }
                let row = rows[rand::random_range(0..rows.len())];
                if let Some(artist) = row.artists.first()
                    && !artists.contains(&artist.name)
                {
                    artists.push(artist.name.clone());
                }
            }
        }
        artists.retain(|name| !name.trim().is_empty());
        if artists.is_empty() {
            return;
        }
        self.load_generation = self.load_generation.wrapping_add(1);
        self.smart.asked = Some(Asked {
            generation: self.load_generation,
            at: Instant::now(),
        });
        self.backend.api(ApiRequest::SimilarSongs {
            generation: self.load_generation,
            artists,
            known,
        });
    }

    /// Takes a radio asked for by smart shuffle. Hands back any other.
    pub(super) fn receive_suggestions(
        &mut self,
        generation: u64,
        result: Result<Vec<Track>, String>,
    ) -> Option<Result<Vec<Track>, String>> {
        if self
            .smart
            .asked
            .as_ref()
            .is_none_or(|asked| asked.generation != generation)
        {
            return Some(result);
        }
        self.smart.asked = None;
        let tracks = result.unwrap_or_else(|error| {
            log::warn!("smart shuffle: {error}");
            Vec::new()
        });
        if tracks.is_empty() && self.local_ready {
            // No radio for this one: look for similar songs instead.
            self.look_up_similar_songs();
            if self.smart.asked.is_some() {
                return None;
            }
        }
        self.take_suggestions(tracks);
        None
    }

    /// Takes the similar songs smart shuffle looked up.
    pub(super) fn receive_similar_songs(
        &mut self,
        generation: u64,
        result: Result<Vec<Track>, String>,
    ) {
        if self
            .smart
            .asked
            .as_ref()
            .is_none_or(|asked| asked.generation != generation)
        {
            return;
        }
        self.smart.asked = None;
        let tracks = result.unwrap_or_else(|error| {
            log::warn!("smart shuffle: {error}");
            Vec::new()
        });
        self.take_suggestions(tracks);
    }

    fn take_suggestions(&mut self, tracks: Vec<Track>) {
        let own: HashSet<String> = self
            .smart
            .context
            .as_deref()
            .and_then(|context| self.context_track_uris(context))
            .unwrap_or_default()
            .into_iter()
            .collect();
        let playing = self.smart.counted.as_ref().map(|(uri, _)| uri.clone());
        let mut fresh: Vec<Track> = tracks
            .into_iter()
            .filter(|track| {
                track.uri.starts_with("spotify:track:")
                    && track.is_playable != Some(false)
                    && !own.contains(&track.uri)
                    && playing.as_ref() != Some(&track.uri)
                    && !self.smart_suggestion(&track.uri)
                    && !self.smart.heard.iter().any(|heard| heard.uri == track.uri)
            })
            .collect();
        for last in (1..fresh.len()).rev() {
            fresh.swap(last, rand::random_range(0..=last));
        }
        self.smart.waiting = fresh.into();
        if self.smart.waiting.is_empty() {
            self.tell_no_suggestions();
        } else {
            self.smart.told = false;
        }
    }

    fn tell_no_suggestions(&mut self) {
        if !std::mem::replace(&mut self.smart.told, true) {
            self.toast(gettext(
                self.locale,
                "Smart shuffle: no suggestions from Spotify right now",
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::headless_app;
    use super::*;
    use crate::api::models::Owner;

    fn song(id: &str) -> Track {
        Track {
            id: Some(id.into()),
            uri: format!("spotify:track:{id}"),
            name: id.into(),
            ..Default::default()
        }
    }

    fn play(app: &mut App, id: &str) {
        app.local.connected = true;
        app.local.shuffle = true;
        app.local.playback = Playback::Playing;
        app.local.track_sequence += 1;
        app.local.track = Some(crate::player::LocalTrack {
            uri: format!("spotify:track:{id}"),
            ..Default::default()
        });
        app.follow_smart_shuffle();
    }

    /// The song that plays is about to end.
    fn nearly_over(app: &mut App) {
        if let Some(track) = &mut app.local.track {
            track.duration_ms = 100_000;
        }
        app.local.position_ms = 90_000;
        app.suggest_in_time(&egui::Context::default());
    }

    fn answer(app: &mut App, songs: &[&str]) {
        let generation = app
            .smart
            .asked
            .as_ref()
            .expect("a radio asked for")
            .generation;
        let songs = songs.iter().map(|id| song(id)).collect();
        assert!(app.receive_suggestions(generation, Ok(songs)).is_none());
    }

    fn smart_app() -> App {
        let mut app = headless_app();
        app.shuffle_wanted = true;
        app.set_smart_shuffle(true);
        app
    }

    #[test]
    fn a_suggestion_is_queued_once_its_gap_of_own_songs_has_played() {
        let mut app = smart_app();
        app.smart.gap = 3;
        play(&mut app, "a");
        answer(&mut app, &["x", "y"]);
        nearly_over(&mut app);
        play(&mut app, "b");
        nearly_over(&mut app);
        assert!(app.manual_queue.is_empty(), "too soon");
        play(&mut app, "c");
        app.local.position_ms = 0;
        app.local.track.as_mut().unwrap().duration_ms = 100_000;
        app.suggest_in_time(&egui::Context::default());
        assert!(app.manual_queue.is_empty(), "not before the song ends");
        nearly_over(&mut app);
        assert_eq!(app.manual_queue.len(), 1);
        let queued = app.manual_queue[0].clone();
        assert!(app.smart_suggestion(&queued));
        assert_eq!(app.smart.gap, 0, "the next gap is drawn anew");
        // Another waits for as long as this one has not played.
        app.smart.own_songs = 5;
        nearly_over(&mut app);
        assert_eq!(app.manual_queue, [queued.clone()]);
        // The suggestion itself does not count as one of the listener's.
        app.manual_queue.clear();
        play(&mut app, queued.trim_start_matches("spotify:track:"));
        assert_eq!(app.smart.own_songs, 0);
        app.backend.shutdown();
    }

    const PLAYLIST: &str = "spotify:playlist:mine";

    /// Smart shuffle on the listener's own playlist, whose songs are "a" and
    /// "b", with the suggestion "x" playing.
    fn suggestion_playing(all_loaded: bool) -> App {
        let mut app = smart_app();
        app.backend.set_offline(true);
        app.user = Some(User {
            id: "me".into(),
            ..Default::default()
        });
        let row = |id: &str| PlaylistItem {
            item: Some(PlayableItem::Track(song(id))),
            ..Default::default()
        };
        app.playlist_pages.insert(
            "mine".into(),
            PlaylistPage {
                playlist: Loadable::Loaded(Playlist {
                    id: "mine".into(),
                    uri: PLAYLIST.into(),
                    name: "Late drive".into(),
                    owner: Owner {
                        id: Some("me".into()),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
                items: PagedList {
                    items: vec![row("a"), row("b")],
                    total: Some(if all_loaded { 2 } else { 900 }),
                    next_offset: (!all_loaded).then_some(2),
                    loaded_once: true,
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        from(&mut app, PLAYLIST);
        app.smart.gap = 1;
        play(&mut app, "a");
        answer(&mut app, &["x"]);
        nearly_over(&mut app);
        app.manual_queue.clear();
        play(&mut app, "x");
        app.backend.take_playlist_add_requests();
        app
    }

    fn from(app: &mut App, context: &str) {
        app.assumed_context = Some(AssumedContext {
            uri: context.into(),
            shuffle: Some(true),
            at: Instant::now(),
        });
    }

    fn press(app: &mut App, id: &str) {
        let heart = Action::ToggleHeart(format!("spotify:track:{id}"));
        app.apply(heart, &egui::Context::default());
    }

    /// What Spotify was asked to change since: "+x" and "-x", or "?x".
    fn asked(app: &App) -> Vec<String> {
        let id = |uri: &String| uri.trim_start_matches("spotify:track:").to_owned();
        app.backend
            .take_playlist_add_requests()
            .iter()
            .map(|request| match request {
                ApiRequest::AddToPlaylist { uris, .. } => format!("+{}", id(&uris[0])),
                ApiRequest::RemoveFromPlaylist { uris, .. } => format!("-{}", id(&uris[0])),
                ApiRequest::CheckPlaylistDuplicates { items, .. } => {
                    format!("?{}", id(&items[0].uri().to_owned()))
                }
                _ => "other".into(),
            })
            .collect()
    }

    fn answered(app: &mut App, done: bool) {
        app.handle_api(ApiResponse::PlaylistItemsChanged {
            id: "mine".into(),
            message: String::new(),
            result: if done {
                Ok(Some("next".into()))
            } else {
                Err(crate::api::ApiError::Status {
                    status: 403,
                    message: "no".into(),
                })
            },
        });
    }

    fn songs(app: &App) -> Vec<String> {
        let mut songs = app.context_track_uris(PLAYLIST).unwrap();
        for uri in &mut songs {
            *uri = uri.trim_start_matches("spotify:track:").to_owned();
        }
        songs
    }

    #[test]
    fn the_heart_of_a_suggestion_puts_it_in_the_playlist_and_takes_it_out() {
        let mut app = suggestion_playing(true);
        let x = "spotify:track:x";
        assert_eq!(app.heart(x), Some(false));
        press(&mut app, "x");
        assert_eq!(app.heart(x), Some(true), "filled at once");
        assert_eq!(asked(&app), ["+x"]);
        assert_eq!(songs(&app), ["a", "b", "x"]);
        assert_eq!(app.is_saved(x), None, "not a liked song");
        answered(&mut app, true);
        assert_eq!(app.heart(x), Some(true));

        press(&mut app, "x");
        assert_eq!(app.heart(x), Some(false));
        assert_eq!(asked(&app), ["-x"]);
        answered(&mut app, true);
        assert_eq!(songs(&app), ["a", "b"]);
        assert_eq!(app.heart(x), Some(false));

        // One in the playlist is not suggested again.
        press(&mut app, "x");
        answered(&mut app, true);
        app.take_suggestions(vec![song("x"), song("y")]);
        let waiting: Vec<_> = app.smart.waiting.iter().map(|track| &track.name).collect();
        assert_eq!(waiting, ["y"]);
        app.backend.shutdown();
    }

    #[test]
    fn every_other_heart_saves_to_liked_songs() {
        // The playlist's own song.
        let mut app = suggestion_playing(true);
        play(&mut app, "b");
        press(&mut app, "b");
        assert_eq!(app.is_saved("spotify:track:b"), Some(true));
        assert!(app.heart_playlist("spotify:track:b").is_none());
        // One from search, and the suggestion itself once played from there.
        from(&mut app, "");
        for id in ["s", "x"] {
            play(&mut app, id);
            press(&mut app, id);
            let uri = format!("spotify:track:{id}");
            assert_eq!(app.is_saved(&uri), Some(true));
            assert_eq!(app.heart(&uri), Some(true));
        }
        assert!(asked(&app).is_empty());
        assert_eq!(songs(&app), ["a", "b"]);
        app.backend.shutdown();

        // A playlist the account may not add to.
        let mut app = suggestion_playing(true);
        let page = app.playlist_pages.get_mut("mine").unwrap();
        page.playlist.get_mut().unwrap().owner.id = Some("someone".into());
        press(&mut app, "x");
        assert_eq!(app.is_saved("spotify:track:x"), Some(true));
        assert!(asked(&app).is_empty());
        app.backend.shutdown();
    }

    #[test]
    fn a_heart_pressed_quickly_or_refused_ends_where_it_shows() {
        let mut app = suggestion_playing(true);
        let x = "spotify:track:x";
        // Out again before Spotify has answered: the second change waits.
        press(&mut app, "x");
        press(&mut app, "x");
        assert_eq!(app.heart(x), Some(false));
        assert_eq!(asked(&app), ["+x"]);
        answered(&mut app, true);
        assert_eq!(asked(&app), ["-x"]);
        answered(&mut app, true);
        assert!(asked(&app).is_empty());
        assert_eq!(songs(&app), ["a", "b"]);
        // Three presses are one, and one song in the playlist.
        for _ in 0..3 {
            press(&mut app, "x");
        }
        answered(&mut app, true);
        assert_eq!(asked(&app), ["+x"]);
        assert_eq!(songs(&app), ["a", "b", "x"]);
        // Taken out in the playlist itself, the heart empties too.
        app.remove_from_playlist("mine".into(), vec![x.into()], Vec::new());
        assert_eq!(app.heart(x), Some(false));
        answered(&mut app, true);
        asked(&app);

        press(&mut app, "x");
        answered(&mut app, false);
        assert_eq!(app.heart(x), Some(false), "refused");
        assert_eq!(asked(&app), ["+x"]);
        assert!(app.heart_playlist(x).is_some(), "and can be tried again");
        app.backend.shutdown();
    }

    #[test]
    fn a_playlist_not_wholly_loaded_is_asked_about_first() {
        let x = "spotify:track:x";
        let checked = |app: &mut App, found: Vec<String>| {
            app.handle_api(ApiResponse::PlaylistDuplicatesChecked {
                playlist_id: "mine".into(),
                playlist_name: "Late drive".into(),
                items: vec![PlayableItem::Track(song("x"))],
                position: None,
                result: Ok(found),
            });
        };
        let mut app = suggestion_playing(false);
        press(&mut app, "x");
        assert_eq!(asked(&app), ["?x"]);
        checked(&mut app, Vec::new());
        assert_eq!(asked(&app), ["+x"]);
        assert_eq!(app.heart(x), Some(true));
        app.backend.shutdown();

        // Called off meanwhile.
        let mut app = suggestion_playing(false);
        press(&mut app, "x");
        press(&mut app, "x");
        checked(&mut app, Vec::new());
        assert_eq!(asked(&app), ["?x"]);
        assert_eq!(app.heart(x), Some(false));
        assert!(!app.playlist_busy);
        app.backend.shutdown();

        // It has the song already: no second copy, and no question.
        let mut app = suggestion_playing(false);
        press(&mut app, "x");
        checked(&mut app, vec![x.into()]);
        assert_eq!(asked(&app), ["?x"]);
        assert!(app.dialog.is_none() && !app.playlist_busy);
        assert!(app.heart_playlist(x).is_none(), "one of its own songs");
        app.backend.shutdown();
    }

    #[test]
    fn suggestions_come_after_one_two_or_three_songs_with_no_pattern() {
        let mut app = smart_app();
        let ids: Vec<String> = (0..200).map(|index| format!("s{index}")).collect();
        play(&mut app, "first");
        answer(
            &mut app,
            &ids.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        let mut gaps = Vec::new();
        let mut own = 1;
        for index in 0..240 {
            nearly_over(&mut app);
            if let Some(next) = (!app.manual_queue.is_empty()).then(|| app.manual_queue.remove(0)) {
                gaps.push(own);
                own = 0;
                play(&mut app, next.trim_start_matches("spotify:track:"));
            } else {
                own += 1;
                play(&mut app, &format!("own{index}"));
            }
        }
        assert!(gaps.iter().all(|gap| (1..=3).contains(gap)), "{gaps:?}");
        for gap in 1..=3 {
            assert!(gaps.contains(&gap), "{gap} never came up: {gaps:?}");
        }
        app.backend.shutdown();
    }

    /// Plays from a playlist of `count` songs, by one artist per `each`.
    fn playlist_app(count: usize, each: usize) -> App {
        let mut app = headless_app();
        let row = |index: usize| crate::api::models::PlaylistItem {
            item: Some(PlayableItem::Track(Track {
                artists: vec![ArtistRef {
                    name: format!("Artist {}", index / each),
                    ..Default::default()
                }],
                ..song(&format!("p{index}"))
            })),
            ..Default::default()
        };
        let mut items = PagedList::default();
        items.restore_cached((0..count).map(row).collect(), count as u32, None);
        app.playlist_pages.insert(
            "mine".into(),
            PlaylistPage {
                items,
                ..Default::default()
            },
        );
        app.smart.context = Some("spotify:playlist:mine".into());
        app
    }

    /// The same, as this computer's Soloist reports it.
    fn soloist_plays(app: &mut App, playing: &str, shuffle: bool) {
        soloist_plays_at(app, playing, shuffle, 0);
    }

    fn soloist_plays_at(app: &mut App, playing: &str, shuffle: bool, position_ms: u32) {
        app.auth = AuthStatus::Connected {
            username: "me".into(),
        };
        app.soloist_device_id = Some("own".into());
        app.remote_poll_seq += 1;
        app.handle_api(crate::backend::ApiResponse::PlaybackState {
            seq: app.remote_poll_seq,
            result: Ok(Some(crate::api::models::PlaybackState {
                device: Some(Device {
                    id: Some("own".into()),
                    is_active: true,
                    ..Default::default()
                }),
                shuffle_state: shuffle,
                is_playing: true,
                progress_ms: Some(position_ms),
                item: Some(PlayableItem::Track(Track {
                    duration_ms: 180_000,
                    ..song(playing)
                })),
                context: Some(crate::api::models::Context {
                    uri: "spotify:playlist:mine".into(),
                    ..Default::default()
                }),
                ..Default::default()
            })),
        });
    }

    /// Soloist's queue: `rows`, the first `queued` of them put there.
    fn soloist_reads(app: &mut App, playing: &str, rows: &[&str], queued: usize) {
        app.pending_queue_batches.clear();
        app.queue_seq += 1;
        let item = |id: &&str| PlayableItem::Track(song(id));
        app.handle_api(crate::backend::ApiResponse::SoloistQueue {
            seq: app.queue_seq,
            queue: Queue {
                currently_playing: Some(item(&playing)),
                queue: rows.iter().map(item).collect(),
            },
            queued,
        });
    }

    fn shown(app: &App) -> Vec<String> {
        let queue = app.queue.get().expect("a queue");
        let rows = queue.queue.iter();
        rows.map(|item| item.uri().replace("spotify:track:", ""))
            .collect()
    }

    fn pick(app: &mut App, id: &str) {
        app.play_request(
            PlayRequest::context("spotify:playlist:mine")
                .starting_at_uri(format!("spotify:track:{id}")),
            false,
        );
    }

    /// The songs named as just heard, for each new order asked for.
    fn new_orders(app: &App) -> Vec<Vec<String>> {
        app.backend
            .take_remote_shuffle_requests()
            .into_iter()
            .filter_map(|request| match request {
                ApiRequest::Reshuffle { heard, .. } => Some(heard),
                _ => None,
            })
            .collect()
    }

    fn soloist_app() -> App {
        let mut app = playlist_app(43, 2);
        app.shuffle_wanted = true;
        soloist_plays(&mut app, "p0", true);
        soloist_reads(&mut app, "p0", &["p1", "p2"], 0);
        assert!(new_orders(&app).is_empty(), "nothing was picked");
        app
    }

    #[test]
    fn every_song_picked_gets_a_new_order() {
        let mut app = soloist_app();
        for (at, id) in ["p5", "p9", "p5"].into_iter().enumerate() {
            pick(&mut app, id);
            assert!(new_orders(&app).is_empty(), "it has not started");
            soloist_plays(&mut app, id, true);
            let orders = new_orders(&app);
            assert_eq!(orders.len(), 1, "pick {at}");
            assert!(!orders[0].contains(&format!("spotify:track:{id}")));
            app.reshuffled(Ok(()));
            soloist_reads(&mut app, id, &["p3", "p4"], 0);
        }
        // The songs that follow by themselves, or by Next, keep it.
        for id in ["p3", "p4"] {
            soloist_plays(&mut app, id, true);
            soloist_reads(&mut app, id, &["p7"], 0);
        }
        assert!(new_orders(&app).is_empty());
        app.backend.shutdown();
    }

    #[test]
    fn the_same_song_picked_again_gets_a_new_order_too() {
        let mut app = soloist_app();
        for _ in 0..3 {
            pick(&mut app, "p0");
            soloist_plays(&mut app, "p0", true);
            soloist_reads(&mut app, "p0", &["p1", "p2"], 0);
            assert_eq!(new_orders(&app).len(), 1);
            app.reshuffled(Ok(()));
        }
        app.backend.shutdown();
    }

    /// Which song starts is not known for an album that was never opened.
    #[test]
    fn a_new_order_waits_for_an_album_whose_songs_are_unknown() {
        let mut app = soloist_app();
        for (before, first) in [("p0", "a1"), ("a1", "a1")] {
            app.play_request(PlayRequest::context("spotify:album:unopened"), false);
            assert!(app.intent_track.is_none(), "the first song is unknown");
            // The song from before still plays for a moment.
            soloist_plays_at(&mut app, before, true, 30_000);
            soloist_reads(&mut app, before, &["p1", "p2"], 0);
            assert!(new_orders(&app).is_empty(), "the album has not started");
            assert!(app.remote_recheck_at.is_some(), "it looks again soon");
            soloist_plays(&mut app, first, true);
            assert_eq!(new_orders(&app).len(), 1);
            app.reshuffled(Ok(()));
        }
        app.backend.shutdown();
    }

    #[test]
    fn a_new_order_begins_with_none_of_the_songs_just_heard() {
        let mut app = soloist_app();
        for id in ["p1", "p2", "p3"] {
            soloist_plays(&mut app, id, true);
        }
        pick(&mut app, "p2");
        soloist_plays(&mut app, "p2", true);
        let heard = new_orders(&app).remove(0);
        assert_eq!(
            heard[..3],
            ["spotify:track:p3", "spotify:track:p1", "spotify:track:p0"]
        );
        assert!(heard.len() <= JUST_HEARD);
        app.backend.shutdown();
    }

    #[test]
    fn no_new_order_without_shuffle_or_for_one_song() {
        let mut app = soloist_app();
        app.play_request(PlayRequest::tracks(vec!["spotify:track:p5".into()]), false);
        soloist_plays(&mut app, "p5", true);
        assert!(new_orders(&app).is_empty());
        app.shuffle_wanted = false;
        pick(&mut app, "p6");
        soloist_plays(&mut app, "p6", false);
        assert!(new_orders(&app).is_empty());
        app.backend.shutdown();
    }

    #[test]
    fn orders_that_do_not_stay_are_not_shown() {
        let mut app = soloist_app();
        pick(&mut app, "p5");
        soloist_plays(&mut app, "p5", true);
        // Off for a moment, with the playlist's own order.
        soloist_plays(&mut app, "p5", false);
        assert_eq!(app.shuffle_mode(), ShuffleMode::On);
        assert!(app.shuffle_wanted);
        soloist_reads(&mut app, "p5", &["p6", "p7", "p8"], 0);
        assert_eq!(shown(&app), ["p1", "p2"], "the last one stays on show");
        app.reshuffled(Ok(()));
        soloist_reads(&mut app, "p5", &["p31", "p7", "p19"], 0);
        assert_eq!(shown(&app), ["p31", "p7", "p19"]);
        app.backend.shutdown();
    }

    #[test]
    fn what_happens_during_a_new_order_is_not_lost() {
        let mut app = soloist_app();
        pick(&mut app, "p5");
        soloist_plays(&mut app, "p5", true);
        pick(&mut app, "p9");
        soloist_plays(&mut app, "p9", true);
        assert_eq!(new_orders(&app).len(), 1, "one at a time");
        app.reshuffled(Ok(()));
        assert_eq!(new_orders(&app).len(), 1, "now the second pick's");
        app.set_shuffle(false);
        app.backend.take_remote_shuffle_requests();
        app.reshuffled(Ok(()));
        let after = app.backend.take_remote_shuffle_requests();
        assert!(matches!(
            after[..],
            [ApiRequest::Remote { flag: false, .. }]
        ));
        app.backend.shutdown();
    }

    #[test]
    fn a_song_stuck_in_the_apps_queue_goes() {
        let mut app = soloist_app();
        app.manual_queue = vec!["spotify:track:p7".into(), "spotify:track:p8".into()];
        soloist_plays(&mut app, "p8", true);
        assert_eq!(app.manual_queue.len(), 2, "the first never left");
        soloist_reads(&mut app, "p8", &["mine", "p2", "p3"], 1);
        assert_eq!(app.manual_queue, ["spotify:track:mine"]);
        // One added just now, which Soloist does not list yet, stays.
        app.show_queued_song("spotify:track:p2", "p2");
        soloist_reads(&mut app, "p8", &["mine", "p2", "p3"], 1);
        assert_eq!(app.manual_queue, ["spotify:track:mine", "spotify:track:p2"]);
        assert_eq!(shown(&app)[..2], ["mine", "p2"]);
        app.backend.shutdown();
    }

    fn hear(app: &mut App, track: &Track) {
        app.smart.heard.push_front(Heard {
            uri: track.uri.clone(),
            artists: track
                .artists
                .iter()
                .map(|artist| artist.name.to_lowercase())
                .collect(),
        });
    }

    #[test]
    fn similar_songs_are_looked_up_without_a_playback_session() {
        let mut app = playlist_app(60, 1);
        app.smart.on = true;
        app.local_ready = false;
        app.ask_for_suggestions("spotify:track:p1");
        let generation = app.smart.asked.as_ref().expect("a search").generation;
        // Neither a song of the playlist nor one heard already.
        hear(&mut app, &song("old"));
        app.receive_similar_songs(generation.wrapping_add(1), Ok(vec![song("late")]));
        assert!(
            app.smart.waiting.is_empty(),
            "an answer to another question"
        );
        app.receive_similar_songs(generation, Ok(vec![song("p3"), song("old"), song("new")]));
        assert!(app.smart.asked.is_none());
        let waiting: Vec<&str> = app
            .smart
            .waiting
            .iter()
            .map(|track| track.uri.as_str())
            .collect();
        assert_eq!(waiting, ["spotify:track:new"]);
        app.backend.shutdown();
    }

    #[test]
    fn a_repeated_report_counts_a_song_once() {
        let mut app = smart_app();
        app.smart.gap = 2;
        play(&mut app, "a");
        answer(&mut app, &["x"]);
        for _ in 0..5 {
            app.follow_smart_shuffle();
            nearly_over(&mut app);
        }
        assert!(app.manual_queue.is_empty());
    }

    #[test]
    fn a_late_answer_queues_the_suggestion_already_due() {
        let mut app = smart_app();
        app.smart.gap = 3;
        for id in ["a", "b", "c"] {
            play(&mut app, id);
        }
        assert!(app.manual_queue.is_empty());
        answer(&mut app, &["c", "x"]);
        nearly_over(&mut app);
        assert_eq!(
            app.manual_queue,
            ["spotify:track:x"],
            "never the song playing"
        );
    }

    #[test]
    fn plain_shuffle_and_no_shuffle_queue_nothing() {
        let mut app = headless_app();
        play(&mut app, "a");
        assert!(app.smart.asked.is_none());
        app.smart.on = true;
        app.local.shuffle = false;
        app.follow_smart_shuffle();
        assert!(app.smart.asked.is_none());
    }

    #[test]
    fn another_radio_is_handed_back() {
        let mut app = smart_app();
        play(&mut app, "a");
        let other = app.load_generation.wrapping_add(1);
        assert!(app.receive_suggestions(other, Ok(Vec::new())).is_some());
        assert!(app.smart.asked.is_some());
    }

    #[test]
    fn no_suggestions_is_said_once() {
        let mut app = smart_app();
        play(&mut app, "a");
        answer(&mut app, &[]);
        play(&mut app, "b");
        answer(&mut app, &[]);
        let said = app
            .toasts
            .iter()
            .filter(|toast| toast.message.contains("Smart shuffle"))
            .count();
        assert_eq!(said, 1);
    }

    #[test]
    fn the_button_goes_off_shuffle_smart_off() {
        let ctx = egui::Context::default();
        let mut app = headless_app();
        let mut seen = Vec::new();
        for _ in 0..3 {
            app.apply(Action::ToggleShuffle, &ctx);
            seen.push((app.shuffle_wanted, app.smart_shuffle()));
        }
        assert_eq!(seen, [(true, false), (true, true), (false, false)]);
    }

    #[test]
    fn the_buttons_mode_follows_each_click() {
        let mut app = headless_app();
        for mode in [ShuffleMode::On, ShuffleMode::Smart, ShuffleMode::Off] {
            app.cycle_shuffle();
            assert_eq!(app.shuffle_mode(), mode);
        }
        app.backend.shutdown();
    }

    #[test]
    fn saving_colours_makes_a_theme_and_never_replaces_one() {
        let ctx = egui::Context::default();
        let mut app = headless_app();
        let mut palette = Palette::dark();
        crate::customize::set_accent(&mut palette, egui::Color32::RED);
        app.settings.customize.colors = Some(palette);
        app.save_custom_theme("Mine", &ctx);
        assert_eq!(app.settings.custom_theme.as_deref(), Some("Mine.json"));
        assert_eq!(app.settings.fixed_palette(), Some(palette));
        assert!(app.settings.customize.colors.is_none());
        let file = app.dirs.config.join("themes").join("Mine.json");
        let first = std::fs::read_to_string(&file).unwrap();

        app.settings.customize.colors = Some(Palette::light());
        app.save_custom_theme("Mine", &ctx);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), first);
        assert!(app.settings.customize.colors.is_some(), "nothing is lost");
        app.backend.shutdown();
    }
}
