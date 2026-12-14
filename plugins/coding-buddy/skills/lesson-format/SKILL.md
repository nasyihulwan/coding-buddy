---
name: lesson-format
description: How to build Coding Buddy board steps with the show_lesson tool, including the rust_memory, plot, physics, and code visual formats with examples. Use before calling show_lesson.
user-invocable: false
---

# Building a board step (`show_lesson`)

```json
{
  "title": "Ownership: move",
  "transcript": "Markdown shown on the board (learner's language).",
  "speech": "Optional plain narration. Omit to read the transcript (code blocks are skipped).",
  "speak": true,
  "visuals": [ ... ]
}
```

Rules:
- `title`: 2–6 words. `transcript`: 40–150 words, Markdown, may include a short fenced code block.
- `speech`: write it when the transcript has symbols or code that sound bad read aloud
  (say "x kuadrat" not "x^2"). No Markdown in `speech`.
- 0–2 visuals per step. Each visual may have a `caption` (one line).

## `rust_memory`: stack/heap step-through

Each step is a **full snapshot** after `line` runs (not a diff). Keep the same `name` for a slot
and the same `id` for a heap block across steps so changes animate.

```json
{
  "kind": "rust_memory",
  "code": "let s1 = String::from(\"hi\");\nlet s2 = s1;\nlet r = &s2;",
  "steps": [
    { "line": 1, "note": "`s1` di stack: pointer, len, cap. Isi \"hi\" di heap.",
      "stack": [ { "name": "s1", "ty": "String", "value": "ptr | len 2 | cap 2", "points_to_heap": "h1" } ],
      "heap":  [ { "id": "h1", "value": "\"hi\"" } ] },
    { "line": 2, "note": "Move: pointer disalin ke `s2`, `s1` tidak valid lagi.",
      "stack": [ { "name": "s1", "ty": "String", "value": "ptr | len 2 | cap 2", "moved": true },
                 { "name": "s2", "ty": "String", "value": "ptr | len 2 | cap 2", "points_to_heap": "h1" } ],
      "heap":  [ { "id": "h1", "value": "\"hi\"" } ] },
    { "line": 3, "note": "`r` meminjam `s2` (shared borrow).",
      "stack": [ { "name": "s1", "ty": "String", "value": "ptr | len 2 | cap 2", "moved": true },
                 { "name": "s2", "ty": "String", "value": "ptr | len 2 | cap 2", "points_to_heap": "h1" },
                 { "name": "r", "ty": "&String", "value": "&s2", "points_to_slot": "s2" } ],
      "heap":  [ { "id": "h1", "value": "\"hi\"" } ] }
  ]
}
```

Slot fields: `name`, `value`, optional `ty`, `mutable` (shows `mut`), `moved` (greyed, struck
through), `points_to_heap` (blue arrow to a heap block), `points_to_slot` (dashed arrow for a
borrow), `frame` (function name, default `main`; use it for calls). Heap fields: `id`, `value`,
optional `ty`, `freed` (fading, use on the step where it is dropped, then remove it next step).
Copy types (`i32`, `f64`, `bool`, `char`) have no heap block. Show drop at scope end with a final
step.

## `plot`: functions, points, vectors

```json
{
  "kind": "plot",
  "functions": [ { "expr": "x^2 - 2x - 3", "label": "f(x)" }, { "expr": "2x - 2", "label": "f'(x)" } ],
  "points": [ { "x": -1, "y": 0 }, { "x": 3, "y": 0 }, { "x": 1, "y": -4, "label": "puncak" } ],
  "vectors": [ { "dx": 3, "dy": 2, "label": "a" } ],
  "x_min": -4, "x_max": 6
}
```

Expression syntax: `+ - * / ^`, parentheses, implicit multiplication (`2x`, `3sin(x)`),
`sin cos tan asin acos atan sinh cosh tanh sqrt abs ln log exp floor ceil sign min max pow`,
constants `pi`, `e`. Variable is `x` (or `t`). `log` is base 10, `ln` natural. `y_min`/`y_max`
are optional (auto-fit). Learners can hover to read values.

## `physics`: animated simulations (SI units, degrees)

```json
{ "kind": "physics", "sim": { "type": "projectile", "v0": 20, "angle_deg": 45, "h0": 0, "g": 9.81 } }
{ "kind": "physics", "sim": { "type": "pendulum", "length": 1.0, "angle_deg": 30, "damping": 0 } }
{ "kind": "physics", "sim": { "type": "spring", "mass": 1, "k": 10, "x0": 0.3, "damping": 0 } }
{ "kind": "physics", "sim": { "type": "orbit", "gm": 1, "r0": 1, "v0": 1.2 } }
```

Each shows live readouts (t, position, velocity, energy or period). Orbit: `v0 = sqrt(gm/r0)` is
circular, below `sqrt(2gm/r0)` is an ellipse, above escapes.

## `code`: listing with highlighted lines

```json
{ "kind": "code", "language": "rust", "code": "fn main() {\n    let v = vec![1, 2, 3];\n}", "highlight_lines": [2] }
```

## Good step sequence (example: borrowing)

1. Text + `code`: the snippet that fails to compile, error line highlighted.
2. `rust_memory`: why (two `&mut` to the same slot).
3. Text + `code`: the fix. Then ask a prediction question in the terminal.
