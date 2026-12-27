# Design rules

The app should look like a tool (OpenCode, Hex), not like a generated landing page,
and look the same on macOS, Windows and Linux. Tokens live at the top of
`src/styles/app.css`. New and touched code uses only these tokens; older literals
are migrated screen by screen (see `odd/tasks/redesign-no-slop.md`).

## Color

- Colors only through named roles: `--canvas`, `--surface`, `--surface-2`, `--sidebar`,
  `--border`, `--ink`, `--muted`, `--brand`, `--brand-ink`, `--brand-soft`,
  `--income`, `--expense`, `--warn` (and their `-soft` variants), `--c-<category>`.
- No hex/rgb literals in components. No gradients.
- `--brand` fill (`.btn.primary`) is for at most one main action per screen, plus
  the submit of an open dialog or inline form. Actions repeated per row and the
  sidebar's update card use `.btn` (bordered) or `.btn.ghost`.

## Shape

- Two radii: `--r-control` (6px) for buttons, inputs, chips, rows; `--r-panel` (10px)
  for panels, dialogs, popovers. Circles (`50%`) only for avatars and dots;
  fully round ends (`99px`) only for switches and progress tracks.
- Spacing on a 4px grid: `--space-1` 4 · `--space-2` 8 · `--space-3` 12 ·
  `--space-4` 16 · `--space-6` 24 · `--space-8` 32.
- Sections are divided by a 1px `--border` line, not by stacking shadowed cards.
- Shadows (`--shadow-float`) only on floating layers: menus, popovers, dialogs, toasts.

## Type

- Bundled faces, same as the website: Funnel Sans (UI, variable 300–800) and
  DM Mono (amounts; 400 and 500, the 500 file also serves heavier weights so
  bold amounts are never synthesized). Files and licenses in `src/styles/fonts/`.
- Four sizes: `--text-sm` 12 (captions), `--text-md` 13 (body, tables),
  `--text-lg` 16 (section titles), `--text-xl` 24 (page title, key numbers).
- Amounts and small numeric captions use `--font-mono` with tabular numbers.
- Sentence case everywhere. No ALL-CAPS tracked labels.

## Views

- Every tab except Resumen (it has its own widget editor) offers three layouts through
  the Vista button. They are declared in `src/lib/views.ts` and arranged in
  `src/styles/views.css`; the first one is the original and stays the default.
- A view rearranges the same markup, so every control keeps working in all of them.
  A new section the user may want to hide gets an entry in `sections` and `hidden={off("id")}`.
- Lay out by the space available (`minmax(min(100%, …))`, flex-wrap, `@container`), not by
  the window. `qa/vistas.js` walks every view and fails when something spills sideways.

## Banned

- Glass / `backdrop-filter` blur.
- `text-transform: uppercase` labels with letter-spacing.
- Sparkle ✨ icons, marketing taglines under the logo.
- Stat cards with an icon inside a tinted square.
- Tinted boxes behind a state, a tip or a chosen option (`-soft` fills with text of the same color). The text or its icon
  carries the color; a segmented control (`.kind`) raises the chosen side.
- Pills (`border-radius: 99px`) as the default shape for chips and buttons.
- Decorative shadows, glows and motion. Motion only explains a change
  (open/close, reorder) and stays under 200ms.

## Checking a change

Every redesign PR shows before/after screenshots of the affected screens in light
and dark.
