//! Upstream built-in theme presets (50 themes fixed from AutumnMark commit
//! `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e`: 35 prior themes plus the 15 featured themes
//! added in ticket 09; 17 of the 50 are featured themes with native motion). The deterministic
//! derivation rules, minimal contrast adjustments and attribution are documented in
//! `docs/research/upstream-theme-palettes.md`.

use std::sync::LazyLock;

use rune::Color;
use rune::color::hex;

use crate::strings;
use crate::theme::{
    StudyPalette, ThemeCategory, ThemeFeaturedMotion, ThemeOrnament, ThemePreset,
    ThemeSyntaxPalette,
};

fn c(value: &str) -> Color {
    hex(value).expect("built-in theme colour is valid hex")
}

struct BuiltinSpec {
    id: &'static str,
    name: &'static str,
    category: ThemeCategory,
    ornament: Option<ThemeOrnament>,
    palette: [&'static str; 13],
    syntax: [&'static str; 17],
}

fn preset(spec: &BuiltinSpec) -> ThemePreset {
    let mut palette = [Color::BLACK; 13];
    for (slot, value) in palette.iter_mut().zip(spec.palette) {
        *slot = c(value);
    }
    let mut syntax = [Color::BLACK; 17];
    for (slot, value) in syntax.iter_mut().zip(spec.syntax) {
        *slot = c(value);
    }
    ThemePreset {
        id: spec.id.to_owned(),
        name: spec.name.to_owned(),
        category: spec.category,
        palette: StudyPalette::from_token_colors(palette),
        syntax: ThemeSyntaxPalette::from_colors(syntax),
        featured_motion: spec
            .ornament
            .map(|ornament| ThemeFeaturedMotion { ornament }),
    }
}

static SPECS: [BuiltinSpec; 50] = [
    BuiltinSpec {
        id: "ayu-light",
        name: strings::THEME_AYU_LIGHT,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#fafafa", "#f0f0f0", "#575f66", "#818487", "#d3d3d3", "#276c9e", "#dee8ef", "#ffffff",
            "#f0f0f0", "#555c63", "#878b8f", "#b9d7ed", "#f0d7d7",
        ],
        syntax: [
            "#a25b28", "#597700", "#805fa0", "#6b6e71", "#8e662b", "#8e662b", "#ad5151", "#575f66",
            "#597700", "#ad5151", "#2972a7", "#8e662b", "#317a62", "#317a62", "#2972a7", "#597700",
            "#2972a7",
        ],
    },
    BuiltinSpec {
        id: "catppuccin-latte",
        name: strings::THEME_CATPPUCCIN_LATTE,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#eff1f5", "#e6e9ef", "#4c4f69", "#7a7c89", "#c6c9d3", "#1a58d3", "#d2dcf0", "#ffffff",
            "#e6e9ef", "#4c4e68", "#828596", "#aac2f1", "#e2bdcb",
        ],
        syntax: [
            "#8738ed", "#307820", "#b34708", "#666973", "#1c5fe5", "#1c5fe5", "#d00f39", "#5c5f77",
            "#307820", "#d00f39", "#935d13", "#1c5fe5", "#12747a", "#12747a", "#935d13", "#307820",
            "#935d13",
        ],
    },
    BuiltinSpec {
        id: "everforest-light",
        name: strings::THEME_EVERFOREST_LIGHT,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#fdf6e3", "#f4f0d9", "#5c6971", "#818580", "#d8d3bd", "#616e01", "#eae8c3", "#ffffff",
            "#f4f0d9", "#515d65", "#858c87", "#d5d898", "#f5d1be",
        ],
        syntax: [
            "#aa561a", "#667401", "#a54e8a", "#676f66", "#8f6600", "#8f6600", "#bf423f", "#5c6a72",
            "#667401", "#bf423f", "#2d739a", "#8f6600", "#277a5b", "#277a5b", "#2d739a", "#667401",
            "#2d739a",
        ],
    },
    BuiltinSpec {
        id: "light",
        name: strings::THEME_GITBOOK_TEAL,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#ffffff", "#f5f7f9", "#3b454e", "#74818d", "#d4d9de", "#0f7964", "#dff0ee", "#ffffff",
            "#e6ecf1", "#3b454e", "#74818d", "#badfdc", "#cfd7dd",
        ],
        syntax: [
            "#17604d", "#24578e", "#80450e", "#414d58", "#654383", "#654383", "#80450e", "#3b454e",
            "#17604d", "#414d58", "#80450e", "#255d4f", "#17604d", "#80450e", "#24578e", "#80450e",
            "#24578e",
        ],
    },
    BuiltinSpec {
        id: "graphite",
        name: strings::THEME_GRAPHITE_LIGHT,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#f7f7f7", "#ededee", "#626667", "#808183", "#cfcfcf", "#506783", "#e0e3e7", "#ffffff",
            "#f0f1f3", "#4e5356", "#7a7d7f", "#bac6d6", "#f3d6d7",
        ],
        syntax: [
            "#57708f", "#477677", "#6d5cd3", "#6e6e6e", "#8e6708", "#8e6708", "#b14f4f", "#505558",
            "#477677", "#b14f4f", "#b14f4f", "#8e6708", "#626f7d", "#626f7d", "#b14f4f", "#477677",
            "#b14f4f",
        ],
    },
    BuiltinSpec {
        id: "gruvbox-light",
        name: strings::THEME_GRUVBOX_LIGHT,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#fbf1c7", "#ebdbb2", "#3c3836", "#7d7562", "#d0be95", "#336164", "#dad2ae", "#fbf1c7",
            "#ebdbb2", "#3c3836", "#827968", "#b9c1a5", "#e5b694",
        ],
        syntax: [
            "#9d0006", "#68630c", "#8f3f71", "#6a5f55", "#86570f", "#86570f", "#9d0006", "#3c3836",
            "#68630c", "#9d0006", "#ad3a03", "#86570f", "#3a6b4d", "#3a6b4d", "#ad3a03", "#68630c",
            "#ad3a03",
        ],
    },
    BuiltinSpec {
        id: "pine-ink",
        name: strings::THEME_PINE_INK,
        category: ThemeCategory::Light,
        ornament: Some(ThemeOrnament::PineBranch),
        palette: [
            "#faf7ef", "#e3ecdf", "#303c35", "#6f8078", "#c1ccc0", "#396953", "#d2dfd1", "#ffffff",
            "#1b352f", "#f3efdd", "#a7c2b5", "#374839", "#37514a",
        ],
        syntax: [
            "#7f9e8f", "#7f9e8f", "#7f9e8f", "#8d9b94", "#7f9e8f", "#7f9e8f", "#929995", "#929995",
            "#7f9e8f", "#929995", "#929995", "#7f9e8f", "#7f9e8f", "#7f9e8f", "#7f9e8f", "#929995",
            "#929995",
        ],
    },
    BuiltinSpec {
        id: "rose-pine-dawn",
        name: strings::THEME_ROSE_PINE_DAWN,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#faf4ed", "#f2e9e1", "#575279", "#827e8a", "#d5cbc3", "#6d5d81", "#e8dedb", "#ffffff",
            "#f2e9e1", "#575279", "#8a8498", "#d5c8d0", "#e6cecc",
        ],
        syntax: [
            "#746389", "#906020", "#955a58", "#6c6875", "#286983", "#286983", "#9a5569", "#6b6782",
            "#906020", "#9a5569", "#9a5569", "#286983", "#42717a", "#42717a", "#9a5569", "#906020",
            "#9a5569",
        ],
    },
    BuiltinSpec {
        id: "solarized-light",
        name: strings::THEME_SOLARIZED_LIGHT,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#fdf6e3", "#eee8d5", "#53656b", "#7a7f7b", "#d0cab9", "#1c669b", "#dadfd5", "#fdf6e3",
            "#eee8d5", "#47565c", "#7f8785", "#b2ccd4", "#eac4b4",
        ],
        syntax: [
            "#616f00", "#1e746e", "#bb3074", "#616a6a", "#846400", "#846400", "#1e6da5", "#576c73",
            "#1e746e", "#1e6da5", "#b64314", "#846400", "#b64314", "#b64314", "#b64314", "#1e746e",
            "#b64314",
        ],
    },
    BuiltinSpec {
        id: "tokyo-night-light",
        name: strings::THEME_TOKYO_NIGHT_LIGHT,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#d5d6db", "#c8c9ce", "#343b58", "#636674", "#acacb2", "#2f4c7e", "#b9bdc7", "#ffffff",
            "#c8c9ce", "#343a57", "#6b6f82", "#9ca6ba", "#bcaeb5",
        ],
        syntax: [
            "#5a4a78", "#465b2f", "#814522", "#53555b", "#34548a", "#34548a", "#853f4d", "#343b58",
            "#465b2f", "#853f4d", "#744d11", "#34548a", "#145d6a", "#145d6a", "#744d11", "#465b2f",
            "#744d11",
        ],
    },
    BuiltinSpec {
        id: "ulysses",
        name: strings::THEME_ULYSSES_LIGHT,
        category: ThemeCategory::Light,
        ornament: None,
        palette: [
            "#f3f3f3", "#ffffff", "#6e6e6e", "#8b8b8b", "#dddddd", "#0a769f", "#e7f3f8", "#ffffff",
            "#e7eef0", "#4d4d4d", "#86898a", "#8fc6da", "#ecd3d5",
        ],
        syntax: [
            "#0a739b", "#147961", "#6c63a5", "#6b6b6b", "#a75431", "#a75431", "#a84b7b", "#656565",
            "#147961", "#a84b7b", "#a84b7b", "#a75431", "#606d7b", "#606d7b", "#a84b7b", "#147961",
            "#a84b7b",
        ],
    },
    BuiltinSpec {
        id: "begonia-letter",
        name: strings::THEME_BEGONIA_LETTER,
        category: ThemeCategory::Light,
        ornament: Some(ThemeOrnament::BegoniaLetter),
        palette: [
            "#fffbf5", "#fdf3eb", "#473935", "#835651", "#e8cdc1", "#a2353e", "#f9eee6", "#ffffff",
            "#f6e8d6", "#473935", "#473935", "#e7c8bb", "#dfcbbb",
        ],
        syntax: [
            "#a2353e", "#a2353e", "#a2353e", "#835651", "#a2353e", "#a2353e", "#473935", "#473935",
            "#a2353e", "#473935", "#473935", "#a2353e", "#a2353e", "#a2353e", "#a2353e", "#473935",
            "#473935",
        ],
    },
    BuiltinSpec {
        id: "airmail",
        name: strings::THEME_AIRMAIL,
        category: ThemeCategory::Light,
        ornament: Some(ThemeOrnament::Airmail),
        palette: [
            "#fafcff", "#eff5ff", "#314662", "#52698b", "#cadbf4", "#1953ba", "#e9f1fc", "#ffffff",
            "#e6effe", "#314662", "#314662", "#c1d3f2", "#c8d4e7",
        ],
        syntax: [
            "#1953ba", "#1953ba", "#1953ba", "#52698b", "#1953ba", "#1953ba", "#314662", "#314662",
            "#1953ba", "#314662", "#314662", "#1953ba", "#1953ba", "#1953ba", "#1953ba", "#314662",
            "#314662",
        ],
    },
    BuiltinSpec {
        id: "sakura-breeze",
        name: strings::THEME_SAKURA_BREEZE,
        category: ThemeCategory::Light,
        ornament: Some(ThemeOrnament::SakuraBreeze),
        palette: [
            "#fff9fb", "#fef4f7", "#44343c", "#885d70", "#f0d5e0", "#b8466e", "#fdeef3", "#ffffff",
            "#fbe8ef", "#44343c", "#44343c", "#f3ccda", "#e4ccd6",
        ],
        syntax: [
            "#b3446b", "#b3446b", "#b3446b", "#885d70", "#b3446b", "#b3446b", "#44343c", "#44343c",
            "#b3446b", "#44343c", "#44343c", "#b3446b", "#b3446b", "#b3446b", "#b3446b", "#44343c",
            "#44343c",
        ],
    },
    BuiltinSpec {
        id: "moonlit-sakura",
        name: strings::THEME_MOONLIT_SAKURA,
        category: ThemeCategory::Light,
        ornament: Some(ThemeOrnament::MoonlitSakura),
        palette: [
            "#fffcf7", "#fcf0ed", "#3c3941", "#76545d", "#e8d5c8", "#9c3051", "#f7e9e6", "#ffffff",
            "#232b43", "#fff4e0", "#767379", "#4f2d48", "#343348",
        ],
        syntax: [
            "#c27f93", "#c27f93", "#c27f93", "#a38d93", "#c27f93", "#c27f93", "#939296", "#939296",
            "#c27f93", "#939296", "#939296", "#c27f93", "#c27f93", "#c27f93", "#c27f93", "#939296",
            "#939296",
        ],
    },
    BuiltinSpec {
        id: "planetary-atlas",
        name: strings::THEME_PLANETARY_ATLAS,
        category: ThemeCategory::Light,
        ornament: Some(ThemeOrnament::PlanetaryAtlas),
        palette: [
            "#fbfaf4", "#f0f3eb", "#33474c", "#526568", "#ccd7cd", "#006763", "#e8f0e9", "#ffffff",
            "#ecece0", "#33474c", "#33474c", "#c2d4ca", "#cdd1c8",
        ],
        syntax: [
            "#006763", "#006763", "#006763", "#526568", "#006763", "#006763", "#33474c", "#33474c",
            "#006763", "#33474c", "#33474c", "#006763", "#006763", "#006763", "#006763", "#33474c",
            "#33474c",
        ],
    },
    BuiltinSpec {
        id: "konoha-dawn",
        name: strings::THEME_KONOHA_DAWN,
        category: ThemeCategory::Light,
        ornament: Some(ThemeOrnament::KonohaDawn),
        palette: [
            "#fffcf4", "#f5efe3", "#383937", "#71614a", "#e6d7bd", "#ae4013", "#f7ecda", "#ffffff",
            "#efece5", "#383937", "#383937", "#e3cdbf", "#d6d0c6",
        ],
        syntax: [
            "#ae4013", "#ae4013", "#ae4013", "#71614a", "#ae4013", "#ae4013", "#383937", "#383937",
            "#ae4013", "#383937", "#383937", "#ae4013", "#ae4013", "#ae4013", "#ae4013", "#383937",
            "#383937",
        ],
    },
    BuiltinSpec {
        id: "konoha-scroll",
        name: strings::THEME_KONOHA_SCROLL,
        category: ThemeCategory::Light,
        ornament: Some(ThemeOrnament::KonohaScroll),
        palette: [
            "#fdf8ee", "#faf1e0", "#3b2f26", "#7f634c", "#e6d4b8", "#b54814", "#f6ead4", "#ffffff",
            "#f4e6ce", "#3b2f26", "#3b2f26", "#eeccad", "#ddccb4",
        ],
        syntax: [
            "#b14714", "#b14714", "#b14714", "#7e634c", "#b14714", "#b14714", "#3b2f26", "#3b2f26",
            "#b14714", "#3b2f26", "#3b2f26", "#b14714", "#b14714", "#b14714", "#b14714", "#3b2f26",
            "#3b2f26",
        ],
    },
    BuiltinSpec {
        id: "violet-diary",
        name: strings::THEME_VIOLET_DIARY,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::VioletDiary),
        palette: [
            "#221e2e", "#2a2337", "#e5dbea", "#c8b8d2", "#50435c", "#efabc8", "#322739", "#000000",
            "#2a2337", "#e5dbea", "#c8b8d2", "#59405d", "#4a4156",
        ],
        syntax: [
            "#efabc8", "#efabc8", "#efabc8", "#c8b8d2", "#efabc8", "#efabc8", "#e5dbea", "#e5dbea",
            "#efabc8", "#e5dbea", "#e5dbea", "#efabc8", "#efabc8", "#efabc8", "#efabc8", "#e5dbea",
            "#e5dbea",
        ],
    },
    BuiltinSpec {
        id: "ayu-dark",
        name: strings::THEME_AYU_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#0a0e14", "#131721", "#b3b1ad", "#6e6f71", "#2f333b", "#39bae6", "#172735", "#0a0e14",
            "#131721", "#f6f5f4", "#737375", "#2a7997", "#3f2932",
        ],
        syntax: [
            "#ff8f40", "#c2d94c", "#d2a6ff", "#7a8188", "#ffb454", "#ffb454", "#39bae6", "#bfbdb6",
            "#c2d94c", "#39bae6", "#95e6cb", "#ffb454", "#f29668", "#f29668", "#95e6cb", "#c2d94c",
            "#95e6cb",
        ],
    },
    BuiltinSpec {
        id: "ayu-mirage",
        name: strings::THEME_AYU_MIRAGE,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#1f2430", "#272d38", "#cbccc6", "#848789", "#444952", "#ffcc66", "#3d3d3d", "#1f2430",
            "#272d38", "#fefffe", "#898c8d", "#88744d", "#503f45",
        ],
        syntax: [
            "#ffcc66", "#bae67e", "#ffad66", "#8c949d", "#ffd580", "#ffd580", "#f28779", "#cbccc6",
            "#bae67e", "#f28779", "#73d0ff", "#ffd580", "#95e6cb", "#95e6cb", "#73d0ff", "#bae67e",
            "#73d0ff",
        ],
    },
    BuiltinSpec {
        id: "dark",
        name: strings::THEME_CADMIUM_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#282828", "#3f3f3f", "#c5c5c5", "#9f9f9f", "#515354", "#76baff", "#3f4852", "#474747",
            "#424344", "#fefefe", "#b3b4b4", "#5479a1", "#425569",
        ],
        syntax: [
            "#66d9ef", "#a6e22e", "#c09eff", "#afafaf", "#e6db74", "#e6db74", "#fc8cb4", "#f8f8f2",
            "#84bc91", "#df9ea3", "#fd971f", "#e6db74", "#ec9a87", "#ec9a87", "#fd971f", "#a6e22e",
            "#fd971f",
        ],
    },
    BuiltinSpec {
        id: "catppuccin-mocha",
        name: strings::THEME_CATPPUCCIN_MOCHA,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#1e1e2e", "#313244", "#cdd6f4", "#8589a0", "#4a4b5a", "#89b4fa", "#3a3f56", "#1e1e2e",
            "#313244", "#ffffff", "#8f94ae", "#5f77a4", "#584458",
        ],
        syntax: [
            "#cba6f7", "#a6e3a1", "#fab387", "#979aaa", "#89b4fa", "#89b4fa", "#f38ba8", "#bac2de",
            "#a6e3a1", "#f38ba8", "#f9e2af", "#89b4fa", "#89dceb", "#89dceb", "#f9e2af", "#a6e3a1",
            "#f9e2af",
        ],
    },
    BuiltinSpec {
        id: "cyberdream",
        name: strings::THEME_CYBERDREAM,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#16181a", "#1e2124", "#ffffff", "#8e9092", "#373a3c", "#5ea1ff", "#242e3a", "#16181a",
            "#1e2124", "#ffffff", "#a5a6a7", "#446ea7", "#4b3030",
        ],
        syntax: [
            "#bd5eff", "#5eff6c", "#ffbd5e", "#7f8899", "#5ea1ff", "#5ea1ff", "#ff6e5e", "#ffffff",
            "#5eff6c", "#ff6e5e", "#ff5ef1", "#5ea1ff", "#5ef1ff", "#5ef1ff", "#ff5ef1", "#5eff6c",
            "#ff5ef1",
        ],
    },
    BuiltinSpec {
        id: "dracula",
        name: strings::THEME_DRACULA,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#282a36", "#44475a", "#f8f8f2", "#9ea0a6", "#5a5d6d", "#d3b8fb", "#504f6a", "#515151",
            "#44475a", "#fffffe", "#b0b1b5", "#806ca8", "#694a59",
        ],
        syntax: [
            "#ff93d1", "#50fa7b", "#c9a7fa", "#adb6d0", "#f1fa8c", "#f1fa8c", "#ff93d1", "#f8f8f2",
            "#50fa7b", "#ff93d1", "#ffb86c", "#f1fa8c", "#f8f8f2", "#f8f8f2", "#ffb86c", "#50fa7b",
            "#ffb86c",
        ],
    },
    BuiltinSpec {
        id: "everforest-dark",
        name: strings::THEME_EVERFOREST_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#2d353b", "#343f44", "#d3c6aa", "#97968c", "#4d575b", "#a8c181", "#404c4a", "#2d353b",
            "#343f44", "#ffffff", "#939081", "#6a7c60", "#584c50",
        ],
        syntax: [
            "#e98e90", "#a7c080", "#d699b6", "#9faaa2", "#7fbbb3", "#7fbbb3", "#e98e90", "#d3c6aa",
            "#a7c080", "#e98e90", "#dbbc7f", "#7fbbb3", "#83c092", "#83c092", "#dbbc7f", "#a7c080",
            "#dbbc7f",
        ],
    },
    BuiltinSpec {
        id: "gruvbox-dark",
        name: strings::THEME_GRUVBOX_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#282828", "#3c3836", "#ebdbb2", "#968d77", "#514e4c", "#98b5aa", "#434340", "#282828",
            "#3c3836", "#fffffe", "#a59a80", "#907233", "#623b36",
        ],
        syntax: [
            "#fc7b6b", "#b8bb26", "#d58da1", "#aba094", "#fabd2f", "#fabd2f", "#fc7b6b", "#ebdbb2",
            "#b8bb26", "#fc7b6b", "#fe8019", "#fabd2f", "#8ec07c", "#8ec07c", "#fe8019", "#b8bb26",
            "#fe8019",
        ],
    },
    BuiltinSpec {
        id: "horizon-dark",
        name: strings::THEME_HORIZON_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#1c1e26", "#232530", "#d5d8da", "#7c7e85", "#393a44", "#ec6a88", "#372a37", "#2e2e2e",
            "#232530", "#d7dadb", "#8e9096", "#9a425b", "#4b2f3e",
        ],
        syntax: [
            "#b877db", "#29d398", "#f09483", "#878aa7", "#fab795", "#fab795", "#e95a7b", "#d5d8da",
            "#29d398", "#e95a7b", "#fab795", "#fab795", "#59e3e3", "#59e3e3", "#fab795", "#29d398",
            "#fab795",
        ],
    },
    BuiltinSpec {
        id: "kanagawa",
        name: strings::THEME_KANAGAWA,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#1f1f28", "#2a2a37", "#dcd7ba", "#838078", "#41414c", "#819ed9", "#323547", "#1f1f28",
            "#2a2a37", "#f3f2e8", "#959286", "#5c6e98", "#492e39",
        ],
        syntax: [
            "#9d88bd", "#98bb6c", "#d27e99", "#92928b", "#7e9cd8", "#7e9cd8", "#d47779", "#9cabca",
            "#98bb6c", "#d47779", "#e6c384", "#7e9cd8", "#7fb4ca", "#7fb4ca", "#e6c384", "#98bb6c",
            "#e6c384",
        ],
    },
    BuiltinSpec {
        id: "material-dark",
        name: strings::THEME_MATERIAL_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#34393f", "#3c4650", "#b8bdc5", "#a0a7b4", "#515a5f", "#f8ac79", "#4e4c4e", "#4c4c4c",
            "#3f454c", "#f8f8f2", "#a0a7b4", "#875d44", "#654c52",
        ],
        syntax: [
            "#f8ac79", "#f8ac79", "#f8ac79", "#abb1bd", "#f8ac79", "#f8ac79", "#b8bdc5", "#b8bdc5",
            "#f8ac79", "#b8bdc5", "#b8bdc5", "#f8ac79", "#f8ac79", "#f8ac79", "#f8ac79", "#b8bdc5",
            "#b8bdc5",
        ],
    },
    BuiltinSpec {
        id: "monokai-pro",
        name: strings::THEME_MONOKAI_PRO,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#2d2a2e", "#403e41", "#fcfcfa", "#9e9d9e", "#5b595b", "#ffd866", "#534d45", "#2d2a2e",
            "#403e41", "#fffffe", "#b1b0b0", "#85754e", "#66454f",
        ],
        syntax: [
            "#ff82a0", "#a9dc76", "#ac9ef2", "#aaa9aa", "#ffd866", "#ffd866", "#ff82a0", "#fcfcfa",
            "#a9dc76", "#ff82a0", "#fc9867", "#ffd866", "#78dce8", "#78dce8", "#fc9867", "#a9dc76",
            "#fc9867",
        ],
    },
    BuiltinSpec {
        id: "nightfox",
        name: strings::THEME_NIGHTFOX,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#192330", "#212e3f", "#cdcecf", "#7b828a", "#394554", "#7aa3d9", "#29394e", "#192330",
            "#212e3f", "#f1f1f2", "#888e95", "#51709a", "#433548",
        ],
        syntax: [
            "#a584d9", "#81b29a", "#f4a261", "#8a95a3", "#dbc074", "#dbc074", "#d5788f", "#cdcecf",
            "#81b29a", "#d5788f", "#719cd6", "#dbc074", "#63cdcf", "#63cdcf", "#719cd6", "#81b29a",
            "#719cd6",
        ],
    },
    BuiltinSpec {
        id: "nord",
        name: strings::THEME_NORD,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#2e3440", "#3b4252", "#d8dee9", "#9398a5", "#515866", "#a7bed4", "#424c5d", "#2e3440",
            "#3b4252", "#feffff", "#99a0ad", "#637892", "#554857",
        ],
        syntax: [
            "#96b1cb", "#a3be8c", "#c3a5bd", "#a6aebc", "#88c0d0", "#88c0d0", "#96b1cb", "#eceff4",
            "#a3be8c", "#96b1cb", "#ebcb8b", "#88c0d0", "#96b1cb", "#96b1cb", "#ebcb8b", "#a3be8c",
            "#ebcb8b",
        ],
    },
    BuiltinSpec {
        id: "one-dark",
        name: strings::THEME_ONE_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#282c34", "#21252b", "#9da5b4", "#70767f", "#383a3a", "#7093d6", "#252d3b", "#2c2c2c",
            "#3a3f4b", "#babfca", "#838996", "#464b56", "#614751",
        ],
        syntax: [
            "#d193e4", "#98c379", "#d49f6e", "#a6aab1", "#98c379", "#62b0ef", "#d49f6e", "#abb2bf",
            "#98c379", "#d49f6e", "#d193e4", "#d193e4", "#57b7c3", "#57b7c3", "#d193e4", "#d49f6e",
            "#d193e4",
        ],
    },
    BuiltinSpec {
        id: "oxocarbon-dark",
        name: strings::THEME_OXOCARBON_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#161616", "#262626", "#f2f4f8", "#8c8d8f", "#3f3f3f", "#78a9ff", "#2e333c", "#161616",
            "#262626", "#fbfbfd", "#a0a2a4", "#5775a8", "#4e2f3c",
        ],
        syntax: [
            "#be95ff", "#42be65", "#ff7eb6", "#8c8c8c", "#78a9ff", "#78a9ff", "#ee5396", "#f2f4f8",
            "#42be65", "#ee5396", "#33b1ff", "#78a9ff", "#3ddbd9", "#3ddbd9", "#33b1ff", "#42be65",
            "#33b1ff",
        ],
    },
    BuiltinSpec {
        id: "palenight",
        name: strings::THEME_PALENIGHT,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#292d3e", "#32374d", "#a8aece", "#888da2", "#4a4e61", "#89aeff", "#3a425f", "#292d3e",
            "#32374d", "#fefefe", "#7b809c", "#5d75ae", "#5b3d54",
        ],
        syntax: [
            "#c792ea", "#c3e88d", "#f78c6c", "#9b9fb9", "#82aaff", "#82aaff", "#f17e84", "#89ddff",
            "#c3e88d", "#f17e84", "#ffcb6b", "#82aaff", "#89ddff", "#89ddff", "#ffcb6b", "#c3e88d",
            "#ffcb6b",
        ],
    },
    BuiltinSpec {
        id: "rose-pine",
        name: strings::THEME_ROSE_PINE,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#191724", "#1f1d2e", "#e0def4", "#807e91", "#3a3947", "#c4a7e7", "#302b40", "#191724",
            "#1f1d2e", "#ffffff", "#9391a5", "#806f9b", "#482d42",
        ],
        syntax: [
            "#c4a7e7", "#568da3", "#f6c177", "#87839a", "#ebbcba", "#ebbcba", "#eb6f92", "#908caa",
            "#568da3", "#eb6f92", "#f6c177", "#ebbcba", "#9ccfd8", "#9ccfd8", "#f6c177", "#568da3",
            "#f6c177",
        ],
    },
    BuiltinSpec {
        id: "rose-pine-moon",
        name: strings::THEME_ROSE_PINE_MOON,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#232136", "#2a273f", "#e0def4", "#85829a", "#444157", "#c4a7e7", "#393450", "#232136",
            "#2a273f", "#fffeff", "#9795ac", "#806e9d", "#513550",
        ],
        syntax: [
            "#c4a7e7", "#f6c177", "#ea9a97", "#918ea3", "#4f99b7", "#4f99b7", "#eb6f92", "#908daa",
            "#f6c177", "#eb6f92", "#eb6f92", "#4f99b7", "#9ccfd8", "#9ccfd8", "#eb6f92", "#f6c177",
            "#eb6f92",
        ],
    },
    BuiltinSpec {
        id: "solarized-dark",
        name: strings::THEME_SOLARIZED_DARK,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#002b36", "#073642", "#96a5a6", "#6d878c", "#204b55", "#5da9dd", "#0a3e50", "#002b36",
            "#073642", "#dce1e1", "#647e83", "#1a6998", "#3e353d",
        ],
        syntax: [
            "#8fa114", "#39a89f", "#e174a9", "#8b9b9f", "#bb9315", "#bb9315", "#4b9fda", "#93a1a1",
            "#39a89f", "#4b9fda", "#da815b", "#bb9315", "#da815b", "#da815b", "#da815b", "#39a89f",
            "#da815b",
        ],
    },
    BuiltinSpec {
        id: "synthwave-84",
        name: strings::THEME_SYNTHWAVE_84,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#262335", "#34294a", "#ffffff", "#9a94a4", "#4c425f", "#ff7edb", "#483259", "#262335",
            "#34294a", "#ffffff", "#aea9b7", "#aa5a9e", "#5c2e4b",
        ],
        syntax: [
            "#ff7edb", "#72f1b8", "#f97e72", "#8c93c1", "#fede5d", "#fede5d", "#ff7edb", "#36f9f6",
            "#72f1b8", "#ff7edb", "#fede5d", "#fede5d", "#36f9f6", "#36f9f6", "#fede5d", "#72f1b8",
            "#fede5d",
        ],
    },
    BuiltinSpec {
        id: "tokyo-night",
        name: strings::THEME_TOKYO_NIGHT,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#1a1b26", "#24283b", "#c0caf5", "#767d9b", "#3d4151", "#7aa2f7", "#2d344e", "#1a1b26",
            "#24283b", "#f7f8fb", "#8289ab", "#5871ac", "#4e384c",
        ],
        syntax: [
            "#bb9af7", "#9ece6a", "#ff9e64", "#878eac", "#7aa2f7", "#7aa2f7", "#f7768e", "#9aa5ce",
            "#9ece6a", "#f7768e", "#e0af68", "#7aa2f7", "#89ddff", "#89ddff", "#e0af68", "#9ece6a",
            "#e0af68",
        ],
    },
    BuiltinSpec {
        id: "tokyo-night-storm",
        name: strings::THEME_TOKYO_NIGHT_STORM,
        category: ThemeCategory::Dark,
        ornament: None,
        palette: [
            "#24283b", "#1f2335", "#c0caf5", "#727896", "#393d4c", "#7aa2f7", "#283048", "#1a1b26",
            "#1f2335", "#f1f4fd", "#8087a8", "#566fa9", "#4a3447",
        ],
        syntax: [
            "#bb9af7", "#9ece6a", "#ff9e64", "#8289a8", "#7aa2f7", "#7aa2f7", "#f7768e", "#c0caf5",
            "#9ece6a", "#f7768e", "#e0af68", "#7aa2f7", "#7dcfff", "#7dcfff", "#e0af68", "#9ece6a",
            "#e0af68",
        ],
    },
    BuiltinSpec {
        id: "night-orbit",
        name: strings::THEME_NIGHT_ORBIT,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::NightOrbit),
        palette: [
            "#0b1326", "#111e37", "#c4d3eb", "#98add1", "#2a4162", "#70e5ef", "#142441", "#000000",
            "#192e4b", "#c4d3eb", "#c4d3eb", "#294f69", "#324766",
        ],
        syntax: [
            "#70e5ef", "#70e5ef", "#70e5ef", "#98add1", "#70e5ef", "#70e5ef", "#c4d3eb", "#c4d3eb",
            "#70e5ef", "#c4d3eb", "#c4d3eb", "#70e5ef", "#70e5ef", "#70e5ef", "#70e5ef", "#c4d3eb",
            "#c4d3eb",
        ],
    },
    BuiltinSpec {
        id: "grand-theatre",
        name: strings::THEME_GRAND_THEATRE,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::GrandTheatre),
        palette: [
            "#1b1416", "#291b1f", "#e4d2c1", "#c7aa93", "#543739", "#eac585", "#322125", "#000000",
            "#3b2628", "#e4d2c1", "#e4d2c1", "#5a4339", "#57403d",
        ],
        syntax: [
            "#eac585", "#eac585", "#eac585", "#c7aa93", "#eac585", "#eac585", "#e4d2c1", "#e4d2c1",
            "#eac585", "#e4d2c1", "#e4d2c1", "#eac585", "#eac585", "#eac585", "#eac585", "#e4d2c1",
            "#e4d2c1",
        ],
    },
    BuiltinSpec {
        id: "celestial-planet",
        name: strings::THEME_CELESTIAL_PLANET,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::CelestialPlanet),
        palette: [
            "#10151c", "#151d29", "#cbd4e0", "#95a4b8", "#283547", "#e8a862", "#192230", "#000000",
            "#1d2736", "#cbd4e0", "#cbd4e0", "#423e3e", "#354050",
        ],
        syntax: [
            "#e8a862", "#e8a862", "#e8a862", "#95a4b8", "#e8a862", "#e8a862", "#cbd4e0", "#cbd4e0",
            "#e8a862", "#cbd4e0", "#cbd4e0", "#e8a862", "#e8a862", "#e8a862", "#e8a862", "#cbd4e0",
            "#cbd4e0",
        ],
    },
    BuiltinSpec {
        id: "spiral-galaxy",
        name: strings::THEME_SPIRAL_GALAXY,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::SpiralGalaxy),
        palette: [
            "#0b0a17", "#131026", "#d1cfe9", "#9c98c2", "#2c264a", "#c996ff", "#181430", "#000000",
            "#1c1738", "#d1cfe9", "#d1cfe9", "#3b2e5c", "#363154",
        ],
        syntax: [
            "#c996ff", "#c996ff", "#c996ff", "#9c98c2", "#c996ff", "#c996ff", "#d1cfe9", "#d1cfe9",
            "#c996ff", "#d1cfe9", "#d1cfe9", "#c996ff", "#c996ff", "#c996ff", "#c996ff", "#d1cfe9",
            "#d1cfe9",
        ],
    },
    BuiltinSpec {
        id: "akatsuki-night",
        name: strings::THEME_AKATSUKI_NIGHT,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::AkatsukiNight),
        palette: [
            "#15151e", "#201e2b", "#d7d4db", "#b7abba", "#413442", "#ff7d80", "#2a202b", "#000000",
            "#25242d", "#d7d4db", "#d7d4db", "#4c343c", "#423f49",
        ],
        syntax: [
            "#ff7d80", "#ff7d80", "#ff7d80", "#b7abba", "#ff7d80", "#ff7d80", "#d7d4db", "#d7d4db",
            "#ff7d80", "#d7d4db", "#d7d4db", "#ff7d80", "#ff7d80", "#ff7d80", "#ff7d80", "#d7d4db",
            "#d7d4db",
        ],
    },
    BuiltinSpec {
        id: "spiral-night",
        name: strings::THEME_SPIRAL_NIGHT,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::SpiralNight),
        palette: [
            "#111122", "#1b1b36", "#cdcce3", "#a9a7ca", "#393859", "#c1b2ff", "#232441", "#000000",
            "#2b2849", "#cdcce3", "#cdcce3", "#46416a", "#444163",
        ],
        syntax: [
            "#c1b2ff", "#c1b2ff", "#c1b2ff", "#a9a7ca", "#c1b2ff", "#c1b2ff", "#cdcce3", "#cdcce3",
            "#c1b2ff", "#cdcce3", "#cdcce3", "#c1b2ff", "#c1b2ff", "#c1b2ff", "#c1b2ff", "#cdcce3",
            "#cdcce3",
        ],
    },
    BuiltinSpec {
        id: "zodiac-cosmos",
        name: strings::THEME_ZODIAC_COSMOS,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::ZodiacCosmos),
        palette: [
            "#101218", "#161720", "#ddd6c8", "#9e9688", "#2e2c32", "#eab85f", "#1b1c24", "#000000",
            "#1e1f29", "#ddd6c8", "#ddd6c8", "#433b33", "#38373c",
        ],
        syntax: [
            "#eab85f", "#eab85f", "#eab85f", "#9e9688", "#eab85f", "#eab85f", "#ddd6c8", "#ddd6c8",
            "#eab85f", "#ddd6c8", "#ddd6c8", "#eab85f", "#eab85f", "#eab85f", "#eab85f", "#ddd6c8",
            "#ddd6c8",
        ],
    },
    BuiltinSpec {
        id: "akatsuki-moon",
        name: strings::THEME_AKATSUKI_MOON,
        category: ThemeCategory::Dark,
        ornament: Some(ThemeOrnament::AkatsukiMoon),
        palette: [
            "#0d0f16", "#14121e", "#ced5e3", "#8f9bb3", "#2a2436", "#f0525c", "#191524", "#000000",
            "#181a28", "#ced5e3", "#ced5e3", "#3f2431", "#303444",
        ],
        syntax: [
            "#f0525c", "#f0525c", "#f0525c", "#8f9bb3", "#f0525c", "#f0525c", "#ced5e3", "#ced5e3",
            "#f0525c", "#ced5e3", "#ced5e3", "#f0525c", "#f0525c", "#f0525c", "#f0525c", "#ced5e3",
            "#ced5e3",
        ],
    },
];

static PRESETS: LazyLock<[ThemePreset; 50]> =
    LazyLock::new(|| std::array::from_fn(|index| preset(&SPECS[index])));

/// Returns all 50 upstream presets in the documented light-then-dark order.
pub(crate) fn upstream_presets() -> Vec<ThemePreset> {
    PRESETS.to_vec()
}

/// Looks up one upstream preset by its stable ID.
pub(crate) fn upstream_preset(id: &str) -> Option<ThemePreset> {
    SPECS
        .iter()
        .position(|spec| spec.id == id)
        .map(|index| PRESETS[index].clone())
}
