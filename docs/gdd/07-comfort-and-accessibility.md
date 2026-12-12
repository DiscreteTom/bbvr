# 07 Comfort and Accessibility

## The comfort position

The game has no artificial movement of any kind.

- The player does not move. They stand or sit still and hold two objects.
- The camera is never moved by the game. Not for a shot, not for the growth, not
  for the loss.
- There is no stick locomotion, no teleportation, no snap turn, no smooth turn
  and no camera shake.

This removes the entire class of discomfort that comes from moving the world
while the player stands still. It also means the game needs almost no floor
space: the cube is held in front of the player, not walked to.

## Two objects, held

- The cube floats at chest height in front of the player, within reach.
- The gun stays in the hand the player keeps it in, and never moves to the other
  one on its own. Pulling the other hand's trigger takes it there; that pull is a
  handover, and the next pull on the new holding hand fires.
- The run's numbers ride one panel above the cube and its controls ride one
  panel below it, so the interface stays with the object being played and
  neither controller carries text. The panels turn toward the player instead of
  moving with either hand.
- The menus — the title, the pause, the leaderboard, the settings, the
  credits and the end-of-run summary — are panels standing in the world rather
  than labels on the player's face: they are summoned in front of the player and
  hold that place, so looking around never carries them along, and they are
  placed level with the ground, so a look up or down or a cocked head never
  leaves one hanging crooked. Only a play-space recentre puts an open one back in
  front. The settings use a taller panel so their rows can be 10 cm farther
  apart while every control still has a clear place: 1.6 × 1.4 m usually, and
  1.6 × 1.65 m on Steam Frame for its extra foveation row. The pause menu is
  the small one because it has only two choices. The
  container and its run panels step aside while one is open.
- Taking hold of the cube is a squeeze: the cube follows the hand's position
  with no spring, no drift and no rubber banding, while its rotation stays
  locked. Turning the wrist does not turn the container.
- The squeeze is remote: it takes the cube wherever the hand is, so the player
  never has to reach out and touch a surface their hand cannot feel. Nothing
  about holding the cube needs the hand to be in any particular place.
- The two thumbsticks are the only way to turn the container, and a squeeze moves it:
  both work the *held container* — a small object in front of the player — and
  neither moves the player, so they are the same "move the board, not the body"
  the squeeze already is, and add no locomotion to lose balance over.
- Letting go leaves the cube where it is. It never flies away, never falls and
  never has to be chased.
- The system button's long press recentres the play space and puts the cube back
  in front of the player from wherever it has got to. Re-grabbing the cube is
  always enough as well.
- Recentring the headset's play space (the system button's long press) also puts
  a cube that was left standing back in front of the player, since that moves
  the player rather than the container. The player ends up wherever they are standing
  in the base the recentre resets, so the container is placed in front of their own
  head rather than at the play space's origin: it comes back to the eye that is
  looking for it, turned to meet them. A cube a hand is holding walks with the
  hand and is left alone.
- **The game makes that recentre itself when it opens.** The first frame the
  session reports a head it can place things against, the container and the menu come
  to the player, so a session opened from off the play space's own base never
  starts with the board behind them. It happens once: from then on the container is
  the player's to move, and the headset's system-button long press is there for
  whenever they want it back.

## Nothing has a physical presence except the cube

- Blocks, devices and balls have no collision with the player: the ball is inside
  the cube and the player is outside it.
- Nothing pushes, blocks, slows or nudges the player.
- The player never needs to duck, weave, lunge or step back.

The intent is that the player can stand still, hold a pose and keep their
attention on the cube. A game that teaches the player to flinch has also taught
them to lose their balance.

## Aiming safety

- Fewer than 180° of arm movement is ever needed, at any point in a run.
- There is no physical action other than holding a pose and turning a small
  object. The game never asks for a throw, a swing or a fast movement.
- Nothing depends on how hard the player moves, or how fast they react. All
  difficulty comes from spatial judgement.

The game therefore has no arm fatigue budget and no fitness ceiling. The
physical demand is limited to holding the gun steady and turning the cube, which
is the lowest demand a VR action game can have while still being about the body.

## Play space

| Requirement | Value |
| --- | --- |
| Minimum play space | About 1.5 × 1.0 m |
| Standing space, recommended | 2.0 × 1.5 m |
| Seated | Fully playable, with no reduction in difficulty |

- The play space only has to fit an arm's reach in front of the player, because
  everything the game needs is held rather than walked to.
- The game asks nothing about the play space and puts nothing in front of the
  player before the first round: what it needs is an arm's reach, which the
  player already has. A standing-space warning belongs to the platform's own
  setup, not to a game whose board is held.

## Input variants

| Variant | Notes |
| --- | --- |
| Left or right handed | The gun starts in the right hand, and the other hand's trigger takes it; the cube can be held by either |
| One-handed | One hand can move the cube with its squeeze and turn it with its stick in turn, while the other fires the gun, with no loss |
| Steam Frame controllers | LT/RT retain the normal trigger actions. LB/RB are bound by BBVR's XR input map to the same per-hand action as LT/RT, so either switch fires or takes the gun. The raw bumper remains a separate input for other games and future rebinding |
| Seated | Fully supported: the cube is held, not reached for on a floor |
| Vibration | A level from silent to full, picked in the settings panel and saved with the profile. A level of zero drops every pulse before it reaches a controller |
| Render scale | 100%, 110%, 120%, 130%, 140% or 150% eye-buffer scale, picked in the settings panel and saved with the new `xr_render_scale` profile key. The current choice's cube is green so it is readable at a glance. Higher values sharpen the image at a higher GPU cost; Pico defaults to 150%, Steam Frame to 130%, and other targets to 120%. The change applies live |
| Foveated rendering | Steam Frame only: disabled, low, medium or high, picked in the settings panel and saved with the profile. Disabled is the default; the change applies live without restarting the XR session |
| Language | English, Simplified Chinese, Russian, Spanish, Portuguese, Japanese, Korean, German or Italian, each shown by its own name and picked in the settings panel. A launch with no profile to read opens in the matching system language when supported, otherwise English |
| Clear save | A confirmed destructive action that resets progress and run saves while keeping the presentation options; a centred HUD says the save was cleared |
| Reset settings | A confirmed action that restores the presentation defaults while keeping the chosen language and progress; a centred HUD says the settings were reset |

## Perception variants

- **Colour blindness.** Hit points are carried by the number a block wears as
  well as by its colour, and by the sound it makes, never by colour alone. Every
  block is the same size whatever state it is in, so size never has to be read
  at all. The game must be playable in monochrome.
- **Low vision.** A block's colour goes by how much material it has left rather
  than by how far away it is, and the aim line is drawn thick and bright enough
  to read against any container. The run panels belong to the container rather than being
  fixed to the view, so the player can bring them as close as their own eyes
  want them. Every word has a dark glyph-shaped outline so passthrough cannot
  erase its edge against the container; menu words use the heavier version of that
  stroke.
- **Hearing.** Every sound that carries gameplay information has a visual
  equivalent, because sound is a primary information channel here. The growth,
  the laser trigger, the pickup and the loss all have visible signals. The music
  and the effects have a level each, so the game can be made quieter — or
  silent — without losing a channel.
- **Touch.** The controller's buzz is the one channel that needs neither the
  eyes nor the ears, and it is the only one that can be switched off without
  losing anything: every word it says is also said in sound and light.
- **Language.** Every word the game shows is translated: both container panels,
  the settings and the end-of-run panel. `assets/strings.i18n.csv` is the source
  of truth; `draclyn assets` generates the typed keys and exhaustive locale
  match at build time. A locale column added to the CSV and to the locale enum
  must cover every key, so no screen can be left behind in the old one.
- **Language, before the player has picked one.** The screen that offers the
  language choices is itself written in the language in force, so the first
  launch asks the machine instead. A supported system language such as `ru-RU`,
  `es-419`, `pt-BR`, `ja-JP`, `ko-KR`, `de-DE` or `it-IT` selects that
  language; an unsupported language falls back to English. The player's own pick
  is what the profile holds from then on.
- **Motion sensitivity.** There is no artificial movement to reduce: nothing
  moves the player, and the camera goes where the head goes. What does move is
  a laser's beam, which sweeps a line in a fixed 0.24 s and then fades. The
  interface moves between a run and the panel over it by fading one layer at a
  time, 0.16 s each: a fade is not movement, and it is the one transition that
  does not have to cover the physical environment to hide the swap (see
  [11-menu-and-flow.md](./11-menu-and-flow.md)).

## Session length

- A run goes on until the container it fills has no empty cell, so how long a session
  is comes down to how much material the player clears per round: they control
  it by how hard they make each shot.
- There are no forced breaks, no timers and no interruptions between rounds.
- The menu button or a trip to the headset's Home/system menu pauses a run at
  any moment, mid-volley included, and puts the pause menu in its place. The
  pause holds the run exactly where it was — the clock and the container both
  stop — while the container and its run panels step out of view. Leaving
  mid-run, or mid-bounce, costs nothing but the wait, and the game returns where
  they left it when they come back. See
  [11-menu-and-flow.md](./11-menu-and-flow.md).
