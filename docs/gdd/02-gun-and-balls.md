# 02 Gun and Balls

## The gun

- The gun is in the player's hand for the whole run. There is no zone to stand
  in and nothing that takes it away.
- The gun stays in the hand the player keeps it in until the other hand's
  trigger calls for it. Taking hold of the cube is a squeeze and nothing else:
  it never passes the gun to the other hand.
- At the start of a run the gun is in the right hand.
- A round starts on the trigger: the gun hand's own trigger, and nothing else.
  The face buttons are the game's other verbs: tapping `A`, `B`, `X` or `Y`
  swaps between VR and AR passthrough on every screen, while holding any of them
  for 0.6 seconds calls the volley home. A long press is consumed by the recall,
  so letting go does not also swap the view. None of the face buttons fires or
  confirms a menu. The headset's system-button long press is the separate
  play-space recenter.
- The other hand's trigger takes the gun. That pull is spent on the handover and
  does not fire; the next pull from the hand now holding the gun does. There is
  no separate hand-swap button.
- Handover works in every phase. On the title, pause, settings and every other
  menu screen, the empty hand's trigger still takes the gun; that pull is spent
  on the handover and does not select or confirm anything. The next pull from
  the new gun hand operates the interface.
- The hand not holding the gun carries one small pale cube at its controller's
  grip pose, so its position stays legible beside the gun. The cube is a visual
  marker with no collider and cannot be hit by a ball, laser or menu ray.
- The gun can be pointed anywhere the arm can point, but it only fires into the
  container from outside it: a trigger pull whose line would leave the cube, or one
  made with the muzzle already inside the cube, is refused, and nothing is spent
  on it.

The gun exists to make the shot physical, not to be a resource. It is always
there, always loaded, and never the reason a round fails.

## Aiming

- The ball's direction is taken from the gun's orientation at the moment the
  trigger is pulled.
- The direction is then **locked**. It is not re-read for the rest of the
  volley, however the hand moves.
- Two-handed aiming is steadier and therefore better. This is a deliberate
  reward for a stable stance, not a required input.

### Aim line

The gun projects a thin line along the shot direction.

- Default: the line runs from the muzzle, through the window, reflecting off the
  cube's closed faces inside and outside it, and stops at the first block it
  reaches. It shows a limited number of reflections.
- A device does not stop the line, exactly as it does not stop a ball: the line
  runs through it and carries on to whatever stands behind.
- Hardcore option: a short fixed-length ray with no reflections shown.
- The line never predicts past the first impact, because everything beyond that
  point depends on blocks that are about to be destroyed.
- The first block under the line carries a softly pulsing shell in the aim
  colour. The pulse is alpha and size only, not bloom, so it remains visible on
  the OpenGL headset renderer. The floating menu's targeted cube uses the same
  cue.

The aim line exists so the game is about choosing a line rather than about
wrestling with the input. Deciding *which* line is still entirely the player's
problem.

## The window

This is the rule the whole game turns on.

- Firing at the cube opens the face the shot goes in through. That face is the
  **window** for the round.
- The window is the only way into the cube and the only way out of it.
- The other five faces are closed. A ball bounces off them from inside and from
  outside alike.
- The window stays where it is for the whole round, even if the player moves the
  gun or turns the cube afterwards. A ball already in flight is playing by the
  rules it started under.
- The next round opens whichever face the next shot is aimed at.

Consequence: a ball can never leave the cube except through the face the volley
came in by. Every shot is a path that starts and ends at the same square of the
cube's surface, and how much of the cube it covers on the way is the shot.

## The cube from outside

- The cube is a physical object in the play space, and the ball is fired at it
  from outside.
- The shot comes from outside the container: the trigger is refused unless the muzzle
  is outside the cube and the line goes into it, so no ball is ever fired off
  into the play space, and none is ever fired from inside the container. A shot can
  be wasted by geometry, never by arithmetic.
- A ball bounces off the outside of the closed faces, which means the outside of
  the cube is a mirror too. Banking a shot off the outside into the window is
  allowed and occasionally useful.
- A ball out there is on its way in or on its way home. A bounce that leaves it
  on a line that misses the container is the one dead end: it is called home, because
  there is nothing out there to hit.

## Firing

- One trigger pull fires the **whole magazine**.
- The shot has to go into the container, from outside it. A pull that would send the
  line past the cube and off into the play space, or one made with the muzzle
  already inside the cube, is refused: no ball leaves the gun, and the round is
  still the player's to take. The aim line turns red while the shot would be
  refused, and the pull answers with the knock the growth makes, so a refused
  pull is both seen and heard.
- The muzzle and the direction are locked at the moment of the pull, and every
  ball of the volley starts from the same point along the same line.
- The balls leave in a stream: one every 0.12 seconds, so a full magazine reads
  as a burst rather than as a wall arriving at once.
- The held hand's trigger does nothing until the volley is over. There is no
  partial magazine and no second trigger pull in a round. The other hand's
  trigger can still take the gun while the volley is out.
- Firing is uninterruptible. Once committed, the round plays out.
- A volley that only bounces off the container's closed faces touches nothing in
  the field. When its last ball comes home, the round stays open: nothing is
  scored, the field does not grow, and the player may fire the next attempt.

## Ball flight

- The flight is simulated: the engine's 3D physics world flies the ball, and the
  cube's own space is that world's space. Turning the cube turns the physical
  world with it, so a ball in flight is exactly where it was in the container.
- **No gravity.** The cube has none. Balls travel in perfectly straight lines.
- **No energy loss.** Reflections off faces and blocks cost nothing. A ball is
  exactly as fast on its twentieth bounce as on its first — the engine's bounces
  are very nearly elastic, so the rules check a ball's speed twice a second and
  put it back if it has really drifted.
- **The field's own boundary is not a surface.** The field fills the container's
  inner layer, and the boundary of that layer is nothing at all: a ball crosses it
  exactly as it crosses any other empty cell face. Only the container's own six faces
  and the blocks turn a ball around, so a ball always has the container's clear outer
  layer to fly in, however full the field is.
- **Mirror reflections.** A ball reflects off the face it struck, using that
  face's normal. Every face in the cube is flat and aligned with the grid, so a
  mirror angle is the only angle there is; the ball has no spin to carry into
  the next bounce.
- **Balls do not collide with each other.** They pass through one another, which
  is what lets a stream share one line without destroying itself at the muzzle.
- **Balls do not collide with the player.** The ball is inside the cube and the
  player is outside it.
- **Width is real.** A ball is a sphere of its own diameter in the container, so it
  fits through the openings its own size fits through — and a ball wedged in a
  pocket of the field stays there until it grinds its way out or finds the
  window.
- Every ball leaves a short, fading 3D trail through the positions it has just
  flown. It is a crossed ribbon whose head is half the standard ball's radius on
  either side of its line, tapers to a fine tail and fades out; it follows the
  ball's own colour, and is present in the menu's one shot as well as a run's
  volley.

### Why the closed box matters

Because five of the six faces mirror and the sixth is the way home, a ball
inside the cube cannot be lost. Every shot resolves: the ball either finds the
window or runs out of time and comes home anyway.

That is what makes a bad aim merely inefficient rather than fatal. The player is
never punished with a dead round, only with a thin one.

### The straight shot is the boring shot

A ball fired perpendicular into a face bounces off the far wall and comes
straight back out of the window: one hit, and home. A ball fired across the cube
at an angle keeps its path for much longer and crosses far more of the field.

Nothing in the game punishes the perpendicular shot, and nothing has to: it is
its own punishment.

## Hitting a block

- An **impact** is a contact: the engine announces it the step a ball and a
  block begin touching and reports its end the step they part, and one contact —
  enter to exit — takes exactly **1 hit point** off the block, however many
  physics steps the ball spends in it. Damage never scales with anything, but
  the number of contacts a shot earns is its own reward.
- This is deliberate. The container is stacked against the player, so a shot that
  keeps finding material — brushing a corner, bouncing in a pocket of the field,
  grinding a wall on the way past — is a shot that is working. Width is real
  here, and so is every contact the ball makes with what it meets.
- The ball reflects off the block and keeps going.
- A ball that rattles — leaves a block and comes back to it — touches it again,
  and each contact pays its own hit point. A ball merely held against a face
  without separating is one contact, and pays once; a ball that cannot get free
  but keeps rebounding inside the material keeps paying.
- A single ball can damage the same block many times if its path returns to it.
  A ball trapped between a block and a closed face will grind that block down.
  This is intended: it costs the ball the rest of the field.
- The ball does not stop, slow or vanish on impact.

## The magazine

- The magazine starts at one ball.
- Every round carries up to one **ball pickup**, dropped into an empty cell
  like the round's blocks. It is placed before the blocks, so there is always a
  cell for it and a way to reach it.
- A ball that strikes a pickup collects it. The pickup is worth one more ball in
  the magazine, and a dimmed copy of the equipped ball model flies home to the
  gun in its place.
- It takes effect from the next round. A pickup struck by the third ball of a
  volley does not extend that volley; the follower fires next round.
- The maximum is 99 balls. Starting from one, a run can generate 98 pickups
  before no more are scattered. A run that finds a pickup in most rounds ends
  up firing a stream.

The pickup is the only thing in the game that makes the player stronger, and it
is the reason a shot deep into the cube is worth more than a shot that grazes
the outside.

## Coming home

- A ball leaves the cube by crossing the window from inside, travelling out.
  Nothing else lets it out.
- Once outside, the ball flies to the gun, wherever the player is holding it.
  The last stretch of the flight is not physics: the ball is caught.
- That last leg is measured in the play space, not the container's own: the ball has
  left the cube, so the player turning or sliding the container carries the container out
  from under it rather than dragging the ball off its line. A ball on its way
  home always reaches the gun, however hard the container is being worked.
- **It is a bend, not a corner.** The ball leaves the container still flying the way
  it arrived, and is turned onto the run at the gun over **0.35 s**, eased at
  each end: it leaves without a step at the window and settles onto the gun
  rather than arriving at it still turning. Where the gun is when a ball comes
  out is the player's own business — it is in their hand — so a ball can leave
  the container going one way with most of a metre of play space to cover sideways,
  and that turn is the flight, not a change of velocity.
- The bend is read in the play space like the rest of the leg, so it is the same
  arc however the container is being worked.
- The player never has to pick anything up and never has to catch.
- The round ends when the last ball is in the gun again, the volley has touched
  a block or reached a device, and every block-hit score cube has reached the
  run panel. Wall bounces alone are not a completed round.

### No clock, and one way out

- A ball inside the cube comes home when it leaves through the window, and only
  then. It is never called home by time, by how far it has travelled, or by how
  many times it has bounced.
- A ball keeps its full colour while it is working through the container. Once it is
  on its way home, it and its trail dim to a muted version of that colour, so a
  recalled ball reads as spent rather than as another live shot. The menu's
  ball does the same when its miss timer starts the return journey.
- A shot is only fired into the container, so there is no shot to call home from open
  space. A ball a bounce has turned off across the play space is called home
  instead, since out there it has nothing left to reach.
- A ball that is bouncing without reaching anything is what the cube's
  intervention is for: it nudges the shot rather than ending it. See
  [03-blocks-and-devices.md](./03-blocks-and-devices.md).

### Calling the volley home

The container can close around a ball faster than the ball can work its way out. The
round is the player's to end, so it does not have to be waited on.

- Holding `A`, `B`, `X` or `Y` calls the volley home: every ball still out goes
  home at once, whichever leg of its journey it is on.
- The whole volley is called, not only the balls in the air: the balls the
  magazine has not fired yet never leave the muzzle, so a round called home is
  over rather than carried on with a thinner volley.
- A called ball is done with the container the moment it is called. It passes through
  the field and the container's own faces on its way out, so nothing standing in the
  way can turn it around, and a ball wedged where it cannot fly is called out of
  the wedge like any other.
- The rest of the flight is the last leg every ball flies: it leaves still going
  the way it was, is bent onto the run at the gun, and is caught by the player's
  own hand however the container is being worked. It is as if the ball had found its
  way out of the container on the far side of the field.
- The round ends when the last called ball is caught and every block-hit score
  cube has reached the run panel, exactly as a round that was fired and flown
  ends.
- It costs the round: the field grows at the end of a called round like any
  other round's, so the button is the way out of a round that has stopped
  paying rather than a free one.
- It has no confirmation and no cooldown. The player presses it when they can
  see the volley is stuck, and the volley comes home.

## Reading a shot

These are the intended shapes of high-skill play. The round's scatter and the
device design should make all of them available.

1. **Threading** — finding a line that stays clear across the container, so the ball
   reaches the far side of the cube.
2. **Banking** — using the closed faces to reach a part of the field that has no
   straight line to it.
3. **Priming** — striking a laser early, so the damage it deals opens the gaps
   the rest of the volley then uses.
4. **Grinding** — pinning the volley against one expensive block to strip it
   down in a single round.

## The gun as an object

- The gun should read as a tool the player owns, not a floating interface
  element. It moves with the hand, has weight in its animation, and kicks back
  on the same moments the hand feels, and never on an impact.
- The gun's body is in the hand: the grip sits where the controller is, and the
  barrel runs from the hand out to the muzzle, which is where the ball leaves.
  Nothing about the gun floats out in front of the hand it is held in.
- The gun wears the hand's whole orientation, roll included. Turning the wrist
  turns the gun; only its aim direction matters to the shot.
- The gun has no other controls. There is no safety, no secondary fire and no
  mode switch.
- The gun carries one text readout, worn above the barrel and tipped up toward
  the eye: `remaining/total`, such as `0/10`. Everything else about the gun is
  body.
- The readout is HUD text rather than a physical label that can disappear into
  the field: it draws in a cleared-depth overlay group above world geometry and
  the container panels, while screen menus and notices remain in front.
- The readout is present in every scene. A run shows its round's magazine; a
  menu or helper screen uses a one-ball interface magazine, so the gun reads
  `1/1` while ready, `0/1` while the menu ball is out, and `1/1` again when that
  ball returns to the muzzle.
- The left number counts the balls still in the gun: it drops by one as each
  ball actually leaves and rises by one as each ball comes home. The right
  number is the round's magazine, temporarily including each `+1` ball once its
  pickup actually reaches the gun; those bonuses join the permanent magazine
  after the round.
- The gun leaves a **copy of itself** where a shot was fired. The gun rides the
  hand, so the round's balls keep leaving the point the trigger was pulled at
  while the gun itself moves on; the copy is what marks that point.
- The copy is the gun's own body in a paler colour, and it carries no number and
  no aim line: it is a marker, not a second gun.
- It goes up the instant the trigger is pulled and is gone once the whole volley
  has left the muzzle: it marks the moment of firing, not the flight.
- It stands in the container's own space, so it stays on the spot the volley came from
  however the player works the container afterwards.
