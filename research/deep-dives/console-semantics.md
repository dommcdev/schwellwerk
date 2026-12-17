# Console semantics: what switches actually do

Research deep-dive for Schwellwerk. This document is about the *meaning* of console events, not their screen arrangement. It separates four state layers that are often conflated:

1. **Physical control state**: key, drawstop, toe/ thumb piston, shoe, ventil, MIDI device.
2. **Logical registration state**: demanded stops, couplers, mutations, tremulants and combinations.
3. **Pallet/voice state**: which notes have opened a wind path, including latches and captured-note devices.
4. **Audible state**: samples/voices still in attack, sustain or release, possibly after a stop has been removed.

An implementation that stores only “stop on/off” cannot correctly represent sostenuto, momentaries, MIDI loss, combination capture, a rank shared by two stops, or a crescendo layered over a hand registration. The terms below have real instrument variations; where there is no single convention, a test profile must name the convention explicitly.

## Executive conclusions

- A stop is a **control over a mapping**, not a pipe and not necessarily a unique rank. A stop can switch several ranks; several stops can address the same rank/pipes; extension can supply pitches outside the original rank compass.
- Couplers are note-routing operators. Unison, octave and sub-octave couplers alter which destination keys are actuated. “Bass” and “melody” couplers are *conditional note-routing* devices, not extra ranks. They are normally evaluated on the source keyboard’s note event and range, and can interact with other couplers.
- A ventil is a **group gate** for a defined set of stops, and combination action commonly uses ventils as an exclusive alternative to drawing a stop list. “Ventil on” can mean the associated group is enabled, or that the wind is cut off: UI labels and source data must establish polarity.
- Combination pistons recall a registration snapshot, but capture scope and merge/replace rules are instrument-specific. General cancel is not universally “turn off all stops”: it may clear combination-set state, exclude hand-set items, reset a ventil, or affect only the currently selected division.
- Crescendo is a sequence of registrations/stages, usually *additive* to the manual registration; German Walze-style implementations may instead behave as full staged registrations. Never infer one from a fader graphic.
- Sostenuto is an event-time latch: capture the notes already sounding when the control is engaged; do not capture later notes. Sustain is the converse pedal behavior for notes played while held. These are distinct from a momentary/pizzicato coupler.
- Floating division means a division’s keyboard/ranks can be coupled to a selected manual (or otherwise reassigned), not that its identity or stop state is copied. Existing keys and shared ranks must not be duplicated as new independent voices merely because the division is “floating”.
- Short octave is an historical keyboard mapping with missing/altered low chromatic keys, not a normal octave transposition. Split stops are a threshold-dependent mapping on a divided manual; boundary and overlapping-key semantics must be explicit.
- Theatre-organ second touch is a second control event from continued key travel after the ordinary note-on. It often activates a stop/coupler/effect; it is not polyphonic aftertouch and must not retrigger the note.
- MIDI disconnect is a transport failure that can orphan held notes and controls. Recovery requires device-scoped synthetic note-offs, controller-state policy and explicit resynchronization; MIDI “panic” messages alone are not guaranteed to reach the disconnected receiver.
- All semantics below can be represented and tested as event streams with expected *logical gates*, *destination key activations*, *rank demand counts*, and *voice lifecycle*. Do not test only what the UI lamp displays.

## 1. A runnable state model

For each source manual `M`, key number `k`, and stop mapping `S`, retain:

```
physical key state:       down/up, source, last event time
logical key references:   set of routes that currently demand destination key(s)
stop state:               manual, combination, crescendo, reversible, momentary layers
coupler state:            engaged, momentary-held, note window/type
rank demand:               set/multiset of origins for each rank pipe/key
voice state:              idle -> attack -> sustain -> release -> idle
captured-key set:         per sostenuto/sostenuto-like device
```

The aggregate pipe gate is boolean (“at least one valid route requests this pallet”), but the **origin set** must be retained so that removing one of two registrations does not close a pallet still requested by the other. This is important for unison couplers, shared ranks, multiple manuals and two stops that unify to the same pipe. Voice identity policy (one shared voice, two unison voices, or phase-coherent duplicate suppression) is a separate design decision. For a sampled organ, when two stops request the same physical pipe at the same pitch, the default should be one pipe/one voice with reference-counted demand, unless the organ definition deliberately represents two independently recorded pipes.

Suggested event order for a timestamp:

1. Apply disconnect/reset and physical control changes.
2. Apply switch graph actions (including exclusive-group resolution).
3. Resolve combination, ventil and crescendo layers.
4. Recompute active stop-to-rank maps and coupler routes.
5. Reconcile destination key demand counts (open only on 0→positive, close only positive→0).
6. Run sample/voice transitions; stop disengagement must initiate release, not hard mute, unless the pipe/stop definition says otherwise.

This ordering is proposed, not an organ-wide standard. A real setter may sequence actions mechanically or with a control circuit. Determinism is nevertheless a software requirement; simultaneous events should have documented tie-breaking.

### Notation used in event tests

- `K(M,C4,down/up)` means a physical key event on manual M.
- `STOP(S,on/off)`, `COUPLER(C,on/off)`, `PISTON(P)`, `SET(on/off)`, `VENTIL(V,on/off)`.
- `CC(device,controller,value)`, `DISCONNECT(device)`, `RECONNECT(device)`.
- `D(M,k)` is the logical demand on destination pallet/key `k` of manual M.
- `R(rank,k)` is the aggregate demand on a rank pipe. `R=1` means the pipe is keyed; it does not imply a single voice-source origin.
- “Release” means the existing pipe voice enters its normal release path. It need not become silent immediately.

For MIDI-generated streams, include source device, port, group/channel, and event timestamp in every assertion. A note number without device identity is insufficient for correct disconnect cleanup.

## 2. Couplers: routing, not tonal registration

### 2.1 Unison and octave routes

An ordinary intermanual coupler lets key events from a source manual actuate a destination manual’s corresponding keys. A `Gt–Ped` coupler, for example, routes Great notes to pedal notes at unison; it does not necessarily couple pedal stops to the Great. Direction matters. A coupler can be intra-manual (e.g. Swell octave), intermanual, or a derived route through a chain.

An octave coupler applies an offset to the destination key: `k + 12` for super-octave, `k - 12` for sub-octave. The source key continues to sound through its own division if that division has an enabled stop. The destination route is then independently tested against destination manual compass, coupler note window, stop/rank map and any other constraints. A sub-octave coupler cannot create a note below the lowest available key/pipe without an extension or explicit mapping.

**Do not implement octave couplers as “play every stop one octave higher.”** The conventional model is a key-action route into the destination division; the destination’s stops and ranks determine the sound. A coupler may therefore sound a 4′ pipe one octave above the played key, a borrowed 8′ rank, or nothing where no destination key/rank is available. Rank mapping can itself be octave-shifted in unit organs, so routing and rank pitch mapping compose.

### 2.2 Bass and melody couplers

These are conditional couplers, usually used with intermanual coupling:

- **Bass coupler**: route only notes below a defined split/boundary to the destination, commonly to supply pedal bass from a manual. It is often associated with an automatic pedal function.
- **Melody coupler**: route only the highest currently held note (or a defined upper note region, depending on instrument) to another division so the melody can be highlighted.

There is no universal boundary rule. Sources may define the split by MIDI note, keyboard key index, or “highest note currently held.” Melody selection becomes nontrivial with repeated same-pitch notes, legato overlap, chord changes and key release. Define the algorithm in the organ profile, including hysteresis (if any) and whether selection follows source note-on order or highest sounding pitch.

**Test sequences (example profile: Bass split below C3; Melody = highest held note):**

1. `COUPLER(Bass,on); K(Great,C2,down)` → `D(Pedal,C2)=1`; `K(Great,C4,down)` → no additional pedal demand.
2. Release C2 while C4 remains down → pedal C2 releases; Great C4 remains.
3. `COUPLER(Melody,on); K(Great,E4,down); K(Great,C5,down)` → melody destination demand moves E4→C5 (profile may overlap for a short transition, but must not leave E4 latched).
4. Release C5 while E4 is still physically held → melody route returns to E4.
5. Disconnect source keyboard while notes held → all its source-derived demands are removed, including bass/melody routes.

### 2.3 Coupler cascades, cycles and limits

Legacy ODFs can encode “couple to subsequent” rules for intra-/intermanual and octave coupling. A naïve recursive graph can make a cycle, double-count routes or produce runaway transposition. Resolve couplers as a finite graph with visited `(manual,key,route)` states and a hard bound on route depth. Deduplicate identical destination key demands while retaining origin references. A route cycle is a validation error or is cut by a documented visited-state policy; it must never recurse indefinitely.

**Composition test:** source Great C4 with Great→Swell unison and Swell→Pedal super-octave yields Swell C4 and Pedal C5 if cascade is enabled. If cascade is disabled, only Swell C4. Add a direct Great→Pedal route and confirm Pedal C4 and C5 are both requested, with independent release accounting.

### 2.4 Mechanical/electrical constraints behind “coupling”

Mechanical tracker organs usually have direct mechanical couplers that add keys/trackers to the action; simultaneous couplers can increase touch weight and make action response less uniform. A software VPO has no key force to add, but it must retain the *musical consequences*: extra pipes, extra wind load, additional release tails, and shared-rank demand. Electrical coupling can route keying without physically moving another keyboard; unit organs can use relay/unification to make one rank available in multiple divisions. Do not emulate tracker touch resistance unless a hardware/action profile asks for it.

Couplers commonly have a limited key range, often to avoid undesirable bass doubling or because the destination manual lacks compass. GrandOrgue’s `FirstMIDINoteNumber`/`NumberOfKeys` and destination keyshift are real examples; Hauptwerk maps division input nodes to rank-note windows. These windows are not display-only.

**Test:** engage coupler with source note at lower bound−1, lower bound, upper bound, upper bound+1; only the inclusive declared window routes. Test both note-on while engaged and engaging the coupler while the source key is already down. The organ profile must specify whether changing a coupler recomputes held-note routes (expected for electronic organs) or only affects subsequent attacks (possible in specialized systems). Default digital behavior should recompute deterministically and release/attack as needed.

## 3. Borrowing, extension, unification and rank identity

### 3.1 Three different operations

These terms are often used loosely; model the transformations explicitly:

1. **Borrowed/shared rank**: two stop controls can select the same rank/pipe set, perhaps from different divisions. The rank retains one identity and one sample source.
2. **Extension**: a rank is lengthened beyond its original compass by adding pipes at one or both ends. The extension may create a new rank segment/pipe set or may derive pitches through a defined mapping; it is not merely a coupler.
3. **Unification/duplexing**: the same rank, often in a theatre organ, is made available at multiple pitches and on multiple manuals/pedal through stop-to-rank maps. One rank can feed many stop controls; each control applies a pitch shift and note window.

A stop may combine multiple ranks (mixture/Cornet) and a rank may be available through several stops. Consequently the core relation is many-to-many: stop → mapping(s) → rank pipe, with key-range transform, pitch transform, division and wind/source attributes.

GrandOrgue `REF:manual:stop:pipe` provides a concrete borrowed-pipe reference; its rank references, accessible pipe ranges and pitch metadata can make shared sound data explicit. Hauptwerk’s `StopRank` rows map division input nodes to rank pipe numbers and include pitch increment and alternate-rank switching. Theatrical “unit” layouts make this relation central rather than exceptional.

### 3.2 Shared pipe demand and releases

If a Great 8′ stop and Pedal 8′ stop both request the *same* shared pipe while both manuals hold the same pitch, removing one stop must not release the pipe while the other origin remains. If the origins request different transpositions of one physical rank, those are different rank pipe numbers/notes and can sound simultaneously. Conversely, two different stops may intentionally point to distinct recordings of the same nominal pipe; then they are not deduplicated merely because labels/pitches match.

Release samples are also per physical pipe/voice lineage. If one demand ends while another remains, do not start a release. When the last demand ends, choose release behavior based on that pipe’s playback history; do not let the stop that happened to be removed last incorrectly select a different attack/release identity.

**Tests:**

- `STOP(Great8,on); STOP(Pedal8,on); K(Great,C4,down)` where both mappings share `R1,C4` → one demand origin or equivalent shared voice.
- Add a second independent source key to same pipe; release first key → `R1,C4` stays keyed; release second → one release begins.
- Turn Great8 off while Pedal8 still on and the Great note down → no release.
- Map one rank to 8′ and 4′ stop, play C4 through both → demands `R1,C4` and `R1,C5` (assuming 4′ mapping transposes +12); release one mapping leaves the other.
- Kill/disable one extended pipe segment → only affected pitches become unavailable; do not silence the complete rank.

### 3.3 Wind and mechanical capacity

Real tracker actions impose leverage and force limits; couplers add mechanical load and extension/unification relies on electrical/pneumatic action and adequate wind supply. In a digital engine, the corresponding constraints are resource and model constraints:

- destination key/pipe compass and missing pipes;
- rank windchest and shared pressure dynamics;
- polyphony/voice budget and release-tail memory;
- sample identity, pitch correctness and tuning;
- conflicting alternate ranks or mutually exclusive switch groups.

An extension may not be a physically recorded pipe in the source organ’s original instrument; imported organs can represent it by explicit extra pipe samples, duplicated recordings, generated transpositions or defined silence. Preserve the source author’s mapping and report inferred/synthetic extension instead of silently extrapolating.

## 4. Ventils and combination action

### 4.1 What a ventil does

In historical/classical combination practice, a ventil (ventil/ventilzug) is a group switch, often used to bring a block of reeds or another stop group into the registration. On some organs it opens a wind supply to a group; on others the electrical/console meaning is “enable this group.” The stop knobs may remain physically drawn while a ventil determines whether their pipes are active. Thus `stop drawn` and `pipe can speak` are separate state variables.

Ventils are often used as alternatives: e.g. one piston recalls a plenum without reeds; a ventil adds the reed chorus. Combination systems can ensure that setting a different combination closes a ventil not included in that registration. But there are organs where ventils are independently latched, accumulative or excluded from combination memory. The first-pass statement that General Cancel “clears ventils” is not universal and needs per-organ semantics.

Represent a ventil as a switch/condition in the stop-to-pipe gate graph, not as a destructive edit of each stop’s stored state:

```
pipe demand = key route AND stop state AND ventil/group gate AND other conditions
```

This preserves the distinction between a stop’s drawn state and the ventil’s enabling state. If a data format labels the closed-wind state as “on,” normalize polarity in the importer and retain source polarity metadata.

### 4.2 Combination capture and recall

Traditional “setter” use: engage Set, press a piston, and capture the current registration. Pressing a piston with Set off recalls. The details vary:

- **General** usually stores stops/couplers/tremulants across divisions; **divisional** usually stores one division, but policies on intermanual couplers, tremulants, and non-displayed switches vary.
- A piston may be **additive/accumulative** (turn on its stored items without turning off others), **replace** (restore a complete state within its scope), or have configurable behavior.
- “Protected” combinations may be recallable but not writable.
- A general may include/exclude divisional couplers, ventils, crescendo, expression settings, MIDI state, or other special switches.
- Some combination actions store only selected stop state; manual stop changes can coexist. Other systems make the combination a complete division snapshot.
- Piston lamps may indicate the last pressed piston, current exact match, or selected bank; these are not equivalent.

The ODF format’s `StoreInDivisional`, `StoreInGeneral`, `DivisionalsStoreIntermanualCouplers`, `DivisionalsStoreTremulants`, `GeneralsStoreDivisionalCouplers`, and `CombinationsStoreNonDisplayedDrawstops` are direct evidence that “what a combination stores” is configurable, not an invariant. Some physical combination systems also separate capture/setter hardware from recall action.

**Recommended normalized representation:** each capture object has an explicit scope and object selector set, plus an explicit recall operation (`replace scoped state`, `add`, `toggle`, or a named organ-specific action). Capture records only declared object categories. Never make “general” mean every boolean in the application.

**Test sequences (replace-scope baseline):**

1. Set `Swell Flute` on; hold Set + Divisional 1 → memory contains only the declared Swell scope and categories.
2. Turn Flute off, `Swell Oboe` on; press Divisional 1 with setter off → Flute on, Oboe off, other manual unchanged.
3. Turn Great Principal on; recall Swell Divisional 1 → Great Principal remains.
4. Capture General 2 with Great principal + Swell flute; alter both; recall General 2 → both restored. A non-stored blower/action-noise switch remains unchanged.
5. Protect memory and attempt Set+Piston → no memory mutation; explicit feedback, no partial capture.
6. Add a source key held during recall while a stop is removed → pipe demand ends through release, not immediate buffer zeroing. A stop newly added while key is held should follow the organ’s declared behavior; digital default is to speak the held note.

### 4.3 General cancel and stop reset

“Cancel” can mean:

- clear the currently active registration (all stop controls off);
- clear only combination-set state while preserving manual hand-drawn stops;
- invoke a dedicated zero piston;
- clear stops and some classes of coupler/tremulant/ventil;
- clear the current division only, or all divisions;
- clear crescendo contributions without touching manual registration.

Therefore cancel must have an explicit scope matrix, not a hard-coded “all switches false.” A GUI should expose the effective result, and MIDI/physical Cancel must call the same operation.

The first-pass note says “clears all stops set by pistons, though it may not clear stops set by hand.” That is a useful possible policy but is not a general law: many combination actions do not preserve provenance of how a stop became active, and a cancel piston may simply de-energize everything in its defined scope. Provenance layers are a software advantage, but emulating a physical organ requires matching its behavior.

### 4.4 Reversible pistons

A reversible is a control that toggles a predefined object or group, commonly a coupler (e.g. Great to Pedal), sometimes a tutti/sforzando or another group. “Reversible” means pressing again reverses the action; it is not necessarily a piston that recalls a complete registration. A group reversible should toggle the group atomically and reflect actual resulting state even if a member changed separately.

Test: `COUPLER(GtPed,on); REV(GtPed)` → off; `REV(GtPed)` → on. If the reversible controls a group `{A,B}`, set A manually off while group remains nominally on, then press reversible: the declared operation must be deterministic (toggle group-state, or invert members; choose one and test). Avoid a single lamp that lies about mixed member state.

## 5. Crescendo, Walze and expression

An expression shoe changes enclosure aperture/attenuation continuously; it does not ordinarily pull stops. Crescendo/Walze is a programmed sequence that adds/removes stops as position crosses stages. They are different controls even when adjacent.

Typical *additive* crescendo semantics: stage N contributes an overlay of stops; returning to zero removes only that overlay, preserving manual/piston registration. A *full-registration* Walze may instead recall complete staged registrations. Historical and modern digital consoles differ; support both through a named mode rather than assuming additive behavior.

Use stage index with hysteresis, not floating-point comparisons every callback. A stage transition is an ordered registration transaction. Moving quickly through multiple stages may either visit every stage (stop/action noises and all intermediate registrations) or jump to final state; this is a musical/organ-profile choice. Provide a policy. The first-pass `add a group, add one stop, or remove` is a useful editor vocabulary but does not replace the organ’s actual stage table.

**Test (additive):**

1. Hand-draw `Principal`; pedal at stage 0 → Principal active.
2. Cross stage 1 containing `Flute` → Principal + Flute.
3. Move to stage 2 adding `Octave` → Principal + Flute + Octave.
4. Return to 0 → Principal remains; Flute/Octave contributions disappear unless independently drawn.
5. Draw Flute manually while crescendo already supplies Flute; return to 0 → Flute remains because manual layer still requests it.
6. Change stage across threshold while a key is held → reconcile stop map; no clicks except defined stop noises; normal release on removed ranks.

**Test (override/Walze):** same sequence, but on stage 0 and stage 1 verify complete staged registration behavior exactly as specified; do not union with hand-drawn state by accident.

Expression shoe is an analog target, not a binary switch. Its input can control one or several enclosures and may have calibrated reverse direction, deadband or position curve. If MIDI disconnect occurs, do not blindly set expression to zero (which can close a box suddenly); hold the last valid value, flag stale source, then apply the profile’s recovery ramp.

## 6. Sostenuto, sustain and momentary couplers

### 6.1 The distinctions

Organ Works describes three features that must not share one “sustain” implementation:

- **Sostenuto**: when engaged, captures notes already sounding/held; subsequent notes are not captured. Releasing a captured key does not end its captured demand until the sostenuto is released. Newly played notes while it is held behave normally.
- **Sustain**: a hold pedal keeps notes played while the pedal is down after the key is released. Depending on instrument, notes already held when pedal goes down may or may not be included; specify.
- **Momentary/pizzicato coupler**: the route is enabled only while control is held, or produces an articulated note for a configured interval. This is not key capture. Some organ console features described as “pizzicato” deliberately produce a short pulse independent of how long the source key remains down.

These are electronic/digital facilities, not universal traits of pipe-organ action. Sostenuto is often more familiar from piano than organ; the Organ Works account documents it as an organ-console feature. A sample organ may implement a “pizzicato coupler” as a special coupler action rather than conventional sustained routing.

### 6.2 Event-time behavior and tests

For sostenuto, capture the set of eligible sounding note-route identities at the rising edge only. If a key is physically released while captured, its physical source demand disappears but the sostenuto latch remains. At falling edge, remove latch demand; if key is still physically down, its ordinary demand remains.

1. `K(Great,C4,down)`; `SOSTENUTO(down)` → C4 captured.
2. `K(Great,C4,up)` → C4 remains demanded by sostenuto; no release yet.
3. `K(Great,E4,down)` while sostenuto held → E4 not captured; it follows ordinary key up.
4. `K(Great,E4,up)` → E4 begins release; C4 remains.
5. `SOSTENUTO(up)` → C4 begins release.
6. Press sostenuto with no keys held; then play C4; release C4 → it releases normally (no retroactive capture).
7. Release sostenuto while C4 key is physically still down → C4 remains demanded by key.
8. If captured note was routed by coupler, releasing/altering coupler should follow documented capture policy: capture the destination note demand (recommended for stable “already sounding” semantics), not dynamically reroute the captured note.

For sustain (profile: pedal-down notes only):

1. Pedal down; play C4; key up → held by sustain.
2. Play E4 before pedal up; key up → also held.
3. Pedal up → both release.
4. Note held before pedal-down; pedal down; key up → release unless profile explicitly “capture held on pedal-down.”

For a momentary coupler:

1. `MOMENTARY_COUPLER(down); K(C4,down)` → destination route active.
2. Release the coupler while key remains down → destination route removed (unless pulse mode).
3. In timed pizzicato mode, key/Coupler down causes one defined pulse; key duration must not retrigger it; subsequent key-up does not extend the timer.

Test repeated presses, overlapping same-pitch keys from different devices, disconnect while pedal/coupler held, and release-tail persistence.

## 7. Floating divisions

“Floating division” is used for an independently addressable division whose keyboard coupling/assignment can be selected or changed, rather than being permanently tied to one manual. In some organs the division may be playable from one of multiple manuals through couplers; in others the division’s stops are “floating” as a registration group that can be assigned to a manual. Digital organs may use the term for a virtual division with configurable keyboard assignment. Do not equate it with a sample-set’s “floating division” label until the builder’s manual establishes the exact mechanism.

Represent division identity, keyboard input routes and stop/rank ownership separately:

```
division D owns stops/ranks
keyboard K routes to D under assignment A
couplers add routes independently
```

Changing assignment must not clone the division or duplicate its saved registration. It may remove old key routing and add new routing; if keys are held, reconcile them consistently. Floating a division is not necessarily an exclusive move—some instruments allow the same division to be playable from multiple manuals simultaneously.

**Tests:**

- D assigned to Manual II; held key C4 demands D/C4. Reassign D to Manual III: old route removed and new route added only if Manual III C4 is down; D’s stop state unchanged.
- With “multi-assign” enabled, both manuals held at C4 → one or two demand origins, but a shared physical pipe must not be prematurely released when either manual releases.
- A stored Divisional on D remains associated with D after assignment change; it must not silently become a Manual III divisional unless the organ says combinations are keyboard-scoped.
- Disconnect one assigned keyboard: only that keyboard’s routes disappear; second assigned keyboard remains effective.

## 8. Short octaves and nonstandard key mapping

Short octave is a historical bass-keyboard arrangement where some low chromatic keys are omitted and visible keys are assigned to different notes (classically certain apparent accidental keys produce diatonic bass notes such as C/D/E rather than the expected chromatic pitches). “Broken octave” arrangements may split or reassign keys differently; conventions vary by instrument, geography and date. It is not the same as a keyboard with fewer MIDI notes or an octave coupler.

The keyboard has a **physical key index** and a **musical/MIDI pitch mapping**. Preserve both. A key’s printed geometry or key name does not guarantee its MIDI number; MIDI input must be mapped through the instrument’s key table before note routing. A fixed MIDI note-to-pitch assumption destroys short-octave repertoire and malformed/non-monotonic mappings. GrandOrgue’s per-key `MIDIKey` mapping and Hauptwerk keyboard-key/division-input mapping show why explicit mappings matter.

**Tests:** establish a small fixture with the documented key map, e.g. physical low keys `C,C#,D,D#,E,F` mapped to `C,D,E,F#,G,A` (illustrative only; use the actual organ’s documented map). Press each physical key and assert output pitch, key lamp and note-off identity. Two physical keys may map to one pitch: releasing one must not release the other’s still-held demand. Test octave coupler after mapping: transform musical pitch or physical key index according to profile; default should transpose mapped pitch, not raw position.

Documentation for historical short-octave tunings often describes notes that are absent from a chromatic keyboard rather than a simple one-to-one remap. Therefore import should support a partial/non-bijective mapping and explicit “no key” pitch gaps; the example above is a test shape, not a universal Renaissance layout.

## 9. Split stops and divided manuals

Spanish and other Iberian organs commonly divide registers between bass and treble portions of a manual (the split point is instrument-specific, often around C/C-sharp near the middle). A stop can be available only below or only above the split, allowing a solo in one hand and accompaniment in the other. This is different from separate manuals: both halves share one keyboard but the stop control’s mapping is conditional on key pitch.

A split stop can be implemented as two controls (bass/treble halves), one control that governs both halves, or one drawstop whose rank mapping changes at the split. Data must specify:

- split pitch and inclusive side (`<= split` vs `< split`);
- whether each half has independent control/state;
- whether each half uses different rank/pipe mapping;
- whether coupling and octave transposition are applied before or after split selection;
- how a note transposed across the split is classified.

**Test at split C4 (profile says bass <= B3, treble >= C4):**

1. Stop on, play B3/C4 together → only B3 routes through bass assignment and C4 through treble assignment.
2. If stop halves independently controlled, disable bass half → C4 still sounds.
3. Great-to-division coupler transposes B3 to C4: verify the declared ordering (source key determines half vs destination pitch determines half); no implicit choice.
4. One hand can play different registration on each side; overlapping same-pitch note via another division remains independent.

## 10. Theatre-organ second touch

Second touch (“second touch”, “second touch stop”) is an additional action after the key reaches its normal playing contact. In theatre-organ consoles it can be a second electrical contact or a continuous-position threshold; pressing beyond first touch may operate a solo stop, coupler or effect. Some Hall-effect MIDI systems implement this without adding a mechanical second contact. It is distinct from:

- ordinary MIDI velocity (one strike scalar);
- channel aftertouch (pressure after key-down, shared by channel);
- polyphonic aftertouch (per-note pressure, often after key-bottom);
- a second note-on (which would reattack/retrigger the pipe).

The primary key-down must create exactly one normal note-on. Crossing the second-touch threshold sends a separate control action, and returning below it disengages that action according to the configured latch/momentary behavior. The trigger can be per-key, per-manual, or mapped to a common stop; the organ’s wiring determines this.

**Tests:**

1. Key trajectory crosses first-contact only → one note-on, no second-touch switch.
2. Continue through second threshold → second-touch action on, still one note voice.
3. Return below second threshold but remain above first → second-touch off; note remains held.
4. Release below first threshold → note-off exactly once.
5. Fast motion crosses both thresholds in one scan interval → ordered first-touch then second-touch with timestamps/order preserved.
6. Debounce/noise oscillation around threshold → hysteresis prevents chatter.
7. Two keys reach second touch concurrently → if controls map to same latching stop, aggregate correctly; releasing one key must not switch it off while the other still requires it for momentary semantics.

## 11. MIDI disconnect, reconnect and recovery

### 11.1 Why “send all notes off” is not enough

MIDI 1.0 has channel-mode messages including All Sound Off (CC 120), Reset All Controllers (CC 121), and All Notes Off (CC 123); sustain/sostenuto and other controllers can affect whether notes actually terminate. Device disconnect means the receiver may not receive any cleanup message. USB/driver stacks can also remove a port while audio continues, or reconnect under a different endpoint identity. A VPO must not rely on a user pressing a panic button after a stuck note.

Track active notes and control values by `(device instance, port, group, channel, note, note-id)` as applicable. On source loss, synthesize local note-offs for that source’s active note IDs, clear its sostenuto/sustain captures and momentary controls, release its coupler/stop demands according to ownership, and leave other devices’ overlapping notes untouched. Do not reset global stop state or global expression merely because one keyboard disappears.

CC 123 is a request/message, not a guaranteed local cleanup mechanism; it is channel-scoped and only works if delivered/implemented. CC 120 is abrupt All Sound Off and may cut tails, so reserve for emergency panic, not ordinary hot-unplug recovery. CC 121 resets controller values and can unexpectedly move expression/shutters; do not issue indiscriminately.

### 11.2 Controller policy

Different controls need different stale-state policy:

| Input class | Disconnect policy | Reconnect policy |
|---|---|---|
| held note/key | locally synthesize note-off; normal release | require fresh key state / note-on; never resurrect stale held notes |
| momentary piston/coupler/second touch | release that source’s hold | off until fresh press |
| latching stop/piston | preserve current logical state unless the source is declared authoritative hardware state | query/synchronize if protocol supports it; otherwise show mismatch and use pickup/explicit sync |
| expression/enclosure | hold last value, flag stale; configurable slow return, not sudden zero | pickup or controlled slew to incoming value |
| crescendo position | hold last stage, do not jump to zero; on reconnect reconcile with declared pickup/absolute policy | pickup/absolute policy visible |
| sostenuto/sustain | clear source-owned captures and release held notes | off until fresh pedal event |
| MIDI clock/sequence | stop or continue by explicit policy; do not free-run invisibly | restart only on fresh start/clock |

If the hardware is a latching physical stop-tab panel and its state cannot be queried, the software cannot know actual position after reconnect. Do not pretend the states are synchronized. Offer “software follows hardware”, “hardware follows software” with confirmation, or pickup/soft takeover; show the mismatch until resolved. A one-time MIDI panic at application startup can prevent stale notes from a prior session only for devices/channels that receive and honor it; it does not replace local state cleanup.

### 11.3 Disconnect tests

1. Device A holds C4; Device B holds same C4 through same rank. `DISCONNECT(A)` → A demand removed, B demand remains, no release. `DISCONNECT(B)` → last demand removed, release begins.
2. A holds C4 through sostenuto; disconnect A → capture removed and release begins.
3. A expression pedal is at 0.7; disconnect → enclosure holds 0.7 and stale indicator appears. No abrupt close.
4. A latching stop CC sends on; disconnect → logical stop remains on but marked unsynchronized if hardware state is unknown.
5. Reconnect with no events → no phantom note-on and no silent state reset.
6. Reconnect sends a note-off without preceding note-on → ignore safely.
7. Device reconnects with same display name but new instance ID → treat as new source until explicitly matched; never inherit active notes.
8. Bulk unplug all MIDI during a full chord → local source cleanup completes on audio thread safely, with no allocation/lock hazard; audio engine remains running.
9. A MIDI port opening fails because another process owns it → audio output remains active; report the specific port and recovery steps (the UX issue recorded in `27-console-usability.md` is a documented failure mode).

## 12. Audit of first-pass simplifications

| First-pass simplification | Correction / required refinement |
|---|---|
| “A piston is set by holding Set while pressing it; Cancel clears registration.” | Capture is common, but scope, setter polarity, protected memories and recall mode vary. Cancel scope is organ-specific; define object categories and provenance. |
| “Generals affect all divisions; divisionals one.” | Useful rule, not guaranteed. Policies explicitly exist for intermanual couplers, tremulants, non-displayed drawstops and divisional couplers. |
| “Ventils turn off by General Cancel.” | One documented implementation; not universal. Model ventil gates and cancel policy separately. |
| “A reversible toggles a coupler.” | Common but can switch groups or tutti/Sforzando; group state and lamp semantics must be explicit. |
| “Crescendo is additive and hand stops stay on.” | Common on many digital/English/American implementations; not universal for Walze/full-registration modes. Support both. |
| “A sostenuto holds notes already sounding.” | Correct event-level principle, but exact capture point (key-down vs audible voice), route/coupler behavior and captured-key release require explicit definition. |
| “Pizzicato coupler sounds only while held, with adjustable duration.” | There are distinct momentary-route and timed-pulse behaviors; do not collapse them. |
| “A floating division couples to a manual.” | Term is overloaded. Establish from the specific builder whether it means selectable keyboard assignment, movable division, or independent virtual division; keep ownership separate from routing. |
| “A borrowed rank is a reference.” | A reference alone misses pitch transforms, key windows, extension pipes, windchest, alternate rank, independent recordings and shared-demand release accounting. |
| “Theatre-organ unification is a special case of shared ranks.” | It is a core mapping graph with pitch/compass transforms and can create significant wind/polyphony load. Model directly. |
| “Short octave means nonstandard key mapping.” | True but insufficient: supports absent pitches, many-to-one/non-monotonic maps, broken octave variants and physical-key identity; octave coupler order must be specified. |
| “Split registers allow bass/treble different stops.” | Split point, inclusive boundary, independent halves, mapping choice before/after transposition and per-stop control are instrument-specific. |
| “Second touch is a theatre stop control.” | It is a second key-position/contact event, not velocity/aftertouch/note-on; threshold, hysteresis, latch/momentary action, and simultaneous keys matter. |
| “MIDI panic = All Notes Off.” | Disconnect can prevent message delivery; CC120 may truncate tails and CC121 can reset expression. Cleanup must be local and source-scoped. |
| “MIDI reconnect restores state.” | Usually impossible for non-queryable latching controls. Treat notes/momentaries as released, preserve or mark latching state stale, and use pickup/explicit reconciliation. |

## 13. Conformance test suite sketch

Each organ definition should ship or generate a semantic fixture containing keyboard maps, stop-to-rank mappings, coupler routes/windows, ventil gates, combination policies, crescendo mode, split points and special-control profiles. Run event sequences as deterministic state-machine tests without audio; a second layer verifies sample voice transitions and release tails.

Minimum assertions after each event:

1. active destination-key demand origins;
2. rank-pipe demand count and route provenance;
3. stop/ventil/coupler effective state;
4. captured-note set per sostenuto/sustain;
5. active voice phase and selected attack/release identity;
6. no orphaned demand after note-off, disconnect, stop-off or route reassignment;
7. no voice retrigger on second touch;
8. no unintended state mutation by a piston outside its declared scope;
9. deterministic result for simultaneous event order;
10. UI/hardware lamp reflects effective state, including mixed/shared states.

Suggested randomized/property tests: generate arbitrary key down/up, coupler on/off, stop on/off, combination recall, disconnect/reconnect and repeated same-pitch inputs. Invariants: demand count never negative; each active origin has a live source or explicit latch; release starts only when demand transitions positive→zero; no disconnect can remove another device’s origin; graph traversal terminates; identical event traces yield identical state.

## Sources and evidence trail

### Builder manuals, product/organ documentation, and organ definitions

1. **GrandOrgue Help / ODF specification** (official project documentation; sections on `[Coupler]`, `[Manual]`, `[Stop]`, `[Divisional]`, `[General]`, `[ReversiblePiston]`, crescendo, setter elements and MIDI): https://raw.githubusercontent.com/GrandOrgue/grandorgue/master/help/grandorgue.xml . Also source-level implementation and tests in GrandOrgue repository: `src/grandorgue/model/GOCoupler.cpp`, `GOCombination.cpp`, `GOOrganModel.cpp`, `src/grandorgue/midi/`, and `src/tests/testing/loader/`. The source is useful for implementation behavior, but should not be mistaken for universal organ practice.
2. **Hauptwerk Installation and User Guide v9.0.1**, combination action, MIDI input, keyboards/divisions and registration sequencer: https://downloadhauptwerk.com/documents/hw9/HauptwerkInstallationAndUserGuide.pdf . Consult the PDF’s contents/bookmarks for “Combination pistons”, “Setting combinations”, “MIDI keyboards”, “MIDI learn”, and “Registration sequencer”; page numbering varies between PDF viewer and printed pagination.
3. **Hauptwerk Advanced User Guide v9**, master reversible combinations, combinations and routing: http://downloadhauptwerk.com/documents/hw9/HauptwerAdvancedUserGuide.pdf . Search headings “Master reversible combinations” and “Combination action”; source establishes product capabilities, not an organ-wide standard.
4. **Organ Works, “Lesser Known Features of a Classic System Part 2”**, ventils, lighted pistons, sostenuto, sustain, pizzicato coupler, MIDI expression/crescendo and console backup: https://www.organworks.com/index.php/articles/243-lesser-known-features-of-a-classic-system-part-2 . This is builder/vendor documentation and is particularly useful as a concrete implementation profile.
5. **Organ Works, “The Registration Quick Step”**, general-piston versus frame sequencer: https://www.organworks.com/index.php/articles/261-the-registration-quick-step .
6. **Plenum User Guide, “Registrations”**, 1,000-frame sequencer, insert/trigger/queue, stepper-affects setting: https://plenum-studio.com/help/playing/registration .
7. **Allen Organ owner’s manual** (toe studs and combination setting examples; model-specific): https://www.allenorgan.com/support/ownersmanuals/03300083-4m.pdf .
8. **GrandOrgue organ format notes**, including couple-to-subsequent options, coupler key windows, `REF:` borrowed pipes and combination inclusion policy: same ODF specification above; see sections named Coupler, Pipe, Rank, General, Divisional and Organ.
9. **Hauptwerk ODF model / GrandOrgue converter notes** in research `26-organ-formats.md` §§2.2.3 and 2.3: `StopRank` note mapping, alternate rank and switch-linkage semantics. This is a source inspection trail; verify each imported feature against the actual file and current converter version.

### Stoplists and documented real-organ practice

10. **Sonus Paradisi, Santanyí organ historical registration notes**, divided registers, Spanish stop families and caution against universalizing local registration directions: https://www.sonusparadisi.cz/en/blog/notes-about-historical-registration-on-the-santanyi-organ/ .
11. **OrganArt Media, Historic Spanish Organs** (instrument descriptions and divided registers; PDF): https://www.organartmedia.com/downloads/Historic_Spanish_organs.pdf .
12. **The Diapason, “The Early Iberian Organ: Design and Disposition”**, split-register and Iberian disposition context: https://www.thediapason.com/content/early-iberian-organ-design-and-disposition .
13. **Theatre Organ Fact Finder, “Units and Unification”**, theatre-organ rank sharing and extension: https://toff.org.uk/miscellaneous/units-and-unification/ .
14. **Pipe Organ Map, “American Theatre Organs”**, unit orchestra, second touch and theatre console context: https://pipeorganmap.com/learn/organ-styles/american-theatre-organs .
15. **Organ Historical Society, “French Classical Organ”**, division and registration context: https://organhistoricalsociety.org/OrganHistory/history/hist029.htm .
16. Stoplist examples should be taken from named instruments, not inferred from generic style labels. For any future implementation fixture, archive the organ’s published specification, builder’s manual and source/version alongside the test. This deep-dive does not claim one stoplist is representative of a whole national tradition.

### MIDI and recovery standards

17. **MIDI Association, MIDI 1.0 Control Change / Channel Mode Messages** (CC 120 All Sound Off, CC 121 Reset All Controllers, CC 123 All Notes Off): https://midi.org/midi-1-0-control-change-messages . Consult the Channel Mode / All Notes Off discussion; receiver behavior and sustain interactions mean CC123 is not a substitute for application-side voice bookkeeping.
18. **MIDI Association, MIDI 1.0 Detailed Specification**, channel messages, note-on velocity zero, channel mode: https://midi.org/midi-1-0-detailed-specification .
19. **USB MIDI 1.0 class specification**, endpoint/stream behavior and device lifecycle (disconnect is outside musical note semantics): https://www.usb.org/document-library/midi-devices-11 .

### Prior research in this project (audit targets, not independent authority)

20. `research/27-console-usability.md` §§1.1–1.4, 3.2 and recommendations: combination action, sequencers, crescendo, cancel/reversibles, sostenuto, port conflict.
21. `research/26-organ-formats.md` §§2.1.2, 2.2.3, 3.1 and 3.3: ODF and Hauptwerk object semantics, borrowed pipes, couplers, switch graph.
22. `research/30-stops-styles-registration.md` §§3.9 / §4 (theatre organ, extension/unification) and §3.8 (Spanish divided registers); use the actual linked organological sources for claims.
23. `research/37-touch-expression-midi.md` §§3.3 and 4.3: Hall-effect second touch and crescendo stage hysteresis; hardware vendor statements should be labeled as such.

## Gaps and confidence

- **Primary manuals and pagination:** URLs above point at official/vendor manuals, but exact page numbers can shift by release and PDF front matter. The relevant section headings are supplied; before freezing an implementation spec, record the exact edition, page label and quoted text in a source ledger. Some search-engine access to the v9 PDF has only exposed snippets.
- **Ventil polarity and cancel scope:** strongly instrument-specific. Need at least one builder’s full switching diagram and one organist account from a named French/classical organ to establish common variants; current evidence proves variation, not prevalence.
- **Sostenuto on pipe/digital organs:** Organ Works documents it, but independent builder manuals and organist accounts are sparse. The event semantics above are a recommended software contract, not a claim that every product captures exactly at note-on or treats couplers identically.
- **Floating division terminology:** overloaded and poorly standardized in accessible builder literature. Require per-product/per-organ definitions; do not make the term a schema primitive without a precise profile.
- **Short-octave mappings:** examples vary by period/region and “short”, “broken”, and “shortened compass” are sometimes conflated. A production importer should cite the exact instrument source for every remap; the illustrative mapping here is not asserted as canonical.
- **Split-stop exact boundary:** documented organs vary. Need published specification/stoplist and builder data per instrument; MIDI split should be stored as a musical pitch with explicit inclusive side.
- **Theatre second touch:** POL and theatre-console vendor materials establish hardware implementation, but not a single standard MIDI encoding. Need a real console’s wiring/encoder manual and an organist account to determine common latch vs momentary practice. The non-retriggering contract is a software safety requirement.
- **MIDI hot unplug behavior:** USB/audio-driver stacks differ. The recovery rules are application design recommendations derived from MIDI channel-mode semantics; test against ALSA, CoreMIDI, Windows MIDI and any MIDI 2.0 transport actually supported.
- **No source in this pass establishes universal note priority for simultaneous coupler graph changes.** Schwellwerk must specify deterministic ordering and encode it in tests.

Claims in this note are accordingly separated into (a) directly documented implementation features, (b) common but non-universal organ practice, and (c) recommended state-machine semantics. The latter should be validated with organists and builders on named instruments before being presented as historical authenticity.
