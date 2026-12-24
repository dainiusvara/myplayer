//! What the Customize panel changes: live colours over the chosen theme, how
//! round corners are, and which buttons are hidden. Also reads the colour
//! schemes of Spicetify themes (`color.ini`).

use egui::Color32;
use serde::{Deserialize, Serialize};

use crate::theme::Palette;

/// The most corners can be rounded, in percent of Spotifast's own.
pub const MAX_CORNERS: u16 = 300;

/// What is painted behind the whole window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackdropKind {
    /// The theme's plain background.
    #[default]
    Off,
    /// The playing cover, blurred.
    Cover,
    /// Pieces of the blurred cover turning over one another.
    Living,
    /// The cover's light from above.
    Glow,
    /// Curtains of light in the cover's colours.
    Aurora,
    /// Soft discs of light rising.
    Bubbles,
}

impl BackdropKind {
    pub const ALL: [Self; 6] = [
        Self::Off,
        Self::Cover,
        Self::Living,
        Self::Glow,
        Self::Aurora,
        Self::Bubbles,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Plain",
            Self::Cover => "Blurred cover",
            Self::Living => "Living colours",
            Self::Glow => "Glow",
            Self::Aurora => "Aurora",
            Self::Bubbles => "Bubbles",
        }
    }

    /// Whether the cover itself is seen in it, so blurring it matters.
    pub fn shows_the_cover(self) -> bool {
        matches!(self, Self::Cover | Self::Living | Self::Aurora)
    }
}

/// How thick the words are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextWeight {
    /// Spotifast's own: thin words, and bold only where it matters.
    #[default]
    Normal,
    Bold,
    /// Every word about as thick as a title, as on a phone set to bold text.
    ExtraBold,
}

impl TextWeight {
    pub const ALL: [Self; 3] = [Self::Normal, Self::Bold, Self::ExtraBold];

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Bold => "Bold",
            Self::ExtraBold => "Extra bold",
        }
    }
}

/// A choice this version does not know, or a damaged one, is the usual one, so
/// the rest of the settings still load.
fn read_known<'de, D, T>(from: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Customization {
    /// Colours being tried out. They win over the chosen theme until they are
    /// saved as a theme, discarded, or another theme is picked.
    #[serde(deserialize_with = "read_known")]
    pub colors: Option<Palette>,
    #[serde(deserialize_with = "read_known")]
    pub text: TextWeight,
    /// How round corners are, in percent.
    pub corners: u16,
    #[serde(deserialize_with = "read_known")]
    pub backdrop: BackdropKind,
    /// How much of the backdrop shows through the page, in percent.
    pub backdrop_show: u8,
    /// How strongly the cover is blurred, in percent.
    pub backdrop_blur: u8,
    /// Whether the backdrop moves while a song plays.
    pub drift: bool,
    /// Whether the backdrop pulses with the bass.
    pub beat: bool,
    /// Whether the panels stand apart with room between them.
    pub floating: bool,
    /// Whether a page fades and slides in.
    pub page_motion: bool,
    /// Whether covers spring: up when pointed at, down when paused.
    pub cover_motion: bool,
    /// Whether buttons sink and swing back, and menus and windows grow out
    /// of what was clicked.
    pub springs: bool,
    /// Whether the full-screen cover is a spinning record.
    pub record: bool,
    pub hide_queue: bool,
    pub hide_lyrics: bool,
    pub hide_now_playing: bool,
    pub hide_equalizer: bool,
    pub hide_activity: bool,
    pub hide_full_screen: bool,
    pub hide_mini_player: bool,
}

impl Default for Customization {
    fn default() -> Self {
        Self {
            colors: None,
            text: TextWeight::Normal,
            corners: 100,
            backdrop: BackdropKind::Off,
            backdrop_show: 75,
            backdrop_blur: 60,
            drift: true,
            beat: false,
            floating: false,
            page_motion: false,
            cover_motion: false,
            springs: true,
            record: false,
            hide_queue: false,
            hide_lyrics: false,
            hide_now_playing: false,
            hide_equalizer: false,
            hide_activity: false,
            hide_full_screen: false,
            hide_mini_player: false,
        }
    }
}

impl Customization {
    /// The styles to pick with one click, the plain one first.
    pub fn styles() -> [(&'static str, Self); 8] {
        let base = Self {
            page_motion: true,
            cover_motion: true,
            ..Self::default()
        };
        [
            ("Classic", Self::default()),
            (
                "Blurred cover",
                Self {
                    backdrop: BackdropKind::Cover,
                    ..base.clone()
                },
            ),
            (
                "Living colours",
                Self {
                    backdrop: BackdropKind::Living,
                    backdrop_show: 90,
                    backdrop_blur: 75,
                    corners: 150,
                    ..base.clone()
                },
            ),
            (
                "Glass",
                Self {
                    backdrop: BackdropKind::Living,
                    backdrop_show: 80,
                    backdrop_blur: 65,
                    corners: 200,
                    floating: true,
                    ..base.clone()
                },
            ),
            (
                "Glow",
                Self {
                    backdrop: BackdropKind::Glow,
                    backdrop_show: 90,
                    ..base.clone()
                },
            ),
            (
                "Aurora",
                Self {
                    backdrop: BackdropKind::Aurora,
                    backdrop_show: 90,
                    corners: 150,
                    floating: true,
                    ..base.clone()
                },
            ),
            (
                "Bubbles",
                Self {
                    backdrop: BackdropKind::Bubbles,
                    backdrop_show: 90,
                    corners: 200,
                    beat: true,
                    ..base.clone()
                },
            ),
            (
                "Record player",
                Self {
                    backdrop: BackdropKind::Cover,
                    backdrop_blur: 80,
                    backdrop_show: 65,
                    corners: 150,
                    record: true,
                    beat: true,
                    ..base
                },
            ),
        ]
    }

    /// The name of the style these choices come closest to: the one with the
    /// same background, and of those the one whose panels and full screen are
    /// alike. Its sliders may since have been moved.
    pub fn closest_style(&self) -> &'static str {
        let alike = |style: &Self| {
            4 * u8::from(style.backdrop == self.backdrop)
                + u8::from(style.floating == self.floating)
                + u8::from(style.record == self.record)
        };
        let mut closest = ("Classic", 0);
        for (name, style) in Self::styles() {
            if alike(&style) > closest.1 {
                closest = (name, alike(&style));
            }
        }
        closest.0
    }

    /// These choices in `style`: its look, with the colours, the text, the
    /// springs and the hidden buttons left as they are.
    pub fn in_style(&self, style: &Self) -> Self {
        Self {
            colors: self.colors,
            text: self.text,
            springs: self.springs,
            hide_queue: self.hide_queue,
            hide_lyrics: self.hide_lyrics,
            hide_now_playing: self.hide_now_playing,
            hide_equalizer: self.hide_equalizer,
            hide_activity: self.hide_activity,
            hide_full_screen: self.hide_full_screen,
            hide_mini_player: self.hide_mini_player,
            ..style.clone()
        }
    }
}

/// How bright `color` looks, from 0 to 1.
fn brightness(color: Color32) -> f32 {
    crate::theme::luma(color)
}

/// `palette` for panels a backdrop shows through: cards and rows are a film
/// of the text's colour, and the quiet words speak up. The window's and the
/// panels' own colours stay whole; how clear they are is set as they are
/// painted.
pub fn on_glass(palette: &Palette) -> Palette {
    let film = |share: f32| palette.text.gamma_multiply(share);
    // A quiet accent, as a grey one, would be the dimmest word on the page.
    let accent = if palette.dark && brightness(palette.accent) < 0.72 {
        mix(palette.accent, palette.text, 0.4)
    } else {
        palette.accent
    };
    Palette {
        accent,
        surface: film(0.08),
        surface_hover: film(0.13),
        surface_active: film(0.20),
        outline: film(0.11),
        secondary: mix(palette.secondary, palette.text, 0.62),
        dim: mix(palette.dim, palette.text, 0.58),
        ..*palette
    }
}

fn mix(from: Color32, to: Color32, share: f32) -> Color32 {
    let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share).round() as u8;
    Color32::from_rgb(
        part(from.r(), to.r()),
        part(from.g(), to.g()),
        part(from.b(), to.b()),
    )
}

fn bright(color: Color32) -> bool {
    0.299 * f32::from(color.r()) + 0.587 * f32::from(color.g()) + 0.114 * f32::from(color.b())
        > 140.0
}

/// Sets the background, and whether the palette counts as dark.
pub fn set_window(palette: &mut Palette, color: Color32) {
    palette.window = color;
    palette.dark = !bright(color);
}

/// Sets the card colour, and the shades that show hovering and pressing.
pub fn set_surface(palette: &mut Palette, color: Color32) {
    palette.surface = color;
    palette.surface_hover = mix(color, palette.text, 0.07);
    palette.surface_active = mix(color, palette.text, 0.14);
    palette.outline = mix(color, palette.text, 0.12);
}

/// Sets the accent, its hover shade and a readable colour to draw on it.
pub fn set_accent(palette: &mut Palette, color: Color32) {
    palette.accent = color;
    palette.accent_hover = mix(color, palette.text, 0.2);
    palette.on_accent = if bright(color) {
        Color32::from_rgb(10, 10, 10)
    } else {
        Color32::WHITE
    };
}

/// Sets the secondary text colour and the dimmer one under it.
pub fn set_secondary(palette: &mut Palette, color: Color32) {
    palette.secondary = color;
    palette.dim = mix(color, palette.window, 0.35);
}

/// The palette as a theme file.
pub fn theme_file(palette: &Palette) -> String {
    let hex = |color: Color32| {
        let [r, g, b, a] = color.to_srgba_unmultiplied();
        if a == 255 {
            format!("#{r:02x}{g:02x}{b:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
        }
    };
    let file = serde_json::json!({
        "base": if palette.dark { "dark" } else { "light" },
        "colors": {
            "window": hex(palette.window),
            "panel": hex(palette.panel),
            "surface": hex(palette.surface),
            "surface_hover": hex(palette.surface_hover),
            "surface_active": hex(palette.surface_active),
            "outline": hex(palette.outline),
            "text": hex(palette.text),
            "secondary": hex(palette.secondary),
            "dim": hex(palette.dim),
            "accent": hex(palette.accent),
            "accent_hover": hex(palette.accent_hover),
            "on_accent": hex(palette.on_accent),
            "danger": hex(palette.danger),
            "warning": hex(palette.warning),
            "overlay": hex(palette.overlay),
            "shadow": hex(palette.shadow),
            "tint": hex(palette.tint),
        }
    });
    format!("{file:#}\n")
}

/// A file name for a theme called `name`: only characters every system
/// accepts. `None` when nothing usable is left.
pub fn theme_filename(name: &str) -> Option<String> {
    let clean: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .take(60)
        .collect();
    let clean = clean.trim();
    // Windows reserves these names whatever the extension.
    let upper = clean.to_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.ends_with(|c: char| c.is_ascii_digit()));
    (!clean.is_empty() && !reserved).then(|| format!("{clean}.json"))
}

/// One colour scheme of a Spicetify theme.
#[derive(Clone, Debug, PartialEq)]
pub struct Scheme {
    pub name: String,
    pub palette: Palette,
}

/// Reads every colour scheme in a Spicetify theme's `color.ini`. A scheme
/// needs at least its `main` and `text` colours; what Spicetify has no name
/// for is worked out from the colours it gives.
pub fn spicetify_schemes(text: &str) -> Vec<Scheme> {
    type Colors = std::collections::HashMap<String, Color32>;
    let mut found: Vec<(String, Colors)> = vec![("Spicetify".into(), Colors::new())];
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.split(']').next())
        {
            found.push((name.trim().to_owned(), Colors::new()));
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value
            .split([';', ' ', '\t'])
            .find(|part| !part.is_empty())
            .unwrap_or_default()
            .trim_start_matches('#');
        if let Some(color) = fastframe_theme::parse_color(&format!("#{value}"))
            && let Some((_, colors)) = found.last_mut()
        {
            colors.insert(key.trim().to_lowercase(), color);
        }
    }
    found
        .into_iter()
        .filter_map(|(name, colors)| {
            let palette = scheme_palette(|key| colors.get(key).copied())?;
            Some(Scheme { name, palette })
        })
        .collect()
}

fn scheme_palette(get: impl Fn(&str) -> Option<Color32>) -> Option<Palette> {
    let (main, text) = (get("main")?, get("text")?);
    let mut palette = if bright(main) {
        Palette::light()
    } else {
        Palette::dark()
    };
    set_window(&mut palette, main);
    palette.text = text;
    palette.panel = get("sidebar").or(get("player")).unwrap_or(main);
    set_surface(
        &mut palette,
        get("card")
            .or(get("main-elevated"))
            .unwrap_or_else(|| mix(main, text, 0.06)),
    );
    if let Some(color) = get("highlight") {
        palette.surface_hover = color;
    }
    if let Some(color) = get("highlight-elevated") {
        palette.surface_active = color;
    }
    set_secondary(
        &mut palette,
        get("subtext").unwrap_or_else(|| mix(text, main, 0.35)),
    );
    if let Some(color) = get("button") {
        set_accent(&mut palette, color);
    }
    if let Some(color) = get("button-active") {
        palette.accent_hover = color;
    }
    if let Some(color) = get("notification-error") {
        palette.danger = color;
    }
    palette.overlay = palette.surface;
    Some(palette)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_keeps_the_colours_the_text_and_the_hidden_buttons() {
        let mine = Customization {
            colors: Some(Palette::light()),
            text: TextWeight::ExtraBold,
            hide_lyrics: true,
            ..Default::default()
        };
        let styles = Customization::styles();
        assert_eq!(styles[0].1, Customization::default(), "the plain one first");
        for (name, style) in &styles {
            let looks = mine.in_style(style);
            assert_eq!(looks.colors, mine.colors, "{name}");
            assert_eq!(looks.text, mine.text, "{name}");
            assert!(looks.hide_lyrics, "{name}");
            assert_eq!(looks.backdrop, style.backdrop, "{name}");
            let alike = styles.iter().filter(|(_, other)| other == style).count();
            assert_eq!(alike, 1, "{name} looks like another");
        }
    }

    #[test]
    fn a_style_is_still_the_chosen_one_after_its_sliders_move() {
        for (name, style) in Customization::styles() {
            assert_eq!(style.closest_style(), name);
            let moved = Customization {
                corners: 125,
                backdrop_show: 40,
                drift: !style.drift,
                hide_queue: true,
                ..style
            };
            assert_eq!(moved.closest_style(), name);
        }
        let plain = Customization {
            floating: true,
            ..Default::default()
        };
        assert_eq!(plain.closest_style(), "Classic");
    }

    #[test]
    fn a_backdrop_is_remembered_and_an_unknown_one_is_plain() {
        let style = &Customization::styles()[3].1;
        let saved = serde_json::to_string(style).unwrap();
        let read: Customization = serde_json::from_str(&saved).unwrap();
        assert_eq!(&read, style);
        // Settings from before backdrops, and from a version with more.
        let old: Customization = serde_json::from_str(r#"{"corners": 125}"#).unwrap();
        assert_eq!((old.corners, old.backdrop), (125, BackdropKind::Off));
        let newer: Customization =
            serde_json::from_str(r#"{"corners": 125, "backdrop": "fireworks"}"#).unwrap();
        assert_eq!((newer.corners, newer.backdrop), (125, BackdropKind::Off));
    }

    #[test]
    fn the_text_is_remembered_and_an_unknown_one_is_normal() {
        for text in TextWeight::ALL {
            let mine = Customization {
                text,
                ..Default::default()
            };
            let saved = serde_json::to_string(&mine).unwrap();
            assert_eq!(serde_json::from_str::<Customization>(&saved).unwrap(), mine);
        }
        // Settings from before this choice, and from a version with more.
        for saved in [
            r#"{"corners": 125}"#,
            r#"{"corners": 125, "text": "hairline"}"#,
        ] {
            let read: Customization = serde_json::from_str(saved).unwrap();
            assert_eq!((read.corners, read.text), (125, TextWeight::Normal));
        }
    }

    #[test]
    fn words_on_glass_are_at_least_as_bright_as_before() {
        let theme = Palette::dark();
        let glass = on_glass(&theme);
        assert!(brightness(glass.secondary) > brightness(theme.secondary));
        assert!(brightness(glass.dim) > brightness(theme.dim));
        assert!(brightness(glass.accent) >= brightness(theme.accent));
        assert_eq!((glass.window, glass.panel), (theme.window, theme.panel));
        assert!(!glass.surface.is_opaque(), "the backdrop shows through");
    }

    /// How far `words` stand out from `page`, as the web's guidelines count
    /// it: 4.5 is enough for small text.
    fn contrast(words: Color32, page: Color32) -> f32 {
        let light = |color: Color32| {
            let color = egui::Rgba::from(color);
            0.2126 * color.r() + 0.7152 * color.g() + 0.0722 * color.b() + 0.05
        };
        let (a, b) = (light(words), light(page));
        a.max(b) / a.min(b)
    }

    #[test]
    fn small_words_are_readable_where_the_backdrop_is_brightest() {
        // The plain grey theme, whose words were the hardest to read.
        let grey = Color32::from_gray;
        let greys = Palette {
            window: Color32::BLACK,
            text: Color32::WHITE,
            secondary: grey(150),
            dim: grey(102),
            accent: grey(168),
            ..Palette::dark()
        };
        for theme in [Palette::dark(), greys] {
            let glass = on_glass(&theme);
            // As bright as crossing curtains may get.
            let page = grey((crate::images::READABLE * 1.1 * 255.0) as u8);
            let card = page.blend(glass.surface);
            assert!(contrast(glass.dim, page) >= 4.5);
            assert!(contrast(glass.secondary, card) >= 4.5);
            assert!(contrast(glass.text, page.blend(glass.surface_active)) >= 4.5);
        }
    }

    #[test]
    fn what_plays_is_never_marked_in_a_grey_dimmer_than_the_rest() {
        let green = Palette::dark();
        assert_eq!(green.mark(), green.accent);
        let greys = Palette {
            accent: Color32::from_gray(168),
            ..green
        };
        assert_eq!(greys.mark(), greys.text);
        assert_eq!(on_glass(&greys).mark(), greys.text);
        let light = Palette {
            accent: Color32::from_gray(120),
            ..Palette::light()
        };
        assert_eq!(light.mark(), light.text);
    }

    #[test]
    fn menus_hide_what_lies_under_them() {
        let see_through = Color32::from_rgba_unmultiplied(20, 40, 60, 204);
        let solid = crate::theme::solid(see_through);
        assert!(solid.a() >= 247, "{solid:?}");
        let words = Color32::WHITE.blend(solid);
        assert!(contrast(Color32::WHITE, words) > 7.0, "{words:?}");
        assert_eq!(crate::theme::solid(Color32::RED), Color32::RED);
    }

    const INI: &str = "[Base]\ntext = FFFFFF ; white\nsubtext=#b9bbbe\nmain = 0a0e14\n\
        sidebar = 0d1117\ncard = 151a21\nbutton = 39bae6\nbutton-active = 59c2ff\n\
        notification-error = ${xrdb:color1}\n\n[Day]\ntext = 101010\nmain = fafafa\n\n\
        [Broken]\ntext = 101010\n";

    #[test]
    fn a_color_ini_gives_each_usable_scheme() {
        let schemes = spicetify_schemes(INI);
        let names: Vec<_> = schemes.iter().map(|scheme| scheme.name.as_str()).collect();
        assert_eq!(names, ["Base", "Day"]);
        let base = schemes[0].palette;
        assert!(base.dark);
        assert_eq!(base.window, Color32::from_rgb(0x0a, 0x0e, 0x14));
        assert_eq!(base.secondary, Color32::from_rgb(0xb9, 0xbb, 0xbe));
        assert_eq!(base.accent, Color32::from_rgb(0x39, 0xba, 0xe6));
        assert_eq!(base.accent_hover, Color32::from_rgb(0x59, 0xc2, 0xff));
        // A colour that is not a hex value keeps Spotifast's own.
        assert_eq!(base.danger, Palette::dark().danger);
        assert!(!schemes[1].palette.dark);
        assert!(spicetify_schemes("hello").is_empty());
        // Schemes pasted without their section still work.
        assert_eq!(spicetify_schemes("main=000000\ntext=ffffff").len(), 1);
    }

    #[test]
    fn a_saved_theme_reads_back_the_same() {
        for palette in [Palette::dark(), spicetify_schemes(INI)[0].palette] {
            let read: Palette = fastframe_theme::parse_palette(&theme_file(&palette)).unwrap();
            assert_eq!(read, palette);
        }
    }

    #[test]
    fn theme_names_become_safe_file_names() {
        assert_eq!(theme_filename(" My theme ").unwrap(), "My theme.json");
        assert_eq!(theme_filename("../../evil").unwrap(), "evil.json");
        for bad in ["", "  ", "../", "con", "LPT1"] {
            assert_eq!(theme_filename(bad), None, "{bad}");
        }
    }

    #[test]
    fn damaged_colours_do_not_lose_the_other_choices() {
        let read: Customization =
            serde_json::from_str(r#"{"colors":{"window":1},"corners":0,"hide_queue":true}"#)
                .unwrap();
        assert_eq!(read.colors, None);
        assert_eq!(read.corners, 0);
        assert!(read.hide_queue);
        assert_eq!(
            serde_json::from_str::<Customization>("{}").unwrap(),
            Customization::default()
        );
    }
}
