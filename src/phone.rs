//! Reads the week's minutes off Spotify's own page on an Android phone.
//!
//! Spotify gives everyone's weekly minutes to its phone app alone. With the
//! phone plugged in, unlocked and USB debugging allowed, Android's `adb` can
//! open that page there and say what it shows. Nothing is written to the
//! phone, and only Spotify's page is read.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// The page with everyone's minutes, by the phone app's own link.
const PAGE: &str = "spotify:listeningstatsdetails:social_minutes_listened";
const SPOTIFY: &str = "com.spotify.music";
/// One question to the phone may take this long.
const ANSWER: Duration = Duration::from_secs(12);
/// How often the page is looked at before giving up on it.
const LOOKS: usize = 10;

/// Where `adb` is, when this computer has it.
fn find_adb() -> Option<PathBuf> {
    let name = if cfg!(windows) { "adb.exe" } else { "adb" };
    let on_path = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .unwrap_or_default();
    let home = std::env::home_dir().unwrap_or_default();
    let sdk = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join("Android/Sdk/platform-tools");
    [home.join("platform-tools"), sdk]
        .into_iter()
        .chain(on_path)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(name))
        .find(|file| file.is_file())
}

async fn adb(exe: &Path, arguments: &[&str]) -> Result<String, String> {
    let mut command = tokio::process::Command::new(exe);
    command
        .args(arguments)
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    // No console window.
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let output = tokio::time::timeout(ANSWER, command.output())
        .await
        .map_err(|_| "Your phone took too long to answer.".to_string())?
        .map_err(|error| format!("Couldn't start adb: {error}"))?;
    let mut said = String::from_utf8_lossy(&output.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(said)
}

/// The phone that is ready to be read, out of what `adb devices` lists.
fn ready_phone(devices: &str) -> Result<String, String> {
    let phones: Vec<(&str, &str)> = devices
        .lines()
        .filter_map(|line| line.trim_end().split_once('\t'))
        .collect();
    if let Some((serial, _)) = phones.iter().find(|(_, state)| *state == "device") {
        return Ok((*serial).to_string());
    }
    Err(
        if phones.iter().any(|(_, state)| *state == "unauthorized") {
            "Tap Allow on your phone, then try again.".into()
        } else {
            "Plug your phone in and turn on USB debugging, then try again.".into()
        },
    )
}

/// Everyone's minutes this week, as the phone shows them.
pub async fn read_minutes() -> Result<Vec<(String, u64)>, String> {
    let exe = find_adb().ok_or("This PC doesn't have adb, Android's phone tool.")?;
    let devices = adb(&exe, &["devices"]).await?;
    let result = match ready_phone(&devices) {
        Ok(serial) => read_page(&exe, &serial).await,
        Err(error) => Err(error),
    };
    // Its helper stays only if something else had started it.
    if devices.contains("daemon not running") {
        let _ = adb(&exe, &["kill-server"]).await;
    }
    result
}

async fn read_page(exe: &Path, serial: &str) -> Result<Vec<(String, u64)>, String> {
    let ask = async |arguments: &[&str]| {
        let arguments: Vec<&str> = ["-s", serial].iter().chain(arguments).copied().collect();
        adb(exe, &arguments).await
    };
    let state = "dumpsys power | grep mWakefulness=; dumpsys window | grep isKeyguardShowing=";
    let state = ask(&["shell", state]).await?;
    if !state.contains("mWakefulness=Awake") || state.contains("isKeyguardShowing=true") {
        return Err("Unlock your phone, then try again.".into());
    }
    let view = "android.intent.action.VIEW";
    let opened = ask(&[
        "shell", "am", "start", "-a", view, "-d", PAGE, "-p", SPOTIFY,
    ])
    .await?;
    if opened.contains("Error") {
        return Err("Couldn't open Spotify on your phone.".into());
    }
    let mut last = Vec::new();
    let mut in_front = false;
    let mut result = Err("Couldn't find the minutes on your phone's screen.".to_string());
    for _ in 0..LOOKS {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let page = ask(&["exec-out", "uiautomator", "dump", "/dev/tty"]).await?;
        in_front = page.contains(&format!("package=\"{SPOTIFY}\""));
        if is_offline(&page) {
            result = Err("Spotify on your phone is offline.".into());
            continue;
        }
        let minutes = minutes(&page);
        // The same twice: the page has finished loading.
        if !minutes.is_empty() && minutes == last {
            result = Ok(minutes);
            break;
        }
        last = minutes;
    }
    // The page closes again, so the next read loads it anew.
    if in_front {
        let _ = ask(&["shell", "input", "keyevent", "4"]).await;
    }
    result
}

/// What Spotify's screen says: each node's text, or else its description.
fn said(page: &str) -> impl Iterator<Item = String> {
    page.split("<node ")
        .skip(1)
        .filter(|node| attribute(node, "package").as_deref() == Some(SPOTIFY))
        .filter_map(|node| {
            attribute(node, "text")
                .filter(|text| !text.is_empty())
                .or_else(|| attribute(node, "content-desc"))
        })
}

/// Spotify says so at the bottom, and shows minutes from earlier.
fn is_offline(page: &str) -> bool {
    said(page).any(|text| matches!(text.as_str(), "You\u{2019}re offline" | "You're offline"))
}

/// Everyone's minutes on the page, in its order. Each line of the board
/// describes itself as "Ana. Rank 2. 1,204 minutes".
fn minutes(page: &str) -> Vec<(String, u64)> {
    said(page)
        .filter_map(|line| {
            let (name, rest) = line.rsplit_once(". Rank ")?;
            let (rank, minutes) = rest.split_once(". ")?;
            rank.parse::<u32>().ok()?;
            let minutes = minutes
                .strip_suffix("minutes")
                .or_else(|| minutes.strip_suffix("minute"))?;
            let minutes: String = minutes
                .chars()
                .filter(|c| !matches!(c, ' ' | ',' | '.' | '\u{a0}' | '\u{202f}'))
                .collect();
            Some((name.to_string(), minutes.parse().ok()?))
        })
        .collect()
}

/// One attribute of a node, as the phone's page dump writes it.
fn attribute(node: &str, name: &str) -> Option<String> {
    let start = node.find(&format!("{name}=\""))? + name.len() + 2;
    let value = &node[start..start + node[start..].find('"')?];
    let mut text = String::new();
    let mut rest = value;
    while let Some(at) = rest.find('&') {
        text.push_str(&rest[..at]);
        let end = at + rest[at..].find(';')?;
        match &rest[at + 1..end] {
            "amp" => text.push('&'),
            "lt" => text.push('<'),
            "gt" => text.push('>'),
            "quot" => text.push('"'),
            "apos" => text.push('\''),
            code => text.extend(
                code.strip_prefix('#')
                    .and_then(|code| code.parse().ok())
                    .and_then(char::from_u32),
            ),
        }
        rest = &rest[end + 1..];
    }
    text.push_str(rest);
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(package: &str, text: &str, description: &str) -> String {
        format!(
            "<node index=\"0\" text=\"{text}\" resource-id=\"\" class=\"a.B\" \
             package=\"{package}\" content-desc=\"{description}\" bounds=\"[0,0][1,1]\" />"
        )
    }

    #[test]
    fn the_board_is_read_off_the_page() {
        let page = [
            node(SPOTIFY, "Dec 21 \u{2013} 27", ""),
            node(
                SPOTIFY,
                "",
                "Minutes listened&#10;You listened for 1,204 minutes this week.",
            ),
            node(SPOTIFY, "", "You. Rank 1. 1,204 minutes"),
            node(
                SPOTIFY,
                "",
                "R&amp;B. Rank 9. \u{17d}ygis. Rank 2. 502 minutes",
            ),
            node(SPOTIFY, "", "&quot;Lee&quot;. Rank 3. 1 minute"),
            node("com.other", "", "Someone. Rank 4. 9 minutes"),
            node(SPOTIFY, "Add friends", ""),
        ]
        .concat();
        assert_eq!(
            minutes(&page),
            [
                ("You".to_string(), 1_204),
                ("R&B. Rank 9. \u{17d}ygis".into(), 502),
                ("\"Lee\"".into(), 1),
            ]
        );
        assert!(!is_offline(&page));
        assert!(is_offline(&node(SPOTIFY, "You\u{2019}re offline", "")));
        assert!(minutes("ERROR: null root node returned").is_empty());
    }

    #[test]
    fn only_a_phone_that_allowed_it_is_read() {
        let list = |phones: &str| format!("List of devices attached\r\n{phones}\r\n");
        assert_eq!(ready_phone(&list("A1\tdevice\r\n")).unwrap(), "A1");
        assert_eq!(
            ready_phone(&list("A1\tunauthorized\r\nB2\tdevice\r\n")).unwrap(),
            "B2"
        );
        let refused = ready_phone(&list("A1\tunauthorized\r\n")).unwrap_err();
        assert!(refused.contains("Allow"), "{refused}");
        assert!(ready_phone(&list("")).unwrap_err().contains("Plug"));
    }
}
