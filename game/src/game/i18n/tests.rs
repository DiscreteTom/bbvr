use super::*;

#[test]
fn controls_use_three_lines_without_carriage_returns_in_every_language() {
    for language in Language::ALL {
        let controls = Key::Controls.tr(language);
        assert_eq!(controls.lines().count(), 3, "{language:?}");
        assert!(!controls.contains('\r'), "{language:?}");
    }
}

#[test]
fn dynamic_lines_keep_their_existing_formatting() {
    assert_eq!(readout(7, 5).tr(Language::En), "ROUND 7    TIME 0:05");
    assert_eq!(readout(7, 754).tr(Language::Zh), "回合 7    时间 12:34");
    assert_eq!(score_stat(100, 123, true).tr(Language::Zh), "分数 100 +123");
    assert_eq!(score_stat(2400, 0, false).tr(Language::En), "SCORE 2400");
    assert_eq!(smashed_stat(20, 8, true).tr(Language::En), "SMASHED 20 +8");
    assert_eq!(smashed_stat(21, 0, false).tr(Language::Zh), "击碎 21");
}

#[test]
fn every_gallery_item_selects_a_translated_key() {
    for item in GalleryItem::all() {
        for language in Language::ALL {
            for key in [
                gallery_name(item),
                gallery_description(item),
                gallery_locked_description(item),
            ] {
                assert!(
                    !key.tr(language).trim().is_empty(),
                    "{key:?} says nothing in {language:?}"
                );
            }
        }
    }
}

#[test]
fn every_ball_unlock_points_to_the_gallery() {
    for ball in BallType::ALL {
        for locale in Language::ALL {
            let text = ball_unlocked(ball).tr(locale);
            let gallery = match locale {
                Language::En => "GALLERY",
                Language::Zh => "展馆",
                Language::Ru => "ГАЛЕР",
                Language::Es => "GALERÍA",
                Language::Pt => "GALERIA",
                Language::Ja => "ギャラリー",
                Language::Ko => "갤러리",
                Language::De => "GALERIE",
                Language::It => "GALLERIA",
            };
            assert!(text.contains(gallery), "{locale:?}: {text}");
        }
    }
}

#[test]
fn language_and_foveation_names_cover_every_choice() {
    for language in Language::ALL {
        for speaking in Language::ALL {
            assert!(!language_name(language).tr(speaking).is_empty());
        }
    }
    for value in Foveation::ALL {
        assert!(!foveation_name(value).tr(Language::En).is_empty());
    }
}

#[test]
fn every_language_has_playable_core_copy() {
    let keys = [
        Key::Controls,
        Key::ContainerFill,
        Key::MenuHint,
        Key::ArcadeObjective,
        Key::Tutorial,
        Key::StartGame,
        Key::ArcadeMode,
        Key::EndlessMode,
        Key::Gallery,
        Key::Help,
        Key::Credits,
        Key::Leaderboard,
        Key::Settings,
        Key::PlayAgain,
    ];
    for language in Language::ALL {
        for key in keys {
            let text = key.tr(language);
            assert!(
                !text.trim().is_empty(),
                "{key:?} says nothing in {language:?}"
            );
        }
        let readout = readout(12, 754).tr(language);
        assert!(
            !readout.contains('{') && !readout.contains('}'),
            "{language:?} left a placeholder in {readout}"
        );
    }
}

#[test]
fn the_menu_hint_names_the_trigger_action() {
    assert_eq!(
        Key::MenuHint.tr(Language::En),
        "- PRESS THE TRIGGER TO FIRE -"
    );
    assert_eq!(Key::MenuHint.tr(Language::Zh), "- 按下扳机键开火 -");
}

#[test]
fn the_container_terminology_matches_the_design() {
    let static_keys = [
        Key::Controls,
        Key::ContainerFill,
        Key::ArcadeObjective,
        Key::TutorialBounce,
        Key::HelpBody,
    ];
    for key in static_keys {
        let en = key.tr(Language::En);
        let zh = key.tr(Language::Zh);
        assert!(!en.to_ascii_lowercase().contains("room"), "{key:?}: {en}");
        assert!(!zh.contains('房'), "{key:?}: {zh}");
    }
}

#[test]
fn the_draclyn_ball_keeps_its_exact_hidden_description() {
    assert_eq!(
        gallery_description(GalleryItem::Ball(BallType::Draclyn)).tr(Language::Zh),
        "【据说里面封印了一只狸猫】"
    );
}
