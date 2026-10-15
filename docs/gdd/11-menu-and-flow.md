# 11 The Menu and the Flow

## Why there is a front end

The game used to start aiming the moment it launched. It now opens on a main
menu, because the menu is where the player picks a language, reads who made the
game, and decides whether this session continues a run or starts a new one —
all before a single ball is fired.

## The phases

| Phase | The menu | The run |
| --- | --- | --- |
| Title | up, with no run to play and a saved run to pick up, if there is one | none yet |
| Playing | down | live, its clock counting |
| Paused | up over the run | live but held: the clock and the room both stop |
| Over | down; the summary is the interface | finished, the score banked |

- The game opens on the **title** screen. The menu is the whole interface, and
  nothing behind it is ticking: the run's clock has not started.
- The title opens **in front of the player**, wherever in the play space they
  happen to be standing: the game makes the recentre the player would otherwise
  have to ask for, once the session can see them (see
  [What the menu does with the room](#what-the-menu-does-with-the-room)).
- The title is also where the run the last session left is waiting, if it left
  one: *continue* picks it back up from here (see
  [The run is written down every round](#the-run-is-written-down-every-round)).
- The **first launch is asked nothing**, because there is nothing to ask yet: a
  launch with no profile to read opens in the language the system itself is set
  to — Chinese on a system set to Chinese, English on any other — so the menu a
  new player is first shown is one they can read. The system is asked that once:
  the profile holds the player's own language from then on (see
  [07-comfort-and-accessibility.md](./07-comfort-and-accessibility.md)).
- **Playing** is the game with no menu up. This is the only phase a run
  advances in.
- **Paused** is a run with the menu, or a screen opened from it, over the top.
- **Over** is a full room. The summary takes over from the menu (see
  [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md)).

## The entries

The menu offers the six things a menu like this always does, in one column:

| Entry | What it does |
| --- | --- |
| Continue | Picks the run back up. The menu's first entry, and only there when there is one |
| Start new game | Begins a fresh run, throwing away whatever run there was |
| Leaderboard | Opens the machine's best runs |
| Settings | Opens the adjustments and language panel |
| Credits | Opens who made the game |
| Quit | Stops the app |

- **Continue** is the menu's first entry and its only conditional one. It is
  there whenever there is a run to pick up — the run the player paused, or the
  run the last round ended with — and it is not there at all when there is
  neither: the menu opens on *start new game* instead, one row shorter.
- Over a pause, *continue* resumes the run that is in memory, exactly where it
  stopped. On the title screen there is no run in memory, so it picks the saved
  run back up instead — which is what lets a run outlive the session that played
  it.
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

## The run is written down every round

- A run is saved at the end of every round: the moment the last ball is back in
  the gun and the room has grown its next batch of blocks.
- What the save holds is the room and the gun. Every cell that has something
  standing in it — each block with the hit points it has left, and each device —
  along with the balls in the magazine, the round, the score and the run's own
  clock. The balls are the balls the run has **after** the round that just
  ended: a pickup the round struck is already counted, because the round's
  bonus joins the magazine before the round is over.
- A run is saved once more the moment it starts, so a run that has not finished
  a round yet is still a run to continue.
- What *continue* picks up is a round about to start: the room with the field
  the last scatter left standing, the gun with the balls it had, and the player
  aiming again. A volley that was in the air when the session ended is not in the
  save — a save is written when the room is still — so that round is played
  again from the trigger.
- The room does not come back as the player had turned it. A saved run opens
  with the room in front of the player, like any other run about to be played.
- A finished run leaves no save behind: the room is full, the run is over, and
  there is nothing to continue.
- There is **one** save, and it is the machine's own, like the profile's
  records: the next round overwrites it, and there is no slot to pick between.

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
  than sitting between the player and the text. Stepping aside is a fade on the
  run's side, not a cut (see
  [The interface fades out, and then fades in](#the-interface-fades-out-and-then-fades-in)).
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
  recentred play space, the desktop stand-in's own reset key, or the game's own
  opening — the first frame the session reports a head it can place the
  interface against, which is what keeps an app opened from off the play space's
  base from opening on a menu behind the player who launched it.
- **Starting a run puts the room back in front of the player.** The title's
  menu and the summary's *play again* both reset the room — out of a hand still
  carrying it, if that is where it was — so a run never opens on a room the
  player has turned away from. *Continue* resumes a run instead of starting one,
  so resuming a pause leaves the room exactly where the run was paused. A
  *continue* that picks a saved run back up has no such place to leave it — the
  room the save names has never been in this player's hands — so that run opens
  with the room in front of the player, like a fresh one.

## The interface fades out, and then fades in

- A switch takes **0.32 s**, both ways: starting a run, continuing one, and the
  menu coming up over a pause. The view going out fades all the way to nothing
  over the first half of it, and the one coming in comes up over the second.
- **The two are never on screen together.** They are deliberately not crossed:
  fading both at once puts a half-transparent panel over a half-transparent room,
  and the middle of the switch reads as one washed-together double instead of as
  one thing leaving and another arriving. What the player sees is the run going,
  and then the panel turning up.
- The seam between the two halves is a moment with nothing drawn at all — one
  frame of it, at most. That is not a black veil over the frame either: it is
  simply nothing, so in passthrough AR the moment shows the player's own room,
  which is the one thing a transition here can never cover.
- The fade is the two views' **own opacity** — the engine's subtree modulate,
  and nothing else. The obvious way to move between screens, a black rectangle
  drawn over the frame with the swap hidden behind it, is the one thing this game
  cannot do: in passthrough AR the app is drawn over the player's own room, and a
  black veil is a black veil stretched across it.
- What fades on the run's side is everything the run *is*: the room and its
  field, the numbers on the blocks, the gun, the balls in the air, and the readout
  on the player's hands. They arrive and leave as one thing.
- **The interface's own screens do not fade with each other.** Opening the
  leaderboard, the settings or the credits from the menu puts the new screen up
  where the menu stood, with no fade at all: the interface never has two panels
  standing at once, and there is no run between the two of them to fade through.
- A panel on its way out is still drawn while it fades, but it is not the
  interface any more: it answers no button, and the menu it is fading into is not
  put up until it has gone. Pausing again in the middle of a fade takes the panel
  on its way out down on the spot and brings the menu back up — the two are never
  seen together.
- The app's own opening is not a fade: the first frame of a session is already
  where the interface belongs, on the title's menu, so nothing is faded in from
  nothing.

## Reaching the menu

- The left controller's **menu button** opens and closes it.
- `O` and `Esc` are the desktop stand-in's own keys.
- When a screen opened from the menu is up, the menu button closes that screen
  and returns to the menu first.

## The end of a run

- The summary is two columns: the run's numbers on the left and the machine's
  leaderboard on the right, so the run that just finished is read against the
  ones before it. The run is banked onto the board before the panel is drawn.
- The save goes with it: the run ended when the room filled, so there is nothing
  for *continue* to pick up, and the menu behind the summary offers none.
- It offers **play again** and **main menu**: the first starts the next run on
  the spot, the second goes back to the title for a player who is done.
