The model in `main.bimowl` is a masonry house of one floor as it stands today: a bedroom, a hall and a living room under a flat concrete roof. It gets a
storey on top for a family, by its brief (`brief.req`). Describe it as work on a standing building: what the file says about the house of today stays as it is,
and what comes down, what is altered and what is new is written after it, so that the price and the plans of the works can be made from the model.
Asked for: a stair of two flights in the hall, through the roof of today, which becomes the floor of the new storey; every side one could fall from has its guard.
The new storey stands on the outer walls and has outer walls of masonry, 300 mm, light inner walls of boards on studs, and a concrete roof 3 m over its floor with a
low parapet: an upper hall with daylight, two bedrooms with windows to the south and a bathroom with a small high window, each entered from the upper hall. Below, the living room, which one reaches
only through the bedroom today, gets a door from the hall; nothing else changes there. Doors do not open into the stair.
The bathroom has a shower, a toilet and a basin, floor and walls tiled, and is made ready for its fitters: `draw . --all` gives the sheets that show its walls from inside, of no other room,
with the water, drains, lights and sockets, and with a fixed electric connection for a towel heater on a wall, away from the shower.
Finish when `check` (without warnings), `test . --final` and `clash` are clean, and look at `./bw works .` too: it must name the hole in the roof of today and what is new.
