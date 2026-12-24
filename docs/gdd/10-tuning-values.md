# 10 Tuning Values

Every tunable number in these documents, in one place. Change the value here and in the document that explains it. Gameplay values live in `game/src/sim/tuning.rs`. Physics and presentation values live in `game/src/game/physics.rs` and `game/src/game/tuning.rs`. The room, menus, HUD, gun models and container shell live in `assets/prefabs/`, with component defaults in `components/src/`.

## XR rendering

| Constant | Value |
| --- | --- |
| Eye-buffer scale | Player choice: 100%, 110%, 120%, 130%, 140% or 150% of the OpenXR runtime's recommended per-eye size. Defaults are Pico 150%, Steam Frame 130%, and other targets 120%. It is saved under `xr_render_scale`; the older `render_scale` key is ignored. A live change rebuilds the session's composition swapchain and XR render targets without restarting the OpenXR session |
| Steam Frame foveation | Player choice: disabled, low, medium or high. Disabled is the default. The enabled levels are eye-tracked and fixed rather than dynamically reduced. The runtime supplies a Vulkan fragment-density map and Draclyn shifts it to the gaze centre each frame. The choice applies live and is saved with the profile. Other targets keep foveation disabled |
| Pico 4 performance evidence | At 72 Hz, the measured complex scene held 72 FPS at 100% with about 10.5–12.2 ms GPU frame time, 74–88% GPU use and 60°C. 125% produced 46–65 FPS at 14.8–17.5 ms; 140% produced 38–64 FPS at 15.5–20.5 ms; 150% produced 41–66 FPS at 15.3–24.5 ms. The setting therefore exposes sharpness as a player-controlled performance tradeoff |
| Scale limit | The result is clamped independently on each axis to the runtime's `max_image_rect_width` / `max_image_rect_height` |
| Anti-aliasing | Off. The extra eye-buffer resolution is the first sharpness improvement; scene MSAA remains `MsaaQuality::Off` |

## The cube

| Constant | Value |
| --- | --- |
| Layers | Two: the inner container the field fills, and a one-cell outer layer around it that the field never enters |
| Cells per edge | 12: the inner container's 10 plus one clear cell on each side |
| Cell size | 7 cm |
| Block size | Fixed at 100% of a cell, whatever state the block is in: damage is read by colour and by its number, never by size |
| Block outline | A 1.5 mm darker perimeter inside every exposed face, with 16% of the block colour retained; it stays in the field's one merged mesh |
| Cube edge | 84 cm |
| Container | 12 × 12 × 12 = 1728 cells |
| Inner container | 10 × 10 × 10 = 1000 cells, one cell in from every face of the container |
| Seed core | 8 blocks at the corners of a 4 × 4 × 4-cell envelope in the middle, with 2 empty cells between neighbours on every axis; all on 1 hit point |
| Blocks scattered per round | Arcade: 8, doubling every 10 rounds to 128. Endless: a fixed 32 |
| Cells the inner container holds | 10 × 10 × 10 = 1000. Arcade ends when every one is taken; endless stops adding content at 900 |

## The magazine and the volley

| Constant | Value |
| --- | --- |
| Starting magazine | 1 ball |
| Ball pickup bonus | +1 ball, live from the next round |
| Ball trail | One blended four-sided tube through up to 16 recent positions, sampled every 12 mm and expiring after 0.18 s. It is 21 mm across at the ball — the standard ball's full radius — tapers to 12% of that at the tail, and fades toward transparent. Every active ball's tube is appended to one shared mesh, so a 99-ball volley costs one trail draw/upload instead of 99. Run balls and the menu ball use the equipped ball's trail colour |
| Recalled ball colour | The ball's normal body, glow and trail are multiplied by 0.58 while it is returning to the gun. The menu ball uses the equipped model and the same dimmed value once its miss timer begins the return |
| Ball pickups per round | 1 while the magazine plus pickups still waiting in the container is below 99 |
| Maximum magazine | 99 balls: the opening ball plus 98 generated pickups |
| Balls in flight | None: the whole magazine streams out, one ball every 0.12 s, whether or not the earlier balls are still in the air |
| Stream interval | 0.12 s between balls |
| Damage per impact | 1, never changes |
| A shot the container will not take | Refused: the growth's knock plays, and no ball is spent. The container will not take a line that misses the cube, or a muzzle already inside it |
| Calling the volley home | Hold `A`, `B`, `X` or `Y` for 0.6 s on a controller. Every ball still out, and every ball the magazine has not fired, goes home at once; the round ends when the last one is caught and every block-hit score cube has reached the run panel, and the field grows as it does at the end of any round. A called ball is done with the container as it is called, so nothing in the way can turn it around |
| Round-growth animation | 0.28 s per scatter. Every newly landed block starts at 8% of its full size and eases out to 100%; existing blocks do not shrink. Firing, the aim line and target highlight are withheld until it finishes |
| Quitting | Removes the struck quit cube, its word and numbers immediately. The remaining menu fades out over 0.5 s while the ball returns to the gun; exit waits for the fade, any live block-break burst and the ball's return |
| A volley that touches nothing | Wall bounces do not complete a round. When the last ball comes home, the round stays open with no score change and no scatter, and the player can aim again |

## Balls

| Constant | Value |
| --- | --- |
| Ball speed | Drift 1.2, BB 1.6, Standard 1.8, Pebble 2.0, Draclyn 2.3, Dart 3.0 m/s |
| Ball diameter | Pebble 26, Dart 34, Standard 42, Draclyn 46, Drift 50, BB 98 mm |
| Ball weight | Pebble 0.55, Dart 0.70, Draclyn 0.90, Standard 1.00, Drift 1.25, BB 1.90. Multiplies the controller amplitude of every shot/home pulse; the setting level is applied after it |
| Ball comes home | By leaving through the window, from outside the container on a line that no longer points into it, or when the player calls the volley home. Never by time or by a count of bounces. A called ball is done with the container the moment it is called, so it flies out through the field and the faces. The last leg is flown in the play space, absolute of how the container is being worked, so a player turning or sliding the container cannot drag the ball off its line |
| The turn onto the way home | 0.35 s, eased at each end. The ball leaves the container still flying the way it arrived and comes round onto the run at the gun: the handoff at the window is not a corner, and the ball settles onto the gun instead of arriving at it still turning. Read in the play space like the rest of the leg, so the arc is the same however the container is worked. It costs about 0.1 s a round |
| Ball look in flight | The equipped ball's own model and colour; no change except the dim recalled colour on a returning ball |
| Ball size in a run | The equipped ball's own diameter, from 26 to 98 mm |
| Ball collected when | It reaches the gun outside the window |
| Fire burst | 10 yellow 3D sparks, one-shot for 0.16 s, in a 24° cone along the locked shot and starting at 0.75–1.25 m/s with 7/s damping. One burst per ball leaving the muzzle |
| Home burst | 14 blue 3D sparks, one-shot for 0.16 s, sprayed in every direction at 0.45–0.85 m/s with 5/s damping. One burst per ball reaching the muzzle |
| Aim line reflections shown | 6 |
| Aim line thickness | 7 mm across, drawn as a beam of a 3.5 mm radius |
| Aim line starts | 8 cm in front of the muzzle |
| Aim line colour | The shot's own blue into the container; the container's red while the trigger would be refused |
| Aim target highlight | A translucent cyan shell around the first block on the line or the menu cube under the ray, growing from 3.5% to 5.5% larger than its target while its alpha pulses at 2.4 Hz. It uses neither bloom nor an HDR colour |
| Cube button hover text | Every labeled button cube on the title and helper screens plays one 0.18 s text-scale pulse when the aim ray first enters it: a cubic ease-out grows the word to 118% at 36% of the duration, then a smoothstep eases it back to 100%. Holding hover does not restart it; leaving and entering again does |

## The window and the faces

| Constant | Value |
| --- | --- |
| Faces | 6: one window, five closed |
| Surfaces a ball turns off | The container's own six faces and every block. The inner container's boundary is not a surface: the ball crosses it like any empty cell face |
| Window chosen when | The volley is fired: it is the face the volley goes in through |
| Window during the round | Fixed, even if the gun moves or the cube is turned |
| Closed faces | Mirrors, from inside and from outside |
| Balls leave the cube | Only by crossing the window travelling outward |

## The physical world

A ball's flight and every one of its collisions are the engine's 3D physics world. That world's own space is the cube's own space, and it stays there: the world's base is the identity and nothing in it is ever re-posed. The player holds the container by moving their own frame around it — the play-space rig wears the inverse of the cube's pose — so turning the cube turns the player around it, and nothing in the rules converts a coordinate.

| Constant | Value |
| --- | --- |
| Physics step | 60 Hz: the engine's own fixed step |
| Ball body | A sphere of the ball's own diameter, CCD on, rotation locked. Drawn as the same sphere, fine enough that the mesh sits within a fraction of a millimetre of the collider that flies it |
| Ball material | Restitution 1, friction 0, no damping |
| Block and wall material | Restitution 1, friction 0, so a bounce is a mirror |
| Block collision | The cube the block is drawn as: 100% of its cell, so the visual face and the physical face agree and neighbouring blocks meet without a seam |
| Block rendering | The whole field is one mesh. Each settled block contributes only faces not buried by a neighbour; each exposed face has a 1.5 mm darker perimeter. Growing blocks keep facing faces until they meet |
| Wall collision | A slab 20 cm thick reaching outwards from each face. The window's own slab collides with nothing |
| Device collision | None: a device is a cell the rules watch a ball cross into |
| An impact | Any contact the ball makes with a block. Grazing a face, brushing a corner and rattling in a one-cell gap all count: the container is stacked against the player, so contacts are the player's friend |
| Impact accounting | One hit point per **contact**, read from the engine's enter transition: a contact begins the step a ball and a block first touch and ends the step they part, and it is one hit point however many physics steps it lasts. A ball that leaves a block and comes back to it begins a new contact, so a rattle pays per bounce; a ball merely held against a face without separating pays once. The ball flies fast enough that the engine keeps a pair "still touching" for the two or three steps after it has already bounced away, and reading that state instead of the transition charged three hit points for one bounce — a straight shot from two balls broke a six-hit-point block |
| Contact window | None: the world's own windows are shut. Rapier's defaults are measured for furniture — a contact for any pair within 2 cm of touching, and a pair's answer reused until it has drifted 5 cm — while this game is a 42 mm ball with 28 mm of clearance in a one-cell pocket. Left open, a ball jamming in the material never left either window: the solver threw it from face to face, which the player saw, while the world reported one unbroken contact, so not one of those bounces paid or was heard. Shut, a contact is the shapes touching, and a pair that parts is seen on the step it parts |
| Energy check | Twice a second, a ball whose speed has drifted more than 1% from its ball's own speed is put back to it. The engine's bounces are very nearly elastic, not exactly |

## Field

| Constant | Value |
| --- | --- |
| Scatters per round | 1 |
| Field's container | The inner container: 10 × 10 × 10, one cell in from every face of the container |
| Blocks per scatter | Arcade opens at 8, dropped into random empty cells, and doubles every 10 rounds to a ceiling of 128: 8 for rounds 1–10, then 16, 32, 64, and 128 from round 41 on. Endless always scatters 32 |
| Why the scatter doubles | Flat at 8 a round against the container's 1000 cells, a run is about 125 rounds even for a player who clears nothing; the doubling brings a passive run to about 36 rounds and a real one to a few dozen, so the field crowds while the player is still playing |
| Where a scatter lands | Any empty cell of the inner container, picked at random. A cell that already holds a block or a device is never taken |
| Cells the player cleared | Space again: a scatter fills empty cells first, wherever they are |
| Clear layer in front of the field | Always at least 1 cell: the outer layer is never entered |
| Endless spawn gate | No new blocks, pickup or devices are placed when the inner container already holds 900 or more blocks and devices. The round still completes and advances with an empty scatter |
| A scatter into a nearly full container | In arcade it takes the empty cells that are left; the round that takes the last one ends the run |
| Hit points per block | The round's ordinal: the seed core is round 1 with 1 hit point, and every round after it scatters its blocks one tougher, capped at 99. Every block generated from batch 99 on has 99 |

### Hit point numbers

| Constant | Value |
| --- | --- |
| Where a number is worn | On the three faces facing the player — one per axis — just off the block's own surface. Each moves to the other face of its axis when the player walks around the block |
| Number height | 38 mm of a 67 mm face |
| Number digits | Seven-segment, one cell wide enough for three marks though the field caps at two digits. Two digits are spaced so their ink never touches: the gap between them is a quarter of a digit's own width |
| Number lift off the face | 1.2 mm |
| Number look | White seven-segment digits with a dark edge, unlit, so they read on any material. The page is pinned to mip level 0: its strokes are already antialiased at the authored resolution, and mip filtering a small oblique face makes the number look soft |
| Number upright | Rolled about its own face's normal until its up is the player's up, whatever the container is turned to |
| Faces left without a number | A face the player is looking along (they are exactly on the axis: a face seen along is a line), and a face with a block in the cell against it: the neighbouring block fills the space where its number would float |

### The pickup's +1

| Constant | Value |
| --- | --- |
| Where it is worn | On the white pickup's own surface, 19.6 mm out from its middle (the pickup sphere fills 28% of a cell), on the side the player is standing on |
| Marker height | 38 mm, on the same page as the numbers, with a `+` drawn in the same stroke |
| Marker lift off the ball | 1.2 mm, the same gap a block's number leaves off its own surface |
| Marker facing | Square on to the player's line of sight — the marker's own normal is the way to the eye — and rolled so its up is the player's up, whatever the container is turned to |
| Marker look | White, unlit, single-sided: a readout, not a surface. Its `+` and `1` use tight marker-only kerning so they read as one compact symbol while staying visually distinct. It is drawn in the container's own space, so a block between the player and the pickup hides it exactly as it hides the ball |

### The scrambler's arrows

| Constant | Value |
| --- | --- |
| Where it is worn | On the cyan scrambler's own surface, 19.4 mm out from its middle (the scrambler sphere fills 26% of a cell), on the side the player is standing on |
| Marker height | 36 mm, a square; the icon is three arrows standing up like a trident — the middle one straight, the outer two leaning ~23° out — drawn in the same round-capped stroke as the numbers |
| Marker lift off the ball | 1.2 mm, the same gap a block's number leaves off its own surface |
| Marker facing | Square on to the player's line of sight, and rolled so its up is the player's up, whatever the container is turned to — the same placement the pickup's `+1` gets |
| Marker look | White, unlit, single-sided: a readout, not a surface. It is drawn in the container's own space, so a block between the player and the scrambler hides it exactly as it hides the ball |

### Hit points by round

| Round | Hit points |
| --- | --- |
| 1 (the seed core) | 1 |
| 2 | 2 |
| 3 | 3 |
| 6 | 6 |
| 24 | 24 |
| 98 | 98 |
| 99 and later | 99 |

## Devices

| Constant | Value |
| --- | --- |
| Ball pickup | Exactly one per round while the total already owned or waiting in the container is below 99; after that, none |
| Lasers and scramblers per round | At most 3 between them; a round scatters none about 70% of the time |
| How many once a round has a device | 1 most of the time, one more on a 30% roll, up to 3 |
| A device is a laser | About 65% of the time; a scrambler otherwise |
| Scatter cone | 80° around the line the ball entered the cube on, with the azimuth the whole circle: a scattered ball keeps at least cos 80° ≈ 0.17 of its speed along that line, so it can never be sent back out of the window it came in by |
| Tutorial scatter cone | 45° around the entering line, used only in tutorial rounds: every scattered ball keeps at least cos 45° ≈ 0.71 of its travel toward the face it entered, so the lesson does not spend a long time sliding almost parallel to that face |
| Scrambler clear run | 3 cells, 21 cm, of flight: a ball a scrambler has just thrown off is left alone by that scrambler until it has flown that far (about 0.12 s at the standard ball's 1.8 m/s, and the same 21 cm in a slower ball's longer time). The shortest a ball can leave a scrambler's cell and come back is the trip one cell out and one cell back — 3 cells less twice the ball's own radius, about 2.5 cells for a ball that fits a cell-wide gap — so 3 cells clears it with space to spare and the ball is through the cell by the time it is the scrambler's to throw off again |
| Device volume | None: a ball flies through a device exactly as it does through an empty cell |
| Optional device generation | Lasers and scramblers are always eligible from the first run; the ordinary device roll alone decides whether they appear. The guaranteed `+1` pickup is always generated while the magazine has capacity |
| Golden mystery chance | 0.01% (0.0001) per scatter, independent of the laser and scrambler switches. It consumes on contact and grants no reward yet |
| Laser trigger | Once per ball that reaches it, so a volley fires it as often as it crosses it |
| Scrambler trigger | Once per ball per clear run, and once per ball per scrambler: a volley is still scattered ball by ball, a ball that has flown clear is scattered again if it comes back, and a second scrambler always throws it off — two can stand one cell apart, which a ball crosses in a fraction of a clear run |
| Ball pickup trigger | Once, settled on the spot: it is collected and gone |
| Triggered laser or scrambler lifetime | Removed at the end of the round that triggered it |
| Untriggered device lifetime | Indefinite: it waits for the round that reaches it |
| Laser beam sweep time | 0.24 s |

## Sound

| Constant | Value |
| --- | --- |
| Impact sounds started per frame | 4, shared by the block hits and the container's own wall bounces |
| Closed-face bounce | The same impact voice as a block, placed where the ball met the wall. A wall takes no damage, so the rules never see the contact: the view collects it from the physics step (one per ball per step, so a corner is one knock) |
| Rising phrase step | +4.5% pitch per successive impact |
| Impact pitch stray | ±10% per impact, on top of the phrase's own rise, so no two hits land on the same note |
| Phrase resets after | 0.35 s without an impact |
| Ball fired | The block-impact clip at −3 dB, played 6% faster and higher at the muzzle, with a ±6% pitch stray. The title's menu ball uses the same clip and variation |
| Ball home | An 0.11 s bright tick settling downward at −4 dB, played at the muzzle once for every ball returning to the gun. The title's returning menu ball uses the same clip |
| Clips | Home, impact (also used for shots), shatter, growth, laser, pickup, loss, the scrambler's warble, one rising tone for a volley called home, and a flat tone for a round that dealt no damage |

## Music

The session's one continuous sound. It belongs to the session, not a run (see
[12-music.md](./12-music.md)).

| Constant | Value |
| --- | --- |
| Track | One piece in two parts: an intro and a loop |
| Order | The intro once, then the body looping forever: intro, body, body, body, ... |
| Starts | With the session: the music opens when the app reaches the main menu |
| Across runs | A run carries the music on: starting a run does not restart it |
| A pause | The music is held with the run and goes on where it left off |
| Starts over | On coming back to the main menu, the track restarts from the intro |
| Level | −10 dB, a bed under every effect, on a bus of its own, scaled by the player's music level |

## Haptics

The controller's own channel. Every pulse is a strength (`0..=1` on the
controller) and a duration in seconds; the frequency is left to the runtime,
because devices differ in what they can render. The engine holds a pulse to what
a device can take and caps one at 5 s. The equipped ball's weight scales the
pulse, then the player's vibration level scales it again, so a level of zero is
a pulse of nothing and half way up is half as hard. The gun's barrel recoil is
unchanged by either.

| Pulse | Strength | Duration |
| --- | --- | --- |
| Ball fired | 0.30 × ball weight | 50 ms |
| Ball home | 0.30 × ball weight | 50 ms |
| Pickup collected | 0.30 × ball weight | 50 ms |

Only three pulses exist, one for each kind of moment the gun hand is struck: a
shot (once for every ball leaving the muzzle), the ball landing back in the gun,
and a pickup collected for the round to come. Firing and the catch share the
same pulse. Each moment also kicks the barrel by its authored recoil, so what
the player sees and what they feel are always the same moment; only the felt
amplitude takes the ball weight.

- Which hand feels it: the gun hand, and only the gun hand. The other hand is
  silent, whatever the frame contains.
- A runtime with no controllers drops every pulse rather
  than failing, so the same gameplay code runs with and without a headset.

## Material

Every block is the same material: what a block is, is its hit points.

| Constant | Value |
| --- | --- |
| Voices | One impact and one shatter, shared by every block |
| Block colour | One ramp over the hit-point range, low to high: green, yellow, amber, red, crimson, deep purple |
| Colour ceiling | 99 hit points: the strongest possible block wears the ramp's deep purple |
| Number ceiling | 99 hit points: the two-digit page states every block the field can generate exactly |
| Colour steps | The ramp is drawn finely at the bottom and coarsely at the top, because the cheap material is what the player meets first: the first ten hit points already walk from green to yellow |
| Ball appearance | Standard pale blue |

### The hit-point colour ramp

| Hit points left | Colour |
| --- | --- |
| 1 | Green |
| 5 | Yellow-green |
| 10 | Yellow |
| 25 | Amber |
| 50 | Red |
| 75 | Crimson |
| 99 | Deep purple |

## Feedback

| Constant | Value |
| --- | --- |
| Impact flash | 0.14 s on the struck block and at the impact point |
| Impact flashes at the impact point | 4, one per impact, drawn around the struck cell (108% of a cell) and grown by 45% as they fade. They are geometry, not lights: a light would make every lit fragment of the cube run one more BRDF for every impact still in flight |
| Wall impact | No face flash or tint. A bounce keeps the glass, frame and diagonal cross-braces at their normal appearance and is carried by sound alone |
| Break burst | 32 white additive 3D sparks, one-shot for 0.5 s, starting 65–115 cm/s with 4/s damping and a small outward acceleration, so they stay close to the broken cell. The emitter is removed 0.08 s after its particles finish |
| Device sparkle | 24 device-coloured additive 3D sparks fading to transparent, 13 mm across, emitted continuously over a 1 s cycle from a 21 mm spherical shell at 12–40 cm/s with 2.2/s damping and no gravity. Velocities cover all directions evenly, so no side is favoured. Pickups use white, lasers purple, and scramblers cyan. The device owns the emitter, so it moves with the container and disappears with collection |
| Gun kick | The barrel kicks on the same three moments the hand feels — firing, ball home, pickup collected — and never on an impact |
| Scrambled ball | Unchanged in size and colour: its turn and the warble are the whole read |
| Laser beam | 12 mm thick, fades over 0.18 s after the sweep |
| Collected pickup | Turns into a dimmed copy of the equipped ball model, flies home to the gun at 1.6 m/s, shrinks over the last two thirds, and lands on the muzzle. The flight is measured in the play space, so a container the player is still working cannot drag the reward off its line. Its landing reuses the ball-home burst, catch sound and controller tick |

## The container's light

| Constant | Value |
| --- | --- |
| Where it hangs | The player's own play space, not the container: the key light rides the play-space rig, so turning the container turns the container under it rather than swinging the light around with the hand |
| Environment | The analytic sky/IBL is sampled in the same player-relative frame as the key light, so its diffuse fill and specular reflections turn with the rig |
| Key light | 1.25 energy, warm white, from the XR origin along the player's level view direction, so the face on screen is lit head-on |
| End of a run | Drops to 0.25 energy, cold blue |

## The player-relative room

`room.prefab.toml` sets lighting, floor dimensions, star distribution and mote emission. The XR origin carries the whole prefab through recentering and passthrough changes.

| Constant | Value |
| --- | --- |
| Ambient lighting | Sky RGB at the top `(0.45, 0.62, 0.85)`, horizon `(0.55, 0.48, 0.42)` and bottom `(0.30, 0.22, 0.18)`, with energy 1.0. The desktop preview also draws this gradient as its background |
| Black sky | The OpenXR eye pass clears to opaque black; no shell geometry is submitted behind the 80 m star sphere |
| Stars | 480 deterministic white quads in one unlit, two-sided mesh on an 80 m sphere centred 1.6 m above the origin; sizes vary from 45 to 250 mm, brightness from 55% to 100% |
| Floor | One mesh covering 50 × 50 m, 12 mm below the play-space floor. It is 16 × 16 square cells, each sampling the same generated 512 × 512 transparent circuit tile with `0..1` UVs. The mesh is unlit and blended, so it writes no depth |
| Backdrop order | Stars use background render group −2, the circuit floor uses group −1 and the game's `WORLD` group is 0. The floor therefore composes after the stars but before the game and all of its transparent world objects |
| Floor pattern | One transparent circuit cell: fine eight-way grid, brighter quarter divisions, orthogonal traces, pads and four chip outlines. Each cell is 3.125 m across. The tile edge is drawn faintly so adjacent cells read as one continuous board |
| Floor fade | Fully bright through 3 m from the play-space origin, then darkens and fades with a radial curve until fully transparent at 20 m. Far vertices keep 18% of their RGB while their alpha reaches zero, so the pattern recedes toward black rather than forming a visible edge |
| Floor texture filtering | Material colour pages carry a full alpha-aware mip chain on desktop and all XR backends, so minified diagonal traces blur instead of sparkling |
| Floating motes | 220 additive cyan billboards, 18 mm nominal size, emitted continuously through an 10 × 3.6 × 10 m box centred 1.8 m above the origin, with an 8 s life |
| Mote motion | 25–90 mm/s initial speed in all directions, 6–22 mm/s² along velocity, 0.015–0.04/s damping, shrinking to 30% and fading to transparent |
| Ownership | The shell, stars, floor and motes are all children of the XR origin; the motes use local-coordinate simulation, so play-space transforms keep the room fixed relative to the player |
| Lifecycle | Persistent across title, briefing, play, pause, failure and summary, and outside every fade. The whole subtree is hidden in AR passthrough |

## Gun models

The hand, gallery and shot marker share the models in `assets/prefabs/guns/`.
Both use a 4.5 × 4.5 × 26 cm barrel centred 13 cm behind the muzzle.
The grip measures 5.5 × 13 × 9 cm, centred 8 cm below and 30 cm behind
the muzzle. Its front overlaps the barrel by 5 mm. The Draclyn model adds
two 1.2 × 1.2 × 22.88 cm rails at x = ±3.2 cm and y = 1.8 cm.
Recoil moves the barrel and its children up to 5 cm back from their authored pose.

## The ammunition text on the gun

| Constant | Value |
| --- | --- |
| What it shows | `remaining/total`: balls still in the gun over the magazine for the current scene |
| Live count | In a run, the left number falls by one per ball actually emitted and rises by one as each ball is caught; balls still queued in the magazine remain counted in the gun. The right number is the magazine plus each `+1` pickup only once its returning sphere reaches the gun, with the bonus separate from the permanent magazine until the round ends. Pickups still flying at round end remain withheld until they land |
| Interface count | Every menu and helper screen keeps the same readout with a maximum of 1: `1/1` while ready, `0/1` while its one menu ball is out or returning, and `1/1` once it reaches the muzzle |
| Refused trigger | For 1.4 s the count gives way to the reason — aim into the container, or take the gun out of it — in refused red at 38 canvas pixels; then the unchanged count returns |
| Where it is | Above the barrel, 5.5 cm off the gun's axis and centred 0.5 cm beyond the muzzle |
| How it is turned | Tipped 0.6 rad up toward the eye looking along the gun |
| Panel | 900 × 96 logical pixels over 0.36 × 0.0384 m, 52 px count in the ball's own pale blue; the longer refusal line uses the same panel at 38 px |
| Draw order | Cleared-depth overlay group 90: above all world geometry and the container panels at group 50, below screen UI at group 100, so blocks cannot crop the ammunition count |

## The mark a shot leaves

| Constant | Value |
| --- | --- |
| What it is | A copy of the gun's body, left standing where the volley was fired from |
| When it shows | From the trigger pull until the whole volley has left the muzzle: it marks the shot, not the flight, and nothing is marked before the run's first shot |
| Where it stands | The gun's own fire pose, read in the container's own space: the point the balls leave from, turning with the container |
| Look | The gun's own body in a paler colour (55% alpha), blended, with no number and no aim line |

## The cube as an object

`assets/prefabs/container.prefab.toml` supplies the frame, diagonal
cross-braces, glass and
window styling. The editor preview selects one of the six faces. In play,
the shot selects the open face for both rendering and collision.

| Constant | Value |
| --- | --- |
| Where it sits | 1.35 m in front of the player's eye and 23 cm below it, in the head's own frame: 1.37 m above the floor for a player standing at the play space's origin |
| PC preview camera | A separate host camera follows the runtime's left-eye pose: the tracked head plus that eye's OpenXR offset. Its vertical FOV stays at 60° on the flat monitor, between the old 45° desktop framing and the headset's roughly 90° lens. The wider host window reveals extra scene to the sides |
| How it is held | Squeeze a hand; the cube keeps the position offset the hand took it with and follows only that hand's translation. The hand's rotation is ignored, so turning the wrist neither moves nor turns the container |
| Reach to take hold | Anywhere: the grab is remote, so a squeeze takes the cube wherever the hand is and the player never has to touch a surface they cannot feel |
| Either stick | The only way to turn the container. It turns about its own middle, its near face going the way the stick is pushed: right swings it right, up tips it up. The push is read in the player's own frame, so the container tips the way they see it however they are turned and a push up is never a roll. 2.5 rad/s at a full push. Both sticks do the same, and working them together is capped at a full push |
| Moving the container | The squeeze alone: a hand holding the container carries it by position while the container's rotation changes only when a stick turns it. Twisting the wrist does not move or turn it, and no stick translates it |
| Stick dead zone | 0.05 of a full push: below it a stick reads as resting, and a resting stick never drifts the container. The sticks are read whether or not a hand is holding the container, so a held container can be moved and turned at the same time |
| Reset | The headset's system-button long press puts the container back in front of the player's own head, wherever the recentred base has left them: 1.35 m ahead of the eye and 23 cm below it, turned to meet them. A container a hand is holding is left alone, and with no head pose to read the container falls back to the play space's own home. Starting or continuing a run preserves the current position, turn and play-space frame, clearing only stale grab state |
| Reset with an interface ball out | The ball, its return start and velocity, and every recorded trail point are transformed by the rig's old-to-new world delta in the same frame, preserving its camera-local visual position |
| Opening the app | The game's own recentre, and the one placement it makes for the player: the first frame the session reports a tracked head higher than **0.3 m** — the height a runtime can report a valid pose at while 6DoF tracking settles, and the height below which the engine's own camera refuses to follow the head — the container and the menu come to the player, exactly where a long press of the system button would leave them. Once: after that the container is the player's to move |
| Face bars | 12 mm square |
| Face cross-braces | Two corner-to-corner diagonal bars forming an X through each closed face; each is 60% of the frame width. On the window they split and recede at the opening ring |
| Glass alpha | 0.24 on a closed face, 0.08 on the window |
| Glass surface | The authored tint times vertex colour, modulated by a scan of `0.88 + 0.12 sin(world_y * 18 + uv_x * 6)`. The scan leaves alpha unchanged |
| Window opening | 0.2 s from centre to corners at constant radial speed. The diagonal cross-braces end at the circle and the frame colour and glow follow the same progress. Collision switches immediately and the old face snaps closed |
| Portal rim | Distances are fractions of the face width. Glass blends within 0.012 of the circle. The window frame colour forms a bright core out to 0.002, fading by 0.009, with a halo out to 0.035. Core and halo weights are 0.70 and 0.23. The rim fades in over the first 0.035 of radius |
| Portal sparks | 32 one-shot additive particles per opening, split into 16 evenly spaced radial lanes of two particles around the face. Each lane starts at the centre in an 8° half-angle cone about its in-plane radial direction and uses the portal rim's speed, `SIDE / (sqrt(2) × 0.2 s)` ≈ 2.97 m/s, with no damping or acceleration. The 18 mm particles live 0.2 s, shrink to 8%, start `(0.62, 0.98, 1.0, 1.0)`, and fade to `(0.20, 0.72, 1.0, 0.0)`. Their emitters are removed 0.06 s after the particles finish |
| Window frame | Bright cyan, lit; closed faces dark steel |

## The container panels

`assets/prefabs/hud/run.prefab.toml` and `controls.prefab.toml` define the
two layouts. `message.prefab.toml` sets the camera-relative position of
briefings, tutorial instructions and notices. `magazine.prefab.toml` sets
the muzzle-relative position and angle of the ammunition counter.

| Constant | Value |
| --- | --- |
| Where they stand | One run panel above the container and one operation panel below it. The run panel's bottom edge touches the top of the sphere circumscribing the cube; the operation panel's top edge touches the sphere's bottom. The sphere radius is 72.75 cm (`sqrt(3) × 42 cm` half-edge). They move and fade with the container, but their offset does not inherit the container's rotation |
| Render group | Both panels use overlay order 50 with cleared depth: above world geometry such as the room floor and cube, below screen UI, menus and notices |
| Rotation | Each panel's plane is rebuilt every frame from the camera position in the container's local space, with up kept on the world-space vertical, so rotating the container never carries the panels to the side or rolls the text |
| Run panel canvas and size | 1960 × 320 logical pixels over 140 × 22.86 cm |
| Operation panel canvas and size | 1260 × 240 logical pixels over 90 × 17.14 cm |
| Run line | The active mode, round and run timer at 60 canvas pixels on the run panel. The mode reads `ARCADE MODE` or `ENDLESS MODE` before the round, so a run's rules are identifiable at a glance. During the tutorial the regular run line, score, smashed count and fill bar are hidden; the current lesson instruction instead fills the whole 1960 × 320 canvas at 60 pixels |
| Score and smashed | The run panel has two groups on one row at 50 canvas pixels. Each group has a `SCORE N` or `SMASHED N` total and a separate `+M` gain label, where `N` is the standing total and `M` the displayed round gain. A gain is hidden until it is greater than zero: neither `+0` nor an empty placeholder is drawn. Between rounds only the run's score and smashed-block totals remain |
| Run timer | The run's own clock, `m:ss`, counting up from the first frame: wall-clock seconds, aiming included, and it stops when the container in an arcade run becomes full. Endless never stops for a loss. Minutes are not capped, so a long run reads `123:45` rather than wrapping |
| Container fill | A rectangular progress bar under the run line, labelled `CONTAINER FILLED` / `容器填充` at 45 canvas pixels. The label owns a 600-pixel left-aligned region, followed by a 40-pixel gap before the bar, so the long English label cannot reach the track. Its fill is the occupied cells of the 10 × 10 × 10 inner container over the 1000-cell capacity; the outer ball-flight layer does not count. The fill stays cyan `(0.32, 0.82, 1.0)` below 60%, turns muted amber `(0.86, 0.58, 0.18)` at 60–79%, and soft red `(0.82, 0.28, 0.24)` at 80–100% |
| Controls rows | Three rows on the operation panel below the container, at 38 canvas pixels: trigger fire; `A/B/X/Y` passthrough toggle with hold-to-recall; stick rotation and squeeze movement. Each row is centred rather than left-aligned |
| Refused trigger | The gun's ammunition count gives way for 1.4 s to a red warning naming why the shot did not happen — aim into the container, or take the gun out of it — then returns. The run and operation panels stay in place |
| Round boundary | The completed round's gain and smashed blocks are banked into the run totals after every block-hit score cube has arrived; the next aiming phase shows those totals until the next round first earns something |
| Not on it | No countdown to the end of the run (the timer counts up; it is not a budget), no window and no magazine: a run has no round limit, and what is left in the cube and the gun is read off the cube and the volley |
| Look | Every flat run panel uses the shared cube nine-patch: a square, 97%-opaque dark slate with cyan edge rails and one isometric cube in each corner, a flat undecorated centre behind the text, and light text that reads whatever the container's light is doing |
| While a panel is up | Not drawn: the title, gallery, leaderboard, settings, credits, pause menu and end-of-run summary are the whole interface while they are up. The run and operation panels are part of the run, so they fade out with the container and back in when it returns |
| Hit popup | One 3.2 cm block-coloured cube per hit point taken off a block by either a ball or a laser. It starts 1.2 cm off the visible face of the struck block, tumbles in flight, begins at 100% scale, reaches 155% at 24% of its flight, then shrinks to 72% and fades over the final 18%. A destroying hit uses the same one popup and has no extra break popup |
| Hit score flight | 0.55 s to the run panel, eased from the struck cell with a 1.2 cm-container-local arc. The panel holds each hit point back until its popup arrives, then advances by exactly 1; a destroying hit's same popup also advances smashed blocks by 1. The round's growth and save wait for the last popup, so no score lands after the round has cleared |
| Score arrival pulse | Each arriving point can restart a 0.22 s grow-then-settle pulse, peaking at 30% of the duration, but restarts are limited to 30 per second (`1/30 s` apart). The score `+M` grows from 50 to 72.5 canvas-pixel text on every hit; the smashed-block `+M` does so only when that hit destroys a block and otherwise stays at 50. The run panel's background expands by a fixed 40 canvas pixels on every side whenever either gain pulses. The total labels and the operation panel keep a fixed size and place so frequent arrivals remain readable |

## The hands

| Constant | Value |
| --- | --- |
| Fire | The gun hand's trigger, and nothing else: the face buttons are the game's other verbs |
| A helper screen's control | Every button on the gallery, the leaderboard, the settings, the credits, the pause menu and the summary is a 1-HP cube. The gun fires the same single equipped-ball model as the title; the first cube it crosses activates that control |
| The gun's hand | The right hand at the start of a run |
| Take the gun | The empty hand's trigger in every phase, including menus. The pull that takes it does not fire or activate a menu control; the next pull from the new holding hand does. There is no dedicated swap button |
| Empty-hand marker | One 4.5 cm pale-blue cube at the grip pose of the hand not holding the gun. It changes hands with the gun, hides when that controller is untracked, and has no collider |
| Swap the view | Tapping `A`, `B`, `X` or `Y` on a controller. It works in every phase: a run, the title and its screens, the pause menu and the end-of-run summary. Face buttons only switch the view; the trigger alone confirms a panel control. VR is the app's own view, and AR passthrough shows the physical environment through it; a device that cannot composite the two refuses the swap and keeps the view it had |
| Hold to call the volley home | Holding `A`, `B`, `X` or `Y` for 0.60 s. Every ball still out, and every ball the magazine has not fired, goes home at once, and the round is over when the last one is caught and every block-hit score cube has reached the run panel. Releasing a press that recalled the volley does not also swap the view |
| Reset the container | Long-press the headset's system button |
| The menu | The left controller's menu button. A screen opened from the menu closes back to the menu first |
| The run panels | Two panels above the container; the hands carry no UI and swapping the gun's hand moves nothing |

## Content and gallery

| Constant | Value |
| --- | --- |
| Balls | Standard, Pebble, Drift, Dart, BB, Draclyn. Every impact deals 1 hit point |
| Ball unlocks | Pebble after the tutorial; Drift on first entering an arcade results screen; Dart on reaching round 50 in endless mode; BB after all title blocks break; Draclyn after three credits strikes |
| Guns | Standard and Draclyn; gun choice changes the model, not the muzzle or shot. Guns are not shown in the gallery |
| Gun unlocks | Standard at launch; Draclyn after all title blocks break |
| Device availability | `+1`, laser and scrambler are all available from launch, with no unlock or enable state |
| Device switches | Devices are not shown or toggled in the gallery |
| Gallery placement | Curved exhibition wall with three rows of three ball positions, 40 cm apart horizontally and 23 cm apart vertically |
| Gallery cells | 17 cm recessed cells, with the ball's world model and a standard 7 cm menu cube only while that ball can be selected. The select cube has no name label; the ball's name belongs to its laser hover card |
| Locked displays | A gold cuboid padlock replaces the item model; no select cube is shown |
| Gallery hover | A gun-laser ray that intersects the ball's model or its 17 × 17 cm background panel shows a 400 × 120 information panel centered 1.2 cm above the ball's own radius and 12 cm in front of the interface plane. The nearest intersected exhibit wins. The panel draws in an overlay group with cleared depth so world geometry cannot cover it. Its orientation is frozen when the gallery opens toward an initial player head at 1.6 m rather than following later head or container movement. It has wrapped name/description text and ball diameter/speed/weight. Unlocked balls do not add an `ENABLED` / “已启用” status line |
| Gallery back | The back cube is centered below the three-row grid at canvas `(800, 760)` |
| Notice HUD | Uses the tutorial/arcade briefing panel: 1200 × 180 canvas over 0.84 × 0.126 m, followed at 1.2 m and 18 cm below eye level, with 44 px centred text, held 3 s. It draws in overlay group 60 and does not replace or fade the screen underneath. Ball unlocks, `SAVE CLEARED` / `存档已清空` and `SETTINGS RESET` / `设置已重置` share one queue |
| Title letters | The mode-selection screen's `BBVR` is built from white cubes at the normal 7 cm run-block size, with 6 mm gaps; each block can be struck by the menu ball. Arcade and endless action screens have no title blocks |
| Credits columns | On the 1600 × 900 panel, author/music copy occupies `(80, 180)`–`(760, 580)`. A 2 px divider runs at x = 805 from y = 170 to 610. The separate engine line occupies `(850, 280)`–`(1350, 400)` |
| Credits engine block | While Draclyn is locked, a teal 3-HP cube at canvas `(1460, 340)` reads `3`, `2`, `1` across three hits. The third hit breaks and removes it and unlocks the Draclyn ball; it never appears again once unlocked. The engine line remains in both cases |
| Credits back | A centered one-hit-point return cube at canvas `(800, 760)` |
| Title instruction | Localized `- trigger hint -`, on a 900 × 100 canvas over 64 × 7.1 cm at 44 px. On mode selection its centre is 6.4 cm below the title's bottom edge; on action screens it is 11 cm above the compact grid. One 1.8 s pulse starts fully transparent for 0.3 s, eases up for 0.35 s, holds at 100% for 0.8 s, then eases down for 0.35 s |
| Main-menu spacing | Menu cubes use 48 cm horizontal and 22 cm vertical spacing, shifted 8 cm down beneath the enlarged title on mode selection. Mode action screens use the same spacing without the title gap and sit 10 cm higher in the space it leaves; their *back* cube drops another 12 cm below the action row |

## The menu

`main.prefab.toml` places the title and mode choices. `mode.prefab.toml` places the actions for a selected mode. When only one neighbour of Start is available, the pair keeps its authored spacing and shifts horizontally to centre on Start. Back stays in its own authored position.

The Draclyn gun extends the standard gun with colour overrides and two rails.
The Steam Frame settings and Steam summary inherit their base panels. Edit shared
values in `settings.prefab.toml` and `summary.prefab.toml`. Their platform
variants hold layout overrides and additional controls. All nine gallery slots
instantiate `panels/shelf.prefab.toml` and keep their own positions and rotations.

The helper screens live in `assets/prefabs/panels/`. Cube transforms use metres from the panel centre. Canvas coordinates below start at the top left. The bottom labels leave space for the cubes to move down 1.8 cm within the 60° vertical desktop view.

The main menu is a world-space three-column grid of floating cubes, summoned in
front of the player and then fixed in place. It uses the same safe placement as
the panels: 1.10 m in front of the eye and 0.10 m below it at the grid's root,
with the cubes themselves 45 cm farther forward. The player's pitch and roll are
dropped when it is summoned, while the container's own turn stays in. A recentre, the
desktop reset key, or the game's own opening puts the whole grid back in front of
the player. Leaving a run discards the gameplay panel's remembered pose before
the reset frame summons the title again.

Each option is the run's 7 cm block, wearing a semantic action colour and the
same three player-facing `1` hit-point numbers as a block. It bobs and turns
with a small random angular velocity; the three numbers switch faces with that
rotation. Its entry text is an engine-rendered world readout below the cube and
always faces the player. The cube itself is the hit target. The gallery, the
leaderboard and the credits still open where the grid stands; the settings sit
farther back for their wider layout, and closing them returns to the same grid
position. A localized trigger instruction
stands between the white `BBVR` title and the mode-selection grid; action
screens keep the instruction above their compact grid without the title.

| Constant | Value |
| --- | --- |
| Mode screen | Tutorial, arcade, endless, gallery, settings, credits, quit. Tutorial is first |
| Mode actions | Arcade: continue when available, start new game, leaderboard, back. Endless: continue when available, start new game, back |
| Cubes | 7 cm solid cubes, the run's block size, 48 cm apart horizontally and 22 cm vertically, floating with a 1.8 cm bob. Colours are semantic: tutorial green, arcade orange, endless cyan, gallery violet, start blue, continue/play green, settings amber, credits teal, leaderboard gold, navigation slate, quit red. Each wears three player-facing `1` numbers, one on the visible side of each local axis, and gets its own random angular velocity between 0.03 and 0.22 rad/s for that menu |
| Title | The top-level mode-selection screen has white `BBVR` block lettering with the localized instruction “- PRESS THE TRIGGER TO FIRE -” / “- 按下扳机键开火 -” directly underneath. A white 360 × 64 canvas over 18 × 3.2 cm at 56 px sits at the title's lower-right corner and shows `v` plus the configured build version, falling back to the crate version. Arcade and endless action screens keep the instruction but omit the block lettering and build tag |
| Labels | The 640 × 112 canvas uses 52 px text on a 46 × 8.05 cm panel centred 10.69 cm below each cube. It always faces the player. A 2 px dark glyph outline keeps the white word clear of an arbitrary camera feed in AR passthrough without a rectangular plate. The top-level menu's `BBVR` is built from breakable blocks; mode action screens use a compact grid without it |
| Continue | The first cube on either mode screen, and only present when that mode has a saved run. Arcade and endless save slots are independent |
| Gun | The same gun used in a run, carrying the same `remaining/total` readout. The menu's one-ball magazine reads `1/1`, `0/1` while its ball is out, then `1/1` when it returns. Its always-blue laser begins at the visible barrel tip with no start gap and stops on the first cube it reaches. No pointer cursor dot is drawn on cubes or helper panels |
| Selection | The gun hand's trigger always fires one ball of the equipped model at 5 m/s when none is already out. Hitting a cube selects it; the laser does not select. The hit ball does not disappear: it dims to the recalled colour and bends back from the impact point, and a missed ball turns home after the miss delay. The laser is hidden until it is caught |
| Effects | The same feedback as a run: the shot sound and controller tick when the menu ball leaves, the home sound and controller tick when it returns, the block-impact sound on a cube hit, yellow firing burst at the muzzle, blue home burst on the catch, and the block-break burst on a cube hit |
| Miss | The ball keeps flying for 0.5 s, then takes a smooth Hermite bend to the current muzzle over 0.35 s. The curve starts with the outgoing velocity and ends with zero velocity, so there is no speed or direction jump. No second ball can be fired until it has landed |
| Screens | Gallery, settings and credits replace the mode-selection cubes. Leaderboard replaces the arcade action cubes. Their buttons, including back, are one-hit-point cubes hit by the same menu ball and coloured by action: positive green, negative orange, primary blue, reward gold, navigation slate and destructive red; text remains engine-rendered text |
| Panel skin | One recipe-generated 160 × 160 pixel-art PNG backs every flat helper, HUD and gallery hover panel. It has square corners with no rounding, one three-faced cube motif with a two-pixel near-black outline in each 40-pixel corner block, and two-pixel cyan rails along the edges; rails are painted first and continue behind the cubes. The centre is one flat dark-slate fill so text never sits over decoration. It is stretched as a nine-patch with 40-pixel source insets, keeping each cube and line thickness fixed at every panel size |
| Helper cube motion | Every helper-screen button bobs by 1.8 cm at 1.25 rad/s and turns at its own 0.03–0.22 rad/s on each axis. Its three `1` numbers choose the positive or negative face on each axis that faces the player; its word follows the bob and remains square-on |
| Helper-screen laser | Always visible while the trigger is ready. It stops at the surface of the first button under it, or runs the straight aim ray out to 6 m when it misses every button |
| Shared menu digits | Every opening control reuses one process-wide prebuilt `1` page and a constant tile aspect; opening a helper screen or returning from the gallery never repaints the digit atlas |
| The pause | The separate pause panel in place of a running game. The run's clock does not tick, the physical world does not step, and the container is not worked or drawn: balls keep their pose and velocity while the container and its run panels are hidden, until the run resumes |
| The end of an arcade run | The final board holds for 1 s while a 0.9 s failure sound plays, then fades out before the summary fades in. The summary has the run's numbers plus one local leaderboard column, or two leaderboard columns on Steam — local and global. Its two 1-HP cubes, *play again* and *main menu*, share one horizontal row below the boards. Their paired labels are 32 cm logical canvases over 21 cm, so the two words stay clear of each other. Endless has no summary/loss phase |
| Fade | 0.16 s for one layer to fade out, or in. A switch moves one layer at a time. A panel taking the run's place or giving it back — starting a run, pausing, continuing, leaving one for the title, or reaching the summary — takes two legs, the outgoing layer first: 0.32 s end to end. A new arcade run first fades its title screen out, fades the centred objective HUD in for a 3 s hold, then fades it out before bringing the container and run panels in. A change between interface screens also takes two legs: the outgoing screen fades out, the replacement is built at the fully transparent seam, then it fades in. So two views are never drawn together, and the middle of a switch holds one going and not yet the next. It is the views' own opacity, never a veil over them, because a black veil is visible in passthrough AR |

## The arcade objective

The loss condition is shown before a new arcade run, never over the live
container.

| Constant | Value |
| --- | --- |
| Text | `DON'T LET THE BLOCKS FILL THE CONTAINER!` / `不要让方块填满容器！` |
| Type | 44 canvas pixels, centred in a 1120 × 106-pixel text box |
| HUD | A typed stereo HUD, 1200 × 180 logical pixels over 0.84 × 0.126 m, wearing the shared cube nine-patch with a clear centre for its one centred text block |
| Following | `UiPresenter::hud` locks it with no smoothing at 1.2 m in front of the camera and 18 cm below eye level. The HUD and its text box are geometrically centred; the downward offset compensates for the headset's slightly high visual centre. The engine projects the same world plane through both eyes so focus and convergence stay together |
| Sequence | The HUD fades in through the interface seam, stays fully visible for 3 s, then fades out before the container and both run panels fade in |
| Input | None: the built run is held in `Briefing`, with its clock, physics and trigger inactive |
| Gun | The equipped gun model remains visible in every phase, including the objective HUD |
| Other starts | Continuing a run skips the objective. Endless new games also skip it because they have no loss condition |

## The tutorial

The tutorial is the first mode-selection entry and is not a saved mode. Every
instruction uses the arcade objective's 1200 × 180 stereo HUD, 1.2 m in front of
the eye and 18 cm below eye level with no smoothing, and holds fully visible for
3 s before the container returns. Tutorial rounds do not scatter or save, and
the anti-loop scrambler is off so only the lesson's own device introduces a
scrambler.

| Constant | Value |
| --- | --- |
| First lesson | 10 balls; one 10-HP block; top tutorial panel only |
| Pickup lesson | 1 ball and one `+1`; top tutorial panel only. After the shot ball and the `+1` reward are both home, replace the pickup with one 2-HP block and 2 balls |
| Bounce lesson | 10 balls; two 10-HP blocks on a diagonal in one depth plane, about two cells apart; top tutorial panel plus the operation panel. A steep side-face shot must rebound through both in one volley or the field and 10-ball magazine reset |
| Laser lesson | 10 balls; one three-axis laser with four 10-HP blocks on its X/Y lines; top tutorial panel plus the operation panel. All four must break in one volley or the field and magazine reset |
| Scrambler lesson | 10 balls and one scrambler; top tutorial panel plus the operation panel. Scrambles use the tutorial's narrower 45° cone. Reaching the scrambler and getting every ball home ends the tutorial |
| Success feedback | Every passed lesson plays one positive chime after its pass condition is fully met |
| Failure feedback | A failed lesson plays the short refusal knock first, then shows `本步骤需一次射击清空所有目标` / `CLEAR ALL TARGETS IN ONE SHOT TO CONTINUE` on the shared HUD for 3 s, then restores the authored field and magazine |
| Completion | `已完成所有教程` / `TUTORIAL COMPLETE` on the shared HUD for 3 s, then the title returns |
| Persistence | Tutorial progress is not written to either run save. Leaving through pause to the title abandons it |

## The pause menu

A small panel standing in place of a stopped run, rather than the full-size
screens that are read instead of one. The container and its run panels are
hidden, leaving the pause menu's two choices as the interface.

| Constant | Value |
| --- | --- |
| Summoned by | The left controller's menu button. Pressed again, it resumes the run |
| Where it stands | Where the interface stands: in front of the player when a run is paused for the first time, and where the panel already was if one is up. 1.10 m in front of the eye and 0.10 m below it, level with the ground |
| Canvas and size | 800 × 340 pixels over 0.72 × 0.306 m: 0.9 mm of panel per canvas pixel, so a 30 px word is 27 mm, and a little over a third of the width and a third of the height of the full-size screens |
| Entries | Continue, main menu — side by side in one horizontal row; continue is positive green and main menu is navigation slate |
| Title | `PAUSED` / `已暂停`, 34 px, at the head of the panel |
| The run under it | Hidden with the container and both run panels. The held simulation keeps its exact pose, velocity and clock, ready to return after *continue* |
| Main menu | Leaves the run and returns to the title. The run survives as the save written at its last round end, which is what the menu's *continue* offers |

## The save

One run per mode, written down at the end of every round and taken down when an
arcade run ends. The slots are independent. Steam builds mirror the profile and
both slots through Steam Cloud; Pico and Quest keep them local.

| Constant | Value |
| --- | --- |
| When it is written | At the end of every completed round — the last ball back in the gun after a block hit or device, every block-hit score cube arrived, and the container's next batch just landed — and once more the moment a run starts. A wall-only volley writes nothing because its round is still in progress |
| What it holds | The mode, every occupied cell of the container: each block with the hit points it has left, and each device, with the laser's axes. Plus the balls in the magazine — the round's pickup already in it, since the save is written once the bonus has joined it — the round, the score, the smashed-block total, the best round damage, the run's clock, and where the run's own random sequence had got to |
| What a save is | A round about to start: nothing is in flight, and the window is chosen again when the next shot is fired |
| When it is taken down | The moment an arcade run ends: a full container leaves nothing to continue in that slot. The endless save remains |
| What it is not | Not the player: where the container was held, how it was turned and where the gun was are not in it, so a run picked back up keeps the current play-space frame |
| Where it lives | The user data directory, beside the profile: `run-arcade.txt` and `run-endless.txt` |
| Steam Cloud | `profile.txt` and both mode slots use the same names in Steam Remote Storage on Windows and Linux. Launch keeps the newer copy per file, uploads local-only saves, downloads cloud-only saves, and compares contents when timestamps tie. Every later save or deletion is mirrored |
| Text that is not a save | Turned away rather than half-read: *continue* offers nothing rather than a run that cannot be trusted |

## The leaderboard

The panel has two sources. The left column is the player's own board: the best
runs they have finished, kept with the profile, so it survives an app restart
and follows the same Steam Cloud sync as settings and runs. Steam builds put the
global `BBVR_ArcadeScore` top ten beside it. The end-of-run summary shows the
local list and, on Steam builds, the global list as well.

| Constant | Value |
| --- | --- |
| Entries kept | The best 10 finished-run scores, high to low. A run that does not reach the top 10 is not kept |
| What a line is | One run's total score, out of the design's scoring (see [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md)). It is not the round count or the single-round damage |
| Held | In the profile, saved with the settings: the scores are the game's own record, not a leaderboard the player edits |
| The panel | Opened from the arcade action screen's *leaderboard* cube, on a 1600 × 900 canvas with the title at y = 60, holding the menu's place in the world. The local scores occupy a 680-pixel column at the left edge. Steam builds add a matching Steam global column at x = 850; rank 1 in each column wears the readout's accent colour and the rest are plain. A compact *back* cube sits at `(1460, 760)` in the bottom-right corner |
| The summary | The same list beside the run's numbers, banked before the panel is drawn so the run reads against the ones before it. Steam builds add the matching global top-ten column to the right; all ten rows in both columns stay above the action row and inside the 1600 × 900 canvas |
| Empty | A board with no finished runs says so rather than showing a blank column |
| Steam global | Steam builds show the top ten entries from `BBVR_ArcadeScore`, sorted descending, with rank, Steam persona name and score. Finished arcade scores upload with keep-best semantics. Loading, empty and unavailable states are written in the same right column |

## Steam achievements

Steam achievements unlock immediately when their milestone event happens during
play. Loading a profile does not retroactively grant any achievement.

| Steam API name | Current condition |
| --- | --- |
| `tutorial` | Complete the final tutorial lesson |
| `bb` | Break the last block in the title's `BBVR` |
| `50` | Reach round 50 in arcade mode |
| `99` | Reach round 99 in endless mode |
| `draclyn` | Unlock the Draclyn ball with the credits' three strikes |

Clearing local progress does not revoke a Steam achievement. Pico and Quest do
not call the achievement API.

## Player options

Set from the settings panel, which is opened from the main menu's *settings*
entry, and saved with the profile. None of them changes a rule.

| Layout | Value |
| --- | --- |
| Panel distance and size | 1.45 m in front of the player, compared with the shared interface's 1.10 m. The usual settings canvas is 1600 × 1400 pixels over 1.6 × 1.4 m. Steam Frame uses 1600 × 1650 pixels over 1.6 × 1.65 m. Two equal 730-pixel panels begin at y = 140: languages on the left and the other options on the right, with a 60-pixel gap between them. Closing the settings does not move the menu's remembered place |
| Rows | The `SETTINGS` title occupies 60 pixels starting at y = 40. The language panel has its own `LANGUAGE` heading. The options panel stacks render scale, Steam Frame foveation and the three comfort levels. Steam Frame uses a taller panel so the increased choice spacing still clears the bottom actions |
| Choices | Nine language cubes form a three-by-three grid in the left panel. Render scale forms a three-by-two grid in the right panel; Steam Frame foveation forms a two-by-two grid below it. Render-scale rows are 18 cm apart, and foveation uses the same row spacing |
| Level controls | One row reads left cube, `-`, progress bar, `+`, right cube, all centred at the same height. The cubes sit at x = 890 and 1460. Signs centre at x = 1000 and 1370. The bar spans x = 1040–1340 and is 28 pixels high. Row centres are at y = 620, 810 and 1000, or 980, 1160 and 1340 on Steam Frame. The cubes carry no text below them |
| Level progress | The bar runs from 0% to 100% in ten-percent steps, uses the engine theme's default blue `(0.35, 0.55, 0.85, 0.90)` without a game override, and draws its exact percentage inside the bar |
| Limits | At 0% the left cube and `-` label are hidden; at 100% the right cube and `+` label are hidden. A hidden cube is also removed from aiming and shot queries |
| Bottom actions | Clear save, reset settings and back form one row at x = 430, 800 and 1170, at y = 1210 by default and y = 1480 on Steam Frame. They sit below both panel surfaces. They use the medium paired label canvas, 320 × 112 pixels over 0.21 × 0.0735 m |
| Confirmation | The first strike on clear save or reset settings changes its label to `CONFIRM CLEAR` / `确认清空` or `CONFIRM RESET` / `确认重置`. Only a second strike on the same cube acts. Any other control cancels the pending action |

| Option | Values |
| --- | --- |
| Vibration | Minus and plus cubes step from silent to full in 10% increments, scaling every haptic pulse |
| Render scale | Six cubes choose 100%, 110%, 120%, 130%, 140% or 150% of the runtime-recommended eye buffer. The active scale's cube is green; the other five are amber. The change is saved under `xr_render_scale` and applied live; defaults are Pico 150%, Steam Frame 130%, and other targets 120% |
| Foveated rendering | Steam Frame only: `DISABLED` / `禁用`, `LOW` / `低`, `MEDIUM` / `中` and `HIGH` / `高` cubes. The active choice is green. Disabled is the default; every change is saved and applied live through the XR runtime |
| Music | Minus and plus cubes step from silent to the music's own −10 dB in 10% increments |
| Effects | Minus and plus cubes step from silent to the level the effects were mixed at in 10% increments |
| Language | English, Simplified Chinese (中文), Russian (РУССКИЙ), Spanish (ESPAÑOL), Portuguese (PORTUGUÊS), Japanese (日本語), Korean (한국어), German (DEUTSCH) or Italian (ITALIANO), each in its own name; saved as `en`, `zh`, `ru`, `es`, `pt`, `ja`, `ko`, `de` or `it`. The active language cube is green and all others are amber, matching render scale. A first launch uses the matching system language when supported and otherwise English |
| Clear save | Resets scores, the leaderboard, unlocks, loadout and both mode saves. It leaves every player option, including language, unchanged |
| Reset settings | Restores vibration, music and effects to 100%, render scale to the current build target's default, and Steam Frame foveation to disabled. It keeps the chosen language and all game progress |

Each level is a square on the amplitude, so half way up its range is half as
loud rather than half the signal. What is *not* an option is part of the
design: the aim line is always the reflected one at its own 7 mm, the light an
event adds is always full, a laser's beam always sweeps at its own 0.24 s, and
none of them is a row in the panel.

## Anti-loop intervention

| Constant | Value |
| --- | --- |
| Trigger | No ball in the container has hit anything for 2.5 s. The count waits while every ball is outside the container, so a shot that is still on its way in gets the whole 2.5 s once it arrives |
| Response | Spawn one scrambler on the path of the ball in the container, and scatter that ball the same way a scrambler does |
| Repeat | Spawn another if it happens again |
| Spawned scrambler behaviour | Exactly like a scrambler the rounds scatter, clear run and all: it scrambles every ball that reaches it, and the ball the intervention has just thrown off keeps the line it was given and passes through the cell it was thrown off in |
| Spawned scrambler lifetime | Until the end of the round, whether or not it was reached |
| Scattered direction | The same cone as a scrambler's, around the line that ball entered the cube on |

## Session

| Constant | Value |
| --- | --- |
| Run length | Arcade has no fixed round limit: its scatter opens at 8 blocks and doubles every 10 rounds, so a player who clears nothing fills the 1000-cell container in about 36 rounds, while clearing more prolongs it. Endless has no ending: it scatters 32 blocks a round until the container holds 900 cells, then advances rounds without adding content |
| Round length | A second to about a dozen seconds of flight, plus untimed aiming. A ball wedged in a pocket of the field chews its way out rather than slipping out; with every contact counting, that chewing is quick enough to stay inside the dozen in the measured runs |
| Round length, measured | One seed and one bot, as its own physics world took the flight over: 31 s a run and a longest round of 2.8 s, with a best round of 49 damage, became 54 s and 11.1 s with 725 damage; counting one hit point per contact brought it to 24 rounds in 46.3 s, longest round 6.5 s and best round 193 damage. Scattering blocks at random rather than growing planes, same seed and bot: a 24-round slice runs 38.5 s of flight with a longest round of 10.1 s and a best round of 184 damage. With the scatter doubling, the same 24-round slice runs 26.5 s of flight, longest round 4.3 s, best round 94 damage and 365 blocks left standing — the turn a ball makes onto its way home adds about 0.1 s a round. A ball that keeps rebounding in the material still grinds it down; a ball that is merely held against a face pays once. A whole run is a few dozen rounds, and is not measured here |
| Restart time after a loss | Under 6 s, including the 3 s arcade objective |
| Pause | Any moment, mid-volley included: the run's clock and the physical world both stop and resume exactly where they were. Nothing but the wait is spent |
| Minimum play space | About 1.5 × 1.0 m: the cube is held, not walked to |

## Not in the build

| Constant | Note |
| --- | --- |
| Coins | Removed: there is no currency or shop |
| Golden mystery reward | The device and its discovery placeholder ship; the random ball/gun reward does not yet |
