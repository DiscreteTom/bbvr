# 11 The Menu and the Flow

## Why there is a front end

The game used to start aiming the moment it launched. It now opens on a main
menu, because the menu is where the player learns the controls, picks a
language, reads who made the game, and decides whether this session continues a
run or starts a new one — all before a run starts. It also asks which mode the
player wants before it offers that mode's saved run.

## The phases

| Phase | The panel | The run |
| --- | --- | --- |
| Title | mode selection, then the chosen mode's run actions | none yet |
| Briefing | the arcade objective, in the run's place | built and saved, held with no input or clock |
| Playing | none | live, its clock counting |
| Failing | none; the final board is held | finished, with no further shots |
| Paused | the pause menu, in the run's place | live but held: the clock and the container both stop |
| Over | the arcade summary, in the run's place | finished, the score banked |

- The game opens on the **title** screen. The menu is the whole interface, and
  nothing behind it is ticking: the run's clock has not started.
- The title opens **in front of the player**, wherever in the play space they
  happen to be standing: the game makes the recentre the player would otherwise
  have to ask for, once the session can see them (see
  [What the menu does with the container](#what-the-menu-does-with-the-container)).
- The title first shows **Tutorial**, **Arcade** and **Endless**. Tutorial starts
  its fixed lesson sequence directly; choosing either scored mode opens that
  mode's own *continue*, *new game* and *back* actions. The mode's saved run is
  the one *continue* offers (see
  [The run is written down every round](#the-run-is-written-down-every-round)).
- The **first launch is asked nothing**, because there is nothing to ask yet: a
  launch with no profile reads the system language and opens in English,
  Simplified Chinese, Russian, Spanish, Portuguese, Japanese, Korean, German or
  Italian when that language is supported, otherwise in English. The system is
  asked that once; the profile holds the player's own language from then on (see
  [07-comfort-and-accessibility.md](./07-comfort-and-accessibility.md)).
- **Playing** is the game with no menu up. This is the only phase a run
  advances in.
- A new **arcade** game first shows the objective on a centred stereo HUD
  that follows the head at a fixed distance: it fades in, stays fully readable
  for 3 s, then fades out before the container and run panels fade in. Nothing
  in the run advances while the panel is up.
- A new **endless** game has no loss objective, so it fades directly into its
  run.
- A **tutorial** opens each lesson on the same centred HUD as the arcade
  objective. The container and run panels are hidden while the line is read,
  then fade in with only the panels the lesson is teaching (see
  [14-tutorial.md](./14-tutorial.md)).
- When a round finishes, its new blocks scale into place before play resumes.
  The round is already scattered and saved, but the player cannot fire or read
  the aim line until the growth animation has completed.
- **Failing** is the arcade scatter taking the last empty cell. The final board
  stays visible while one failure sound plays, but the clock and input are
  already stopped. After a 1 s hold, the container and its panels fade out.
  Only at the transparent seam is the container reset, after which the summary
  is built in interface space and fades in.
- **Paused** is a run held with the **pause menu** in its place. The container,
  field, balls, and run panels are hidden; the held state returns unchanged when
  the player continues (see [The pause menu](#the-pause-menu)).
- **Over** is the summary after the failure sequence. The run is banked and the
  summary takes the container's place; an endless run has no loss phase (see
  [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md)).

## The entries

The title uses two levels of floating cubes. The first starts the tutorial,
chooses a mode and opens the common tools; the second belongs to the chosen
scored mode.

The mode-selection screen offers:

| Entry | What it does |
| --- | --- |
| Tutorial | Starts the fixed beginner sequence from its first HUD instruction |
| Arcade | Opens the arcade run actions and leaderboard |
| Endless | Opens the endless run actions |
| Gallery | Opens the arcade-wall collection and loadout screen |
| Settings | Opens the adjustments and language panel |
| Credits | Opens who made the game |
| Quit | Stops the app |

The arcade screen offers *continue*, *start new game*, *leaderboard* and
*back*. The endless screen offers *continue*, *start new game* and *back*.
On both screens the mode's actions stay together on the row above, and *back*
stands centred on its own row below them, with extra space between the actions
and the way out.

| Entry | What it does |
| --- | --- |
| Continue | Picks this mode's saved run back up. The first entry, and only there when there is one |
| Start new game | Begins a fresh run, throwing away whatever run there was. Arcade starts with its objective HUD; endless starts directly |
| Leaderboard | Opens the player's local best runs and, on Steam, the Steam global top ten; arcade only |
| Back | Returns to mode selection |

- **Continue** is the menu's first cube and its only conditional one. It is
  there whenever this mode has a run written down to pick up, and it is not
  there at all when it has none: the mode's screen opens on *start new game*
  instead, one cube fewer.
- The menu is the title screen's own interface, so what *continue* picks up is the
  **saved** run: the run as the last round left it, which is what lets a run
  outlive the session that played it. A run the player is in the middle of is the
  pause menu's business, and *continue* there gives it back exactly where it
  stopped (see [The pause menu](#the-pause-menu)).
- The **leaderboard** always includes the player's own board: the best local
  runs, kept with the profile so they survive a restart. Steam builds add the
  global top ten from `BBVR_ArcadeScore` in a second column, including each
  player's Steam persona name. Only arcade runs join either board. It is opened
  from the arcade screen, never the top-level mode screen (see
  [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md)).
- The **credits** are the game's record of itself: who made it, the background
  music and the AI model that generated it (see
  [12-music.md](./12-music.md)), and the engine it is built on. The author and
  music information form the left column; the engine line forms the right. The
  engine attribution always remains; while Draclyn is locked, a nearby 3-HP
  cube is destroyed on its third hit to unlock the hidden Draclyn ball. Back is
  centered along the bottom edge. The running build's version belongs to the
  title screen instead.
- Gallery, settings and credits are drawn **instead of** the
  mode-selection cubes. The leaderboard is drawn instead of the arcade screen.
  The screen that opened the panel comes back when it closes.
- The **gallery** is a curved exhibition wall with three rows of three ball
  positions. Locked balls show a padlock instead of their model. The gun's laser
  hovering over a ball or its background panel brings up a separate information
  panel, and a ball cube equips that ball. Guns and devices are not shown here. See
  [13-gallery-and-content.md](./13-gallery-and-content.md).
- Selecting *quit* fires the usual cube break burst. The app waits for that
  burst to finish before standing the menu down and requesting exit, so the
  click never ends on a frozen first frame of its own effect. The quit cube,
  its word and its three `1` readouts vanish immediately; the rest of the menu
  fades out while the hit ball dims and returns to the muzzle. Exit waits for
  the particle burst, the fade and the returning ball.

## Every screen uses the menu's cube controls

- Text remains engine-rendered text, but every button on the helper screens is
  now the same kind of object as a main-menu entry: a 7 cm cube in the
  action's semantic colour, wearing `1` on its three local axes. Positive actions
  are green, primary actions blue, rewards gold, navigation slate and
  destructive actions red. This includes each *back* button, the pause choices
  and the summary actions.
- Helper cubes bob and turn with their own low angular velocities just like the
  title cubes. Their three `1` readouts move to the faces currently facing the
  player, one per local axis, while the text label follows the bob but stays
  square-on and readable.
- Every labeled cube button, on the title and on every helper screen, gives its
  word one quick scale pulse when the aim ray first enters it. The word grows
  nonlinearly to 118% of its authored size over the first 36% of 0.18 s, then
  eases back to 100%. Holding the aim on the cube does not repeat the pulse;
  leaving and entering again does. The cube's shared aim highlight continues
  independently.
- A control's word is a separate world UI canvas from the panel behind it. The
  game declares named `Backdrop` and `Control` canvas bands with
  `#[derive(RenderLayer)]`, so the word always composes on top; head movement
  cannot make the translucent panel cover and darken it.
- Every flat helper screen, in-run HUD and gallery hover card uses the same
  cube-themed background image. It is authored as a 160 × 160 pixel-art recipe
  and stretched as a nine-patch with 40-pixel insets: four outlined three-faced
  cubes sit over straight two-pixel cyan edge rails they cover where they meet,
  while the square body has no rounded corners and the centre remains a flat
  dark slate, so headings, rows and instructions always sit on an undecorated
  field. The gallery places this background one presenter layer behind its
  curved 3-D exhibit wall.
- The gun keeps its straight menu laser over these screens. The trigger fires
  the same single menu ball, wearing the equipped ball's model, and the first
  cube it crosses activates that one control. A miss flies for 0.5 s and then
  bends home over 0.35 s; a second ball cannot be fired until the first is home.
- The muzzle laser belongs to the layer currently being shown. It stays hidden
  through the arcade briefing, fades in with the container when the room starts,
  and fades out with the room or outgoing menu before the next interface's laser
  fades in. Returning to the title therefore never cuts from one laser path to
  the other.
- The helper-screen laser is always drawn while the trigger is ready. A cube
  under it stops the beam at the cube's surface; with no cube under it, the beam
  continues along the aim direction for the same six-metre reach instead of
  disappearing.
- The settings levels use one unlabelled cube on the left and one on the right
  of a horizontal progress bar instead of UI sliders. A `-` label sits between
  the left cube and the bar, and a `+` label sits between the bar and the right
  cube; all five share one height. Every hit moves the level by 10%; the label
  and cube that cannot move farther are hidden at 0% or 100%. Language choices
  are translated text under their own cubes.
- The settings use a taller 1600 × 1400 layout over 1.6 × 1.4 m usually. Steam
  Frame's added foveation row makes that panel 1600 × 1650 over 1.6 × 1.65 m.
  Render-scale rows are 180 pixels apart. The three level bars are 190 pixels
  apart by default and 180 pixels apart on Steam Frame. The action row sits
  at y = 1210, or y = 1480 on Steam Frame. The title leaves a 4 cm gap
  above the panel surfaces. The current render scale and foveation choices are
  marked both with dashes and a green cube. Steam Frame's foveation row offers
  disabled, low, medium and high, with disabled as the default.
- The bottom row holds clear save, reset settings and back. Clear save and reset
  settings require a second strike on the changed `CONFIRM` label; any other
  control cancels the pending action. Clear save removes progress and run saves
  but keeps settings, while reset settings keeps progress and the chosen
  language. A successful action raises the shared centred HUD with `存档已清空`
  / `SAVE CLEARED` or `设置已重置` / `SETTINGS RESET`.
- Pause and the end-of-run summary use the same shared ball and cube controls,
  so there is no screen left that needs a UI pointer to activate a button.

## The floating cubes

- Every entry is a solid cube the same size as a run block: one cell, or 7 cm.
  Its colour names its function: green tutorial, orange arcade, cyan endless, violet
  gallery, blue start, amber settings, teal credits, gold leaderboard,
  slate navigation and red quit. It wears the same `1` hit-point readout on all
  three faces visible to the player, one per world axis. Each cube bobs and gets
  its own random, constant low angular velocity, so the group drifts without
  moving in lockstep and its visible faces turn with it.
- The entry's word hangs below the cube, rather than in front of it. The engine
  renders the text with the game's normal font and language fallback, and the
  readout always turns to face the player while the cube keeps its random
  rotation. Its top edge clears the cube's circumscribed sphere, so no rotating
  corner can pass through the words.
- The player holds the same gun as in a run, but no ammunition count is shown.
  The laser starts at the barrel tip and projects straight to the cube it is
  aimed at. No second cursor dot is drawn on the hit point.
- The laser is always blue, and the trigger can always fire. Aiming away from a
  cube simply produces a miss that returns after the normal delay.
- The laser is the gun's ready state: pulling the trigger hides it for the
  whole flight, including the return, and raising it again when the ball lands
  in the muzzle.
- The trigger fires the menu's one ball, using the ball equipped in the gallery.
  Striking a cube selects that entry; the laser is only the aim read, not the
  selection itself. A hit ball stays visible, dims immediately and flies back
  from the cube just as a missed ball does, including when selecting another
  screen closes the old one.
- A miss keeps flying for **0.5 s**, then bends home to the current muzzle over
  **0.35 s**. The bend starts from the ball's outgoing velocity and eases to a
  stop at the muzzle, like the run's own ball turning home from the container, so
  there is no speed or direction jump at the handoff. The next shot is available
  only after the ball has landed, so the menu can never have two balls out at
  once.
- The menu uses the run's own ball feedback: the shot sound and controller tick
  belong to the ball leaving the muzzle, and the catch sound and controller tick
  belong to it returning, just as they do in a run. Striking a cube uses the
  run's block-impact sound and break burst. The same shared ball-feedback code
  drives both screens: the yellow firing burst leaves the muzzle, the blue home
  burst marks the catch, and the menu has no separate sound or feedback policy.
- The cube grid is summoned in front of the player and then holds its place.
  Looking around, walking, or recentring does not make the selected cube slide
  with the head; a recentre puts the whole grid back in front of the player.
- The `BBVR` title above the grid is made of one-hit-point blocks at the normal
  run-block size, in white. It belongs to the mode-selection screen only.
  Arcade and endless action screens omit the block lettering and use a compact
  grid. A localized, gently pulsing line says
  "- press the trigger to fire the ball -" on every menu level; on
  mode-selection it sits under the title, and on an action screen it sits above
  the smaller grid. The menu laser and ball can strike each title block.
  Breaking the final block unlocks the BB ball and the Draclyn gun for the
  profile. The black Draclyn ball belongs to the credits' three-strike secret
  instead. A small white build tag sits at the lower-right corner of `BBVR`, and
  leaves with the title on the mode action screens.

## The pause menu

- The menu button stops a run where it is, and the pause menu takes the run's
  place — **not** the main menu. The container, field, balls, and the run panels
  above and below the container are hidden while the pause menu is up.
- Every headset build treats loss of OpenXR focus as a pause request. Returning
  from the Home/system menu, SteamVR's dashboard or a headset-off interruption
  therefore reveals the game's pause menu rather than dropping the player back
  into a live run. Standalone Pico and Quest also retain the controller menu
  button as a direct pause.
- It has two entries, and they are the whole of the decision: **continue** puts
  the run back in the player's hands where it stopped — a volley in flight and
  all, because a pause is a pause — and **main menu** leaves it and goes back to
  the title. The two cubes sit side by side rather than in a vertical stack.
- The same button resumes: a pause is closed the way it was opened.
- The pause panel is small on purpose. The settings, the credits, the
  leaderboard and the summary are read *instead of* the game and are sized to be
  read; the pause menu has two words and only needs room for its two choices.
- Nothing about the run is worked while it is paused: the container holds still,
  the container's reset, the trigger and the call home are not read, and the
  run's clock does not tick (see
  [Pausing holds the run, not just the input](#pausing-holds-the-run-not-just-the-input)).
- **Leaving a run for the main menu does not throw it away.** A run is written
  down at the end of every round, so the title's *continue* has the run the
  player was in — as its last round left it, which is what a save is. Only what
  was played since that round end is left out of it, exactly as it would be if
  the session had been closed mid-round.
- Leaving the game for the title, or ending the run at the summary, resets the
  container's play-space pose at the transparent seam after the outgoing screen
  has faded. The pause menu therefore keeps the gameplay frame for its entire
  fade, and the title menu is built only after the reset. The failed board does
  the same before the summary is built. Menus and summaries use their own
  interface coordinates and never inherit the turn the container had during
  play. A pause keeps the live run's state exactly as it was, but hides its
  drawing.
- A failed run's key light is restored to its authored energy and colour when
  the title is summoned. The dim failure light belongs to the failed board, not
  to the menu that follows it.
- The panel stands where the interface stands (see
  [What the menu does with the container](#what-the-menu-does-with-the-container)), and a
  run being played lets that place go — so the first pause of a run puts the
  panel in front of the player, and a recentred play space puts it back there.
  Leaving the run also lets the pause's place go, because that place belongs to
  the gameplay frame the container has just reset.

## The run is written down every round

- A run is saved at the end of every round: the moment the last ball is back in
  the gun, every block-hit score cube has reached the run panel, and the next
  batch of blocks has landed in the container.
- What the save holds is the container and the gun. Every cell that has something
  standing in it — each block with the hit points it has left, and each device —
  along with the balls in the magazine, the round, the score, the smashed-block
  total and the run's own clock. The balls are the balls the run has **after** the round that just
  ended: a pickup the round struck is already counted, because the round's
  bonus joins the magazine before the round is over.
- A run is saved once more the moment it starts, so a run that has not finished
  a round yet is still a run to continue.
- What *continue* picks up is a round about to start: the container with the field
  the last scatter left standing, the gun with the balls it had, and the player
  aiming again. A volley that was in the air when the session ended is not in the
  save — a save is written when the container is still — so that round is played
  again from the trigger.
- The container does not come back as the player had turned it. A save does not
  carry the container's play-space pose, so continuing from the title keeps the
  current position, turn and play-space frame.
- A finished arcade run leaves no arcade save behind: the container is full, the run
  is over, and there is nothing to continue. The endless save remains separate.
- There is **one save per mode**, both synced with the profile's records on
  Steam builds. Playing or finishing one mode never overwrites the other
  mode's save.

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

## What the menu does with the container

- While a panel is the interface — the gallery, the leaderboard, the
  settings, the credits or the summary — the container and the gun step aside rather than sitting
  between the player and the text. Stepping aside is a fade on the run's side,
  not a cut (see
  [The interface fades, and one layer moves at a time](#the-interface-fades-and-one-layer-moves-at-a-time)).
- The title is the exception that makes the menu playable: the container and its panel
  step aside, but the gun stays in the player's hand and the ammunition counter
  is hidden. The floating cubes and the gun's straight laser are the title
  interface.
- **The pause menu puts the container aside too.** Its two choices are the whole
  interface: the container, its field, the balls, and the run panels above and
  below it are hidden. The equipped gun model stays visible in every phase as
  the interface pointer.
- The container is also held still: the squeeze and thumbsticks are part of *playing*
  the container, so a panel over the game leaves it exactly where it was. Working the
  container under a menu would also swing the menu — a thing standing in the world —
  out of the player's view.
- The menu and its helper screens stand in the world. Every selectable control
  on every screen is hit directly by the gun's one menu ball.
- The empty hand's trigger switches the gun hand on every menu screen. Its pull
  is spent on the handover rather than firing the menu ball; the next pull from
  the new gun hand operates the interface.
- The cube menu is summoned in front of the player and then holds its place: it
  has all six degrees of freedom, and looking around never carries it along. It
  is something the player can look away from and look back to, not a label glued
  to the eye.
- A panel stands **level with the ground**. The player's pitch and roll are
  dropped when it is put up, so looking up or down, or cocking the head over,
  never leaves the menu hanging crooked; what it keeps is the player's share of
  the turn about the vertical, and the container's own turn, which is the ground they
  are standing on rather than a tilt of their head.
- The cube grid and the screens opened from it are **one interface standing in one
  place**. The leaderboard and the credits are put up where the menu is standing
  rather than in front of the player, so switching from one screen to another —
  and back again — never moves the place being read. The settings are the
  deliberate exception: they stand farther back for their wider rows, and
  closing them returns the menu to its original place. A run
  being played has no panel over it, so its place is let go. Leaving a run lets
  the gameplay panel's place go too: the first pause of a run, the title after
  leaving one, and the summary at the end are each summoned against the current
  container frame instead of inheriting the old gameplay-container turn.
- Only what moves the *player* out from under a panel puts it back in front: a
  recentred play space, or the game's own opening — the first frame the session
  reports a head it can place the interface against, which is what keeps an app
  opened from off the play space's base from opening on a menu behind the player
  who launched it.
- **Starting a run or the tutorial keeps the current play-space frame.** The
  title's mode entries and the summary's *play again* leave the container's
  position and rotation untouched, clearing only any stale hand-grab marker, so
  entering a mode never recentres the room and player rig. *Continue* resumes a
  paused run exactly where it stopped, and continuing a saved run from the title
  also keeps the title's current container frame. No rig jump means an interface
  ball, its path and its recorded trail stay exactly where they are.

## The interface fades, and one layer moves at a time

Every phase is two layers — the run, and the panel over it — and where the two
stand is the phase's own word:

| Phase | The run | The panel |
| --- | --- | --- |
| Playing | drawn | — |
| Briefing | — | the arcade objective, in the run's place |
| Paused | — | the pause menu, in its place |
| Failing | drawn | — |
| Title | — | the floating cubes and the player's gun, in the run's place |
| Over | — | the summary, in the run's place |

- A layer takes **0.16 s** to fade out, or to fade in.
- **A new arcade run is three legs:** the title screen fades out, the objective
  panel fades in and holds for 3 s, then the objective fades out before the
  container and run panels fade in. The run does not advance until its panel is
  gone.
- **Only one layer moves at a time.** A switch that moved both at once would put
  two half-drawn layers on screen together — a half-transparent menu over a
  half-transparent container — and the middle of it reads as one washed-together
  double instead of as one thing leaving and another arriving.
- Where a panel takes the run's place, or gives it back — starting a run,
  pausing, continuing, or leaving one for the title — the two move one after the
  other, the layer going out first: **0.32 s end to end**. The seam between the
  two legs is a moment with nothing drawn at all — one frame of it, at most.
  That is not a black veil over the frame either: it is simply nothing, so in
  passthrough AR the moment shows the physical environment, which is the one
  thing a transition here can never cover.
- The fade is the two layers' **own opacity** — the engine's subtree modulate,
  and nothing else. The obvious way to move between screens, a black rectangle
  drawn over the frame with the swap hidden behind it, is the one thing this game
  cannot do: in passthrough AR the app is drawn over the physical environment, and a
  black veil is a black veil stretched across it.
- What fades on the run's side is everything the run *is*: the container, its panel,
  its field, the numbers on the blocks, the gun and the balls in the air. They
  arrive and leave as one thing. The title keeps the gun visible as the menu's
  input, and its muzzle readout stays visible too, showing the interface's
  one-ball magazine.
- The interface uses the gun's `remaining/total` readout: `1/1` while the menu
  ball is ready, `0/1` from the trigger pull until that ball reaches the muzzle,
  and `1/1` again when it is caught.
- **The interface's own screens fade through a transparent seam.** Opening the
  arcade or endless actions, gallery, leaderboard, settings or credits
  first fades the current screen out over 0.16 s. The new screen is built at
  zero opacity where the old one stood, then fades in over the same 0.16 s.
  Closing a helper screen fades it out before the menu level that opened it
  returns the same way. The two screens are never half-drawn over each other.
  *Main menu* first fades the pause or summary out completely. At that invisible
  seam it resets the container and lets go of the old container frame, then
  summons and fades in the title cubes against the player's current frame. The
  same handover applies to both arcade and endless pauses.
- A panel on its way out is still drawn while it fades, but it is not the
  interface any more: it answers no button, and the menu it is fading into is not
  put up until it has gone. Pausing again in the middle of a fade takes the panel
  on its way out down on the spot and brings the menu back up — the two are never
  seen together.
- The app's own opening is not a fade: the first frame of a session is already
  where the interface belongs, with the title's cubes up, so nothing is faded in
  from nothing.

## Reaching the menu

- The left controller's **menu button**, or losing headset focus to the
  Home/system menu, stops a run and puts the pause menu in its place. The menu
  button pressed again puts the run back. At the title the menu is already what
  is up, so it has nothing to pause.
- When a screen opened from the menu is up, the menu button closes that screen
  and returns to the menu first.

## The end of a run

- The scatter that fills the container starts the failure beat immediately:
  shooting and the run clock stop, while the final board remains visible and the
  failure sound plays for 0.9 s.
- After a 1 s hold, the container and its run panels fade out. At the
  transparent seam the container pose is reset; only then is the summary built
  and faded in, using the same one-layer-at-a-time rule as the other phase
  changes.
- Resetting before the summary exists means the panel is placed directly in the
  player's interface frame and cannot inherit the container's final gameplay
  rotation.
- The summary puts the run's numbers on the left. Non-Steam builds show the
  local leaderboard beside them; Steam builds show the local board and the
  Steam global board in two further columns, so the run is read against both
  before the panel is drawn.
- The save goes with it: the run ended when the container became full, so there
  is nothing for *continue* to pick up, and the menu behind the summary offers
  none.
- It offers **play again** and **main menu** side by side in one horizontal row
  on the panel's left: the first starts the next run on the spot, including the
  arcade objective when the finished run was arcade; the second goes back to the
  title for a player who is done.
