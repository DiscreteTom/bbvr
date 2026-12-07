# 12 Music

## Why there is music

The sound effects are the cube's own voice: they say what a shot is doing and
where. Music is the other, longer channel — it sets the pace of a session and
covers the aiming, when the cube is quiet and the player is thinking.

It is the one sound in the game that is not the cube's.

## The track

The music ships as one piece in two parts:

| Part | Role |
| --- | --- |
| Intro | The opening phrase, heard once at the top of the track |
| Body | The loop, repeated for as long as the session lasts |

- The parts play in the order **intro, body, body, body, ...**: the intro is
  heard exactly once, and the body then repeats from its own end.
- The two parts are cut so the body joins the intro cleanly, and so the body
  joins itself as it loops.
- The split is what gives the music a beginning: the track opens on the intro
  when the app starts, and again whenever the player comes back to the menu.

## Credit

The track is **Shanghai Nights**, cut into the intro and the body above. It was
generated with **Minimax Music-3.0**, an AI music model: no performer played it,
and it is not a recording.

- The credits screen carries the attribution: the panel names the track and the
  model that made it, under the game's own author.
- The source clips ship in `assets/bgm/` as *Shanghai Nights part 1.ogg* and
  *Shanghai Nights part 2.ogg*.
- BBVR dedicates its project-owned music edits to CC0 1.0, subject to the
  provider and third-party terms recorded in
  [`ASSET_LICENSES.md`](../../ASSET_LICENSES.md).
- The sound effects stay the game's own: only the music is generated.

## When it plays

- The music belongs to the **session**, not a run: it begins when the app opens
  on the main menu and plays on from there.
- Starting a run does not restart it. A run inherits the music the menu was
  already playing, and the track carries across runs.
- The pause holds the music with the run: the music is held while the run is
  paused, and goes on from where it was when the run resumes. A pause heard
  again is not a beginning.
- Coming back to the main menu from a scored run starts the track over from the
  intro, so every scored sitting at the menu opens on the beginning.
- Coming back from the tutorial keeps the current part playing. The tutorial is
  part of the sitting that started at the menu, so its return does not replay
  the intro.
- A finished run does not stop the music: the summary keeps it, and the start
  over waits for the menu. *Play again* goes straight into the next run, so it
  carries the music on like any other run.
- The music never stops for the life of the app, except to be held by the pause.

## How loud

- The music is a bed under every effect: an impact, a laser and the growth all
  read over it, so it plays well below them.
- It plays at a level of its own, below the effects, so its loudness can be
  moved without touching what the cube says.
- It is the one sound that is present for a whole run, and so the one a player
  is most likely to want down; it never swamps the cube.
- The settings panel gives the music a level of its own, beside the effects'
  level, so the two can be balanced against each other. Half way up is half as
  loud, and all the way down is silence.
