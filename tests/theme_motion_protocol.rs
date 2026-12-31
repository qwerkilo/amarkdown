//! Supplementary pure-logic tests for tickets 08/09 (listed in docs/amarkdown-audit.md): the
//! theme motion policy matrix, large-file boundaries, cached document counts and typing-deadline
//! reset/expiry/protection-off state transitions, the frozen 17-theme featured descriptor list
//! and the 17 self-authored ornament asset sizes/UTF-8/embedded bytes/host decode.

use amarkdown::settings::{
    MOTION_LARGE_FILE_BYTES, MOTION_LARGE_FILE_CHARS, MOTION_TYPING_PAUSE_SECONDS,
    ThemeMotionIntensity, ThemeMotionSettings,
};
use amarkdown::theme::{
    CustomTheme, STUDY_DARK_ID, STUDY_LIGHT_ID, StudyPalette, ThemeCategory, ThemeFeaturedMotion,
    ThemeOrnament, ThemeSyntaxPalette, builtin_preset, builtin_presets, study_kit,
};
use amarkdown::theme_motion::{
    MOTION_FPS, MotionContext, PINE_BRANCH_SVG, ThemeMotionAssets, ThemeMotionPlan,
    ThemeMotionRuntime, TypingPoll, is_large_document, ornament_svg, plan,
};

fn featured() -> Option<ThemeFeaturedMotion> {
    Some(ThemeFeaturedMotion {
        ornament: ThemeOrnament::PineBranch,
    })
}

fn active_context() -> MotionContext {
    MotionContext {
        rendered_surface: true,
        system_reduced_motion: false,
        large_document: false,
        typing_paused: false,
        focused: true,
        visible: true,
    }
}

#[test]
fn large_document_thresholds_match_utf8_bytes_and_unicode_scalars() {
    assert_eq!(MOTION_LARGE_FILE_BYTES, 65_536);
    assert_eq!(MOTION_LARGE_FILE_CHARS, 30_000);
    assert!(!is_large_document(0, 0));
    assert!(!is_large_document(65_535, 29_999));
    assert!(is_large_document(65_536, 1));
    assert!(is_large_document(1, 30_000));
    assert!(is_large_document(65_536, 30_000));

    // UTF-8 bytes count multi-byte scalars by encoded length while chars count scalars.
    let two_byte_under = "é".repeat(29_999);
    assert_eq!(two_byte_under.len(), 59_998);
    assert!(two_byte_under.len() < 65_536);
    assert!(!is_large_document(
        two_byte_under.len(),
        two_byte_under.chars().count()
    ));
    let two_byte_over = "é".repeat(30_000);
    assert_eq!(two_byte_over.len(), 60_000);
    assert!(two_byte_over.len() < 65_536, "byte gate is not triggered");
    assert!(is_large_document(
        two_byte_over.len(),
        two_byte_over.chars().count()
    ));

    let three_byte_under = format!("{}abc", "€".repeat(21_844));
    assert_eq!(three_byte_under.len(), 65_536 - 1);
    assert_eq!(three_byte_under.chars().count(), 21_847);
    assert!(!is_large_document(
        three_byte_under.len(),
        three_byte_under.chars().count()
    ));
    let three_byte_over = format!("{}abcd", "€".repeat(21_844));
    assert_eq!(three_byte_over.len(), 65_536);
    assert!(three_byte_over.chars().count() < 30_000);
    assert!(is_large_document(
        three_byte_over.len(),
        three_byte_over.chars().count()
    ));
}

#[test]
fn runtime_caches_document_counts_and_typing_deadline() {
    let mut runtime = ThemeMotionRuntime::default();
    assert!(runtime.focused());
    assert!(runtime.visible());
    assert!(!runtime.large_document());
    assert!(!runtime.typing_paused());

    runtime.sync_document(&"é".repeat(29_999));
    assert!(!runtime.large_document());
    runtime.sync_document(&"é".repeat(30_000));
    assert!(runtime.large_document());
    let under_bytes = format!("{}abc", "€".repeat(21_844));
    let over_bytes = format!("{}abcd", "€".repeat(21_844));
    assert_eq!(under_bytes.len(), 65_535);
    assert_eq!(over_bytes.len(), 65_536);
    runtime.sync_document(&under_bytes);
    assert!(!runtime.large_document());
    runtime.sync_document(&over_bytes);
    assert!(runtime.large_document());
    runtime.sync_document(&under_bytes);
    assert!(
        !runtime.large_document(),
        "sync_document clears the byte gate when the latest source shrinks"
    );
    runtime.clear_document();
    assert!(!runtime.large_document());

    runtime.set_focused(false);
    runtime.set_visible(false);
    assert!(!runtime.focused());
    assert!(!runtime.visible());

    assert_eq!(
        runtime.note_input(10.0, true),
        Some(10.0 + MOTION_TYPING_PAUSE_SECONDS)
    );
    assert!(runtime.typing_paused());
    assert_eq!(
        runtime.poll_typing_state(11.0, true),
        TypingPoll::Pending(10.0 + MOTION_TYPING_PAUSE_SECONDS)
    );
    assert!(
        runtime.typing_paused(),
        "pending deadline keeps pause active"
    );
    assert_eq!(
        runtime.note_input(11.0, true),
        Some(11.0 + MOTION_TYPING_PAUSE_SECONDS),
        "a new input resets the deadline"
    );
    assert_eq!(
        runtime.poll_typing_state(12.499, true),
        TypingPoll::Pending(11.0 + MOTION_TYPING_PAUSE_SECONDS)
    );
    assert_eq!(
        runtime.poll_typing_state(11.0 + MOTION_TYPING_PAUSE_SECONDS, true),
        TypingPoll::Cleared(true),
        "poll clears the pause once the deadline expires"
    );
    assert!(!runtime.typing_paused());
    assert_eq!(runtime.poll_typing_state(13.0, true), TypingPoll::Idle);

    // Turning the protection off clears a pending pause before the deadline.
    assert_eq!(
        runtime.note_input(20.0, true),
        Some(20.0 + MOTION_TYPING_PAUSE_SECONDS)
    );
    assert!(runtime.typing_paused());
    assert_eq!(
        runtime.poll_typing_state(20.1, false),
        TypingPoll::Cleared(true),
        "protection-off poll clears the pending pause"
    );
    assert!(!runtime.typing_paused());
    assert_eq!(
        runtime.note_input(21.0, false),
        None,
        "disabled protection does not arm the typing pause"
    );
    assert!(!runtime.typing_paused());
    assert_eq!(runtime.poll_typing_state(21.0, true), TypingPoll::Idle);

    // Closing the document clears both cached counts and any pending typing pause.
    assert_eq!(
        runtime.note_input(30.0, true),
        Some(30.0 + MOTION_TYPING_PAUSE_SECONDS)
    );
    runtime.sync_document(&"é".repeat(30_000));
    assert!(runtime.large_document());
    runtime.clear_document();
    assert!(!runtime.large_document());
    assert!(
        !runtime.typing_paused(),
        "clear_document clears typing pause"
    );
}

#[test]
fn motion_plan_covers_intensity_protections_and_surfaces() {
    assert_eq!(
        MOTION_FPS, 30.0,
        "decorative loops share the 30 fps cadence"
    );
    let featured = featured();
    let mut settings = ThemeMotionSettings::default();
    let ctx = active_context();
    assert_eq!(
        plan(featured, &settings, ctx),
        ThemeMotionPlan::Active { full: false }
    );
    assert!(plan(featured, &settings, ctx).mounted());
    assert!(plan(featured, &settings, ctx).active());
    assert!(!plan(featured, &settings, ctx).frozen());
    assert!(!plan(featured, &settings, ctx).full());

    settings.intensity = ThemeMotionIntensity::Full;
    assert_eq!(
        plan(featured, &settings, ctx),
        ThemeMotionPlan::Active { full: true }
    );
    assert!(plan(featured, &settings, ctx).full());

    settings.intensity = ThemeMotionIntensity::Off;
    assert_eq!(plan(featured, &settings, ctx), ThemeMotionPlan::Static);
    assert!(!plan(featured, &settings, ctx).mounted());
    settings.intensity = ThemeMotionIntensity::Gentle;

    // Only featured presets on rendered document surfaces mount motion.
    assert_eq!(plan(None, &settings, ctx), ThemeMotionPlan::Static);
    assert_eq!(
        plan(
            featured,
            &settings,
            MotionContext {
                rendered_surface: false,
                ..ctx
            }
        ),
        ThemeMotionPlan::Static
    );

    // Large-file protection is optional (off by default) and gates independently when enabled.
    let large_ctx = MotionContext {
        large_document: true,
        ..ctx
    };
    assert!(
        !settings.disable_large_files,
        "large-file disable switch defaults off so large documents keep theme motion"
    );
    assert_eq!(
        plan(featured, &settings, large_ctx),
        ThemeMotionPlan::Active { full: false }
    );
    settings.disable_large_files = true;
    assert_eq!(
        plan(featured, &settings, large_ctx),
        ThemeMotionPlan::Static
    );
    settings.disable_large_files = false;

    // Reduced motion defaults to static; disabling the protection allows loops.
    let reduced_ctx = MotionContext {
        system_reduced_motion: true,
        ..ctx
    };
    assert_eq!(
        plan(featured, &settings, reduced_ctx),
        ThemeMotionPlan::Static
    );
    settings.respect_reduced_motion = false;
    assert_eq!(
        plan(featured, &settings, reduced_ctx),
        ThemeMotionPlan::Active { full: false }
    );
    settings.respect_reduced_motion = true;

    // Background focus/visibility freezes mounted loops; disabling the protection runs them.
    for background_ctx in [
        MotionContext {
            focused: false,
            ..ctx
        },
        MotionContext {
            visible: false,
            ..ctx
        },
    ] {
        assert_eq!(
            plan(featured, &settings, background_ctx),
            ThemeMotionPlan::Frozen { full: false }
        );
        settings.pause_in_background = false;
        assert_eq!(
            plan(featured, &settings, background_ctx),
            ThemeMotionPlan::Active { full: false }
        );
        settings.pause_in_background = true;
    }

    // Typing pauses only the motion subtree; disabling the protection runs it.
    let typing_ctx = MotionContext {
        typing_paused: true,
        ..ctx
    };
    assert_eq!(
        plan(featured, &settings, typing_ctx),
        ThemeMotionPlan::Frozen { full: false }
    );
    settings.pause_while_typing = false;
    assert_eq!(
        plan(featured, &settings, typing_ctx),
        ThemeMotionPlan::Active { full: false }
    );
    settings.pause_while_typing = true;

    // Full survives freeze/background states.
    settings.intensity = ThemeMotionIntensity::Full;
    assert_eq!(
        plan(featured, &settings, typing_ctx),
        ThemeMotionPlan::Frozen { full: true }
    );
    assert!(plan(featured, &settings, typing_ctx).full());
    assert!(plan(featured, &settings, typing_ctx).mounted());
    assert!(!plan(featured, &settings, typing_ctx).active());
}

/// Frozen 17-theme featured list in upstream order, with each theme's ornament.
const FEATURED_THEMES: [(&str, ThemeOrnament); 17] = [
    ("pine-ink", ThemeOrnament::PineBranch),
    ("begonia-letter", ThemeOrnament::BegoniaLetter),
    ("airmail", ThemeOrnament::Airmail),
    ("sakura-breeze", ThemeOrnament::SakuraBreeze),
    ("moonlit-sakura", ThemeOrnament::MoonlitSakura),
    ("planetary-atlas", ThemeOrnament::PlanetaryAtlas),
    ("konoha-dawn", ThemeOrnament::KonohaDawn),
    ("konoha-scroll", ThemeOrnament::KonohaScroll),
    ("violet-diary", ThemeOrnament::VioletDiary),
    ("night-orbit", ThemeOrnament::NightOrbit),
    ("grand-theatre", ThemeOrnament::GrandTheatre),
    ("celestial-planet", ThemeOrnament::CelestialPlanet),
    ("spiral-galaxy", ThemeOrnament::SpiralGalaxy),
    ("akatsuki-night", ThemeOrnament::AkatsukiNight),
    ("spiral-night", ThemeOrnament::SpiralNight),
    ("zodiac-cosmos", ThemeOrnament::ZodiacCosmos),
    ("akatsuki-moon", ThemeOrnament::AkatsukiMoon),
];

#[test]
fn only_featured_builtin_presets_carry_motion_and_study_custom_stay_static() {
    let presets = builtin_presets();
    assert_eq!(presets.len(), 52, "Study x2 + 50 upstream presets");
    let mut featured_count = 0usize;
    let mut non_featured_upstream = 0usize;
    for preset in &presets {
        let expected =
            FEATURED_THEMES
                .iter()
                .find(|(id, _)| *id == preset.id)
                .map(|(_, ornament)| ThemeFeaturedMotion {
                    ornament: *ornament,
                });
        assert_eq!(
            preset.featured_motion, expected,
            "{}: featured motion descriptor",
            preset.id
        );
        assert_eq!(preset.has_featured_motion(), expected.is_some());
        if expected.is_some() {
            featured_count += 1;
        } else if preset.id != STUDY_LIGHT_ID && preset.id != STUDY_DARK_ID {
            non_featured_upstream += 1;
        }
    }
    assert_eq!(featured_count, 17, "all 17 featured upstream themes");
    assert_eq!(non_featured_upstream, 33, "33 non-featured upstream themes");
    for (id, ornament) in FEATURED_THEMES {
        let preset = builtin_preset(id).unwrap_or_else(|| panic!("featured preset {id}"));
        assert_eq!(
            preset.featured_motion,
            Some(ThemeFeaturedMotion { ornament }),
            "{id} maps to its ornament"
        );
    }
    let mut ornaments: Vec<ThemeOrnament> = FEATURED_THEMES
        .iter()
        .map(|(_, ornament)| *ornament)
        .collect();
    ornaments.sort_by_key(|ornament| *ornament as u8);
    ornaments.dedup();
    assert_eq!(
        ornaments.len(),
        17,
        "each featured theme has a distinct ornament"
    );
    assert_eq!(ThemeOrnament::ALL.to_vec(), ornaments);

    for id in [
        STUDY_LIGHT_ID,
        STUDY_DARK_ID,
        "ayu-light",
        "dracula",
        "light",
        "tokyo-night",
    ] {
        let preset = builtin_preset(id).unwrap_or_else(|| panic!("preset {id}"));
        assert!(
            !preset.has_featured_motion(),
            "{id} stays static (non-featured or Study)"
        );
        assert_eq!(preset.featured_motion, None);
    }

    let custom = CustomTheme::new(
        "custom:static",
        "静态",
        ThemeCategory::Light,
        StudyPalette::light(),
        ThemeSyntaxPalette::from_kit(&study_kit(false)),
    );
    assert!(!custom.preset().has_featured_motion());
    assert_eq!(custom.preset().featured_motion, None);
}

#[test]
fn self_authored_ornament_assets_are_tiny_embedded_and_distinct() {
    assert_eq!(ThemeOrnament::ALL.len(), 17);
    assert_eq!(ornament_svg(ThemeOrnament::PineBranch), PINE_BRANCH_SVG);
    assert_eq!(PINE_BRANCH_SVG.len(), 1_228);
    let mut seen = std::collections::BTreeSet::new();
    let mut total_bytes = 0usize;
    for ornament in ThemeOrnament::ALL {
        let svg = ornament_svg(ornament);
        assert_eq!(
            ornament as usize,
            ThemeOrnament::ALL
                .iter()
                .position(|candidate| *candidate == ornament)
                .expect("ornament in ALL"),
            "{ornament:?}: discriminant matches asset-table index"
        );
        assert!(
            (512..=2_560).contains(&svg.len()),
            "{ornament:?}: asset is within ~0.5-2.5 KiB, got {} bytes",
            svg.len()
        );
        assert!(svg.starts_with(b"<svg "), "{ornament:?}: SVG root");
        let text = std::str::from_utf8(svg).expect("ornament asset is UTF-8");
        assert!(
            text.contains("viewBox=\"0 0 260 64\""),
            "{ornament:?}: shared ornament viewBox"
        );
        assert!(
            seen.insert(svg.to_vec()),
            "{ornament:?}: asset bytes are distinct"
        );
        total_bytes += svg.len();
    }
    assert_eq!(seen.len(), 17);
    assert!(
        total_bytes <= 17 * 2_560,
        "total ornament bytes stay bounded: {total_bytes}"
    );
    let assets = ThemeMotionAssets::default();
    for ornament in ThemeOrnament::ALL {
        assert!(
            assets.pixels(ornament).is_some(),
            "{ornament:?}: host ornament decode returns pixels"
        );
    }
}
