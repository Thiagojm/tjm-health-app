---
name: interview
description: "Fill in or complete the health record by asking the user questions in short thematic blocks. Use when the user wants to do, continue, or resume the interview, or to fill in one part of the record. Example requests: \"vamos fazer a entrevista\"."
---

# Interview

Section names in bold refer to `AGENTS.md` at the record root, unless the section is in this file. Paths are relative to the record root.

Short thematic blocks, in order: personal data (including blood type, emergency contact, implanted devices, health insurance, advance directives, and organ donation) and attending physicians → past history → family history → medications, supplements, allergies, vaccines → habits and current measurements. Before asking anything, read the person's existing files and list what is already filled; never ask again about items that are already filled, unless the user wants to review them. Ask a few questions at a time. At the end of each block write the corresponding file(s), add known conditions to `problems.csv`, update `timeline.md` for dated events, append dated measurement values to `measurements.csv` as in the section "Recording measurements" of `.agents/skills/record-visit-or-measurements/SKILL.md`, validate, show the summary, and follow **Saving changes**.

When the user names no block, continue from the first incomplete one. If every block is filled, say so and offer to review one.

When the user asks for a single block, do only that block: write its file(s), show the summary, follow **Saving changes**, and stop.
