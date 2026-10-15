//! Every word the game says, in every language it says it in.
//!
//! The engine's i18n is compile-time: the keys and the locales are enums, and
//! [`I18nKey::tr`] is one exhaustive match over `(key, locale)`. Adding a
//! language, or a key, stops the build until every cell of that table is filled,
//! so there is no runtime table to be missing an entry — the compiler is the
//! translation check.
//!
//! Two ways in, as the engine lays them out:
//!
//! - a label that never changes wears its key as a [`Translated`] component, and
//!   the engine's i18n system keeps its text in step with the locale, including
//!   for trees spawned after startup;
//! - a line with numbers in it is built by the system that owns it, from
//!   [`I18n::tr`], because auto-applying a key with placeholders would write the
//!   template itself.
//!
//! The locale — [`Language`] — is the game's own type, saved with the profile,
//! so a player picks their language once.

use std::borrow::Cow;

use draclyn::ecs::prelude::World;
use draclyn::{I18n, I18nKey};

use crate::sim::options::{
    AimBrightness, AimLine, AimWidth, Haptics, Language, LaserSweep, RoomLight,
};

/// The language the interface is speaking: the resource the engine keeps, or the
/// default until one is set.
pub fn language_of(world: &World) -> Language {
    world
        .get_resource::<I18n<Language>>()
        .map(|i18n| i18n.locale())
        .unwrap_or_default()
}

/// A key's text in the world's current language.
///
/// Labels that wear a [`Translated`](draclyn::Translated) key are spawned with
/// this, so a panel is right the frame it appears rather than the frame after;
/// the engine then keeps it right from there.
pub fn tr(world: &World, key: Key) -> String {
    key.tr(language_of(world)).into_owned()
}

/// Every word the game says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    /// The three controls, under the run's numbers on the readout.
    Controls,
    /// The run's numbers themselves: the round, the score, and how long the run
    /// has been going.
    Readout {
        round: u32,
        score: u64,
        secs: u32,
    },
    /// The warning a refused trigger wears on the readout — why the shot did
    /// not happen — one key per way the room refuses a shot.
    RefusedOutside,
    RefusedInside,

    /// The main menu, and every word it says.
    Tagline,
    StartGame,
    Continue,
    Credits,
    CreditsBody,
    Quit,
    /// The way out of the settings and the credits.
    Back,
    /// The way back to the main menu from the end-of-run summary.
    BackToMenu,

    /// The leaderboard: the panel the main menu opens, and the list the
    /// end-of-run summary shows beside the run's own numbers.
    Leaderboard,
    LeaderboardNote,
    LeaderboardEmpty,
    LeaderboardRow {
        rank: u32,
        score: u64,
    },

    /// The settings panel, and every row in it.
    Settings,
    SettingsNote,
    AimLineRow,
    LineWidthRow,
    LineBrightnessRow,
    LaserSweepRow,
    RoomLightRow,
    HapticsRow,
    LanguageRow,
    AimLine(AimLine),
    AimWidth(AimWidth),
    AimBrightness(AimBrightness),
    LaserSweep(LaserSweep),
    RoomLight(RoomLight),
    Haptics(Haptics),
    /// A language's own name for itself, which is what a language picker shows:
    /// a player looking for their language looks for these words, whichever
    /// language the game is currently speaking.
    Language(Language),

    RoundsAndBest {
        rounds: u32,
        best: u32,
    },
    Score {
        score: u64,
    },
    BestScore {
        score: u64,
        damage: u32,
    },
    PlayAgain,
}

/// Seconds as a clock face, `m:ss` — what the run's own timer wears. Minutes
/// are not capped, so a long run reads `123:45` rather than wrapping.
fn clock(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

impl I18nKey<Language> for Key {
    fn tr(self, locale: Language) -> Cow<'static, str> {
        use Language::{En, Zh};

        match self {
            Key::Controls => match locale {
                En => Cow::Borrowed(
                    "TRIGGER/A FIRES   SQUEEZE GRABS   X SWAPS HANDS   Y RESETS\n\
                     EITHER STICK TURNS   SQUEEZE MOVES   B SWAPS AR / VR",
                ),
                Zh => Cow::Borrowed(
                    "扳机/A 开火   抓握抓取方块   X 切换左右手   Y 复位方块房间\n\
                     任意摇杆旋转   抓握平移   B 切换 AR / VR",
                ),
            },
            Key::Readout { round, score, secs } => match locale {
                En => Cow::Owned(format!(
                    "ROUND {round}    SCORE {score}    TIME {}",
                    clock(secs)
                )),
                Zh => Cow::Owned(format!(
                    "回合 {round}    得分 {score}    时间 {}",
                    clock(secs)
                )),
            },
            Key::RefusedOutside => match locale {
                En => Cow::Borrowed("SHOT REFUSED — AIM INTO THE ROOM"),
                Zh => Cow::Borrowed("无法射击 — 请瞄准房间"),
            },
            Key::RefusedInside => match locale {
                En => Cow::Borrowed("SHOT REFUSED — GUN IS INSIDE THE ROOM"),
                Zh => Cow::Borrowed("无法射击 — 枪口在房间内"),
            },

            Key::Tagline => match locale {
                En => Cow::Borrowed("HOLD THE CUBE, TURN IT, SHOOT INTO IT"),
                Zh => Cow::Borrowed("握住方块，转动它，向里面开火"),
            },
            Key::StartGame => match locale {
                En => Cow::Borrowed("START NEW GAME"),
                Zh => Cow::Borrowed("开始新游戏"),
            },
            Key::Continue => match locale {
                En => Cow::Borrowed("CONTINUE"),
                Zh => Cow::Borrowed("继续"),
            },
            Key::Credits => match locale {
                En => Cow::Borrowed("CREDITS"),
                Zh => Cow::Borrowed("制作人员"),
            },
            Key::CreditsBody => match locale {
                En => Cow::Borrowed(
                    "BBVR\nA VR BRICK GAME\n\n\
                     DESIGN, CODE AND SOUND\nDISCRETETOM\n\n\
                     BGM SHANGHAI NIGHTS\nGENERATED WITH MINIMAX MUSIC-3.0 (AI)\n\n\
                     BUILT ON THE DRACLYN ENGINE",
                ),
                Zh => Cow::Borrowed(
                    "BBVR\n一款 VR 打砖游戏\n\n\
                     设计、程序与音效\nDISCRETETOM\n\n\
                     背景音乐 SHANGHAI NIGHTS\n由 MINIMAX MUSIC-3.0 生成（AI）\n\n\
                     基于 DRACLYN 引擎构建",
                ),
            },
            Key::Quit => match locale {
                En => Cow::Borrowed("QUIT"),
                Zh => Cow::Borrowed("退出"),
            },
            Key::Back => match locale {
                En => Cow::Borrowed("BACK"),
                Zh => Cow::Borrowed("返回"),
            },
            Key::BackToMenu => match locale {
                En => Cow::Borrowed("MAIN MENU"),
                Zh => Cow::Borrowed("主菜单"),
            },

            Key::Leaderboard => match locale {
                En => Cow::Borrowed("LEADERBOARD"),
                Zh => Cow::Borrowed("排行榜"),
            },
            Key::LeaderboardNote => match locale {
                En => Cow::Borrowed("YOUR BEST RUNS ON THIS MACHINE"),
                Zh => Cow::Borrowed("本机历史上的最佳成绩"),
            },
            Key::LeaderboardEmpty => match locale {
                En => Cow::Borrowed("NO RUNS FINISHED YET"),
                Zh => Cow::Borrowed("还没有完成的成绩"),
            },
            Key::LeaderboardRow { rank, score } => match locale {
                En => Cow::Owned(format!("{rank}.    SCORE {score}")),
                Zh => Cow::Owned(format!("{rank}.    得分 {score}")),
            },

            Key::Settings => match locale {
                En => Cow::Borrowed("SETTINGS"),
                Zh => Cow::Borrowed("设置"),
            },
            Key::SettingsNote => match locale {
                En => Cow::Borrowed("NOTHING HERE CHANGES THE RULES"),
                Zh => Cow::Borrowed("这里的一切都不改变规则"),
            },
            Key::AimLineRow => match locale {
                En => Cow::Borrowed("AIM LINE"),
                Zh => Cow::Borrowed("瞄准线"),
            },
            Key::LineWidthRow => match locale {
                En => Cow::Borrowed("LINE WIDTH"),
                Zh => Cow::Borrowed("线宽"),
            },
            Key::LineBrightnessRow => match locale {
                En => Cow::Borrowed("LINE BRIGHTNESS"),
                Zh => Cow::Borrowed("线亮度"),
            },
            Key::LaserSweepRow => match locale {
                En => Cow::Borrowed("LASER SWEEP"),
                Zh => Cow::Borrowed("激光扫描"),
            },
            Key::RoomLightRow => match locale {
                En => Cow::Borrowed("ROOM LIGHT"),
                Zh => Cow::Borrowed("房间灯光"),
            },
            Key::HapticsRow => match locale {
                En => Cow::Borrowed("VIBRATION"),
                Zh => Cow::Borrowed("手柄震动"),
            },
            Key::LanguageRow => match locale {
                En => Cow::Borrowed("LANGUAGE"),
                Zh => Cow::Borrowed("语言"),
            },
            Key::AimLine(value) => match (value, locale) {
                (AimLine::Reflected, En) => Cow::Borrowed("REFLECTED"),
                (AimLine::Reflected, Zh) => Cow::Borrowed("反射"),
                (AimLine::Short, En) => Cow::Borrowed("SHORT RAY"),
                (AimLine::Short, Zh) => Cow::Borrowed("短射线"),
            },
            Key::AimWidth(value) => match (value, locale) {
                (AimWidth::Thin, En) => Cow::Borrowed("THIN"),
                (AimWidth::Thin, Zh) => Cow::Borrowed("细"),
                (AimWidth::Standard, En) => Cow::Borrowed("STANDARD"),
                (AimWidth::Standard, Zh) => Cow::Borrowed("标准"),
                (AimWidth::Thick, En) => Cow::Borrowed("THICK"),
                (AimWidth::Thick, Zh) => Cow::Borrowed("粗"),
            },
            Key::AimBrightness(value) => match (value, locale) {
                (AimBrightness::Dim, En) => Cow::Borrowed("DIM"),
                (AimBrightness::Dim, Zh) => Cow::Borrowed("暗"),
                (AimBrightness::Standard, En) => Cow::Borrowed("STANDARD"),
                (AimBrightness::Standard, Zh) => Cow::Borrowed("标准"),
                (AimBrightness::Bright, En) => Cow::Borrowed("BRIGHT"),
                (AimBrightness::Bright, Zh) => Cow::Borrowed("亮"),
            },
            Key::LaserSweep(value) => match (value, locale) {
                (LaserSweep::Standard, En) => Cow::Borrowed("STANDARD"),
                (LaserSweep::Standard, Zh) => Cow::Borrowed("标准"),
                (LaserSweep::Quick, En) => Cow::Borrowed("QUICK"),
                (LaserSweep::Quick, Zh) => Cow::Borrowed("快"),
            },
            Key::RoomLight(value) => match (value, locale) {
                (RoomLight::Full, En) => Cow::Borrowed("FULL"),
                (RoomLight::Full, Zh) => Cow::Borrowed("全亮"),
                (RoomLight::Calm, En) => Cow::Borrowed("CALM"),
                (RoomLight::Calm, Zh) => Cow::Borrowed("平静"),
            },
            Key::Haptics(value) => match (value, locale) {
                (Haptics::On, En) => Cow::Borrowed("ON"),
                (Haptics::On, Zh) => Cow::Borrowed("开"),
                (Haptics::Off, En) => Cow::Borrowed("OFF"),
                (Haptics::Off, Zh) => Cow::Borrowed("关"),
            },
            Key::Language(value) => match value {
                Language::En => Cow::Borrowed("ENGLISH"),
                Language::Zh => Cow::Borrowed("中文"),
            },

            Key::RoundsAndBest { rounds, best } => match locale {
                En => Cow::Owned(format!("{rounds} ROUNDS      BEST ROUND {best} DAMAGE")),
                Zh => Cow::Owned(format!("{rounds} 个回合      最佳回合 {best} 伤害")),
            },
            Key::Score { score } => match locale {
                En => Cow::Owned(format!("SCORE {score}")),
                Zh => Cow::Owned(format!("得分 {score}")),
            },
            Key::BestScore { score, damage } => match locale {
                En => Cow::Owned(format!(
                    "BEST SCORE {score}      BEST ROUND {damage} DAMAGE"
                )),
                Zh => Cow::Owned(format!("最高分 {score}      最佳回合 {damage} 伤害")),
            },
            Key::PlayAgain => match locale {
                En => Cow::Borrowed("PLAY AGAIN"),
                Zh => Cow::Borrowed("再来一局"),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key, so the table can be walked: a key added without a line here
    /// fails to compile in its `tr` match long before it fails in this list.
    const ALL: [Key; 45] = [
        Key::Controls,
        Key::Readout {
            round: 3,
            score: 1200,
            secs: 83,
        },
        Key::RefusedOutside,
        Key::RefusedInside,
        Key::Tagline,
        Key::StartGame,
        Key::Continue,
        Key::Credits,
        Key::CreditsBody,
        Key::Quit,
        Key::Back,
        Key::BackToMenu,
        Key::Leaderboard,
        Key::LeaderboardNote,
        Key::LeaderboardEmpty,
        Key::LeaderboardRow {
            rank: 1,
            score: 2400,
        },
        Key::Settings,
        Key::SettingsNote,
        Key::AimLineRow,
        Key::LineWidthRow,
        Key::LineBrightnessRow,
        Key::LaserSweepRow,
        Key::RoomLightRow,
        Key::HapticsRow,
        Key::LanguageRow,
        Key::AimLine(AimLine::Reflected),
        Key::AimLine(AimLine::Short),
        Key::AimWidth(AimWidth::Thin),
        Key::AimWidth(AimWidth::Standard),
        Key::AimWidth(AimWidth::Thick),
        Key::AimBrightness(AimBrightness::Dim),
        Key::AimBrightness(AimBrightness::Standard),
        Key::AimBrightness(AimBrightness::Bright),
        Key::LaserSweep(LaserSweep::Standard),
        Key::LaserSweep(LaserSweep::Quick),
        Key::RoomLight(RoomLight::Full),
        Key::RoomLight(RoomLight::Calm),
        Key::Haptics(Haptics::On),
        Key::Haptics(Haptics::Off),
        Key::Language(Language::En),
        Key::Language(Language::Zh),
        Key::RoundsAndBest {
            rounds: 12,
            best: 31,
        },
        Key::Score { score: 2400 },
        Key::BestScore {
            score: 40000,
            damage: 12,
        },
        Key::PlayAgain,
    ];

    #[test]
    fn every_key_says_something_in_every_language() {
        for key in ALL {
            for language in Language::ALL {
                let text = key.tr(language);
                assert!(
                    !text.trim().is_empty(),
                    "{key:?} says nothing in {language:?}"
                );
            }
        }
    }

    /// The two tables are different where they should be: a key that reads the
    /// same in both languages is a key somebody forgot to translate.
    #[test]
    fn the_languages_are_actually_two_languages() {
        for key in ALL {
            if matches!(key, Key::Language(_)) {
                continue;
            }
            assert_ne!(
                key.tr(Language::En),
                key.tr(Language::Zh),
                "{key:?} was left in one language"
            );
        }
        assert_eq!(Key::Language(Language::En).tr(Language::Zh), "ENGLISH");
        assert_eq!(Key::Language(Language::Zh).tr(Language::En), "中文");
    }

    #[test]
    fn numbers_are_formatted_into_the_line() {
        assert_eq!(
            Key::Readout {
                round: 7,
                score: 2400,
                secs: 5
            }
            .tr(Language::En),
            "ROUND 7    SCORE 2400    TIME 0:05"
        );
        assert_eq!(
            Key::Readout {
                round: 7,
                score: 2400,
                secs: 754
            }
            .tr(Language::Zh),
            "回合 7    得分 2400    时间 12:34"
        );
        assert_eq!(
            Key::RoundsAndBest {
                rounds: 12,
                best: 31
            }
            .tr(Language::Zh),
            "12 个回合      最佳回合 31 伤害"
        );
        assert_eq!(
            Key::BestScore {
                score: 40000,
                damage: 12
            }
            .tr(Language::En),
            "BEST SCORE 40000      BEST ROUND 12 DAMAGE"
        );
        assert_eq!(
            Key::LeaderboardRow {
                rank: 2,
                score: 3300
            }
            .tr(Language::En),
            "2.    SCORE 3300"
        );
        assert_eq!(
            Key::LeaderboardRow {
                rank: 2,
                score: 3300
            }
            .tr(Language::Zh),
            "2.    得分 3300"
        );
    }
}
