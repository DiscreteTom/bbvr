# 09 Scope

## First playable build

The goal of the first build is to answer one question: **is turning a cube room
to choose which face to shoot into, and watching a volley find its way back out,
actually interesting?**

In:

- The cube: equal on every axis, held and turned by either hand, with one face
  open and five that bounce.
- The gun, the aim line into the cube, and the rule that the face the volley
  enters by becomes the window for the round.
- One trigger pull firing the whole magazine along one locked line, as a stream.
- Ball flight with no gravity, no energy loss and mirror reflections inside and
  outside the cube, and no ball-to-ball collision.
- Balls coming home to the gun, the ball's own flight clock, and the round
  ending when the last one is back in the gun.
- The ball pickup: one guaranteed in every generated plane, worth one more ball
  from the next round, and flying to the player when struck.
- The field growing out of a solid seed core, one plane per round, onto any face
  that still has room, never as a solid wall.
- The run ending when the field has filled the cube, and the score being final.
- The plane-based hit point curve, including spike planes every sixth round.
- Full cubes, and cut cubes once the design brings them in.
- One device besides the pickup: the laser, all three variants.
- Scramblers as generated plane content.
- The anti-loop scrambler intervention.
- Synthesised sound: impacts with a rising phrase, the growth thud, lasers,
  pickups and the loss tone, placed in the cube's own space.
- Score, the end-of-run summary, and a restart in under three seconds.
- A temporary HUD line standing in for the readouts that have no physical form
  yet.
- Cut cubes: one corner sliced off, and the ball deflected at an angle when it
  reaches the cut.
- Ball trails, and a scrambled ball that changes colour for the rest of its life.
- A laser's beam sweeping the lines it cleared, and a collected pickup flying to
  the player.
- A clear-the-area screen before the first round of a sitting.
- Either hand can aim the gun, and either hand can hold the cube.
- A settings panel for the aim line (reflected or short), its width and
  brightness, the laser sweep time, and how much light the cube's events add.
- The solo entrance a new type gets: one of them arrives alone in front of the
  field, stops, and joins it, with a spike plane staged at a larger scale.
- Four material families, each with its own impact and shatter, spike material
  one register lower, and a look of its own for every ball type.

Out:

- Coins and the shop. There is no currency in the game yet.
- Balls other than the standard one.
- Blocks that print their own hit points.

## Third phase

- A shop and a currency, if the game needs a meta layer.
- Additional device types.
- More ball appearances and impact sound families beyond the first catalogue.
- A physical alternative to the HUD line.

## Constraints that apply to every phase

- No win condition is ever added. The run ends when the cube fills, and that is
  the only ending.
- Nothing ever retreats. The field only grows.
- Damage per impact stays at 1 forever.
- The player always has at least one ball, and the magazine has no maximum.
- The cube is never bigger than something the player can hold and turn.
- No artificial movement is ever added to the player.
- Nothing may be added that makes the player want to dodge.
- No other game title appears in the build, the store page, or these documents.
