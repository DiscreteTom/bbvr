# 13 Gallery and Content

## Why there is a gallery

The gun and the container stay the same from one run to the next; the content that
goes into them is earned by playing. The **gallery** is the title screen's
ball collection and loadout view. It shows every ball in the catalogue, whether
it is unlocked, and which ball the player currently has equipped. Guns and
devices are no longer displayed here; future gallery content is balls only.

## The exhibition wall

- The gallery is opened from the mode-selection screen.
- It stands where the title interface stood and returns there when closed.
- The displays form a shallow concave arc in front of the player as three rows
  of three positions.
- A separate backmost panel carries the shared cube nine-patch behind the
  exhibits, so the wall has the same square dark slate, cyan rails and cube
  corners as every other helper screen without covering the 3-D shelves.
- Every display is one recessed cell with a world-space model in it and the
  same one-hit-point cube control used by the rest of the menu below it.
- The six balls in the current catalogue occupy the first six positions. The
  remaining positions stay as empty, recessed cells so later balls can be added
  without changing the gallery layout.
- The gun's laser doubles as the hover readout. A ray that touches either a
  ball's model or that ball's recessed background panel belongs to the same
  exhibit and brings up its separate information panel. The panel is centered
  directly above the exhibit and in front of the gallery plane, wears the shared
  cube nine-patch with its text inset clear of the corner motifs, and draws
  after the world with a cleared depth range so exhibits cannot cover it. Its
  left-right yaw is calculated separately for each exhibit from that exhibit's
  horizontal position toward a fixed origin on the gallery's own facing axis.
  The panels therefore fan inward rather than remaining parallel. This fan does
  not depend on the XR play-space base, so the game's opening recentre, a later
  system recentre, head movement or container movement cannot leave the cards
  facing a different origin. The canvas is double-sided so a hover card at the
  edge of the arc cannot disappear when its plane turns away from one eye by a
  few degrees.
- The panel shows the ball's name, description, current state, and how to unlock
  it.
- Ball entries also show their exact diameter, speed and weight. Weight is the
  multiplier on the shot and home vibration pulses. Locked items remain visible
  but are replaced by a gold padlock, with no item model and no select cube.
- A locked item's description is specific to that item. Some descriptions and
  status lines reveal the unlock condition; others deliberately say that the
  condition is unknown.
- A ball cube equips that ball. An equipped ball has no select cube; when its
  cube is struck it leaves at once with the same block-break particles as a run
  block, and the previously equipped ball regains its cube.
- Every menu control, in the gallery and on every other interface screen, uses
  one shared one-hit-point cube component for its size, three `1`s, bob, spin,
  facing label, and removal.
- Gallery ball-selection cubes carry no name label. A ball's name is shown only
  by the laser hover card, so adjacent shelves cannot occlude the same name.
- The gallery has no persistent instruction label under its title; the hover
  card itself is the instruction and the readout.
- The back control is centered below the three-row grid.

## Balls

All balls deal one hit point per impact. They differ in model, size, speed,
weight and the description shown in the gallery.

| Ball | Colour | Diameter | Speed | Weight | Character | Unlock |
| --- | --- | --- | --- | --- | --- | --- |
| White | White | 42 mm | 1.8 m/s | 1.00 | The balanced default ball | Available from the first launch |
| Pebble | Green | 26 mm | 2.0 m/s | 0.55 | Small enough to thread one-cell gaps | Complete the tutorial |
| Drift | Yellow | 50 mm | 1.2 m/s | 1.25 | Large, slow and easy to follow | Enter an arcade results screen for the first time |
| Dart | Violet | 34 mm | 3.0 m/s | 0.70 | Small and fast; rounds resolve quickly | Reach round 50 in endless mode |
| BB | Brick blue | 98 mm | 1.6 m/s | 1.90 | Wide and very heavy; needs two-cell openings | Hidden: break every title block |
| Draclyn | Black | 46 mm | 2.3 m/s | 0.90 | Black engine ball | Hidden: break the 3-HP engine block in the credits |

The Pebble, Drift and Dart reveal their conditions in the gallery. The BB and
Draclyn cases say that the condition is unknown; their clues are atmospheric
rather than instructions.

**Clear save** in settings removes every unlock and returns the catalogue to the
white starter ball. It also restores the standard gun and removes the
leaderboard and both mode saves; presentation settings stay as they are. A
centred `存档已清空` / `SAVE CLEARED` HUD confirms the action.

A ball selection takes effect immediately. The equipped ball's own model, size,
speed and trail are used by the menu and helper-screen balls, by future shots,
by a ball already in flight when the selection changes, and by the recalled
pickup's return flight.

Every ball is one plain sphere in its catalogue colour. There are no stripes,
bands, studs, rails or other extra blocks around any ball model, including in
the gallery, menu, recalled and pickup-return views. The Draclyn ball's
unlocked description is exactly `【据说里面封印了一只狸猫】`.

Every unlock is announced after its milestone with the same centred,
head-following stereo HUD used by tutorial instructions. The HUD holds for
three seconds and says `BALL UNLOCKED` above the ball's name, followed by
`SWITCH BALLS IN THE GALLERY` / `可在展馆中切换小球`. Several unlocks
that complete together are queued and read one after another. A ball that is
already unlocked, or whose unlock HUD has already been shown, is not announced
again.

## Guns

The gun catalogue remains part of the run view, but guns are no longer shown or
selected in the gallery. Gun choice, where used, is cosmetic and does not change
the muzzle, the shot, the magazine, or any rule.

| Gun | Character | Unlock |
| --- | --- | --- |
| Standard | The compact dark starting gun | Available from the first launch |
| Draclyn | A long gun with cyan rails and a dark engine grip | Break every block in the title's `BBVR` |

The gun in the player's hand and the translucent marker left at a shot's origin
both use the equipped model.

## Devices

Lasers, scramblers and the guaranteed `+1` pickup are available from the first
launch. The optional devices are not progression rewards and have no unlock or
enable state; each round's ordinary device roll decides whether they appear.
They are not shown in the gallery.

| Device | Character | Unlock |
| --- | --- | --- |
| `+1` ball | White ball; worth one more ball from the next round | Available from the first launch |
| Laser | Fires along one, two, or all three axes | Available from the first launch |
| Scrambler | Scatters a ball within an 80-degree cone | Available from the first launch |
| Golden mystery ball | Rare future-content placeholder | Future update |

## The white pickup

- The pickup is the same white as the standard ball.
- It keeps the `+1` marker that says what it gives.
- When struck, the pickup leaves the cell and becomes a dimmed copy of the
  player's currently equipped ball model. That recalled-looking copy flies home
  to the gun.
- The arrival still adds one ball to the next round's magazine.

## The title's BBVR

- The word `BBVR` above the top-level floating menu is built from one-hit-point
  blocks at the same 7 cm size as a normal run block, rather than a text
  label. It appears only on mode selection; arcade and endless action screens
  omit it.
- The larger title sits above a more compact, lower mode-selection grid so the
  two do not overlap. Action screens use their space for a compact grid.
- The running build's version is a small white tag at the title's lower-right
  corner. It is not shown on the action screens or the credits panel.
- The menu ball can strike and remove each block. The title blocks are also
  valid targets for the menu laser and aim highlight.
- Breaking the final block permanently unlocks the BB ball and the Draclyn gun
  for the profile.
- The Draclyn ball is independent of the title: it stays locked until the
  credits condition is completed.
- The unlock is independent of arcade finish count and survives a restart.

## The engine signature

- The credits are split left and right. The left paragraph carries the author
  and music credits; the right paragraph is the separate engine credit
  `BUILT ON THE DRACLYN ENGINE` / `基于 DRACLYN 引擎构建`.
- While the Draclyn ball is locked, a teal 3-HP cube sits beside the right-hand
  engine paragraph. Its
  three player-facing numbers start at `3`, then read `2` and `1` after the
  first two menu-ball hits. Those hits do not shatter it.
- The third hit plays the normal break effect, removes the cube and permanently
  unlocks the black Draclyn ball with the standard unlock HUD.
- Once unlocked, the block does not return when the credits are reopened; the
  engine attribution text remains.
- The return cube is centered on the bottom edge below both columns.

## The golden mystery ball

- It is a gold device reserved for a future random ball or gun reward.
- It has a 0.01% chance to appear in a round's scatter.
- Reaching it consumes it and plays the mystery discovery placeholder. No
  reward is granted in this build.
- The roll is independent of whether optional lasers and scramblers are enabled.
