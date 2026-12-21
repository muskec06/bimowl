# Phase 8 / 07 — Walkthrough video

**Goal:** `bimowl render <model> --path tour` writes an MP4.

**To do**
- Camera along the `path` of step 04: smooth, constant speed, never through a wall (use the
  clash code to check it before rendering).
- Frames rendered in ranges (`--frames 1..100`), so a run can stop and go on, and CI jobs can
  share the work; joined by ffmpeg as a separate process (check the build's licence first).
- Estimate the total time from three frames and print it before the run starts.

**Done when:** a 10-second draft walkthrough of the house plays, with its render time recorded; push.

**Out of scope:** Sound, titles, final-quality long videos on CPU.
