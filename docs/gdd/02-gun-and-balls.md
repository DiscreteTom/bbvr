# 02 Gun and Balls

## The launch zone and the gun

- The launch zone is a marked area on the floor at the back of the room.
- The gun exists in the player's hand **only** while the player is standing inside the launch zone.
- Leaving the zone makes the gun disappear from the hand. This is the entire firing restriction: there is nothing to switch off, block or warn about, because the tool is simply not there.
- Re-entering the zone brings the gun back immediately, with no delay and no cost.
- The front face of the launch zone is the launch plane. Blocks that reach it end the run. Balls that cross it on the way back are collected.

The launch zone is deliberately small. It is a place the player has to return to, not a place they live in.

## Aiming

- The ball's direction is taken from the gun's orientation at the moment the trigger is pulled.
- The direction is then **locked**. It cannot be adjusted after the trigger is pulled.
- The gun can only be aimed into the room's forward hemisphere. Pointing it back into the player's own space is not possible.
- Two-handed aiming is steadier and therefore better. This is a deliberate reward for a stable stance, not a required input.

### Aim line

The gun projects a thin line along the shot direction.

- Default: the line runs straight from the muzzle, reflecting off any surfaces it meets, and stops at the first block it touches. It shows a limited number of reflections.
- Hardcore option: a short fixed-length ray with no reflections shown.
- The line never predicts past the first block impact, because everything beyond that point depends on blocks that are about to be destroyed.

The aim line exists so the game is about choosing a line rather than about wrestling with the input. Deciding *which* line is still entirely the player's problem.

## Firing

- One trigger pull fires the **entire magazine**. The player cannot fire a partial magazine.
- Balls leave the muzzle in a stream, one every fraction of a second.
- The muzzle position and the direction are fixed for the whole stream. Every ball starts from the same point and travels the same initial line.
- The muzzle sits in front of the player's hand and therefore behind the launch plane. A ball on its way out has not entered the room yet and passes through the empty space in between; only a ball travelling the other way is collected at the plane.
- Firing is uninterruptible. Once committed, the round plays out.

These rules are the whole shooting mechanic, and they are why a single aiming decision can carry an entire round.

## Ball flight

- **No gravity.** The room has none. Balls travel in perfectly straight lines.
- **No energy loss.** Reflections off surfaces and off blocks cost nothing. A ball is exactly as fast on its twentieth bounce as on its first.
- **Mirror reflections, normally.** A ball reflects off the face it struck, using that face's normal. Blocks with slanted faces are the exception, see [03-blocks-and-devices.md](./03-blocks-and-devices.md).
- **Balls do not collide with each other.** Balls pass through each other without interacting.
- **Balls do not collide with the player.** The player has no physical presence in the room, and a ball passing through them has no effect on either.

The last two rules are requirements, not simplifications. If balls collided with each other, a stream would destroy itself at the muzzle. If balls collided with the player, the player would have to dodge.

### Why the sealed room matters

Because the room is closed and the ball never loses energy, **a ball cannot be wasted by a clean miss.** A ball that misses everything keeps travelling and will eventually strike something.

Bad aim therefore costs efficiency, not the round. The player is never punished with a dead shot, only with a poor one.

## Hitting a block

- Each ball takes exactly **1 hit point** off a block per impact. Damage never scales with anything.
- The ball reflects off the block and keeps going.
- A single ball can damage the same block many times if its path returns to it. A ball fired perpendicular into a block with a parallel wall behind it will ping-pong and grind that block down repeatedly. This is intended: grinding one hard block flat is a legitimate strategy that costs the player the rest of the field.
- The ball does not stop, slow or vanish on impact.

## Ball collection

- A ball is collected when it returns to the launch zone: that is, when it crosses the launch plane travelling back toward the player.
- The ball fades out at the plane and returns to the magazine. The player never has to pick anything up.
- The round ends when the last ball has been collected.
- A ball is also collected once it has been in flight for its full lifetime, target 12 seconds, whether or not it found its way home.
- The ball dims over its final second, so the end of its flight is legible rather than abrupt.

The lifetime covers the case the anti-loop rule cannot: a ball ricocheting
inside a dense field is hitting things constantly, so the anti-loop timer never
fires, and without a lifetime the round would only end when that ball happened
to find its way home. The anti-loop rule in
[03-blocks-and-devices.md](./03-blocks-and-devices.md) covers the other stall — a
ball that is not hitting anything at all.

## Magazine

- The magazine starts at one ball.
- It grows by one ball every round.
- It grows by one more for every ball pickup collected.
- Ball pickups are guaranteed to appear in every generated layer.
- There is no maximum. The magazine grows for as long as the run lasts.

## Reading a shot

These are the intended shapes of high-skill play. Generation and device design should make all of them available.

1. **Threading** — hitting a gap so the stream passes through several layers before it first touches anything.
2. **Priming** — striking a laser first, so the damage it deals opens the gaps the rest of the stream then uses.
3. **Grinding** — pinning the stream against one high-value block to strip it down in a single round.
4. **Sweeping** — letting a scrambler fan the stream across a wide part of the field instead of drilling one line.

## The gun as an object

- The gun should read as a tool the player owns, not a floating interface element. It moves with the hand, has weight in its animation, and recoils slightly on each shot in the stream.
- The magazine is visible on the gun and drains as the stream fires.
- The gun has no other controls. There is no safety, no secondary fire and no mode switch.
