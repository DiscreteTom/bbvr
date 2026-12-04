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

use crate::sim::options::{Foveation, Language};
use crate::sim::GalleryItem;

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
    /// The controls under the run's information on the second container panel.
    Controls,
    /// The label beside the container's fill bar.
    ContainerFill,
    /// The round and run timer on the information panel.
    Readout {
        round: u32,
        secs: u32,
    },
    /// The score on the first container panel. During a round it is the standing
    /// total followed by the round's gain in `N +M` form; between rounds it is
    /// the run's total.
    ScoreStat {
        standing: u64,
        gain: u64,
        round: bool,
    },
    /// The smashed-block count on the first container panel, shown as the round's
    /// standing and gain in `N +M` form while it is being played, and as the
    /// run's total between rounds.
    SmashedStat {
        standing: u64,
        gain: u64,
        round: bool,
    },
    /// The one-line instruction under the BBVR title blocks.
    MenuHint,
    /// The loss condition shown before a new arcade run.
    ArcadeObjective,
    /// The first entry on the title screen and its staged instructions.
    Tutorial,
    TutorialFire,
    TutorialPickup,
    TutorialBounce,
    TutorialLaser,
    TutorialScrambler,
    TutorialRetry,
    TutorialComplete,
    /// A ball unlocked by finishing a milestone.
    BallUnlocked(GalleryItem),
    /// The warning a refused trigger wears on the gun's readout — why the shot
    /// did not happen — one key per way the container refuses a shot.
    RefusedOutside,
    RefusedInside,

    /// The main menu, and every word it says.
    ArcadeMode,
    EndlessMode,
    Gallery,
    GalleryBalls,
    GalleryGuns,
    GalleryDevices,
    GalleryLocked,
    GallerySelected,
    GalleryEquipped,
    GalleryEnabled,
    GalleryDisabled,
    GalleryBallStats {
        diameter_mm: u32,
        speed_x10: u32,
        weight_x10: u32,
    },
    GalleryName(GalleryItem),
    GalleryDescription(GalleryItem),
    GalleryLockedDescription(GalleryItem),
    GalleryUnlockAfterFinishes {
        finishes: u32,
    },
    GalleryUnlockTutorial,
    GalleryUnlockArcadeSummary,
    GalleryUnlockAfterEndlessRounds {
        rounds: u32,
    },
    GalleryUnlockTitle,
    GalleryFuture,
    GalleryUnknown,
    StartGame,
    Continue,
    Help,
    HelpBody,
    Credits,
    CreditsBody,
    CreditsEngineLine,
    Quit,
    /// The way out of the settings, the help and the credits.
    Back,
    /// The way back to the main menu: out of the end-of-run summary, and out of
    /// the pause menu.
    BackToMenu,
    /// The pause menu's own word, in place of the run it has stopped.
    Paused,

    /// The leaderboard: the panel the main menu opens, and the list the
    /// end-of-run summary shows beside the run's own numbers.
    Leaderboard,
    LeaderboardNote,
    LeaderboardEmpty,
    LeaderboardRow {
        rank: u32,
        score: u64,
    },
    LeaderboardNoteSteam,
    LeaderboardLocalHeading,
    LeaderboardSteamHeading,
    LeaderboardSteamEmpty,
    LeaderboardSteamLoading,
    LeaderboardSteamUnavailable,

    /// The settings panel, and every row in it.
    Settings,
    HapticsRow,
    MusicRow,
    EffectsRow,
    LanguageRow,
    RenderScaleRow,
    FoveationRow,
    ClearSave,
    ConfirmClearSave,
    ResetSettings,
    ConfirmResetSettings,
    SaveCleared,
    SettingsReset,
    /// A language's own name for itself, which is what a language picker shows:
    /// a player looking for their language looks for these words, whichever
    /// language the game is currently speaking.
    Language(Language),
    Foveation(Foveation),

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
                    "TRIGGER FIRES\n\
                     A/B/X/Y TOGGLES PASSTHROUGH / HOLD TO RECALL\n\
                     STICK TURNS THE CONTAINER / SQUEEZE MOVES IT",
                ),
                Zh => Cow::Borrowed(
                    "扳机键开火\n\
                     A/B/X/Y切换透视 / 长按召回小球\n\
                     摇杆旋转容器 / 抓握移动容器",
                ),
            },
            Key::ContainerFill => match locale {
                En => Cow::Borrowed("CONTAINER FILLED"),
                Zh => Cow::Borrowed("容器填充"),
            },
            Key::Readout { round, secs } => match locale {
                En => Cow::Owned(format!("ROUND {round}    TIME {}", clock(secs))),
                Zh => Cow::Owned(format!("回合 {round}    时间 {}", clock(secs))),
            },
            Key::ScoreStat {
                standing,
                gain,
                round,
            } => {
                let value = if round {
                    format!("{standing} +{gain}")
                } else {
                    standing.to_string()
                };
                match locale {
                    En => Cow::Owned(format!("SCORE {value}")),
                    Zh => Cow::Owned(format!("分数 {value}")),
                }
            }
            Key::SmashedStat {
                standing,
                gain,
                round,
            } => {
                let value = if round {
                    format!("{standing} +{gain}")
                } else {
                    standing.to_string()
                };
                match locale {
                    En => Cow::Owned(format!("SMASHED {value}")),
                    Zh => Cow::Owned(format!("击碎 {value}")),
                }
            }
            Key::MenuHint => match locale {
                En => Cow::Borrowed("- PRESS THE TRIGGER TO FIRE -"),
                Zh => Cow::Borrowed("- 按下扳机键开火 -"),
            },
            Key::ArcadeObjective => match locale {
                En => Cow::Borrowed("DON'T LET THE BLOCKS FILL THE CONTAINER!"),
                Zh => Cow::Borrowed("不要让方块填满容器！"),
            },
            Key::Tutorial => match locale {
                En => Cow::Borrowed("TUTORIAL"),
                Zh => Cow::Borrowed("新手教程"),
            },
            Key::TutorialFire => match locale {
                En => Cow::Borrowed("PULL THE TRIGGER TO SHATTER THE BLOCK"),
                Zh => Cow::Borrowed("使用扳机键开火击碎方块"),
            },
            Key::TutorialPickup => match locale {
                En => Cow::Borrowed("SHOOT THE +1 TO EARN AN EXTRA BALL"),
                Zh => Cow::Borrowed("射击+1以获得额外小球"),
            },
            Key::TutorialBounce => match locale {
                En => Cow::Borrowed("TURN THE CONTAINER WITH THE STICK"),
                Zh => Cow::Borrowed("使用摇杆旋转容器"),
            },
            Key::TutorialLaser => match locale {
                En => Cow::Borrowed("THE PURPLE LASER STRIKES EVERY BLOCK IN ITS PATH"),
                Zh => Cow::Borrowed("紫色激光会攻击光路上的所有方块"),
            },
            Key::TutorialScrambler => match locale {
                En => Cow::Borrowed("THE SCRAMBLER SCATTERS THE BALLS"),
                Zh => Cow::Borrowed("散射器会使小球分散"),
            },
            Key::TutorialRetry => match locale {
                En => Cow::Borrowed("CLEAR ALL TARGETS IN ONE SHOT TO CONTINUE"),
                Zh => Cow::Borrowed("本步骤需要一次射击打碎所有方块"),
            },
            Key::TutorialComplete => match locale {
                En => Cow::Borrowed(
                    "TUTORIAL COMPLETE\nNEW BALL UNLOCKED: PEBBLE\n\
                     SWITCH BALLS IN THE GALLERY",
                ),
                Zh => Cow::Borrowed("已完成所有教程\n解锁新球：细石球\n可在展馆中切换小球"),
            },
            Key::BallUnlocked(item) => {
                let name = Key::GalleryName(item).tr(locale);
                match locale {
                    En => Cow::Owned(format!(
                        "BALL UNLOCKED\n{name}\nSWITCH BALLS IN THE GALLERY"
                    )),
                    Zh => Cow::Owned(format!("新球已解锁\n{name}\n可在展馆中切换小球")),
                }
            }
            Key::RefusedOutside => match locale {
                En => Cow::Borrowed("SHOT REFUSED — AIM INTO THE CONTAINER"),
                Zh => Cow::Borrowed("无法射击 — 请瞄准容器"),
            },
            Key::RefusedInside => match locale {
                En => Cow::Borrowed("SHOT REFUSED — GUN IS INSIDE THE CONTAINER"),
                Zh => Cow::Borrowed("无法射击 — 枪口在容器内"),
            },

            Key::StartGame => match locale {
                En => Cow::Borrowed("START NEW GAME"),
                Zh => Cow::Borrowed("开始新游戏"),
            },
            Key::ArcadeMode => match locale {
                En => Cow::Borrowed("ARCADE MODE"),
                Zh => Cow::Borrowed("街机模式"),
            },
            Key::EndlessMode => match locale {
                En => Cow::Borrowed("ENDLESS MODE"),
                Zh => Cow::Borrowed("无尽模式"),
            },
            Key::Gallery => match locale {
                En => Cow::Borrowed("GALLERY"),
                Zh => Cow::Borrowed("展馆"),
            },
            Key::GalleryBalls => match locale {
                En => Cow::Borrowed("BALLS"),
                Zh => Cow::Borrowed("小球"),
            },
            Key::GalleryGuns => match locale {
                En => Cow::Borrowed("GUNS"),
                Zh => Cow::Borrowed("枪械"),
            },
            Key::GalleryDevices => match locale {
                En => Cow::Borrowed("DEVICES"),
                Zh => Cow::Borrowed("装置"),
            },
            Key::GalleryLocked => match locale {
                En => Cow::Borrowed("LOCKED"),
                Zh => Cow::Borrowed("未解锁"),
            },
            Key::GallerySelected => match locale {
                En => Cow::Borrowed("SELECTED"),
                Zh => Cow::Borrowed("已选择"),
            },
            Key::GalleryEquipped => match locale {
                En => Cow::Borrowed("EQUIPPED"),
                Zh => Cow::Borrowed("已装备"),
            },
            Key::GalleryEnabled => match locale {
                En => Cow::Borrowed("ENABLED"),
                Zh => Cow::Borrowed("已启用"),
            },
            Key::GalleryDisabled => match locale {
                En => Cow::Borrowed("DISABLED"),
                Zh => Cow::Borrowed("已禁用"),
            },
            Key::GalleryBallStats {
                diameter_mm,
                speed_x10,
                weight_x10,
            } => match locale {
                En => Cow::Owned(format!(
                    "DIAMETER {} MM    SPEED {}.{} M/S    WEIGHT {}.{}",
                    diameter_mm,
                    speed_x10 / 10,
                    speed_x10 % 10,
                    weight_x10 / 10,
                    weight_x10 % 10
                )),
                Zh => Cow::Owned(format!(
                    "直径 {} 毫米    速度 {}.{} 米/秒    重量 {}.{}",
                    diameter_mm,
                    speed_x10 / 10,
                    speed_x10 % 10,
                    weight_x10 / 10,
                    weight_x10 % 10
                )),
            },
            Key::GalleryName(item) => match (locale, item) {
                (En, GalleryItem::Ball(crate::sim::BallType::Standard)) => {
                    Cow::Borrowed("WHITE BALL")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Standard)) => {
                    Cow::Borrowed("白色小球")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Pebble)) => Cow::Borrowed("PEBBLE"),
                (Zh, GalleryItem::Ball(crate::sim::BallType::Pebble)) => Cow::Borrowed("细石球"),
                (En, GalleryItem::Ball(crate::sim::BallType::Drift)) => Cow::Borrowed("DRIFT"),
                (Zh, GalleryItem::Ball(crate::sim::BallType::Drift)) => Cow::Borrowed("漂流球"),
                (En, GalleryItem::Ball(crate::sim::BallType::Dart)) => Cow::Borrowed("DART"),
                (Zh, GalleryItem::Ball(crate::sim::BallType::Dart)) => Cow::Borrowed("飞镖球"),
                (En, GalleryItem::Ball(crate::sim::BallType::Bb)) => Cow::Borrowed("BB BALL"),
                (Zh, GalleryItem::Ball(crate::sim::BallType::Bb)) => Cow::Borrowed("BB 球"),
                (En, GalleryItem::Ball(crate::sim::BallType::Draclyn)) => {
                    Cow::Borrowed("DRACLYN BALL")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Draclyn)) => {
                    Cow::Borrowed("DRACLYN 球")
                }
                (En, GalleryItem::Gun(crate::sim::GunType::Standard)) => {
                    Cow::Borrowed("STANDARD GUN")
                }
                (Zh, GalleryItem::Gun(crate::sim::GunType::Standard)) => Cow::Borrowed("标准枪"),
                (En, GalleryItem::Gun(crate::sim::GunType::Draclyn)) => {
                    Cow::Borrowed("DRACLYN GUN")
                }
                (Zh, GalleryItem::Gun(crate::sim::GunType::Draclyn)) => Cow::Borrowed("DRACLYN 枪"),
                (En, GalleryItem::Device(crate::sim::DeviceKind::Pickup)) => {
                    Cow::Borrowed("+1 BALL")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Pickup)) => {
                    Cow::Borrowed("+1 球装置")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Laser)) => Cow::Borrowed("LASER"),
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Laser)) => Cow::Borrowed("激光"),
                (En, GalleryItem::Device(crate::sim::DeviceKind::Scrambler)) => {
                    Cow::Borrowed("SCRAMBLER")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Scrambler)) => {
                    Cow::Borrowed("散射器")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Golden)) => {
                    Cow::Borrowed("GOLDEN MYSTERY BALL")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Golden)) => {
                    Cow::Borrowed("金色神秘球")
                }
            },
            Key::GalleryDescription(item) => match (locale, item) {
                (En, GalleryItem::Ball(crate::sim::BallType::Standard)) => {
                    Cow::Borrowed("THE DEFAULT WHITE BALL. BALANCED SIZE AND SPEED.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Standard)) => {
                    Cow::Borrowed("默认白色小球，尺寸和速度均衡。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Pebble)) => {
                    Cow::Borrowed("TINY AND QUICK. THREADS NARROW GAPS.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Pebble)) => {
                    Cow::Borrowed("小巧快速，可以穿过狭窄缝隙。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Drift)) => {
                    Cow::Borrowed("LARGER AND SLOW. EASY TO READ IN FLIGHT.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Drift)) => {
                    Cow::Borrowed("更大更慢，飞行轨迹容易观察。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Dart)) => {
                    Cow::Borrowed("SMALL AND FAST. QUICK ROUNDS, SHARP LINES.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Dart)) => {
                    Cow::Borrowed("小而快，回合更短，弹道更锐利。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Bb)) => Cow::Borrowed(
                    "A WIDE BRICK BLUE BALL. VERY HEAVY, AND IT NEEDS TWO-CELL OPENINGS.",
                ),
                (Zh, GalleryItem::Ball(crate::sim::BallType::Bb)) => {
                    Cow::Borrowed("宽大的砖蓝色小球，非常沉重，需要至少两格宽的通道。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Draclyn)) => {
                    Cow::Borrowed("LEGEND SAYS A TANUKI IS SEALED INSIDE.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Draclyn)) => {
                    Cow::Borrowed("【据说里面封印了一只狸猫】")
                }
                (En, GalleryItem::Gun(crate::sim::GunType::Standard)) => {
                    Cow::Borrowed("THE ORIGINAL COMPACT HAND CANNON.")
                }
                (Zh, GalleryItem::Gun(crate::sim::GunType::Standard)) => {
                    Cow::Borrowed("最初陪伴玩家的紧凑手持炮。")
                }
                (En, GalleryItem::Gun(crate::sim::GunType::Draclyn)) => {
                    Cow::Borrowed("A LONG BLACK GUN WITH CYAN RAILS.")
                }
                (Zh, GalleryItem::Gun(crate::sim::GunType::Draclyn)) => {
                    Cow::Borrowed("带青色导轨的黑色长枪。")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Pickup)) => {
                    Cow::Borrowed("WHITE +1 BALL. ADDS ONE BALL NEXT ROUND.")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Pickup)) => {
                    Cow::Borrowed("白色 +1 球，下回合增加一颗小球。")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Laser)) => {
                    Cow::Borrowed("FIRES A BEAM ALONG ONE, TWO, OR THREE AXES.")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Laser)) => {
                    Cow::Borrowed("沿一根、两根或三根轴线发射光束。")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Scrambler)) => {
                    Cow::Borrowed("TURNS EACH BALL INSIDE AN 80 DEGREE CONE.")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Scrambler)) => {
                    Cow::Borrowed("让每颗经过的小球在 80 度锥形内偏转。")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Golden)) => {
                    Cow::Borrowed("A RARE MYSTERY BALL. ITS REWARD IS COMING LATER.")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Golden)) => {
                    Cow::Borrowed("稀有神秘球，奖励内容将在后续版本开放。")
                }
            },
            Key::GalleryLockedDescription(item) => match (locale, item) {
                (En, GalleryItem::Ball(crate::sim::BallType::Standard)) => {
                    Cow::Borrowed("THE WHITE STARTER BALL IS ALWAYS AVAILABLE.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Standard)) => {
                    Cow::Borrowed("白色初始小球始终可用。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Pebble)) => {
                    Cow::Borrowed("A TINY BALL ROLLS BEHIND THE LOCK.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Pebble)) => {
                    Cow::Borrowed("锁后滚动着一颗很小的球。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Drift)) => {
                    Cow::Borrowed("SOMETHING LARGE DRIFTS IN THE CASE.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Drift)) => {
                    Cow::Borrowed("盒中有什么缓慢漂移的东西。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Dart)) => {
                    Cow::Borrowed("A FAST SHADOW CROSSES THE LOCKED CASE.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Dart)) => {
                    Cow::Borrowed("一道很快的影子掠过上锁的盒子。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Bb)) => {
                    Cow::Borrowed("A BRICK BLUE BALL KNOCKS BEHIND THE LOCK.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Bb)) => {
                    Cow::Borrowed("锁后传来一颗砖蓝色小球撞击的声音。")
                }
                (En, GalleryItem::Ball(crate::sim::BallType::Draclyn)) => {
                    Cow::Borrowed("A BLACK ENGINE BALL SLEEPS BEHIND THE LOCK.")
                }
                (Zh, GalleryItem::Ball(crate::sim::BallType::Draclyn)) => {
                    Cow::Borrowed("一颗黑色引擎球沉睡在锁后。")
                }
                (En, GalleryItem::Gun(crate::sim::GunType::Standard)) => {
                    Cow::Borrowed("THE STANDARD GUN IS ALWAYS AVAILABLE.")
                }
                (Zh, GalleryItem::Gun(crate::sim::GunType::Standard)) => {
                    Cow::Borrowed("标准枪始终可用。")
                }
                (En, GalleryItem::Gun(crate::sim::GunType::Draclyn)) => {
                    Cow::Borrowed("FOUR BROKEN LETTERS HOLD THE DRACLYN MARK.")
                }
                (Zh, GalleryItem::Gun(crate::sim::GunType::Draclyn)) => {
                    Cow::Borrowed("四个破碎的字母封存着 DRACLYN 的标记。")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Laser)) => {
                    Cow::Borrowed("AN ENERGY DEVICE HUMS BEHIND THE LOCK.")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Laser)) => {
                    Cow::Borrowed("锁后传来能量装置的嗡鸣。")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Scrambler)) => {
                    Cow::Borrowed("THE CASE BENDS THE LIGHT AROUND IT.")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Scrambler)) => {
                    Cow::Borrowed("盒子周围的光线发生了偏折。")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Golden)) => {
                    Cow::Borrowed("A GOLDEN LOCK WITH NO KEYHOLE.")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Golden)) => {
                    Cow::Borrowed("一把没有钥匙孔的金色锁。")
                }
                (En, GalleryItem::Device(crate::sim::DeviceKind::Pickup)) => {
                    Cow::Borrowed("THE FIRST DEVICE. IT IS NEVER LOCKED.")
                }
                (Zh, GalleryItem::Device(crate::sim::DeviceKind::Pickup)) => {
                    Cow::Borrowed("最初的装置，永远不会被锁住。")
                }
            },
            Key::GalleryUnlockAfterFinishes { finishes } => match locale {
                En => Cow::Owned(if finishes == 1 {
                    "COMPLETE 1 ARCADE RUN TO UNLOCK".to_string()
                } else {
                    format!("COMPLETE {finishes} ARCADE RUNS TO UNLOCK")
                }),
                Zh => Cow::Owned(if finishes == 1 {
                    "完成 1 次街机模式后解锁".to_string()
                } else {
                    format!("完成 {finishes} 次街机模式后解锁")
                }),
            },
            Key::GalleryUnlockTutorial => match locale {
                En => Cow::Borrowed("COMPLETE THE TUTORIAL TO UNLOCK"),
                Zh => Cow::Borrowed("完成教程后解锁"),
            },
            Key::GalleryUnlockArcadeSummary => match locale {
                En => Cow::Borrowed("REACH AN ARCADE RESULTS SCREEN TO UNLOCK"),
                Zh => Cow::Borrowed("首次进入街机模式结算页面时解锁"),
            },
            Key::GalleryUnlockAfterEndlessRounds { rounds } => match locale {
                En => Cow::Owned(format!("REACH ROUND {rounds} IN ENDLESS MODE")),
                Zh => Cow::Owned(format!("无尽模式达到第 {rounds} 回合后解锁")),
            },
            Key::GalleryUnlockTitle => match locale {
                En => Cow::Borrowed("BREAK EVERY BLOCK IN THE BBVR TITLE"),
                Zh => Cow::Borrowed("击碎主菜单 BBVR 标题的全部方块后解锁"),
            },
            Key::GalleryFuture => match locale {
                En => Cow::Borrowed("COMING IN A FUTURE UPDATE"),
                Zh => Cow::Borrowed("将在后续版本开放"),
            },
            Key::GalleryUnknown => match locale {
                En => Cow::Borrowed("UNLOCK CONDITION UNKNOWN"),
                Zh => Cow::Borrowed("解锁条件未知"),
            },
            Key::Continue => match locale {
                En => Cow::Borrowed("CONTINUE"),
                Zh => Cow::Borrowed("继续"),
            },
            Key::Help => match locale {
                En => Cow::Borrowed("HELP"),
                Zh => Cow::Borrowed("帮助"),
            },
            Key::HelpBody => match locale {
                En => Cow::Borrowed(
                    "HEADSET\n\
                     GUN HAND TRIGGER      FIRE\n\
                     EMPTY HAND TRIGGER    TAKE THE GUN; NEXT PULL FIRES\n\
                     A / B / X / Y (TAP)   SWAP VR / AR ON EVERY SCREEN\n\
                     A / B / X / Y (HOLD)  RECALL THE VOLLEY\n\
                     MENU (LEFT)           OPEN / CLOSE THE MENU\n\
                     SYSTEM BUTTON (HOLD)  RECENTER THE PLAY SPACE\n\
                     SQUEEZE               MOVE THE CONTAINER\n\
                     THUMBSTICK            TURN THE CONTAINER",
                ),
                Zh => Cow::Borrowed(
                    "头显\n\
                     持枪手扳机        射击\n\
                     空手扳机          接管枪；再次扣动射击\n\
                     A / B / X / Y 短按  所有界面切换 VR / AR\n\
                     A / B / X / Y 长按  召回小球\n\
                     菜单键（左手）     打开 / 关闭主菜单\n\
                     长按系统键        复位容器\n\
                     抓握              移动容器\n\
                     摇杆              旋转容器",
                ),
            },
            Key::Credits => match locale {
                En => Cow::Borrowed("CREDITS"),
                Zh => Cow::Borrowed("制作人员"),
            },
            Key::CreditsBody => match locale {
                En => Cow::Borrowed(
                    "DESIGN, CODE AND SOUND\nDISCRETETOM\n\n\
                     BGM SHANGHAI NIGHTS\nGENERATED WITH MINIMAX MUSIC-3.0 (AI)",
                ),
                Zh => Cow::Borrowed(
                    "设计、程序与音效\nDISCRETETOM\n\n\
                     背景音乐 SHANGHAI NIGHTS\n由 MINIMAX MUSIC-3.0 生成（AI）",
                ),
            },
            Key::CreditsEngineLine => match locale {
                En => Cow::Borrowed("BUILT ON THE DRACLYN ENGINE"),
                Zh => Cow::Borrowed("基于 DRACLYN 引擎构建"),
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
            Key::Paused => match locale {
                En => Cow::Borrowed("PAUSED"),
                Zh => Cow::Borrowed("已暂停"),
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
            Key::LeaderboardNoteSteam => match locale {
                En => Cow::Borrowed("LOCAL BEST RUNS AND THE STEAM GLOBAL TOP 10"),
                Zh => Cow::Borrowed("本机最佳成绩与 STEAM 全球前十"),
            },
            Key::LeaderboardLocalHeading => match locale {
                En => Cow::Borrowed("LOCAL"),
                Zh => Cow::Borrowed("本机"),
            },
            Key::LeaderboardSteamHeading => match locale {
                En => Cow::Borrowed("STEAM GLOBAL"),
                Zh => Cow::Borrowed("STEAM 全球"),
            },
            Key::LeaderboardSteamEmpty => match locale {
                En => Cow::Borrowed("NO STEAM SCORES YET"),
                Zh => Cow::Borrowed("STEAM 暂无成绩"),
            },
            Key::LeaderboardSteamLoading => match locale {
                En => Cow::Borrowed("LOADING STEAM LEADERBOARD"),
                Zh => Cow::Borrowed("正在加载 STEAM 排行榜"),
            },
            Key::LeaderboardSteamUnavailable => match locale {
                En => Cow::Borrowed("STEAM LEADERBOARD UNAVAILABLE"),
                Zh => Cow::Borrowed("STEAM 排行榜不可用"),
            },

            Key::Settings => match locale {
                En => Cow::Borrowed("SETTINGS"),
                Zh => Cow::Borrowed("设置"),
            },
            Key::HapticsRow => match locale {
                En => Cow::Borrowed("VIBRATION"),
                Zh => Cow::Borrowed("手柄震动"),
            },
            Key::MusicRow => match locale {
                En => Cow::Borrowed("MUSIC VOLUME"),
                Zh => Cow::Borrowed("BGM 音量"),
            },
            Key::EffectsRow => match locale {
                En => Cow::Borrowed("SFX VOLUME"),
                Zh => Cow::Borrowed("音效音量"),
            },
            Key::LanguageRow => match locale {
                En => Cow::Borrowed("LANGUAGE"),
                Zh => Cow::Borrowed("语言"),
            },
            Key::RenderScaleRow => match locale {
                En => Cow::Borrowed("RENDER SCALE"),
                Zh => Cow::Borrowed("渲染缩放"),
            },
            Key::FoveationRow => match locale {
                En => Cow::Borrowed("FOVEATED RENDERING"),
                Zh => Cow::Borrowed("注视点渲染"),
            },
            Key::ClearSave => match locale {
                En => Cow::Borrowed("CLEAR SAVE"),
                Zh => Cow::Borrowed("清空存档"),
            },
            Key::ConfirmClearSave => match locale {
                En => Cow::Borrowed("CONFIRM CLEAR"),
                Zh => Cow::Borrowed("确认清空"),
            },
            Key::ResetSettings => match locale {
                En => Cow::Borrowed("RESET SETTINGS"),
                Zh => Cow::Borrowed("重置设置"),
            },
            Key::ConfirmResetSettings => match locale {
                En => Cow::Borrowed("CONFIRM RESET"),
                Zh => Cow::Borrowed("确认重置"),
            },
            Key::SaveCleared => match locale {
                En => Cow::Borrowed("SAVE CLEARED"),
                Zh => Cow::Borrowed("存档已清空"),
            },
            Key::SettingsReset => match locale {
                En => Cow::Borrowed("SETTINGS RESET"),
                Zh => Cow::Borrowed("设置已重置"),
            },
            Key::Language(value) => match value {
                Language::En => Cow::Borrowed("ENGLISH"),
                Language::Zh => Cow::Borrowed("中文"),
            },
            Key::Foveation(value) => match value {
                Foveation::Disabled => match locale {
                    En => Cow::Borrowed("DISABLED"),
                    Zh => Cow::Borrowed("禁用"),
                },
                Foveation::Low => match locale {
                    En => Cow::Borrowed("LOW"),
                    Zh => Cow::Borrowed("低"),
                },
                Foveation::Medium => match locale {
                    En => Cow::Borrowed("MEDIUM"),
                    Zh => Cow::Borrowed("中"),
                },
                Foveation::High => match locale {
                    En => Cow::Borrowed("HIGH"),
                    Zh => Cow::Borrowed("高"),
                },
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
    const ALL: [Key; 117] = [
        Key::Controls,
        Key::ContainerFill,
        Key::Readout { round: 3, secs: 83 },
        Key::ScoreStat {
            standing: 1000,
            gain: 200,
            round: true,
        },
        Key::SmashedStat {
            standing: 30,
            gain: 9,
            round: false,
        },
        Key::MenuHint,
        Key::ArcadeObjective,
        Key::Tutorial,
        Key::TutorialFire,
        Key::TutorialPickup,
        Key::TutorialBounce,
        Key::TutorialLaser,
        Key::TutorialScrambler,
        Key::TutorialRetry,
        Key::TutorialComplete,
        Key::BallUnlocked(GalleryItem::Ball(crate::sim::BallType::Standard)),
        Key::RefusedOutside,
        Key::RefusedInside,
        Key::ArcadeMode,
        Key::EndlessMode,
        Key::Gallery,
        Key::GalleryBalls,
        Key::GalleryGuns,
        Key::GalleryDevices,
        Key::GalleryLocked,
        Key::GallerySelected,
        Key::GalleryEquipped,
        Key::GalleryEnabled,
        Key::GalleryDisabled,
        Key::GalleryBallStats {
            diameter_mm: 42,
            speed_x10: 18,
            weight_x10: 10,
        },
        Key::GalleryName(GalleryItem::Ball(crate::sim::BallType::Standard)),
        Key::GalleryName(GalleryItem::Ball(crate::sim::BallType::Pebble)),
        Key::GalleryName(GalleryItem::Ball(crate::sim::BallType::Drift)),
        Key::GalleryName(GalleryItem::Ball(crate::sim::BallType::Dart)),
        Key::GalleryName(GalleryItem::Ball(crate::sim::BallType::Bb)),
        Key::GalleryName(GalleryItem::Ball(crate::sim::BallType::Draclyn)),
        Key::GalleryName(GalleryItem::Gun(crate::sim::GunType::Standard)),
        Key::GalleryName(GalleryItem::Gun(crate::sim::GunType::Draclyn)),
        Key::GalleryName(GalleryItem::Device(crate::sim::DeviceKind::Pickup)),
        Key::GalleryName(GalleryItem::Device(crate::sim::DeviceKind::Laser)),
        Key::GalleryName(GalleryItem::Device(crate::sim::DeviceKind::Scrambler)),
        Key::GalleryName(GalleryItem::Device(crate::sim::DeviceKind::Golden)),
        Key::GalleryDescription(GalleryItem::Ball(crate::sim::BallType::Standard)),
        Key::GalleryDescription(GalleryItem::Ball(crate::sim::BallType::Pebble)),
        Key::GalleryDescription(GalleryItem::Ball(crate::sim::BallType::Drift)),
        Key::GalleryDescription(GalleryItem::Ball(crate::sim::BallType::Dart)),
        Key::GalleryDescription(GalleryItem::Ball(crate::sim::BallType::Bb)),
        Key::GalleryDescription(GalleryItem::Ball(crate::sim::BallType::Draclyn)),
        Key::GalleryDescription(GalleryItem::Gun(crate::sim::GunType::Standard)),
        Key::GalleryDescription(GalleryItem::Gun(crate::sim::GunType::Draclyn)),
        Key::GalleryDescription(GalleryItem::Device(crate::sim::DeviceKind::Pickup)),
        Key::GalleryDescription(GalleryItem::Device(crate::sim::DeviceKind::Laser)),
        Key::GalleryDescription(GalleryItem::Device(crate::sim::DeviceKind::Scrambler)),
        Key::GalleryDescription(GalleryItem::Device(crate::sim::DeviceKind::Golden)),
        Key::GalleryLockedDescription(GalleryItem::Ball(crate::sim::BallType::Standard)),
        Key::GalleryLockedDescription(GalleryItem::Ball(crate::sim::BallType::Pebble)),
        Key::GalleryLockedDescription(GalleryItem::Ball(crate::sim::BallType::Drift)),
        Key::GalleryLockedDescription(GalleryItem::Ball(crate::sim::BallType::Dart)),
        Key::GalleryLockedDescription(GalleryItem::Ball(crate::sim::BallType::Bb)),
        Key::GalleryLockedDescription(GalleryItem::Ball(crate::sim::BallType::Draclyn)),
        Key::GalleryLockedDescription(GalleryItem::Gun(crate::sim::GunType::Standard)),
        Key::GalleryLockedDescription(GalleryItem::Gun(crate::sim::GunType::Draclyn)),
        Key::GalleryLockedDescription(GalleryItem::Device(crate::sim::DeviceKind::Pickup)),
        Key::GalleryLockedDescription(GalleryItem::Device(crate::sim::DeviceKind::Laser)),
        Key::GalleryLockedDescription(GalleryItem::Device(crate::sim::DeviceKind::Scrambler)),
        Key::GalleryLockedDescription(GalleryItem::Device(crate::sim::DeviceKind::Golden)),
        Key::GalleryUnlockAfterFinishes { finishes: 2 },
        Key::GalleryUnlockTutorial,
        Key::GalleryUnlockArcadeSummary,
        Key::GalleryUnlockAfterEndlessRounds { rounds: 50 },
        Key::GalleryUnlockTitle,
        Key::GalleryFuture,
        Key::GalleryUnknown,
        Key::StartGame,
        Key::Continue,
        Key::Help,
        Key::HelpBody,
        Key::Credits,
        Key::CreditsBody,
        Key::CreditsEngineLine,
        Key::Quit,
        Key::Back,
        Key::BackToMenu,
        Key::Paused,
        Key::Leaderboard,
        Key::LeaderboardNote,
        Key::LeaderboardEmpty,
        Key::LeaderboardRow {
            rank: 1,
            score: 2400,
        },
        Key::LeaderboardNoteSteam,
        Key::LeaderboardLocalHeading,
        Key::LeaderboardSteamHeading,
        Key::LeaderboardSteamEmpty,
        Key::LeaderboardSteamLoading,
        Key::LeaderboardSteamUnavailable,
        Key::Settings,
        Key::HapticsRow,
        Key::MusicRow,
        Key::EffectsRow,
        Key::LanguageRow,
        Key::RenderScaleRow,
        Key::FoveationRow,
        Key::ClearSave,
        Key::ConfirmClearSave,
        Key::ResetSettings,
        Key::ConfirmResetSettings,
        Key::SaveCleared,
        Key::SettingsReset,
        Key::Language(Language::En),
        Key::Language(Language::Zh),
        Key::Foveation(Foveation::Disabled),
        Key::Foveation(Foveation::Low),
        Key::Foveation(Foveation::Medium),
        Key::Foveation(Foveation::High),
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

    /// The game calls its play-space cube a container. Keeping that user-facing
    /// language uniform avoids confusing it with the physical environment in AR
    /// passthrough.
    #[test]
    fn chinese_copy_calls_the_play_space_a_container() {
        for key in ALL {
            let text = key.tr(Language::Zh);
            assert!(
                !text.contains("\u{623f}\u{95f4}"),
                "{key:?} uses the legacy Chinese term: {text}"
            );
        }
    }

    #[test]
    fn english_copy_calls_the_play_space_a_container() {
        for key in ALL {
            let text = key.tr(Language::En);
            assert!(
                !text.to_ascii_lowercase().contains("\u{72}oom"),
                "{key:?} uses the legacy English term: {text}"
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
    fn the_bounce_lesson_names_only_the_rotation_control() {
        assert_eq!(Key::TutorialBounce.tr(Language::Zh), "使用摇杆旋转容器");
        assert_eq!(
            Key::TutorialBounce.tr(Language::En),
            "TURN THE CONTAINER WITH THE STICK"
        );
    }

    #[test]
    fn the_laser_lesson_describes_the_device_rather_than_the_target() {
        assert_eq!(
            Key::TutorialLaser.tr(Language::Zh),
            "紫色激光会攻击光路上的所有方块"
        );
        assert_eq!(
            Key::TutorialLaser.tr(Language::En),
            "THE PURPLE LASER STRIKES EVERY BLOCK IN ITS PATH"
        );
    }

    #[test]
    fn every_ball_unlock_hud_points_to_the_gallery() {
        for locale in Language::ALL {
            let tutorial = Key::TutorialComplete.tr(locale);
            let unlocked =
                Key::BallUnlocked(GalleryItem::Ball(crate::sim::BallType::Pebble)).tr(locale);
            let gallery = match locale {
                Language::En => "SWITCH BALLS IN THE GALLERY",
                Language::Zh => "可在展馆中切换小球",
            };
            assert!(tutorial.contains(gallery), "{locale:?}: {tutorial}");
            assert!(unlocked.contains(gallery), "{locale:?}: {unlocked}");
        }
    }

    #[test]
    fn the_failure_hud_states_the_step_requirement() {
        assert_eq!(
            Key::TutorialRetry.tr(Language::Zh),
            "本步骤需要一次射击打碎所有方块"
        );
        assert_eq!(
            Key::TutorialRetry.tr(Language::En),
            "CLEAR ALL TARGETS IN ONE SHOT TO CONTINUE"
        );
    }

    #[test]
    fn the_draclyn_ball_keeps_its_exact_hidden_description() {
        assert_eq!(
            Key::GalleryDescription(GalleryItem::Ball(crate::sim::BallType::Draclyn))
                .tr(Language::Zh),
            "【据说里面封印了一只狸猫】"
        );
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
            Key::Readout { round: 7, secs: 5 }.tr(Language::En),
            "ROUND 7    TIME 0:05"
        );
        assert_eq!(
            Key::Readout {
                round: 7,
                secs: 754
            }
            .tr(Language::Zh),
            "回合 7    时间 12:34"
        );
        assert_eq!(
            Key::ScoreStat {
                standing: 2400,
                gain: 0,
                round: false
            }
            .tr(Language::En),
            "SCORE 2400"
        );
        assert_eq!(
            Key::ScoreStat {
                standing: 100,
                gain: 123,
                round: true
            }
            .tr(Language::Zh),
            "分数 100 +123"
        );
        assert_eq!(
            Key::SmashedStat {
                standing: 20,
                gain: 8,
                round: true
            }
            .tr(Language::En),
            "SMASHED 20 +8"
        );
        assert_eq!(
            Key::SmashedStat {
                standing: 21,
                gain: 0,
                round: false
            }
            .tr(Language::Zh),
            "击碎 21"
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
