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
| Surface | The struck block flashes |
| Flash | A flash at the impact point |
| Sound | A material-specific impact, pitch rising with the chain |
| Gun | A short pulse in the hand holding the gun |

- Material determines the impact sound. Four clearly different families are
  enough, and the player learns what a shot is doing from sound alone.
- Impact pitch rises with each successive impact in one shot, so a long chain
  plays as a rising phrase. This is the cheapest way to make a good shot feel
  good.
- The gun's pulse is the player's only direct physical confirmation that the
  shot is still connecting. It is tied to impacts, not to firing.
- A block the player is not looking at still announces itself: the flash at the
  impact point is drawn around the struck cell rather than on the block's own
  faces, so the block that was hit cannot hide it.
- The flash is geometry, not a light. A light at the impact point would join
  every draw in the cube and make every lit fragment pay for each impact still
  in flight; a field that is being shot at has several.

## The window

The window is the round's most important piece of state, and it has to be
readable without being counted.

- The window's frame goes bright and its ribs stand aside; the five closed faces
  stay dark and ribbed.
- The change happens the instant the shot is fired, so the player sees the cube
  close around the shot they just took.
- While the player is aiming, the face the shot would enter by is the lit one.
  What the player is pointing at is what is open.

## The refused shot

The trigger is refused while the shot would leave the room, or while the muzzle
is already inside it (see [02-gun-and-balls.md](./02-gun-and-balls.md)), so the
player has to be able to tell before they pull, not only after.

- While the shot would be refused, the aim line is drawn in the room's own red
  instead of the shot's blue. The line is what the player is looking along
  anyway, so the answer arrives where their attention already is, and the same
  red means "as far as it goes" on the walls the field has reached.
- A refused pull still makes a sound — the growth's knock — so a player who
  pulls without watching the line hears that no shot happened rather than
  hearing a shot go somewhere.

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
- Every block along the line flashes as the beam passes it, in sequence, so the
  player can read which line was hit.
- The cube's lighting peaks on the firing and falls back as the beam fades.

### Ball pickup

- A pickup must read as desirable from a distance: brighter than everything
  around it, and the only green thing in the cube.
- A pickup is the loudest single sound in the game. It should feel like an
  event even when the player was not looking at it.
- Collection sends a visible object travelling to the player, so the reward
  arrives rather than simply appearing in a counter.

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
| Impact | One voice, strayed and rising: the phrase says how the shot is going, and where it lands says what it is working on |
| Closed face | A flat, dull thud, so the player can tell a bounce off the cube from a hit on a block |
| Ball home | A short, unmistakable catch, so the player knows the round is over |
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

The whole soundtrack is synthesised: an impact, a shatter, the growth, a laser,
a pickup and the loss tone.

## Placing the sound

- Impacts are placed at the cell that was hit and panned between the player's
  ears, in the cube's own space: a hit on the left of the cube arrives on the
  left. The cell is turned into the play space by wherever the player is holding
  the cube, so the sound follows the object.
- Hits are budgeted per frame. One shot can hit a dozen blocks, and they must not
  swamp everything else in the same instant.

## The end of a round

A round ends when the ball is back in the gun. That moment needs to be clearly
marked so the player knows the round is over rather than paused.

- The catch is audible.
- The growth follows immediately, with the new plane arriving on whichever face
  the field found room on.
- The new plane's sound is identical every round: the beat the run is counted
  in.

## The end of a run

A run ends at the growth that finds nowhere to go, which is when the field has
grown up against all six walls of its own room and holds no gap. The cube says
how close that is without ever stating it.

- Every face of the inner room the field's box has reached is drawn as a
  semi-transparent red sheet on the inside — one cell in from the glass, exactly
  where the field stops. The field never touches the room's own wall, so the
  *inner* face lights, not the glass.
- The walls light one at a time as the field fills toward them, so the six of
  them read as a countdown from any angle, without a number and without the
  player having to count planes.
- The window keeps its own look: the wall is drawn on the inner room's face
  rather than on the glass, so a face that is also the round's window still
  reads red from inside while its glass stays clear.

When the sixth wall is red, the cube stops. The light drops, the sound cuts to
nothing, and the field freezes. Then the summary appears.

The summary is summoned in front of the player and then left standing in the
world. It does not ride the head: looking around does not carry it along, so the
player reads it the way they read the room, not the way they read a label on
their face.

The loss presentation must not read as a punishment or a joke. Nothing shakes,
nothing mocks, nothing explodes. The field simply ran out of room, and the
summary gives the player a number to beat.

## The room's light

- The key light is a lamp in the player's own space, not a part of the room:
  turning the cube turns the cube under the light, so the lit side of the field
  never swings around with the player's hand.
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
- How many balls the player has is worn on the gun, above the barrel: the one
  number that is read while aiming, and the one the run's whole power curve is
  about.
- The run's numbers — the round, and the score — are on a panel riding the hand
  the gun is not in. The player raises that hand to read them and lowers it to
  put them away.
- The panel moves and turns with the hand, held out in front of it rather than
  above it: it is an object with a place in the room, not a label on the
  player's face. Nothing the player has to read ever follows their head.
- The panel is the whole of the interface, and it is deliberately thin: the round
  and the score, and nothing else but the controls. No countdown to the end of
  the run, no name for the window, no magazine and no state word. A run has no
  round limit — it lasts while the field has somewhere to grow — so there is
  nothing to count down to, and what is left in the cube and in the gun is read
  off the cube and the volley themselves.
- The panel carries the game's controls under the numbers — trigger fires,
  squeeze grabs the cube, `A` / `X` swaps the hands, `Y` puts the room back in
  front of the player, and `B` swaps between the opaque VR view and AR
  passthrough, where the real room shows through around the cube — so the game
  can be played without being told anything and without a tutorial.
- The numbers are written there because the physical alternatives are not built
  yet. The end state replaces the panel with objects in the room.
