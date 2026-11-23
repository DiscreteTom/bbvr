# 08 Balls and the Magazine

## The magazine

- The magazine starts at one ball.
- Rounds carry a ball pickup while the run is below its maximum. Striking it
  adds one ball.
- The extra ball is live from the next round.
- The magazine holds at most 99 balls, and there is no way to lose a ball.
  Starting from one, the run generates 98 pickups and then stops scattering
  them; pickups still waiting in the container count toward the limit.
- One trigger pull fires the whole magazine along one locked line.
- The count is worn on the gun, not on the container panels, as `remaining/total`:
  balls still in the gun over the round's magazine. The pair
  updates one ball at a time as the stream leaves and as the balls return. The
  total temporarily includes the `+1` from a pickup when that pickup reaches
  the gun, then keeps it permanently when the round ends.
- The count never leaves the gun. On the title, pause, summary, settings,
  gallery, leaderboard and credits screens the menu ball and its return are the
  magazine, whose maximum is one: `1/1` while ready, `0/1` while the ball is out,
  and `1/1` when it is caught.

The magazine is the run's power curve and its only one. Everything the player
gains as a run goes on is more balls on the same line, which is why the pickup
is the thing worth routing a shot for.

## What a ball type is

A ball type has five properties: **model**, **size**, **speed**, **weight** and
**description**.

The rule that holds the whole system together: **every ball deals exactly 1 hit
point per impact, always.** Size and speed change how a ball travels, never how
much damage it does, and nothing changes the magazine.

There is no shop and no currency: the player earns catalogued balls by finishing
the tutorial, first entering an arcade results screen, reaching round 50 in
endless mode, breaking the title or breaking the 3-HP engine block in the
credits. The gallery holds the full catalogue and the equip choice; there is
still only one ball equipped for a run.

The starting white ball is 42 mm at 1.8 m/s. The catalogue adds a 26 mm Pebble,
50 mm Drift, 34 mm Dart, 98 mm BB, and the 46 mm black Draclyn ball. Their
unlock conditions and descriptions are in
[13-gallery-and-content.md](./13-gallery-and-content.md).

### Size

Size decides exactly one thing: **which gaps the ball can fit through.**

- Size does not change speed, bounce behaviour, damage, or how the ball comes
  home.
- The cube is a grid with discrete openings, so a ball can only pass through a
  gap wider than its own diameter.

| Size | Fits through | Character |
| --- | --- | --- |
| Small | Any gap, including a single empty cell | 26 mm: threads the narrowest tunnels in the field |
| Standard | Single-cell gaps | 42 mm: the balanced starting ball |
| Large | Only gaps two cells wide or more | 98 mm: needs the field to have been opened up first, and sweeps more of it as it travels |

This is a real trade in both directions. Small balls reach places nothing else
can, which matters most when the field is dense. Large balls depend on gaps that
have already been opened, so they reward a run that is going well and punish one
that is not.

### Speed

Speed is a pacing property, not a power property, and this is deliberate.

Because there is no gravity and no energy loss, a ball's path depends only on
the geometry it meets, never on how fast it is travelling. Two balls of
different speeds fired along the same line follow the same path, hit the same
blocks in the same order, and deal the same total damage in the round. The only
thing that changes is how long the round takes in real time.

| Speed | Effect |
| --- | --- |
| Slow | Long, readable rounds where the player can follow one ball by eye |
| Standard | Baseline |
| Fast | Short rounds; the volley becomes a blur and the player reads the outcome rather than the balls |

Speed therefore changes how the game feels and how long a session lasts, and it
never changes how well the player does.

### Weight

Weight is the strength of the ball's shot and home vibration in the gun hand.
It is shown in the gallery as a multiplier where the standard ball is `1.00`.
The gallery descriptions call this property **weight**:

| Weight | Effect |
| --- | --- |
| Light | Softer controller pulses: easier on the hand and less tactile feedback |
| Standard | The white ball's baseline pulses |
| Heavy | Stronger pulses, making the ball feel larger and more physical |

Weight never changes damage, size, speed or flight. The catalogue's multipliers
run from `.55` for the Pebble to `1.90` for the BB ball.

### Appearance

Purely cosmetic: the sphere's colour and size, the material, and the sound
family of the impacts. Every catalogue ball is one unadorned sphere with no
extra blocks, bands, rails or other decoration. A selected ball keeps that
sphere in play, on the title and helper-screen menu ball, in the recalled
return, and on a collected `+1` pickup's flight home.

## Design rules for the catalogue

- No ball is strictly better than the standard ball. Every difference must carry
  a real cost.
- Damage per impact is never for sale and never changes.
- The magazine is never for sale: it grows by playing, not by paying.
- Ball size and speed must both be readable from the ball itself: the container panels
  carry the run's numbers and controls, not the catalogue's statistics.
