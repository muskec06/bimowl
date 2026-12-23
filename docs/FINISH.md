# A finish by an image model

`bimowl render` works without any service. If you want finer cloth, stone and light in a presentation, one more
word sends the finished picture through your own Google Gemini:

```
export GEMINI_API_KEY=…                                             # your own key; Google bills you
bimowl render examples/house --shot living --finish fast            # living.png and living-finished.png
bimowl render examples/house --shot living --finish fine --from living.png   # a picture made before, not rendered again
bimowl render examples/house --plan L00 --finish fast               # the level; names, doors and legend stay ours
```

| `--finish` | Model | List price of a picture (2K), read 2026-12-23 |
| --- | --- | --- |
| `fast` | gemini-nano-banana-3 | $0.05 |
| `fine` | gemini-3-pro-image | $0.13 |

- **What leaves your machine:** the picture and a fixed English text (`crates/bimowl-finish/src/lib.rs`). No model, no
  names, no place; a plan goes without its names. The call asks Google not to store it. Before the call the command says
  what is sent, to whom and the price; it is made once and never repeated by itself. With the variable `CI` set it is
  not made at all.
- **Your picture stays as it is.** The answer lies beside it as `…-finished.png`. It says in its data that an image
  model made it, and Google adds its own invisible mark (SynthID).
- **The guard** compares both pictures thing by thing. It knows which element, and which material of it, is at every point. When
  an outline is gone, a thing has another colour, a plain surface has become slats or boards, or a large patch is new or gone, the
  answer is refused: it is named `…-refused.png` and the command says what changed.
- **What the guard does not see:** things smaller than 0.4 % of the picture, unless they are one of several alike (chairs
  round a table are judged together); moves of less than about 2 % of its width; small additions (a door handle, a
  cable, a book); the view through a window; and changes of light. Look at the picture before you show it.
- Only a picture: nothing may be measured, counted or built from it, and bimowl reads nothing back.
