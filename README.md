# MyPlayer

A light Spotify player for Windows that changes its colours with every song.

![MyPlayer in four colours](pictures/looks.jpg)

## Download

**[Download MyPlayer for Windows](../../releases/latest)** (64-bit, no installing)

1. Unzip it anywhere and open `MyPlayer.exe`.
2. Windows may warn you because the app is not signed: choose **More info**, then **Run anyway**.
3. Follow the five steps on the sign-in screen. You make your own free Client ID on Spotify's site, which takes about two minutes.

You need **Spotify Premium**. Your sign-in stays on your own computer. The app doesn't update itself, so look here for new versions.

## What it does

- Backgrounds and colours that follow the song, with many styles to choose from
- Smart shuffle that mixes in songs like the ones in your playlist
- Lyrics, an equalizer and your listening stats for the week
- Under 100 MB of memory, playback helper included. Spotify's own app used 825 to 934 MB on the same PC after opening a few pages (Task Manager, December 2026).

## Where it comes from

MyPlayer is a changed version of [Spotifast](https://github.com/crmne/spotifast) by Carmine Paolino, used under the [MIT License](LICENSE). Inside the app you still see the name Spotifast. Please don't send problems with this version to Spotifast's author.

The code of this version is in this repository, and Spotifast's own description is in [README-spotifast.md](README-spotifast.md). To build it: `cargo build --release --locked --no-default-features --features soloist-native-audio,personal`.

This is a hobby project. It is not made, checked or supported by Spotify. Spotify is a trademark of Spotify AB.
