//! Modal dialogs: playlist details, confirmations, shortcuts.

use egui::{Align, Frame, Layout, Margin};

use crate::app::App;
use crate::i18n::{Locale, gettext, ngettext};
use crate::model::{Action, Dialog};
use crate::theme;

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !matches!(app.dialog, Some(Dialog::CoverArt { .. })) {
        crate::motion::forget(ctx, cover_art_id().with("out"));
        ctx.data_mut(|data| data.remove::<bool>(cover_art_id().with("closing")));
    }
    let Some(dialog) = app.dialog.clone() else {
        return;
    };
    if let Dialog::CoverArt { url, shown, title } = &dialog {
        cover_art(app, ctx, url, shown.as_deref(), title);
        return;
    }
    let palette = app.palette;
    let locale = app.locale;
    // fastframe-ui's dialog: the look's surface, scrim, Escape and
    // click-outside closing, and focus kept inside.
    let mut open = true;
    let done = std::cell::Cell::new(false);
    // The shortcuts are a table, wider than the other dialogs' sentences.
    let width = if matches!(dialog, Dialog::Shortcuts) {
        520.0
    } else {
        420.0
    };
    let mut builder = fastframe_ui::Dialog::new("dialog")
        .width(width + 48.0)
        .padding(24.0)
        .close_button(false)
        .centered()
        .entrance(fastframe_ui::DialogEntrance::Fade);
    if matches!(dialog, Dialog::Shortcuts) {
        // The shortcuts list is longer than a short window is tall. Done
        // sits in the dialog's footer, which stays in view while the list
        // scrolls above it.
        builder = builder.footer(|ui| {
            buttons(ui, |ui| {
                if theme::pill_button(ui, &palette, &gettext(locale, "Done"), true).clicked() {
                    done.set(true);
                }
            });
        });
    }
    let response = builder.show(ctx, &mut open, |ui| {
            ui.set_width(width);
            match dialog {
                // Drawn by cover_art above.
                Dialog::CoverArt { .. } => {}
                Dialog::PersonalAppIntro => {
                    theme::text(ui, gettext(locale, "Register Spotifast with Spotify"), theme::bold(20.0), palette.text);
                    ui.add_space(12.0);
                    ui.add(egui::Label::new(egui::RichText::new(gettext(locale, "You're on the shared sign-in Spotifast used before. Spotifast no longer offers it, and Spotify can stop accepting it at any time. Register Spotifast so nothing stops your music. It takes about two minutes.")).font(theme::regular(14.0)).color(palette.secondary)).wrap());
                    ui.add_space(10.0);
                    ui.add_space(8.0);
                    buttons(ui, |ui| {
                        if theme::pill_button(ui, &palette, &gettext(locale, "Register Spotifast"), true).clicked() {
                            app.actions.push(Action::OpenPersonalAppSetup);
                        }
                        if theme::pill_button(ui, &palette, &gettext(locale, "Not now"), false).clicked() {
                            app.actions.push(Action::CloseDialog);
                        }
                    });
                }
                Dialog::CreatePlaylist { .. } => create_playlist(app, ui),
                Dialog::EditPlaylist { .. } => edit_playlist(app, ui),
                Dialog::SharePlaylist { id, name, invite } => {
                    share_playlist(app, ui, &id, &name, invite)
                }
                Dialog::MatchPhone { .. } => match_phone(app, ui),
                Dialog::ConfirmDeletePlaylist { id, name, owned } => {
                    theme::text(
                        ui,
                        if owned {
                            gettext(locale, "Delete playlist?")
                        } else {
                            gettext(locale, "Remove from Your Library?")
                        },
                        theme::bold(20.0),
                        palette.text,
                    );
                    ui.add_space(8.0);
                    let body = if owned {
                        // Translators: {name} is a playlist name.
                        gettext(locale, "Delete “{name}”? You can recover it from Spotify for 90 days.")
                    } else {
                        // Translators: {name} is a playlist name.
                        gettext(locale, "“{name}” will no longer appear in Your Library.")
                    }
                    .replace("{name}", &name);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(body)
                                .font(theme::regular(14.0))
                                .color(palette.secondary),
                        )
                        .wrap(),
                    );
                    ui.add_space(20.0);
                    buttons(ui, |ui| {
                        if theme::pill_button(
                            ui,
                            &palette,
                            &if owned {
                                gettext(locale, "Delete")
                            } else {
                                gettext(locale, "Remove")
                            },
                            true,
                        )
                        .clicked()
                        {
                            app.actions.push(Action::DeletePlaylist(id.clone()));
                        }
                        if theme::pill_button(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
                            app.actions.push(Action::CloseDialog);
                        }
                    });
                }
                Dialog::ConfirmPlaylistDuplicates {
                    playlist_id,
                    playlist_name,
                    items,
                    position,
                    duplicate_uris,
                } => {
                    let multiple = items.len() > 1;
                    theme::text(
                        ui,
                        if multiple {
                            gettext(locale, "Songs already in this playlist")
                        } else {
                            gettext(locale, "Song already in this playlist")
                        },
                        theme::bold(20.0),
                        palette.text,
                    );
                    ui.add_space(8.0);
                    let body = duplicate_message(locale, &playlist_name, &items, &duplicate_uris);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(body)
                                .font(theme::regular(14.0))
                                .color(palette.secondary),
                        )
                        .wrap(),
                    );
                    ui.add_space(20.0);
                    buttons(ui, |ui| {
                        if theme::pill_button(ui, &palette, &gettext(locale, "Add anyway"), true).clicked() {
                            app.actions.push(Action::ConfirmAddToPlaylist {
                                playlist_id: playlist_id.clone(),
                                playlist_name: playlist_name.clone(),
                                items: items.clone(),
                                position,
                            });
                        }
                        if theme::pill_button(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
                            app.actions.push(Action::CloseDialog);
                        }
                    });
                }
                Dialog::Shortcuts => {
                    theme::text(ui, gettext(locale, "Keyboard shortcuts"), theme::bold(20.0), palette.text);
                    ui.add_space(12.0);
                    // A shortcut is unusable when abbreviated, so its column
                    // is as wide as the longest of them. What it does wraps
                    // in the room that leaves.
                    let shortcuts = super::keys::shortcuts(locale);
                    let keys_font = theme::semibold(13.0);
                    let keys_width = shortcuts
                        .iter()
                        .map(|(keys, _)| {
                            ui.painter()
                                .layout_no_wrap(keys.to_string(), keys_font.clone(), palette.text)
                                .size()
                                .x
                        })
                        .fold(0.0, f32::max)
                        .ceil();
                    let words = |text: &str, font: egui::FontId, color| {
                        egui::Label::new(egui::RichText::new(text).font(font).color(color))
                            .selectable(false)
                    };
                    // The list scrolls in the room the dialog's body has
                    // left, above the footer that holds Done.
                    let room = ui.clip_rect().bottom() - ui.cursor().top() - 1.0;
                    crate::autoscroll::show(
                        ui,
                        // egui's own salt for a scroll area that names none.
                        "scroll_area",
                        egui::ScrollArea::vertical()
                        .max_height(room.max(120.0))
                        .auto_shrink([false, true]),
                        egui::Vec2b::new(false, true),
                        |ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(0.0, 8.0);
                            for (keys, description) in &shortcuts {
                                ui.horizontal_top(|ui| {
                                    let left = ui.cursor().left();
                                    ui.add(words(keys, keys_font.clone(), palette.text).extend());
                                    let column = left + keys_width + 24.0;
                                    ui.add_space((column - ui.cursor().left()).max(0.0));
                                    // Clear of the scroll bar.
                                    let room = ui.available_width() - 14.0;
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(room, 0.0),
                                        Layout::top_down(Align::Min),
                                        |ui| {
                                            ui.add(
                                                words(
                                                    description,
                                                    theme::regular(13.5),
                                                    palette.secondary,
                                                )
                                                .wrap(),
                                            );
                                        },
                                    );
                                });
                            }
                        },
                    );
                }
                Dialog::PremiumNeeded => {
                    theme::text(
                        ui,
                        gettext(locale, "This account cannot play music here"),
                        theme::bold(20.0),
                        palette.text,
                    );
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(gettext(
                                locale,
                                "Playback needs Spotify Premium. Free accounts can browse and search, but cannot play music through Spotifast.",
                            ))
                            .font(theme::regular(14.0))
                            .color(palette.secondary),
                        )
                        .wrap(),
                    );
                    ui.add_space(20.0);
                    buttons(ui, |ui| {
                        if theme::pill_button(ui, &palette, &gettext(locale, "OK"), true).clicked() {
                            app.actions.push(Action::CloseDialog);
                        }
                    });
                }
            }
        });
    if let Some(surface) = &response.response {
        app.dialog_rect = Some(surface.rect);
    }
    if response.closed || !open || done.get() {
        app.actions.push(Action::CloseDialog);
    }
}

// Keep button rows content-sized when the shared modal area last held a taller dialog.
fn buttons(ui: &mut egui::Ui, add_buttons: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
        Layout::right_to_left(Align::Center),
        add_buttons,
    );
}

fn duplicate_message(
    locale: Locale,
    playlist_name: &str,
    items: &[crate::api::models::PlayableItem],
    duplicate_uris: &[String],
) -> String {
    let mut seen = std::collections::HashSet::new();
    let names: Vec<&str> = items
        .iter()
        .filter(|item| duplicate_uris.iter().any(|uri| uri == item.uri()))
        .map(crate::api::models::PlayableItem::name)
        .filter(|name| seen.insert(*name))
        .collect();
    let one_item = items.len() == 1;
    let message = match names.as_slice() {
        [] if one_item => {
            // Translators: {playlist} is a playlist name.
            gettext(
                locale,
                "This song is already in “{playlist}”. Add it again?",
            )
        }
        [] => {
            // Translators: {playlist} is a playlist name.
            gettext(
                locale,
                "This song is already in “{playlist}”. Add them anyway?",
            )
        }
        [name] if one_item => {
            // Translators: {name} is a song name and {playlist} a playlist name.
            gettext(locale, "“{name}” is already in “{playlist}”. Add it again?")
                .replace("{name}", name)
                .into()
        }
        [name] => {
            // Translators: {name} is a song name and {playlist} a playlist name.
            gettext(
                locale,
                "“{name}” is already in “{playlist}”. Add them anyway?",
            )
            .replace("{name}", name)
            .into()
        }
        [first, second] => {
            // Translators: {first} and {second} are song names, {playlist} a playlist name.
            gettext(
                locale,
                "“{first}” and “{second}” are already in “{playlist}”. Add them anyway?",
            )
            .replace("{first}", first)
            .replace("{second}", second)
            .into()
        }
        [first, second, rest @ ..] => ngettext(
            locale,
            // Translators: {first} and {second} are song names, {count} is how many more songs are already in the playlist, and {playlist} is a playlist name.
            "“{first}”, “{second}”, and {count} more are already in “{playlist}”. Add them anyway?",
            "“{first}”, “{second}”, and {count} more are already in “{playlist}”. Add them anyway?",
            rest.len() as u32,
        )
        .replace("{first}", first)
        .replace("{second}", second)
        .replace("{count}", &rest.len().to_string())
        .into(),
    };
    message.replace("{playlist}", playlist_name)
}

fn text_field(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    locale: crate::i18n::Locale,
    id: &str,
    text: &mut String,
    hint: &str,
    focus: bool,
) -> egui::Response {
    let response = Frame::new()
        .fill(palette.surface)
        // Dark themes give the dialog the same colour.
        .stroke(egui::Stroke::new(1.0, palette.outline))
        .corner_radius(theme::corner(6))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            super::widgets::text_edit(
                ui,
                locale,
                egui::TextEdit::singleline(text)
                    .id(egui::Id::unique(id))
                    .hint_text(egui::RichText::new(hint).color(palette.dim))
                    .font(theme::regular(14.0))
                    .frame(egui::Frame::NONE)
                    .desired_width(f32::INFINITY),
            )
        })
        .inner;
    if focus && ui.memory(|memory| memory.focused().is_none()) {
        response.request_focus();
    }
    response
}

/// The minutes a field holds, if it holds a number.
fn typed_minutes(text: &str) -> Option<u64> {
    let digits: String = text
        .trim()
        .trim_end_matches("min")
        .chars()
        .filter(|c| !matches!(c, ' ' | ',' | '.' | '\u{a0}' | '\u{202f}'))
        .collect();
    digits.parse().ok()
}

/// The minutes Spotify's phone app shows, typed in for the leaderboard to
/// count on from.
fn match_phone(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let Some(Dialog::MatchPhone {
        rows,
        reading,
        error,
    }) = &mut app.dialog
    else {
        return;
    };
    theme::text(ui, "Match your phone", theme::bold(20.0), palette.text);
    ui.add_space(8.0);
    let note = |ui: &mut egui::Ui, text: &str, color| {
        ui.add(
            egui::Label::new(
                egui::RichText::new(text)
                    .font(theme::regular(13.5))
                    .color(color),
            )
            .wrap(),
        );
    };
    if reading.is_some() {
        ui.horizontal(|ui| {
            theme::spinner(ui, 18.0, palette.accent);
            ui.add_space(4.0);
            note(
                ui,
                "Reading the minutes off your phone. Leave it unlocked and plugged in.",
                palette.secondary,
            );
        });
        ui.add_space(12.0);
        buttons(ui, |ui| {
            if theme::pill_button(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
                app.actions.push(Action::CloseDialog);
            }
        });
        return;
    }
    if let Some(error) = error {
        note(ui, error, palette.text);
        ui.add_space(8.0);
        if theme::pill_button(ui, &palette, "Try again", false).clicked() {
            app.actions.push(Action::ReadPhone);
        }
        ui.add_space(12.0);
    }
    note(
        ui,
        "Or type the minutes from the Minutes listened page in Spotify on your phone. Leave a \
         name empty to keep it as it is.",
        palette.secondary,
    );
    ui.add_space(12.0);
    egui::ScrollArea::vertical()
        .max_height((ui.ctx().content_rect().height() - 330.0).max(100.0))
        .show(ui, |ui| {
            for (index, row) in rows.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    let field = 120.0;
                    let width = ui.available_width() - field - 12.0;
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 36.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.set_width(width);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&row.name)
                                        .font(theme::medium(14.0))
                                        .color(palette.text),
                                )
                                .truncate(),
                            );
                        },
                    );
                    ui.allocate_ui(egui::vec2(field, 36.0), |ui| {
                        text_field(
                            ui,
                            &palette,
                            locale,
                            &format!("phone-minutes-{}", row.uri),
                            &mut row.minutes,
                            &row.now,
                            index == 0,
                        );
                    });
                });
                ui.add_space(6.0);
            }
        });
    let typed: Vec<(String, u64)> = rows
        .iter()
        .filter_map(|row| Some((row.uri.clone(), typed_minutes(&row.minutes)?)))
        .collect();
    let wrong = rows
        .iter()
        .any(|row| !row.minutes.trim().is_empty() && typed_minutes(&row.minutes).is_none());
    ui.add_space(10.0);
    buttons(ui, |ui| {
        ui.add_enabled_ui(!typed.is_empty() && !wrong, |ui| {
            if theme::pill_button(ui, &palette, &gettext(locale, "Save"), true).clicked() {
                app.actions.push(Action::MatchPhone(typed));
                app.actions.push(Action::CloseDialog);
            }
        });
        if theme::pill_button(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
            app.actions.push(Action::CloseDialog);
        }
    });
}

/// A playlist's link for friends to listen to and save, or an invite to add
/// songs, copied or handed to a messaging app.
fn share_playlist(app: &mut App, ui: &mut egui::Ui, id: &str, name: &str, invite: bool) {
    use crate::model::ShareTo;
    let palette = app.palette;
    let locale = app.locale;
    let access = app.share_access(id);
    // Only the owner can let others add songs.
    let invite = invite && access.owned;
    let say = |ui: &mut egui::Ui, text: &str| {
        ui.add(
            egui::Label::new(
                egui::RichText::new(text)
                    .font(theme::regular(13.5))
                    .color(palette.secondary),
            )
            .wrap(),
        );
    };
    theme::text(
        ui,
        format!("Share “{name}”"),
        theme::bold(20.0),
        palette.text,
    );
    ui.add_space(12.0);
    if access.owned {
        let options = [(false, "Listen and save"), (true, "Add songs together")];
        if let Some(chosen) = super::widgets::wrapped_chips(ui, &palette, &options, invite)
            && let Some(Dialog::SharePlaylist { invite, .. }) = &mut app.dialog
        {
            *invite = chosen;
        }
        ui.add_space(10.0);
    }
    if !invite {
        say(
            ui,
            "Friends can open the link, listen, and add the playlist to their own Spotify.",
        );
    } else if app.local_ready {
        say(
            ui,
            "Whoever opens the invite joins as a collaborator and can add and remove songs. \
             The link works for 7 days.",
        );
    } else {
        say(
            ui,
            "Let friends add and remove songs. Turning this on takes the playlist off your \
             public profile.",
        );
    }
    // Without the session's invites, the playlist itself is opened up; one
    // that is already open can be closed again either way.
    if invite && access.owned && (!app.local_ready || access.collaborative) {
        ui.add_space(12.0);
        let mut on = access.collaborative;
        ui.horizontal(|ui| {
            let label = "Anyone with the link can add songs";
            super::widgets::switch(ui, &palette, label, &mut on);
            ui.add_space(4.0);
            theme::text(ui, label, theme::medium(13.5), palette.text);
        });
        if on != access.collaborative {
            app.actions.push(Action::SetCollaborative {
                id: id.to_string(),
                on,
            });
        }
    }
    ui.add_space(16.0);
    if app.sharing() {
        ui.horizontal(|ui| {
            theme::spinner(ui, 16.0, palette.secondary);
            say(ui, "Making the link…");
        });
    } else {
        let ready = !invite || app.local_ready || access.collaborative;
        ui.add_enabled_ui(ready, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let mut to = None;
                let copy = if invite { "Copy invite" } else { "Copy link" };
                if theme::pill_button(ui, &palette, copy, true).clicked() {
                    to = Some(ShareTo::Copy);
                }
                for (label, target) in [
                    ("WhatsApp", ShareTo::WhatsApp),
                    ("Telegram", ShareTo::Telegram),
                    ("Email", ShareTo::Email),
                ] {
                    if theme::soft_button(ui, &palette, None, label, false).clicked() {
                        to = Some(target);
                    }
                }
                if let Some(to) = to {
                    app.actions.push(Action::SharePlaylist {
                        id: id.to_string(),
                        name: name.to_string(),
                        invite,
                        to,
                    });
                }
            });
        });
    }
    if invite && !app.local_ready {
        ui.add_space(16.0);
        say(
            ui,
            "Or connect Spotify once to make invite links like the Spotify app's, which stop \
             working after 7 days.",
        );
        ui.add_space(8.0);
        super::settings::spotify_access_control(app, ui);
    } else if !invite && access.owned && !access.public && !app.local_ready {
        ui.add_space(12.0);
        say(
            ui,
            "This playlist is not public. If the link doesn't open for a friend, turn on \
             Public in Edit details.",
        );
    }
    ui.add_space(16.0);
    buttons(ui, |ui| {
        if theme::pill_button(ui, &palette, &gettext(locale, "Done"), false).clicked() {
            app.actions.push(Action::CloseDialog);
        }
    });
}

fn create_playlist(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let busy = app.playlist_busy;
    let Some(Dialog::CreatePlaylist {
        name,
        public,
        add_uris,
    }) = &mut app.dialog
    else {
        return;
    };
    theme::text(
        ui,
        gettext(locale, "New playlist"),
        theme::bold(20.0),
        palette.text,
    );
    ui.add_space(12.0);
    theme::text(
        ui,
        gettext(locale, "Name"),
        theme::medium(13.0),
        palette.secondary,
    );
    let field = text_field(
        ui,
        &palette,
        locale,
        "playlist-name",
        name,
        &gettext(locale, "My playlist"),
        true,
    );
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        super::widgets::switch(ui, &palette, &gettext(locale, "Public playlist"), public);
        theme::text(
            ui,
            gettext(locale, "Public playlist"),
            theme::regular(14.0),
            palette.text,
        );
    });
    if !add_uris.is_empty() {
        ui.add_space(6.0);
        let count = add_uris.len();
        theme::text(
            ui,
            ngettext(
                locale,
                // Translators: {count} is the number of songs.
                "{count} song will be added.",
                "{count} songs will be added.",
                count as u32,
            )
            .replace("{count}", &count.to_string()),
            theme::regular(13.0),
            palette.secondary,
        );
    }
    ui.add_space(20.0);
    let submit = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    let name_value = name.trim().to_string();
    let public_value = *public;
    let uris = add_uris.clone();
    buttons(ui, |ui| {
        if busy {
            theme::spinner(ui, 18.0, palette.accent);
        } else {
            let create = theme::pill_button(ui, &palette, &gettext(locale, "Create"), true)
                .clicked()
                || submit;
            if create && !name_value.is_empty() {
                app.actions.push(Action::CreatePlaylist {
                    name: name_value.clone(),
                    public: public_value,
                    add_uris: uris.clone(),
                });
            }
            if theme::pill_button(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
                app.actions.push(Action::CloseDialog);
            }
        }
    });
}

fn edit_playlist(app: &mut App, ui: &mut egui::Ui) {
    let existing_image = if let Some(Dialog::EditPlaylist { id, .. }) = &app.dialog {
        app.library
            .playlists
            .get()
            .and_then(|playlists| playlists.iter().find(|playlist| &playlist.id == id))
            .and_then(|playlist| crate::api::models::pick_image(&playlist.images, 100))
            .map(str::to_owned)
    } else {
        None
    };
    let palette = app.palette;
    let locale = app.locale;
    let busy = app.playlist_busy;
    let Some(Dialog::EditPlaylist {
        cover,
        id,
        name,
        description,
        public,
    }) = &mut app.dialog
    else {
        return;
    };
    theme::text(
        ui,
        gettext(locale, "Edit details"),
        theme::bold(20.0),
        palette.text,
    );
    ui.add_space(12.0);
    egui::ScrollArea::vertical()
        .max_height((ui.ctx().content_rect().height() - 210.0).max(100.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(selected) = &cover.selection {
                    ui.ctx()
                        .include_bytes(selected.uri.clone(), selected.jpeg.clone());
                    ui.add(
                        egui::Image::new(selected.uri.clone())
                            .texture_options(crate::images::COVER_TEXTURE)
                            .fit_to_exact_size(egui::vec2(72.0, 72.0))
                            .alt_text(gettext(locale, "Selected playlist cover")),
                    );
                } else if let Some(url) = &existing_image {
                    ui.add(
                        egui::Image::new(url)
                            .texture_options(crate::images::COVER_TEXTURE)
                            .fit_to_exact_size(egui::vec2(72.0, 72.0))
                            .alt_text(gettext(locale, "Current playlist cover")),
                    );
                }
                ui.vertical(|ui| {
                    if cover.request.is_some() || cover.uploading.is_some() {
                        theme::spinner(ui, 18.0, palette.accent);
                        theme::text(
                            ui,
                            if cover.uploading.is_some() {
                                gettext(locale, "Uploading cover…")
                            } else {
                                gettext(locale, "Choosing cover…")
                            },
                            theme::regular(13.0),
                            palette.secondary,
                        );
                    } else {
                        if theme::pill_button(ui, &palette, &gettext(locale, "Change cover"), false)
                            .clicked()
                        {
                            app.actions.push(Action::ChoosePlaylistCover(id.clone()));
                        }
                        if cover.selection.is_some()
                            && theme::pill_button(
                                ui,
                                &palette,
                                &gettext(locale, "Upload cover"),
                                true,
                            )
                            .clicked()
                        {
                            app.actions.push(Action::UploadPlaylistCover(id.clone()));
                        }
                    }
                });
            });
            if let Some(error) = &cover.error {
                ui.add(egui::Label::new(egui::RichText::new(error).color(palette.text)).wrap());
            }
            ui.add_space(10.0);
            theme::text(
                ui,
                gettext(locale, "Name"),
                theme::medium(13.0),
                palette.secondary,
            );
            text_field(
                ui,
                &palette,
                locale,
                "edit-name",
                name,
                &gettext(locale, "Playlist name"),
                true,
            );
            ui.add_space(10.0);
            theme::text(
                ui,
                gettext(locale, "Description"),
                theme::medium(13.0),
                palette.secondary,
            );
            Frame::new()
                .fill(palette.surface)
                .corner_radius(theme::corner(6))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    super::widgets::text_edit(
                        ui,
                        locale,
                        egui::TextEdit::multiline(description)
                            .id(egui::Id::unique("edit-description"))
                            .hint_text(
                                egui::RichText::new(gettext(locale, "Optional description"))
                                    .color(palette.dim),
                            )
                            .font(theme::regular(14.0))
                            .frame(egui::Frame::NONE)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                // Unknown shows as off; only a change of the switch is sent, so
                // a playlist nothing has described keeps whatever it was.
                let mut shown = public.unwrap_or(false);
                if super::widgets::switch(
                    ui,
                    &palette,
                    &gettext(locale, "Public playlist"),
                    &mut shown,
                )
                .changed()
                {
                    *public = Some(shown);
                }
                theme::text(
                    ui,
                    gettext(locale, "Public playlist"),
                    theme::regular(14.0),
                    palette.text,
                );
            });
        });
    ui.add_space(20.0);
    let id = id.clone();
    let busy = busy || cover.uploading.is_some() || cover.request.is_some();
    let name_value = name.trim().to_string();
    let description_value = description.trim().to_string();
    let public_value = *public;
    buttons(ui, |ui| {
        if busy {
            theme::spinner(ui, 18.0, palette.accent);
        } else {
            if theme::pill_button(ui, &palette, &gettext(locale, "Save"), true).clicked()
                && !name_value.is_empty()
            {
                app.actions.push(Action::UpdatePlaylist {
                    id: id.clone(),
                    name: name_value.clone(),
                    description: description_value.clone(),
                    public: public_value,
                });
            }
            if theme::pill_button(ui, &palette, &gettext(locale, "Cancel"), false).clicked() {
                app.actions.push(Action::CloseDialog);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::duplicate_message;
    use crate::api::models::{PlayableItem, Track};
    use crate::i18n::Locale;

    fn song(uri: &str, name: &str) -> PlayableItem {
        PlayableItem::Track(Track {
            uri: uri.into(),
            name: name.into(),
            ..Default::default()
        })
    }

    #[test]
    fn duplicate_dialog_names_the_song() {
        let items = vec![song("spotify:track:honey", "Honey")];
        let message = duplicate_message(
            Locale::English,
            "The best music ever",
            &items,
            &["spotify:track:honey".into()],
        );

        assert_eq!(
            message,
            "“Honey” is already in “The best music ever”. Add it again?"
        );
    }

    #[test]
    fn duplicate_dialog_names_only_the_duplicates_in_a_selection() {
        let items = vec![
            song("spotify:track:honey", "Honey"),
            song("spotify:track:new", "New song"),
        ];
        let message = duplicate_message(
            Locale::English,
            "The best music ever",
            &items,
            &["spotify:track:honey".into()],
        );

        assert_eq!(
            message,
            "“Honey” is already in “The best music ever”. Add them anyway?"
        );
    }
}

pub fn cover_art_id() -> egui::Id {
    egui::Id::unique("cover-art")
}

/// Where the cover that is shown enlarged stands on its page, for it to fly
/// out of there and back.
pub fn cover_art_from(ctx: &egui::Context, rect: egui::Rect) {
    ctx.data_mut(|data| data.insert_temp(cover_art_id().with("from"), rect));
}

/// A page's header cover, as large as the window allows, over the dimmed
/// page. A click anywhere, on the cover or around it, or Esc closes it.
fn cover_art(app: &mut App, ctx: &egui::Context, url: &str, shown: Option<&str>, title: &str) {
    let palette = app.palette;
    let side = cover_art_side(ctx.content_rect().size());
    let id = cover_art_id();
    let from = ctx
        .data(|data| data.get_temp::<egui::Rect>(id.with("from")))
        .filter(|_| crate::motion::springs(ctx));
    let closing = ctx
        .data(|data| data.get_temp::<bool>(id.with("closing")))
        .unwrap_or(false);
    let out = if from.is_some() {
        let target = if closing { 0.0 } else { 1.0 };
        crate::motion::spring_by(ctx, id.with("out"), target, crate::motion::CALM)
    } else {
        1.0
    };
    let dim = if palette.dark { 190.0 } else { 150.0 };
    let response = egui::Modal::new(id)
        .frame(Frame::new().shadow(egui::epaint::Shadow {
            offset: [0, 10],
            blur: 40,
            spread: 0,
            color: palette.shadow,
        }))
        .backdrop_color(egui::Color32::from_black_alpha(
            (dim * out.clamp(0.0, 1.0)) as u8,
        ))
        .show(ctx, |ui| {
            let (rect, cover) =
                ui.allocate_exact_size(egui::Vec2::splat(side), egui::Sense::click());
            let mark = crate::motion::mark(ui);
            cover.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, title));
            super::widgets::paint_cover_with_thumbnail(
                ui,
                &palette,
                super::widgets::CoverSources {
                    requested: Some(url),
                    previous: shown,
                    ..Default::default()
                },
                rect,
                8.0,
                theme::Icon::Music,
                Some(app.backend.art()),
            );
            if let Some(from) = from {
                mark.fly(ctx, from, rect, out);
            }
            cover.clicked()
        });
    app.dialog_rect = Some(response.response.rect);
    if from.is_none() {
        if response.inner || response.should_close() {
            app.actions.push(Action::CloseDialog);
        }
    } else if closing {
        // Back in its place on the page, near enough.
        if out < 0.03 {
            app.actions.push(Action::CloseDialog);
        }
    } else if response.inner || response.should_close() {
        ctx.data_mut(|data| data.insert_temp(id.with("closing"), true));
        ctx.request_repaint();
    }
}

/// The enlarged cover's side: as much of the window as leaves a margin
/// around it, and no larger than Spotify's largest artwork, 640 pixels wide.
fn cover_art_side(window: egui::Vec2) -> f32 {
    (window.x.min(window.y) - 96.0).clamp(120.0, 640.0)
}

#[cfg(test)]
mod cover_art_tests {
    use super::cover_art_side;

    #[test]
    fn the_enlarged_cover_fits_the_window_up_to_spotifys_largest_artwork() {
        assert_eq!(cover_art_side(egui::vec2(1240.0, 800.0)), 640.0);
        assert_eq!(cover_art_side(egui::vec2(760.0, 620.0)), 524.0);
        assert_eq!(cover_art_side(egui::vec2(100.0, 100.0)), 120.0);
    }
}

#[cfg(test)]
mod shortcuts_tests {
    use crate::app::{App, AppOptions};
    use crate::backend::Waker;
    use crate::model::Dialog;
    use crate::paths::AppDirs;
    use crate::settings::Settings;
    use crate::theme;

    /// The shortcuts list is taller than a laptop window, so it scrolls,
    /// and Done stays inside the dialog where it can be clicked.
    #[test]
    fn the_shortcuts_dialog_keeps_done_in_view_in_a_short_window() {
        for height in [800.0, 600.0, 480.0] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            theme::install(&ctx);
            let root = std::env::temp_dir().join(format!(
                "spotifast-shortcuts-done-{}-{height}",
                std::process::id()
            ));
            let mut app = App::new(
                &Waker::default(),
                AppDirs {
                    config: root.join("config"),
                    state: root.join("state"),
                    cache: root.join("cache"),
                },
                Settings::default(),
                AppOptions {
                    media_controls: false,
                    restore_sign_in: false,
                    tray: false,
                    autostart: false,
                },
            );
            app.dialog = Some(Dialog::Shortcuts);
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, height));
            let mut tree = None;
            // Let the dialog fade in and settle on its measured height.
            for _ in 0..40 {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ui| super::show(&mut app, ui.ctx()),
                );
                output.textures_delta.clear();
                tree = output.platform_output.accesskit_update;
            }
            let tree = tree.expect("an accessibility tree");
            let done = tree
                .nodes
                .iter()
                .find(|(_, node)| {
                    node.label() == Some("Done") && node.role() == egui::accesskit::Role::Button
                })
                .expect("the Done button")
                .1
                .bounds()
                .unwrap();
            let surface = app.dialog_rect.expect("the dialog's surface");
            assert!(
                done.y0 >= f64::from(surface.top()) && done.y1 <= f64::from(surface.bottom()),
                "Done at {done:?} lies outside the dialog {surface:?} in a window {height} tall"
            );
            assert!(
                done.y1 <= f64::from(height),
                "Done at {done:?} lies below a window {height} tall"
            );
            // Every shortcut and what it does, side by side in the dialog.
            let inside = f64::from(surface.right()) - 24.0;
            let place = |words: &str| {
                let node = tree
                    .nodes
                    .iter()
                    .find(|(_, node)| node.label() == Some(words) || node.value() == Some(words));
                let (_, node) = node.unwrap_or_else(|| panic!("{words} is missing"));
                node.bounds().expect("a place")
            };
            for (keys, what) in crate::ui::keys::shortcuts(app.locale) {
                let (key, does) = (place(&keys), place(&what));
                assert!(key.x1 + 12.0 <= does.x0, "{what} lies on {keys}");
                assert!(does.x1 <= inside, "{what} ends past {inside}: {does:?}");
            }
        }
    }

    #[test]
    fn minutes_are_read_the_way_the_phone_writes_them() {
        for (text, minutes) in [
            ("854", Some(854)),
            (" 1,204 min ", Some(1_204)),
            ("1 204", Some(1_204)),
            ("", None),
            ("lots", None),
        ] {
            assert_eq!(super::typed_minutes(text), minutes, "{text}");
        }
    }
}
