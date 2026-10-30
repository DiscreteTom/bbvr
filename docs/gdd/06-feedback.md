# 06 Feedback

## The core problem

The player cannot see the whole cube at once. One face is open, the field inside
it is up to ten cells deep, and during a shot their attention is on one part of
the cube at a time.

Every feedback decision exists to answer one question: **how does the player
know what just happened somewhere they were not looking?**

## Hit feedback

Every impact must be perceivable through at least two independent channels, so a
hit is never missed.

| Channel | Signal |
| --- | --- |
| Surface | The struck block flashes, or the struck closed wall face lights |
| Flash | A flash at the impact point |
| Score flight | A block-coloured cube leaves a damaged block and flies to the room score |
| Break burst | A short radial spray of sparks where a block loses its last hit point |
| Sound | A material-specific impact, pitch rising with the chain |

- Material determines the impact sound. Four clearly different families are
  enough, and the player learns what a shot is doing from sound alone.
- Impact pitch rises with each successive impact in one shot, so a long chain
  plays as a rising phrase. This is the cheapest way to make a good shot feel
  good.
- **The gun does not move on an impact.** The barrel kicks only on the moments
  the gun hand feels (see *What the hands feel* below), so a shot rattling
  around the cube leaves the gun steady in the hand: a hit that lands where the
  player is looking is seen and heard, not felt.
- A block the player is not looking at still announces itself: the flash at the
  impact point is drawn around the struck cell rather than on the block's own
  faces, so the block that was hit cannot hide it.
- A ball striking one of the five closed faces lights the face itself for
  0.14 s. Its glass shifts toward a subdued cool blue close to its own tint, and
  its frame and ribs glow softly. A wall has no separate impact-point marker:
  the face-sized change is enough, and avoids a bright flash in the headset.
  The wall takes no damage, so the read is entirely transient.
- The window is the one face with no hit read. It collides with nothing, and the
  stale-contact guard means an old physics contact cannot briefly light it.
- The flash is geometry, not a light. A light at the impact point would join
  every draw in the cube and make every lit fragment pay for each impact still
  in flight; a field that is being shot at has several.
- A block that breaks leaves a small white firework at its cell: bright sparks
  burst outward in every direction, slow quickly, and fade before they can
  reach far into the neighbouring cells. The burst belongs to the room, so it
  travels with the cube if the player is still working it. All sparks share one
  lifetime, so none is recycled back to the cell while a new round arrives.

## Shot and return bursts

- Every ball gets a short yellow spark burst as it leaves the muzzle. The
  sparks follow the locked shot direction, so a long volley reads as a stream
  of separate muzzle flashes rather than one flash for the trigger pull.
- Every ball also carries a short luminous trail through the path it has just
  flown. The menu ball uses the same trail, so the projectile stays readable
  against both the room and the floating menu cubes.
- A ball on its way home dims its body, glow and trail together. The menu's
  returning ball uses the same dimmed look, making the outbound and recalled
  states distinct without adding a new effect.
- Helper screens use the same ball feedback as the title. Their controls are
  one-hit-point cubes, so a shot, a hit and a return read identically whether
  the player is choosing *settings*, *back*, *continue* or *play again*.
- Every ball also gets its own short launch sound and controller tick as it
  leaves the muzzle. The title's single menu ball and a run's volley use the
  same feedback, so firing feels the same on both screens.
- A menu cube is struck with the run's block-impact sound. Shot, return and
  impact feedback are shared ball feedback, not menu-specific copies.
- Every ball gets a short blue spark burst at the muzzle when it comes home.
  The blue spray is radial, marking the catch without suggesting that another
  shot went out.
- A ball that was never fired gets no fire burst and no home burst. Calling a
  volley home therefore marks the balls actually in flight, not the unfired
  remainder of the magazine.
- Both bursts are brief and belong to the room's space. A normal stream can
  overlap two of them, but each stays compact enough to read as its own event,
  and the emitters are removed shortly after their particles finish.

## The window

The window is the round's most important piece of state, and it has to be
readable without being counted.

- The window's frame goes bright and its ribs stand aside; the five closed faces
  stay dark and ribbed.
- The change happens the instant the shot is fired, so the player sees the cube
  close around the shot they just took.
- While the player is aiming, the face the shot would enter by is the lit one.
  What the player is pointing at is what is open.
- The first block under the aim line wears a slowly pulsing translucent shell
  around its cell. The menu's targeted cube wears the same shell. This is a
  direct alpha-and-scale pulse rather than bloom, keeping the cue on every
  renderer the headset can use.

## The refused shot

The trigger is refused while the shot would leave the room, or while the muzzle
is already inside it (see [02-gun-and-balls.md](./02-gun-and-balls.md)), so the
player has to be able to tell before they pull, not only after.

- While the shot would be refused, the aim line is drawn in the room's own red
  instead of the shot's blue. The line is what the player is looking along
  anyway, so the answer arrives where their attention already is.
- A refused pull still makes a sound — the growth's knock — so a player who
  pulls without watching the line hears that no shot happened rather than
  hearing a shot go somewhere.
- A refused pull also says *why* on the readout: the run's numbers give way for
  a moment to a short line naming the refusal — aiming into the room, or taking
  the gun back out of it — and then come back. The red line answers a look; the
  warning answers a pull.

## Devices

Devices are not blocks, and they must not sound or look like blocks. Each device
needs a distinct, unmistakable identity: the player has to be able to hear a
laser trigger from behind their own head.

### Laser

A laser firing is the largest event in the game and should be staged like one.

- The impact that triggers a laser produces a beat of silence before the beam
  fires. A short pause is what makes the player look.
- The beam sweeps its full line rather than appearing instantly. Target: 0.24
  seconds end to end.
- Every block along the line gets the full impact read as the beam passes it, in
  sequence: its surface flashes, a white flash pulses around its cell, a small
  cube in the block's colour starts flying to the score, and the impact sound
  plays. The laser hit therefore reads the same as a ball hit, and the sequence
  shows the player which line was cleared.
- Ball and laser damage call the same block-hit feedback function. New feedback
  belongs in that function so the two damage sources cannot drift apart.
- The cube's lighting peaks on the firing and falls back as the beam fades.

### Ball pickup

- A pickup must read as desirable from a distance: white and bright, with its
  `+1` marker clear against the field.
- A pickup is the loudest single sound in the game. It should feel like an
  event even when the player was not looking at it.
- Collection sends a dimmed copy of the equipped ball travelling to the player,
  so the reward arrives rather than simply appearing in a counter. When the
  copy reaches the gun, it uses the same home burst, catch sound and controller
  tick as a ball returning from the room.

### Scrambler

- Nothing about a scrambled ball changes: it keeps its size, its colour and its
  speed, because every ball in the cube is the same ball. The turn it takes —
  always into the field, never back out of the window — and the warble are what
  say it has been scattered.
- When the cube has to intervene, the player should read it as the cube helping,
  not as a bug or a punishment.
- The spawned scrambler appears with a clear effect at the place it is created,
  on the ball's path.

## The sound of the cube

Because the player's attention is narrow, sound is a navigation tool, not
decoration.

| What | Why |
| --- | --- |
| Ball fired | The block-impact knock played slightly higher and faster, with a little pitch stray so each ball is distinct |
| Impact | One voice, strayed and rising: the phrase says how the shot is going, and where it lands says what it is working on |
| Closed face | The same impact voice as a block, in the same rising phrase: a bounce off the cube is an impact the player hears |
| Ball home | A short, unmistakable catch, so the player knows the round is over; the menu's returning ball uses the same sound |
| Call home | One rising tone, the loss's own shape the other way up: the volley gathering back to the player, never a shot going away |
| Growth | A single heavy mechanical sound, identical every round |
| Refused trigger | The growth's own knock, borrowed: the shot did not happen, and it must not sound like one that missed |
| Laser | The beam sweep is the loudest event in the game |
| Loss | One falling tone, and then nothing |

The growth sound is the most important single sound in the game. It is the
beat of the run, and the player should be able to feel how fast the field is
advancing by ear alone.

The refusal is the one sound that is a copy: a trigger pull the room will not
take makes the growth's knock, so the player hears the game say no rather than
hearing a shot go somewhere.

The whole soundtrack is synthesised: a shot, an impact, a shatter, the growth, a
laser, a pickup, the loss tone, the scrambler's warble and the call home.

The music is the one exception: it is a shipped track rather than a synthesised
sound, it is the only sound that is not the cube's, and it belongs to the
session rather than to a shot (see [12-music.md](./12-music.md)).

## What the hands feel

The controller is a feedback channel of its own, and the only one that reaches
the player with their eyes already on the cube. It is used sparingly: only the
moments the gun hand is struck are felt, and they are felt in the hand holding
the gun. Everything else the game does is left to the sound and the light.

| What | The buzz |
| --- | --- |
| Ball fired | One short tick in the gun hand for every ball leaving the muzzle |
| Ball home | A tick as the ball lands back in the gun |
| Pickup collected | A tick as the `+1` is taken — one more ball for the round to come |

**The gun and the hand are the same moment.** Every buzz has a matching kick of
the barrel, and every kick a matching buzz: they are one value, applied in one
place, so what the player sees in the gun and what they feel in the hand never
say different things. Turning the vibration down silences the hand and leaves the
kick, since the gun's own movement is part of how it looks.

Firing and a ball coming home use the same brief pulse. A volley therefore
ticks once for each ball, and the menu's one ball uses both the same firing
feedback and the same catch feedback as a run's ball.

The other hand does not buzz, and no other moment does either. A volley that
lands a dozen impacts is heard, not felt: the hands stay quiet so the buzz keeps
its meaning — a shot that went out, a ball that came back, and a pickup that won
the next one.

## Placing the sound

- Impacts are placed at the cell that was hit and panned between the player's
  ears, in the cube's own space: a hit on the left of the cube arrives on the
  left. The cell is turned into the play space by wherever the player is holding
  the cube, so the sound follows the object.
- A bounce off the room's own face has no cell to be placed at — a wall is not a
  cell — so it is placed where the ball met the wall. It wears the impact voice
  and shares the frame's budget, which is what lets a shot that is only ringing
  off the cube still read as a shot.
- Hits are budgeted per frame. One shot can hit a dozen blocks, and they must not
  swamp everything else in the same instant.

## The end of a round

A round ends when the ball is back in the gun after touching a block or reaching
a device. That moment needs to be clearly marked so the player knows the round
is over rather than paused.

- The catch is audible.
- The growth follows immediately, with the round's blocks arriving in whichever
  cells the room had empty.
- Each arriving block grows from a small seed to its full cell size in 0.28 s,
  with most of the size arriving early. The gun is held: no trigger shot, aim
  line or target highlight appears until the last block finishes growing.
- The growth's sound is identical every round: the beat the run is counted in.
- A volley that only bounces off the walls leaves the round open. Its last catch
  uses the ordinary home feedback, with no growth sound or scatter, because the
  player still has the same round to retry.

## The end of a run

A run ends at the scatter that takes the last empty cell, which is when the room
is full of blocks and devices. The player reads how close that is off the field
itself: the room's free cells are visible, and they are the run's clock.

There is no extra warning and no countdown: the room filling is the one signal,
and it is the same one the player has been reading all run. When it is full, the
cube stops. The light drops, the sound cuts to nothing, and the field freezes.
Then the summary appears.

The summary is summoned in front of the player and then left standing in the
world. It does not ride the head: looking around does not carry it along, so the
player reads it the way they read the room, not the way they read a label on
their face.

The loss presentation must not read as a punishment or a joke. Nothing shakes,
nothing mocks, nothing explodes. The field simply ran out of room, and the
summary sets the run against the machine's leaderboard: a number to beat, and
the list of the runs it is measured by.

## The room's light

- The key light is a lamp in the player's own space, not a part of the room:
  it follows the level heading of the XR origin/head and shines toward the
  room. The face the player is looking at is the lit face; turning the room or
  looking around carries side and back faces into the darker part of the light
  rather than moving the light independently.
- The environment fill and reflections use that same frame. Whether the player
  turns the room with a hand or a stick, every surface light evaluates against
  one player-relative basis instead of mixing a moving key with a room-fixed
  fill.
- The light carries the run's state as much as its look: it is steady while the
  run lasts, and it drops when the field runs out of room.

## What the player reads

- The cube is the interface: the window, the field, the ball and the gun are all
  physical objects. Nothing is fastened to the player's view.
- A block wears its hit points on the three faces the player can see — one per
  axis — so what a shot left behind is read off the block itself, wherever the
  player is looking from, rather than off a counter. A face nothing can read
  draws no number: one the player is looking along, and one the block next door
  is against.
- A ball pickup wears a `+1`, so the one target that grows the magazine is never
  mistaken for a laser or a scrambler. The marker stands on the ball's own
  surface, square on to the player's line of sight: the ball is always behind
  the text and the text is always read head on, whatever the room is doing.
- The aim line disappears the moment the trigger is pulled.
- A shot leaves a paler copy of the gun on the spot it was fired from, so a
  player whose hand has already moved on can still see where the volley left
  from — the marker is up for as long as the volley is still leaving the muzzle,
  and no longer.
- How many balls are in the gun and in the round's magazine is worn on the gun,
  above the barrel as `remaining/total`. It is the readout the run's whole power
  curve is about. A pickup raises the total only on the frame it reaches the
  gun, together with its catch feedback, showing the temporary `+1` before it
  joins the next round's magazine. The remaining side counts down one ball at a
  time as the stream leaves and back up as each ball is caught.
- The run's numbers — the round, the score and how long the run has been going —
  are on a panel riding each of the player's hands, one apiece, standing in the
  **web between the thumb and the index finger**: the crook a hand closed around
  the gun's grip leaves open, which is where that hand looks back at the player.
  The run is read by glancing down at the hand that is already holding the gun,
  with no wrist turned for it, and either hand will do.
- The panels move and turn with the hands, standing in the web and clear of the
  barrel the gun is drawn with: reading one costs a glance, not a turned wrist.
  It is an object with a place in the room, not a label on the player's face, and
  nothing the player has to read ever follows their head.
- Turning the hand over puts the readout away, so its back is the same slate as
  its front and never the numbers mirrored: a world panel is a card, and this
  one's back is a flat fill of the panel's own slate rather than the canvas drawn
  from behind.
- The panel is the whole of the interface, and it is deliberately thin: the
  round, the score and the run's own timer, and nothing else but the controls.
  Its slate is 90% opaque in both views, so passthrough cannot soften the
  contrast around the glyphs.

- A second score readout stands above the room itself, showing
  `standing +this-round` (for example `100 +123`). While this round's gain is
  zero, it shows only the standing score rather than a `+0` suffix. Its bottom
  centre is the base anchor: that point stays on the world-space vertical above
  the room centre, on the sphere circumscribing the cube, while the panel grows
  upward from it. It turns square-on to the camera instead of inheriting the
  room's rotation. Turning the room therefore never carries the scoreboard
  around to its side or rolls the text.
- Every hit point removed from a block, whether by a ball or a laser, starts a
  small cube in the struck block's colour on the visible side of the cell. It
  tumbles, first scales up, then scales down and fades while flying to the score
  panel. Its lit PBR material matches the field's blocks; only its alpha changes
  for the fade. The panel holds that point back until the cube lands, then adds
  one to its displayed score and pulses the score text up before settling it
  back down. Multiple impacts keep their own cubes and arrive independently, so
  the displayed score advances one point at a time.
  The timer counts *up*, from the moment the run starts: it is a measurement of
  the run, not a budget to spend, and it goes on rising while the player thinks.
  There is no countdown to the end of the run, no name for the window, no
  magazine and no state word. A run has no round limit — it lasts while the room
  has an empty cell — so there is nothing to count down to, and what is left in
  the cube and in the gun is read off the cube and the volley themselves.
- The panel carries the game's controls under the numbers, in three rows: the
  trigger fires the gun in hand and the empty hand's trigger takes it; `A` swaps
  between the opaque VR view and AR passthrough, where the real room shows
  through around the cube, and `B` calls every ball of the volley home; the
  system button's long press recentres the play space and brings the room back;
  and either stick is the only way to turn the room while squeeze moves it. So
  the game can be played without being told anything and without a tutorial.
- The numbers are written there because the physical alternatives are not built
  yet. The end state replaces the panel with objects in the room.
