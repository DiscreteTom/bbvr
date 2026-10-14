# 11 The Menu and the Flow

## Why there is a front end

The game used to start aiming the moment it launched. It now opens on a main
menu, because the menu is where the player picks a language, reads who made the
game, and decides whether this session continues a run or starts a new one —
all before a single ball is fired.

## The phases

| Phase | The menu | The run |
| --- | --- | --- |
| Title | up, with no run behind it | none yet |
| Playing | down | live, its clock counting |
| Paused | up over the run | live but held: the clock and the room both stop |
| Over | down; the summary is the interface | finished, the score banked |

- The game opens on the **title** screen. The menu is the whole interface, and
  nothing behind it is ticking: the run's clock has not started.
- **Playing** is the game with no menu up. This is the only phase a run
  advances in.
- **Paused** is a run with the menu, or a screen opened from it, over the top.
- **Over** is a full room. The summary takes over from the menu (see
  [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md)).

## The entries

The menu offers the six things a menu like this always does, in one column:

| Entry | What it does |
| --- | --- |
| Start game | Begins a fresh run, throwing away whatever run there was |
| Continue | Resumes the run in progress. Dimmed and inert until there is one |
| Leaderboard | Opens the machine's best runs |
| Settings | Opens the adjustments and language panel |
| Credits | Opens who made the game |
| Quit | Stops the app |

- **Continue** is the menu's only conditional entry. On the title screen there is
  no run behind the menu, so it is dimmed and pressing it does nothing; over a
  pause it resumes. This is what makes the pause a pause rather than an exit.
- A run lives in memory only. *Continue* resumes the run this session paused; it
  does not restore a run across an app restart.
- The **leaderboard** is the machine's own board, not a network one: the best
  runs finished on this headset, kept with the profile so they survive a
  restart. It is where a good run is measured against the ones before it (see
  [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md)).
- The **credits** are the game's record of itself: who made it, the background
  music and the AI model that generated it (see
  [12-music.md](./12-music.md)), the engine it is built on, and the version of
  the running build along the foot of the panel.
- The leaderboard, the settings and the credits are drawn **instead of** the
  menu, not beside it, and the menu comes back when they close. There is never
  more than one panel in front of the player.

## Pausing holds the run, not just the input

- A paused run advances **nowhere**. The rules' clock is not ticked, and the
  physical world is not stepped at all: every ball keeps the pose and the
  velocity it had, mid-bounce if it was mid-bounce.
- This is what lets a pause land in the middle of a volley and still be honest.
  A ball held against a block when the menu opened is still travelling at the
  same speed, on the same line, when the run resumes — no hit point is lost and
  none is double-counted.
- No time passes on the run's clock either, so a long look at the menu costs the
  player nothing but the wait.

## What the menu does with the room

- While a panel is the interface — the title, the pause, the leaderboard, the
  settings, the credits or the summary — the room and the gun step aside rather
  than sitting between the player and the text.
- The room is also held still: the squeeze, the thumbsticks, `Y` and the desktop
  stand-in's own controls are all part of *playing* the room, so a panel over the
  game leaves it exactly where it was. Working the room under a menu would also
  swing the menu — a thing standing in the world — out of the player's view.
- The menu, like the leaderboard, the settings and the summary, is a panel
  standing in the world, so a controller can point at it in a headset and the
  desktop stand-in's own aim ray can too. One menu works the same way on both. A
  panel is a card with a front and a back: the back is blank, and both rays only
  reach the front, so a player who steps behind a menu sees a plain panel and has
  nothing to press.
- A panel is summoned in front of the player and then holds its place: it has all
  six degrees of freedom, and looking around never carries it along. It is
  something the player can look away from and look back to, not a label glued to
  the eye.
- A panel stands **level with the ground**. The player's pitch and roll are
  dropped when it is put up, so looking up or down, or cocking the head over,
  never leaves the menu hanging crooked; what it keeps is the player's share of
  the turn about the vertical, and the room's own turn, which is the ground they
  are standing on rather than a tilt of their head.
- The menu and the screens opened from it are **one interface standing in one
  place**. The leaderboard, the settings and the credits are put up where the
  menu is standing rather than in front of the player, so switching from one
  screen to another — and back again — never moves the panel being read. A run
  being played has no panel over it, so its place is let go: the pause, and the
  summary at the end of a run, are summoned in front of the player again.
- Only what moves the *player* out from under a panel puts it back in front: a
  recentred play space, or the desktop stand-in's own reset key.
- **Starting a run puts the room back in front of the player.** The title's
  menu and the summary's *play again* both reset the room — out of a hand still
  carrying it, if that is where it was — so a run never opens on a room the
  player has turned away from. *Continue* resumes a run instead of starting one,
  so it leaves the room exactly where the run was paused.

## Reaching the menu

- The left controller's **menu button** opens and closes it.
- `O` and `Esc` are the desktop stand-in's own keys.
- When a screen opened from the menu is up, the menu button closes that screen
  and returns to the menu first.

## The end of a run

- The summary is two columns: the run's numbers on the left and the machine's
  leaderboard on the right, so the run that just finished is read against the
  ones before it. The run is banked onto the board before the panel is drawn.
- It offers **play again** and **main menu**: the first starts the next run on
  the spot, the second goes back to the title for a player who is done.
