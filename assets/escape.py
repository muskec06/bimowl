# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Mustafa Keceli
"""Walks the people of a level out of the building with JuPedSim (pip install jupedsim).

usage: python escape.py escape.json [--level L01] [--seed 1] [--speed 1.2] [--save folder]
       python escape.py escape.json --compare    (lengths of ways only)

Each level by itself: everybody starts at once, at a place of their own in the room, and goes to the nearest
exit; at a door they are outside, at a stair they step on it and are gone. Stairs, people of other
levels, smoke, and the time until somebody starts are not in it. `--save` writes a file for each level
that JuPedSim's viewer and PedPy read. No time from here proves anything (docs/FIRE.md).
"""
import argparse
import json
import pathlib

import jupedsim as jps
from shapely import box, polygons, unary_union
from shapely.geometry import MultiPolygon

RADIUS = 0.2
NARROW = 0.5


def metres(points):
    return [(x / 1000, y / 1000) for x, y in points]


def floor(level):
    """The parts of a level where one can walk to an exit, and the exits."""
    exits = [polygons(metres(e["outline"])) for e in level["exits"]]
    open_ = [box(*(v / 1000 for v in r)) for r in level["open"]]
    # closes the joints between cells
    area = unary_union(open_ + exits).buffer(0.01, join_style="mitre").buffer(-0.01, join_style="mitre")
    # nobody squeezes through less than half a metre, say between a column and a wall
    area = area.buffer(-NARROW / 2, join_style="mitre").buffer(NARROW / 2, join_style="mitre")
    parts = list(area.geoms) if isinstance(area, MultiPolygon) else [area]
    # a cell: slanted walls come as steps
    return [a.simplify(0.1) for a in parts if any(e.representative_point().within(a) for e in exits)], exits


def length(router, at, to):
    try:
        line = router.compute_waypoints(at, to)
    except Exception:
        return float("inf")
    return sum(((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2) ** 0.5 for a, b in zip(line, line[1:]))


def compare(level):
    """The longest way of each room beside that of `bimowl ways`, both from 400 mm off the walls."""
    parts, exits = floor(level)
    found = []
    for part in parts:
        router, free = jps.RoutingEngine(part), part.buffer(-0.4)
        ends = [e.centroid for e in exits if e.centroid.within(part)]
        for room in level["rooms"]:
            spots = [polygons(metres(ring)).intersection(free) for ring in room["outlines"]]
            spots = [g for q in spots for g in getattr(q, "geoms", [q]) if g.geom_type == "Polygon" and not g.is_empty]
            ways = [min(length(router, c, (e.x, e.y)) for e in ends) for g in spots for c in g.exterior.coords]
            ways = [w for w in ways if w < float("inf")]
            if ways:
                found.append((max(ways) - room["way"] / 1000, room["id"], max(ways)))
    if not found:
        print(f"{level['level']}: no room is wide enough to compare")
    else:
        (a, _, _), (b, worst, far) = min(found), max(found)
        print(f"{level['level']}: {len(found)} rooms, {a:+.1f} to {b:+.1f} m beside bimowl, most in {worst} ({far:.1f} m)")


def walk(level, seed, speed, limit, save):
    parts, exits = floor(level)
    left, out = 0, []
    for n, part in enumerate(parts, 1):
        router = jps.RoutingEngine(part)
        writer = None
        if save:
            pathlib.Path(save).mkdir(parents=True, exist_ok=True)
            name = level["level"] + (f"-{n}" if len(parts) > 1 else "")
            writer = jps.SqliteTrajectoryWriter(output_file=pathlib.Path(save) / f"{name}.sqlite")
        sim = jps.Simulation(model=jps.CollisionFreeSpeedModel(), geometry=part, trajectory_writer=writer)
        ways = []
        for k, e in enumerate(exits):
            if not e.representative_point().within(part):
                continue
            stage = sim.add_exit_stage(e.buffer(-0.03, join_style="mitre"))
            ways.append((k, sim.add_journey(jps.JourneyDescription([stage])), stage, e.representative_point()))
        to = {}
        for room in level["rooms"]:
            for ring in room["outlines"]:
                spot = polygons(metres(ring)).intersection(part)
                if spot.area < 0.3:
                    continue
                spot = max(spot.geoms, key=lambda s: s.area) if hasattr(spot, "geoms") else spot
                share = room["persons"] if len(room["outlines"]) == 1 else room["persons"] // len(room["outlines"])
                try:
                    places = jps.distribute_by_number(
                        polygon=spot, number_of_agents=share, distance_to_agents=2 * RADIUS,
                        distance_to_polygon=RADIUS, seed=seed)
                except Exception as e:  # too many for the free floor
                    print(f"  {room['id']}: {share} persons do not fit: {e}")
                    continue
                for at in places:
                    k, journey, stage, _ = min(ways, key=lambda w: length(router, at, (w[3].x, w[3].y)))
                    agent = sim.add_agent(jps.CollisionFreeSpeedModelAgentParameters(
                        position=at, journey_id=journey, stage_id=stage, desired_speed=speed, radius=RADIUS))
                    to[agent] = k
        while sim.agent_count() > 0 and sim.elapsed_time() < limit:
            sim.iterate()
            for a in sim.removed_agents():
                out.append((sim.elapsed_time(), to[a]))
        left += sim.agent_count()
        if writer:
            writer.close()
    return out, left


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("file")
    ask.add_argument("--level")
    ask.add_argument("--seed", type=int, default=1)
    ask.add_argument("--speed", type=float, default=1.2, help="m/s of everybody")
    ask.add_argument("--limit", type=float, default=600, help="seconds after which it stops")
    ask.add_argument("--save")
    ask.add_argument("--compare", action="store_true", help="the lengths of ways beside those of bimowl")
    a = ask.parse_args()
    model = json.loads(pathlib.Path(a.file).read_text(encoding="utf-8"))
    for level in model["levels"]:
        if a.level and level["level"] != a.level:
            continue
        if a.compare:
            compare(level)
            continue
        out, left = walk(level, a.seed, a.speed, a.limit, a.save)
        print(f"{level['level']}: {len(out)} persons out in {max((t for t, _ in out), default=0):.0f} s"
              + (f", {left} still in after {a.limit:.0f} s" if left else ""))
        for k, e in enumerate(level["exits"]):
            own = [t for t, x in out if x == k]
            print(f"  {e['id']} {e['width']} mm: {len(own)} (bimowl: {e['takes']:.0f}), last at {max(own, default=0):.0f} s")


if __name__ == "__main__":
    main()
