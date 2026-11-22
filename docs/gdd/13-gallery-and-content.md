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
- Every display is one recessed cell with a world-space model in it and the
  same one-hit-point cube control used by the rest of the menu below it.
- The six balls in the current catalogue occupy the first six positions. The
  remaining positions stay as empty, recessed cells so later balls can be added
  without changing the gallery layout.
- The gun's laser doubles as the hover readout. A ray that touches either a
  ball's model or that ball's recessed background panel belongs to the same
  exhibit and brings up its separate information panel. The panel is centered
  directly above the exhibit and in front of the gallery plane, and draws after
  the world with a cleared depth range so exhibits cannot cover it. Its
  orientation is frozen when the gallery opens toward the player's initial head
  position, assumed to be 1.6 m high, rather than following later head or container
  movement.
- The panel shows the ball's name, description, current state, and how to unlock
  it.
- Ball entries also show their exact diameter and speed. Locked items remain
  visible but are replaced by a gold padlock, with no item model and no select
  cube.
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

All balls deal one hit point per impact. They differ in model, size, speed, and
the description shown in the gallery.

| Ball | Diameter | Speed | Character | Unlock |
| --- | --- | --- | --- | --- |
| White | 42 mm | 1.8 m/s | The balanced default ball | Available from the first launch |
| Pebble | 26 mm | 1.8 m/s | Small enough to thread one-cell gaps | Finish 1 arcade run |
| Drift | 50 mm | 1.2 m/s | Plain yellow; large, slow, and easy to follow | Finish 2 arcade runs |
| Dart | 34 mm | 3.0 m/s | Small and fast; rounds resolve quickly | Finish 3 arcade runs |
| Cannon | 98 mm | 1.6 m/s | Wider than a cell; needs two-cell openings | Finish 5 arcade runs |
| Draclyn | 46 mm | 2.3 m/s | Black engine ball with cyan axis rails | Break every block in the title's `BBVR` |

A ball selection takes effect immediately. The equipped ball's own model, size,
speed and trail are used by the menu and helper-screen balls, by future shots,
by a ball already in flight when the selection changes, and by the recalled
pickup's return flight.

The Drift ball is a plain yellow sphere. It deliberately has no dark stripes:
the yellow body is the whole model, including in the gallery, menu, recalled
and pickup-return views.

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

Devices are unlocked by finished arcade runs and continue to appear in the run.
They are no longer shown in the gallery, so the gallery has no device switches.
The first launch has only the guaranteed `+1` pickup.

| Device | Character | Unlock |
| --- | --- | --- |
| `+1` ball | White ball; worth one more ball from the next round | Available from the first launch |
| Laser | Fires along one, two, or all three axes | Finish 1 arcade run |
| Scrambler | Scatters a ball within an 80-degree cone | Finish 2 arcade runs |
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
  blocks at the same 6.72 cm size as a normal run block, rather than a text
  label. It appears only on mode selection; arcade and endless action screens
  omit it.
- The larger title sits above a more compact, lower mode-selection grid so the
  two do not overlap. Action screens use their space for a compact grid.
- The running build's version is a small muted tag at the title's lower-right
  corner. It is not shown on the action screens or the credits panel.
- The menu ball can strike and remove each block. The title blocks are also
  valid targets for the menu laser and aim highlight.
- Breaking the final block permanently unlocks the Draclyn ball and gun for the
  profile.
- The unlock is independent of arcade finish count and survives a restart.

## The golden mystery ball

- It is a gold device reserved for a future random ball or gun reward.
- It has a 0.01% chance to appear in a round's scatter.
- Reaching it consumes it and plays the mystery discovery placeholder. No
  reward is granted in this build.
- The roll is independent of whether optional lasers and scramblers are enabled.
