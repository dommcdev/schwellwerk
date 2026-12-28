# Schwellwerk UI/UX Research & Design Defense

Primary-source design research synthesizing **Apple Human Interface Guidelines (HIG)**, **GNOME HIG / libadwaita**, **Gestalt psychology & Nielsen Norman Group (NN/g)**, **independent Mac/Linux UI critiques**, and **pro-audio instrument ergonomics** (MainStage, Logic Pro, GarageBand, Pianoteq, MuseScore).

Every design choice, word, icon, and container in `crates/schwellwerk-ui` must trace directly to these findings rather than folklore or ad-hoc intuition.

---

## 1. Primary Sources & Critiques Consulted

### Apple HIG & Independent Mac Design Critiques
- **Apple HIG (macOS):** Toolbars (context-driven actions, avoid overcrowding, automatic width adaptation), Popovers (single active instance, click-outside dismissal, focused localized controls rather than cascading flows), Settings (`Ctrl/Cmd+,`, logical categories), Empty States (never leave daunting blanks; explain absence + one primary CTA), Progress Indicators (always prefer determinate bars over indeterminate spinners whenever work is measurable).
- **Mario Guzmán — *Macintosh Layout & Toolbar Guidelines*** (`marioaguzman.github.io/design/layoutguidelines/`, `toolbarguidelines/`):
  > *"Users tend to ignore symmetry and balance but will notice inconsistency. Inconsistencies in a window can also lead users to conclude that the window was poorly designed and/or implemented."*
  - Drives our strict vertical-rail alignment across Settings sliders/readouts, symmetric margins, and uniform button/popover sizing.
- **Nikita Prokopov (Tonsky) — *"It's hard to justify Tahoe icons"*** (`tonsky.me/blog/tahoe-icons/`):
  > *"The main function of an icon is to help you find what you are looking for faster. If everything has an icon, nothing stands out."*
  - Drives our restraint: menu items (`App Menu`, `Organ Switcher`, `Library Overflow`) stay clean, scannable text without decorative icon noise; icons are reserved strictly for high-frequency spatial anchors (Menu, Audio speaker, Keyboard piano, Panic, Settings gear, and Settings sidebar categories).
- **Craig Hockenberry & John Gruber (toolbar label legibility):** Pure icon-only toolbars create ambiguity for infrequent users. Status controls whose state changes (`Audio`, `Keyboard` / `2 keyboards` / `No keyboard`) keep **icon + concise label**; only universally unambiguous utilities (`Menu`, `Panic`, `Settings`) are icon-only with tooltips and shortcuts.
- **macOS System Settings vs. System Preferences critiques (Pro Audio perspective):** Consumer OS trends toward deep iPad-style nesting and oversized chrome hurt musicians who need immediate hardware visibility and troubleshooting. Schwellwerk keeps Settings flat (4 shallow sections, zero deep sub-pages, remembers last opened section) and surfaces live Audio & Keyboard quick controls directly from toolbar popovers.

### GNOME HIG / libadwaita (`developer.gnome.org/hig/`)
- **Header Bars** (`patterns/containers/header-bars.html`): Three alignment zones (start / center / end). *"Contents should dynamically update based on view or mode changes to keep controls relevant to the immediate context."*
- **Boxed Lists** (`patterns/containers/boxed-lists.html`): Best for small static groups (preferences, organ pickers). Differentiate multiple text lines by size, weight, and color; constrain max width for readability.
- **Placeholder / Status Pages** (`patterns/feedback/placeholders.html` — `AdwStatusPage`): Centered symbolic icon (subtle neutral color, not shouting), concise heading, one-line guidance, and one suggested primary action button.
- **Progress Bars** (`patterns/feedback/progress-bars.html`):
  > *"Some tasks can be made up of a series of stages, each of which has a separate time estimation. In these situations, try to create a single composite calculation of the remaining time for the entire task."*
  > *"Progress bars should have a text label that describes how much of the task has been completed... expressed using units which are appropriate to the task."*
  - Directly drives our composite weighted `LoadSnapshot` progress bar (never sticking at `100%` during console image decode or audio startup) and real unit counters (`Rank 12 of 44`, `18 of 48 console images`).
- **Writing Style** (`guidelines/writing-style.html`):
  > *"Try to find the fewest possible words to satisfactorily convey the necessary meaning. However, do not shorten text to the point of losing meaning. A three-word label that provides clear information is better than a one-word label that is ambiguous or vague."*
  > *"Use words, phrases, and concepts that are familiar to the people who will be using your app, rather than terms from the underlying system."*
  - Ellipses (`…`) ONLY when clicking requires further input (dialog/picker/sheet). No trailing periods on single-phrase labels/headings. Avoid `"you"`/`"my"` and Latin abbreviations (`e.g.`, `i.e.`).
- **Where we intentionally diverge from rigid libadwaita dogma:** Critiques of libadwaita for pro-audio software rightly note that oversized CRUD padding breaks dense musical instruments. Schwellwerk applies GNOME HIG calm to **Library, Settings, Popovers, and Empty States**, while giving the **Organ Console** full-bleed photorealistic artwork (with zoom/pan) and MainStage-style live immediacy.

### Gestalt Psychology, NN/g & Disabled-Control Critiques
- **Proximity vs. Common Region / Card Overload (NN/g):** Wrapping every group in a heavy bordered card flattens hierarchy ("when everything is a card, nothing stands out") and breaks scanability on homogeneous lists. In **Console (Controls)** and **Stops**, divisions are separated by whitespace and crisp headings rather than nested card boxes.
- **Single-object affordance (NN/g Common Region):** *"What users perceive as one thing should act as one thing."* A hovered Library organ row must itself open the organ on click—never display a hover highlight that ignores clicks outside a small trailing button.
- **Disabled Buttons Critique (NN/g & Adam Silver):** Greyed-out buttons in an empty-state toolbar act as dead ends with low contrast and zero explanation. Contextual organ actions (`Volume`, `Transpose`, `Panic`, `Play MIDI`, `Record`) are **hidden completely** until an organ is open.
- **Progressive Disclosure & Information Scent (Jakob Nielsen / NN/g):** Hide hardware-specific/specialist tuning behind clearly labeled **Advanced** disclosures; keep core physics (wind network, onset transients, pipe coupling, direct/diffuse swell isolation) working automatically at researched defaults rather than exposing engineering switches.

### Pro-Audio Reference Benchmarks
- **MainStage:** Top control bar gives instant live reassurance (MIDI activity, audio status, one-click Panic) while Performance mode strips away chrome so the instrument dominates the screen.
- **GarageBand:** Plug-and-play simplicity, friendly device labels, one-click hardware refresh, zero jargon.
- **Pianoteq:** Live MIDI activity indicator inside keyboard settings so players can confirm keys are arriving before troubleshooting manuals.
- **MuseScore Studio:** Keeps MIDI/audio setup accessible in one click without turning the main canvas into an engineering HUD.

---

## 2. Word-by-Word & Pixel-by-Pixel Defense of Key Decisions

| Surface | Decision | Research Justification |
|---|---|---|
| **Empty-state toolbar** | Shows only `≡ Schwellwerk` (left) and `🔊 Audio`, `🎹 No keyboard`, `⚙` (right). | NN/g & Adam Silver (hide irrelevant contextual actions instead of disabling); GNOME Header Bars (update contents by mode). |
| **Audio & Keyboard buttons** | Icon + short status label (`Audio`, `Keyboard` / `2 keyboards` / `No keyboard`); friendly device names in anchored popover; raw ALSA/PipeWire IDs only in Diagnostics. | Craig Hockenberry (don't hide changeable labels behind ambiguous icons); GNOME Writing Style (user-familiar names, not system strings); MainStage (immediate hardware check without raw backend clutter). |
| **App Menu & Organ Switcher** | Clean text rows, no per-item icons; ellipsis (`…`) strictly on dialog triggers (`Open organ…`, `Settings…`). | Tonsky (if every menu item has an icon, nothing stands out); GNOME Writing Style (strict ellipsis rule). |
| **Library rows** | Entire row opens the organ on click; `"Active"` state badge instead of `"Open"` next to `"Reload"`; clean `⋯` overflow menu for favorite/reorder/remove. | NN/g Common Region (a highlighted row must act as one target); unambiguous state vs. action copy. |
| **Loading modal** | Single composite weighted progress bar (`0%..100%`) across Reading → Pipes (per-rank & per-sample) → Console images → Audio start, with real unit counts and `Cancel` (`Esc`), keeping previous organ alive until swap. | GNOME Progress Bars (composite multi-stage progress + task units + cancel); Apple HIG (prefer determinate over fake 100% stalls). |
| **Photorealistic Console** | Organ's own artwork by default (GrandOrgue panels + Hauptwerk `DisplayPage` with `KeyImageSet` + `TextStyle`/`TextInstance`), zoom/pan + fit reset, right-click MIDI Learn, subtle panel switcher only when helpful. | MainStage Perform Mode (instrument owns the viewport); avoids forcing consumer CRUD chrome onto a musical instrument. |
| **Settings** | 4 shallow sections (`Audio`, `Keyboards`, `Sound`, `General`), remembers last section, scrollable sidebar & content (`.min_h(0.0)` everywhere), laser-aligned slider rails, pruned internal DSP knobs, live search across all controls. | Mario Guzmán (strict alignment & consistency); pro-audio critique of deep System Settings nesting; NN/g Progressive Disclosure. |
| **Diagnostics** | Leads with a plain-language health summary (`Audio running smoothly` / `Audio dropouts detected` + 1-click fix) above collapsible/structured technical metrics and XDG paths. | GNOME Writing Style & MainStage (actionable reassurance first, raw telemetry on demand). |
