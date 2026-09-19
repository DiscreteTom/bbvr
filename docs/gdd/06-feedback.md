# 06 Feedback

## The core problem

The player cannot see the whole room at once. The field is up to seven metres deep, the player is looking at the near face of it, and during a shot their attention is on one part of the room at a time. Later in a run the player may also be standing inside the field, surrounded by geometry.

Every feedback decision exists to answer one question: **how does the player know what just happened somewhere they were not looking?**

## Hit feedback

Every impact must be perceivable through at least two independent channels, so a hit is never missed.

| Channel | Signal |
| --- | --- |
| Hit point number | Jumps and decrements |
| Surface | Cracks spread, the block flashes |
| Light | A flash at the impact point, and a brief brightening of the ball's trail |
| Sound | A shape- and material-specific impact, pitch rising with the chain |
| Gun | A short pulse in the hand holding the gun |

- Material determines the impact sound. Four clearly different families are enough, and the player learns what a shot is doing from sound alone.
- Impact pitch rises with each successive impact in one stream, so a long chain plays as a rising phrase. This is the cheapest way to make a good shot feel good.
- The gun's pulse is the player's only direct physical confirmation that the stream is still alive. It should be tied to impacts, not to firing, so the player can feel whether the shot is connecting.

## Devices

Devices are not blocks, and they must not sound or look like blocks. Each device needs a distinct, unmistakable identity: the player has to be able to hear a laser trigger from behind their own head.

### Laser

A laser firing is the largest event in the game and should be staged like one.

- The impact that triggers a laser produces a beat of silence before the beam fires. A short pause is what makes the player look.
- The beam sweeps its full line rather than appearing instantly. Target: 0.3 seconds end to end.
- Every block along the line flashes as the beam passes it, in sequence, so the player can read which line was hit.
- The room's lighting peaks on the firing and falls back as the beam fades.

### Ball pickup and coin

- Both should read as desirable from a distance: brighter than everything around them, and gently moving.
- Collection sends a visible object travelling to the player, so the reward arrives rather than simply appearing in a counter.
- The ball pickup is the loudest single sound in the game. It should feel like an event even when the player was not looking at it.

### Scrambler

- Its effect must be immediately visible: the affected ball changes direction with a visible distortion, and its trail changes colour for the rest of its life.
- The player must always be able to tell which ball was affected and which were not.

### Anti-loop scramblers

When the room has to intervene, the player should read it as the room helping, not as a bug or a punishment.

- The spawned scrambler appears with a clear spawn effect at the place it is created, on the ball's path, in front of the player.
- It plays the normal scrambler sound, so it is recognizably the same device.
- There is no error tone, no warning text and no change to the score. The round simply continues.

## Scheduled events

The run has one predictable event: the spike layer, generated on every round divisible by ten.

- A spike layer must be recognizable as one from several rounds away, by the density and the shade of the material in it.
- When it arrives, it gets the same solo entrance as a new block type, at a larger scale.
- Its impact sounds sit at a lower register than normal material, so the player can hear that the shot is doing expensive work.
- There must be no other scheduled event in the game. One rhythm that the player can count is worth more than several they cannot.

## The sound of the room

Because the player's view is narrow, sound is a navigation tool, not decoration.

| Information | How sound carries it |
| --- | --- |
| Left and right | Standard stereo placement |
| Near and far | Distance attenuation, with a slight low-pass on distant impacts |
| Inside the field | Impacts the player cannot see are louder and more present than they would be visually, so they pull attention |
| Block type | Material families |
| Field advance | A single heavy mechanical sound, identical every round, so the player never has to look to know it happened |

The field advance sound is the most important single sound in the game. It is the metronome of the run, and the player should be able to feel where they are in the countdown by ear alone.

## Balls passing the player

The player can stand inside the field, and balls pass through them. A ball passing close to the head is the most intense sensation the game can produce.

Design intent, for later:

- A short, sharp whoosh with a strong directional component as a ball passes close to the head.
- Intensity scaled by how close it came.
- No other reaction: no shake, no blur, no flinch feedback that would encourage the player to move out of the way.

This is a polish item, not part of the first playable build. See [09-scope.md](./09-scope.md).

## Round endings

A round ends when the last ball is collected. That moment needs to be clearly marked so the player knows the round is over rather than paused.

- The return of the last ball is audible and visible as the magazine refills.
- The field advance follows immediately after.
- If the round dealt no damage at all, the impact silence is replaced by a single flat, dull tone. No other penalty and no other signal.

## The loss

The room stops. Lights drop to the floor marking, the sound cuts to nothing, and the field freezes. Then the summary appears.

The loss presentation must not read as a punishment or a joke. Nothing shakes, nothing mocks, nothing explodes. The machine simply stopped, and the summary gives the player a number to beat.

## Interface rules

- No floating panels, no HUD attached to the view, and no score visible during a round.
- The magazine is represented by physical balls: in the gun, and in the rack beside the launch zone.
- The aim line is the only overlay in the game. It is thin, dim, and disappears the moment the trigger is pulled.
- Almost all information is delivered in the room itself or through sound. The player should be able to play without ever reading a number that is not printed on a block.
