# 09 Scope

## First playable build

The goal of the first build is to answer one question: **is turning a cube container
to choose which face to shoot into, and watching a volley find its way back out,
actually interesting?**

In:

- The cube: equal on every axis, moved by either hand's squeeze and turned by
  either thumbstick, with one face open and five that bounce. Two layers: the
  inner container the field fills, and a one-cell layer around it that only the ball
  flies in.
- The gun, the aim line into the cube, and the rule that the face the volley
  enters by becomes the window for the round.
- One trigger pull firing the whole magazine along one locked line, as a stream.
- Ball flight with no gravity, no energy loss and mirror reflections inside and
  outside the cube, and no ball-to-ball collision. The flight and every
  collision are the engine's own 3D physics world, whose space is the cube's
  own and is never moved: the player's rig carries the inverse of the cube's
  pose instead.
- Balls coming home to the gun by leaving the window, and the round ending when
  the last one is back in the gun.
- The ball pickup: one per round while below the 99-ball maximum, worth one more
  ball from the next round, and flying to the player when struck.
- The field growing out of a spaced seed core: eight blocks at the corners of a
  4 × 4 × 4-cell envelope, with two empty cells between neighbours on every
  axis, then a batch of blocks scattered into random empty cells of the container
  every round — eight at the start, doubling every ten rounds up to 128 — along
  with the round's pickup and up to three random devices.
- The run ending when the container is full, and the score being final.
- The hit point curve: every round's blocks arrive one hit point tougher than
  the round before, up to 99 hit points.
- Every block wearing its hit points as a number on the three faces facing the
  player, kept upright to the player's own up however the container is turned.
- One block shape: a full cube, sized to its cell, that mirrors a shot.
- One device besides the pickup: the laser, all three variants.
- Scramblers as scattered round content.
- The anti-loop scrambler intervention.
- Synthesised sound: impacts with a rising phrase, the growth thud, lasers,
  pickups and the loss tone, placed in the cube's own space.
- Background music: one shipped track in two parts, played as an intro and then
  a loop across the session, held with the pause.
- Score, the end-of-run summary, and a restart in under three seconds.
- A leaderboard of the player's own best runs, kept with the profile: shown on
  the end-of-run summary and opened from the arcade mode screen.
- A main menu the app opens on — a first-entry tutorial, mode selection plus
  gallery, settings, credits and quit, selected by shooting them with the
  game's gun — and the
  small pause menu the menu button puts in a run's place: continue, or main menu
  to leave it, with the container and its run panels hidden while the clock and
  container stay held.
- A curved gallery with three rows of three positions for unlockable ball
  models, descriptions, and equips. The title `BBVR` is a breakable block puzzle
  that unlocks the BB ball and Draclyn gun. The Draclyn ball is a separate
  hidden credits secret.
- Six ball styles with distinct colours, sizes, speeds and vibration weights.
  Every new ball unlock is announced by the tutorial-style HUD.
- A rare golden mystery device reserved for future random unlocks.
- A run written down at the end of every round — the field cell by cell, the
  magazine and the numbers — so *continue* picks it back up from the title
  screen and a run outlives the session that played it. A finished run leaves
  nothing behind.
- One run panel above the cube container with round, timer, container fill, score and
  smashed blocks, plus one operation panel below it with controls. Refusal
  messages replace the gun's ammunition count. The player's hands carry no UI.
- A laser's beam sweeping the lines it cleared, and a collected pickup flying to
  the player.
- Either hand can aim the gun, and either hand can hold the cube.
- A settings panel for the language, the render-scale tier and the levels the
  game plays at — the controllers' buzz, the music and the effects. Steam Frame
  adds four live foveated-rendering levels. It is opened from the main menu.
- One material for every block, with one impact and one shatter voice, strayed
  per hit, and a look of its own for every ball type.

Out:

- Coins and the shop. There is no currency in the game yet.
- Blocks that print their own hit points.
- The solo entrance a new type used to get: a new thing now joins its round
  with everything else in it, and the player finds it while playing.

## Third phase

- A shop and a currency, if the game needs a meta layer.
- Additional device types beyond the golden mystery placeholder.
- More ball appearances and impact sound families beyond the first catalogue.
- A run readout built out of objects in the container rather than a panel above it.

## Constraints that apply to every phase

- The game ships to WebXR browsers, standalone Pico / Quest, Steam PC VR on
  64-bit Windows, and Steam Frame on ARM64 Linux. The browser target is packaged
  by the `web` preset and retains the same VR/AR gameplay through
  `XRWebGLLayer`. Steam Frame uses its own `steam-frame` build feature and the
  Steamworks `linuxarm64` runtime library; gameplay and tuning do not fork by
  platform. Steam PC VR keeps its windowed left-eye preview; Steam Frame is a
  standalone headset build with no desktop window. Shipped Steam Frame builds
  use eye-tracked foveation without Draclyn's `xr-foveation-debug` overlay or
  angular guide rings.
- Steam PC VR and Steam Frame mirror the profile and both mode saves through
  Steam Remote Storage. Each file keeps the newer of the local and cloud copy
  at launch, local saves not yet in Steam are uploaded, and later writes and
  deletions are mirrored. Pico, Quest and WebXR remain local-only.
- Steam builds submit finished arcade scores to the descending numeric
  `BBVR_ArcadeScore` leaderboard and display its global top ten beside the local
  board. Other targets show only the local board.
- Steam builds mirror tutorial completion, the broken `BBVR` title, arcade round
  50, endless round 99 and the Draclyn-ball unlock into the Steam achievements
  named `tutorial`, `bb`, `50`, `99` and `draclyn`. Other targets keep only the
  equivalent local profile unlocks.
- No win condition is ever added. Arcade ends when the container is full, and that is
  its only ending. Endless has no loss phase and stops adding content at 900
  occupied cells.
- Nothing the player has not cleared ever retreats. The field only takes empty
  cells, and only the player's own damage ever clears one.
- Damage per impact stays at 1 forever.
- The player always has at least one ball, and the magazine holds at most 99.
- The cube is never bigger than something the player can hold and turn.
- No artificial movement is ever added to the player.
- Nothing may be added that makes the player want to dodge.
- No other game title appears in the build, the store page, or these documents.
