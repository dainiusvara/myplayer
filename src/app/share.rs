//! Sharing a playlist: a link anyone can open and save, or an invite that
//! lets friends add songs.
//!
//! Spotify's own apps make an invite by asking for a token that carries a
//! permission for a week and adding it to the playlist's link as `pt`. That
//! takes the streaming session. Without one a playlist can still be made
//! collaborative through the Web API, after which its plain link does.

use super::*;
use crate::model::ShareTo;

/// A share waiting for Spotify's token.
pub(super) struct PendingShare {
    request: u64,
    id: String,
    name: String,
    invite: bool,
    to: ShareTo,
}

/// A playlist's sharing as Spotify last had it.
pub(super) struct Undo {
    id: String,
    collaborative: bool,
    public: Option<bool>,
}

/// What the account may do with a playlist's sharing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShareAccess {
    pub owned: bool,
    pub public: bool,
    pub collaborative: bool,
}

/// The playlist's link, carrying Spotify's token when it has one.
fn playlist_link(id: &str, token: Option<&str>) -> String {
    let link = format!("https://open.spotify.com/playlist/{id}");
    match token {
        Some(token) => format!("{link}?pt={}", urlencoding::encode(token)),
        None => link,
    }
}

/// The page that hands `link` to a messaging app, with the message ready
/// for the listener to send. `None` when the link is only copied.
pub(super) fn share_page(to: ShareTo, link: &str, text: &str) -> Option<String> {
    let encode = |text: &str| urlencoding::encode(text).into_owned();
    match to {
        ShareTo::Copy => None,
        ShareTo::WhatsApp => Some(format!(
            "https://wa.me/?text={}",
            encode(&format!("{text}\n{link}"))
        )),
        ShareTo::Telegram => Some(format!(
            "https://t.me/share/url?url={}&text={}",
            encode(link),
            encode(text)
        )),
        ShareTo::Email => Some(format!(
            "mailto:?subject={}&body={}",
            encode(text),
            encode(&format!("{text}\r\n{link}"))
        )),
    }
}

impl App {
    fn shared_playlist(&self, id: &str) -> Option<&Playlist> {
        self.playlist_pages
            .get(id)
            .and_then(|page| page.playlist.get())
            .or_else(|| self.known_playlist(id))
    }

    pub fn share_access(&self, id: &str) -> ShareAccess {
        let Some(playlist) = self.shared_playlist(id) else {
            return ShareAccess::default();
        };
        ShareAccess {
            owned: self.user_id().is_some_and(|user| playlist.owned_by(user)),
            public: playlist.public == Some(true),
            collaborative: playlist.collaborative,
        }
    }

    /// Whether Spotify is being asked for an invite.
    pub fn sharing(&self) -> bool {
        self.share_pending.is_some()
    }

    pub(super) fn share_playlist(&mut self, id: String, name: String, invite: bool, to: ShareTo) {
        let access = self.share_access(&id);
        let mut share = PendingShare {
            request: 0,
            id,
            name,
            invite,
            to,
        };
        // A private playlist opens for nobody else without a token.
        if self.local_ready && access.owned && (invite || !access.public) {
            self.share_requests += 1;
            share.request = self.share_requests;
            self.backend.send(Command::InviteToPlaylist {
                request: share.request,
                id: share.id.clone(),
                add_songs: invite,
            });
            self.share_pending = Some(share);
            return;
        }
        if invite && !access.collaborative {
            self.toast_error("Turn on adding songs first");
            return;
        }
        self.hand_over(&share, None);
    }

    pub(super) fn receive_invite(&mut self, request: u64, result: Result<String, String>) {
        let Some(share) = self
            .share_pending
            .take_if(|pending| pending.request == request)
        else {
            return;
        };
        match result {
            Ok(token) => self.hand_over(&share, Some(&token)),
            // The plain link still opens a playlist that is not private.
            Err(error) if !share.invite => {
                log::warn!("no link token for the playlist: {error}");
                self.hand_over(&share, None);
            }
            Err(error) => self.toast_error(format!("Couldn't make the invite: {error}")),
        }
    }

    fn hand_over(&mut self, share: &PendingShare, token: Option<&str>) {
        let text = if share.invite {
            format!("Add songs to my playlist \"{}\" on Spotify", share.name)
        } else {
            format!("Listen to \"{}\" on Spotify", share.name)
        };
        let done = match (share.invite, token.is_some()) {
            (true, true) => "Invite link copied. It works for 7 days.",
            (true, false) => "Link copied. Anyone who opens it can add songs.",
            (false, _) => "Link copied",
        };
        self.actions.push(Action::DeliverShare {
            link: playlist_link(&share.id, token),
            text,
            done: done.into(),
            to: share.to,
        });
    }

    pub(super) fn deliver_share(
        &mut self,
        ctx: &egui::Context,
        link: String,
        text: &str,
        done: String,
        to: ShareTo,
    ) {
        if matches!(self.dialog, Some(Dialog::SharePlaylist { .. })) {
            self.dialog = None;
        }
        match share_page(to, &link, text) {
            Some(page) => self.actions.push(Action::OpenUrl(page)),
            None => {
                ctx.copy_text(link);
                self.toast(done);
            }
        }
    }

    /// Lets everyone with the playlist's link add songs, or no longer.
    pub(super) fn set_collaborative(&mut self, id: String, on: bool) {
        if !self.share_access(&id).owned {
            return;
        }
        let Some(before) = self.shared_playlist(&id) else {
            return;
        };
        let (collaborative, public) = (before.collaborative, before.public);
        self.share_undo = Some(Undo {
            id: id.clone(),
            collaborative,
            public,
        });
        // Shown at once. Spotify allows it on playlists that are not public
        // only.
        self.show_sharing(&id, on, if on { Some(false) } else { public });
        self.playlist_busy = true;
        self.backend.api(ApiRequest::SetCollaborative { id, on });
    }

    /// Spotify answered a playlist's change: one it refused is taken back.
    pub(super) fn settle_collaborative(&mut self, id: &str, agreed: bool) {
        if let Some(undo) = self.share_undo.take_if(|undo| undo.id == id)
            && !agreed
        {
            self.show_sharing(id, undo.collaborative, undo.public);
        }
    }

    fn show_sharing(&mut self, id: &str, collaborative: bool, public: Option<bool>) {
        let set = |playlist: &mut Playlist| {
            playlist.collaborative = collaborative;
            playlist.public = public;
        };
        if let Some(playlists) = self.library.playlists.get_mut() {
            playlists
                .iter_mut()
                .filter(|playlist| playlist.id == id)
                .for_each(set);
        }
        if let Some(playlist) = self
            .playlist_pages
            .get_mut(id)
            .and_then(|page| page.playlist.get_mut())
        {
            set(playlist);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::headless_app;
    use super::*;
    use crate::api::models::{Owner, User};

    fn app_with(owner: &str, public: bool) -> App {
        let mut app = headless_app();
        app.user = Some(User {
            id: "me".into(),
            ..User::default()
        });
        app.library.playlists = Loadable::Loaded(vec![Playlist {
            id: "pl1".into(),
            name: "Road trip".into(),
            uri: "spotify:playlist:pl1".into(),
            owner: Owner {
                id: Some(owner.into()),
                ..Owner::default()
            },
            public: Some(public),
            ..Playlist::default()
        }]);
        app.actions.clear();
        // Tests that need the streaming session say so.
        app.local_ready = false;
        app
    }

    fn share(app: &mut App, invite: bool) {
        app.share_playlist("pl1".into(), "Road trip".into(), invite, ShareTo::Copy);
    }

    /// The link the app was about to hand over.
    fn delivered(app: &mut App) -> Option<String> {
        app.actions.drain(..).find_map(|action| match action {
            Action::DeliverShare { link, .. } => Some(link),
            _ => None,
        })
    }

    #[test]
    fn a_link_reaches_each_messaging_app_whole() {
        let link = playlist_link("pl1", Some("a+b/c="));
        assert_eq!(
            link,
            "https://open.spotify.com/playlist/pl1?pt=a%2Bb%2Fc%3D"
        );
        assert_eq!(share_page(ShareTo::Copy, &link, "Listen"), None);
        let whatsapp = share_page(ShareTo::WhatsApp, &link, "Listen & sing").unwrap();
        assert_eq!(
            whatsapp,
            "https://wa.me/?text=Listen%20%26%20sing%0Ahttps%3A%2F%2Fopen.spotify.com\
             %2Fplaylist%2Fpl1%3Fpt%3Da%252Bb%252Fc%253D"
        );
        let telegram = share_page(ShareTo::Telegram, &link, "Listen").unwrap();
        assert!(telegram.starts_with("https://t.me/share/url?url=https%3A%2F%2Fopen"));
        assert!(telegram.ends_with("&text=Listen"));
        let email = share_page(ShareTo::Email, &link, "Listen").unwrap();
        assert!(email.starts_with("mailto:?subject=Listen&body=Listen%0D%0Ahttps"));
    }

    #[test]
    fn an_invite_waits_for_its_token() {
        let mut app = app_with("me", false);
        app.local_ready = true;
        share(&mut app, true);
        assert!(app.sharing());
        assert_eq!(delivered(&mut app), None);
        let request = app.share_requests;
        app.receive_invite(request + 1, Ok("late".into()));
        assert!(app.sharing(), "another share's answer is not this one's");
        app.receive_invite(request, Ok("token".into()));
        assert!(!app.sharing());
        assert_eq!(
            delivered(&mut app).unwrap(),
            "https://open.spotify.com/playlist/pl1?pt=token"
        );
        // A refused invite says so; it never becomes a link that only reads.
        share(&mut app, true);
        app.receive_invite(app.share_requests, Err("HTTP 403".into()));
        assert_eq!(delivered(&mut app), None);
        assert!(app.toasts.last().unwrap().message.contains("HTTP 403"));
        // A plain share still has its plain link.
        share(&mut app, false);
        app.receive_invite(app.share_requests, Err("HTTP 403".into()));
        assert_eq!(
            delivered(&mut app).unwrap(),
            "https://open.spotify.com/playlist/pl1"
        );
        app.backend.shutdown();
    }

    #[test]
    fn a_public_or_foreign_playlist_needs_no_token() {
        for (owner, public) in [("me", true), ("someone", false)] {
            let mut app = app_with(owner, public);
            app.local_ready = true;
            share(&mut app, false);
            assert!(!app.sharing(), "{owner}");
            assert_eq!(
                delivered(&mut app).unwrap(),
                "https://open.spotify.com/playlist/pl1"
            );
            app.backend.shutdown();
        }
    }

    #[test]
    fn a_playlist_is_opened_to_collaborators_only_by_its_owner() {
        let mut app = app_with("me", true);
        share(&mut app, true);
        assert_eq!(delivered(&mut app), None, "not open yet");
        app.set_collaborative("pl1".into(), true);
        assert!(matches!(
            app.backend.take_playlist_add_requests().as_slice(),
            [ApiRequest::SetCollaborative { id, on: true }] if id == "pl1"
        ));
        let access = app.share_access("pl1");
        assert!(access.collaborative && !access.public, "shown at once");
        // Refused, it stands as it did.
        app.settle_collaborative("other", false);
        assert_eq!(app.share_access("pl1"), access);
        app.settle_collaborative("pl1", false);
        let access = app.share_access("pl1");
        assert!(!access.collaborative && access.public);
        app.set_collaborative("pl1".into(), true);
        app.settle_collaborative("pl1", true);
        assert!(app.share_access("pl1").collaborative);
        share(&mut app, true);
        assert_eq!(
            delivered(&mut app).unwrap(),
            "https://open.spotify.com/playlist/pl1"
        );
        app.backend.shutdown();

        let mut app = app_with("someone", true);
        app.set_collaborative("pl1".into(), true);
        assert!(app.backend.take_playlist_add_requests().is_empty());
        app.backend.shutdown();
    }
}
