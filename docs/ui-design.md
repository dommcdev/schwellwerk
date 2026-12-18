# Schwellwerk UI/UX Design Specification

Schwellwerk's interface combines **GNOME Human Interface Guidelines (HIG)** discipline with **paid macOS pro-audio craft** (MainStage, Logic Pro, Things 3, Linear): calm, legible, immediate, and usable by an organist who barely knows what MIDI or audio buffers are.

## Core Design Principles

1. **Instrument first, quiet chrome.** Neutral surfaces with one semantic accent — warm organ brass (`#D9A441` dark / `#A8701A` light) — reserved strictly for active stops, chosen controls, and live interaction states.
2. **Strict 4-step typographic scale.** Page title (`20px/600`), muted sentence-case group header (`13px/500`), row label (`14px/400`), muted secondary/hint text (`13px/400`). No ALL-CAPS labels, no decorative badges, no technical jargon on primary surfaces.
3. **Boxed lists & spacing cadence.** Related controls share one rounded surface (`10px` radius) separated by `1px` inset hairlines, `48–56px` row height, `16px` horizontal padding, `8px` title-to-box gap, `26–28px` between groups.
4. **Plain human language.** Speak in musical and physical terms, never engineering internals:
   - `Response speed`: **Fastest / Fast / Balanced / Safe** (never raw buffer frames on primary screens).
   - `Natural wind sag` (never "Coupled pneumatic wind network validated against Koenig 2026").
   - `Room acoustics`: **Organ's own recording / Warm parish church / Large cathedral** (never "8-channel unitary Hadamard FDN").
   - `Silence` (calm button, never an alarming red `Panic` button in resting state).
   - `Keyboard` / `No keyboard` (never `MIDI` / `No MIDI` in the main toolbar).
5. **Aggressive progressive disclosure.** Daily musical controls stay front-and-center; technical settings (pitch resampler quality, custom WAV room recording, file locations, raw MIDI channel/CC/note numbers) sit cleanly inside collapsed **Advanced** / **Edit manually** disclosures, still searchable across all Settings pages.
6. **Guided, zero-jargon MIDI Learn sheet.** Clicking **Assign…** on any manual opens a dedicated sheet with **two large, unmistakable side-by-side primary action cards**:
   - **Detect keyboard** (*Press any key*) — binds a full keyboard or pedalboard on a single press.
   - **Detect key range** (*Press lowest, then highest key*) — 2-step guided capture for split keyboards (e.g. Pedal + Great on one controller) or compact 49/61/76-key keyboards, with visual keyboard zone preview.
   - Expression pedals open a matching **Detect expression pedal** (*Move pedal from closed to open*) sheet with a live calibrated travel bar and instant **Reverse direction** toggle.
   - Manual channel, range, transpose, and CC editing lives quietly inside a collapsed **Edit manually** disclosure at the bottom of the sheet.
7. **No engineering HUD on performance screens.** Voice counts, stream slots, callback microseconds, wind pressure in Pascals, and RAM savings belong in **Menu → Diagnostics**, never permanently stamped across the bottom of the playing window. Surface issues inline only when something actually needs attention, with a one-click fix.
8. **First-class empty states & immediate feedback.** Empty Library invites action with a single primary **Open organ…** CTA. Settings apply live with zero `OK`/`Apply` walls.
