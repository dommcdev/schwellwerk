# 27 — Organ console usability and VPO user experience

Research topic: how organists actually use consoles (combination action, sequencers, crescendo, reversibles, toe studs), what VPO hardware people build, the software pain points that show up in forums and manuals, and what modern audio software does well that Schwellwerk could copy.

Citations are inline as [n] and map to the Sources list at the end.

---

## Summary

1. **Organists judge a VPO by the console, not the samples.** The things that decide whether a player keeps using a VPO are the ones the console does every few minutes: changing registration on a piston without a click, stepping through a planned sequence, and knowing what state the stops are in. Combination action, sequencer behaviour and cancel semantics are the core of "usability" for this audience [1][2][7][8].

2. **The most common failure in the field is a stop change that crackles or silently kills audio.** Hauptwerk owners describe stop-change spikes that were fixed by a Windows real-time priority setting [20][21]. Silent failures also happen when a MIDI port is already open elsewhere; Hauptwerk shuts its audio off with only a short error line [22]. A VPO that fails this way in front of a congregation is not adopted.

3. **Setup is a major adoption barrier.** Users hit audio device selection, output channel mapping, MIDI channel assignment and "which key is which manual" problems. Several of them only resolved the issue through forums or a right-click that the manual does not mention [22][30][61]. GrandOrgue's SourceForge reviews include a 1-star complaint that the organ would not connect and a note that installation is hard for non-Linux experts [28].

4. **Load time and RAM are visible UX problems.** Hauptwerk loads whole sample sets into RAM and can report "no memory" even when the OS shows free memory [24][33]. Users have found that the cache only works if the organ and the software are on the same drive [32]. GrandOrgue's cache gives large load-time gains but is tucked behind a "Save" and "Update Cache" step [26].

5. **Modern audio software has solved some of these problems well.** Ableton's MIDI Map Mode (click a parameter, move a control, see it in a mapping list with min/max and invert) is the clearest model for MIDI learn [66][67]. Its "pick-up" takeover modes are directly relevant to drawknob and stop state sync [69]. Kontakt shows the cost of too many browsers and of learn features that only work for some instruments [62][63][64].

6. **Hardware demand is real but mostly served by expensive or DIY options.** Turnkey MIDI consoles run from about £14,500 for a 3-manual, 34-stop Viscount [45] and CHF 6,620 for a Content Cambiare MIDI console [50]. Cheap paths are a DIY encoder (a Hauptwerk Universal MIDI Encoder costs £112 [36]) or a hobbyist stop-tab encoder board [34]. A wide gap exists between "a real console for £15k" and "a keyboard with a mouse".

7. **Accessibility is underexplored in this niche.** I found almost no organist-specific accessibility material. The general screen-reader and braille guidance [72] and a single forum thread on multi-keyboard layouts for screen readers [71] are the only sources. This is a gap, not a finding that the problem is small.

**Recommendation in one line:** make the console (combination action, sequencer, crescendo, lamps) the primary UI; make first sound and first stop change take under two minutes with a bundled organ; make every failure state say what to do; and make every control MIDI-learnable with a visible mapping list.

---

## Method and coverage

I ran about 30 searches and fetched around 20 pages. Full text was available for: the Organ Works articles, Lars's VPO site, the Jasberger Hauptwerk help pages, MIDIWorks' Hauptwerk audio guide, Roy Creek Ranch's stop-tab encoder post, the Sweelinq about page, the Viscount product pages, the Walcker commissioning report, Ableton's MIDI Map documentation, and the Wikipedia and Craftsman pages on crescendos [1–74 in Sources].

Gaps:
- **Hauptwerk's PDF manuals** came back as search excerpts, not full text. I quote only what the excerpts show.
- **Reddit (r/organ) and Organforum threads** came back mostly as titles and first posts. Threads ask about software comparisons, getting started, and setup [39–44]. I use them to show recurring questions, not as evidence of a numerical trend.
- **GitHub issue #1762** (GrandOrgue MIDI setup with a Launchpad) timed out on fetch; I use only the search snippet.
- **Facebook group posts** (Hauptwerk Virtual Organ Users) are partially rendered. I cite them for specific claims only.
- **No organist survey** on usability or accessibility turned up.

---

## 1. How organists use a real console

### 1.1 Combination action: capture, recall, cancel

The combination action is the central usability feature of a modern organ. The basic model is the same on pipe and digital organs. A piston is set by holding a "Set" control while pressing a piston, and the stops currently drawn are stored [17]. Cancel clears the registration. Hauptwerk documents the same model: a combination piston recalls when the setter is off and captures when the setter is on [1].

Two features complicate the basic model:

- **Divisional versus general pistons.** Generals set stops across all divisions; divisionals set one division only [17][19]. Hauptwerk documents both and notes that any setting can be captured to a divisional, but generals are the cross-division memory [1].
- **Memory levels.** Pistons can have several levels of memory. Organ Works describes General 1 on the next memory level playing after General 8 on a 'general piston sequencer', so the organist's position in the sequence jumps from one level to the next [7]. Viscount's Consort 34 DLX has 99 general memories and 16 divisional memories, and keeps separate banks for generals and divisionals [45]. The Cantorum Duo Plus has 6 general pistons and 16 banks, for 96 generals [47].

The implication for software: memory levels are a second-order concept that users find hard to see. An organ with 99 generals shown as "1–99" with no bank indicator will confuse people who expect a fixed set of pistons.

The Organ Works "Lesser Known Features" article describes a feature VPO designers should copy: **lighted generals and divisionals** show which piston was last pressed [6]. This is the console's answer to "what did I just select?" and it is missing from most software consoles.

### 1.2 Sequencers: next, previous and frame-based stepping

Organists use sequencers in two very different ways, and the difference matters for software design.

- **General piston sequencer.** The organist presses "Next" or "Previous" (often toe studs or thumb pistons) to step through the general pistons in order. Organ Works says this is the style most European organists know [7]. Its limit: you cannot insert a registration between two existing steps without re-programming every later piston [7].
- **Registration sequencer (frame-based).** The organist stores a list of frames that can contain any stop. The Organist's Reference Manual for a large console describes UP/DOWN steps, a "SEQ" button and an "any piston sequencer" that inserts the most recent press at the current step [9]. Plenum's sequencer has 1,000 frames with Insert, Trigger and queue functions, and a "stepper affects" setting that chooses whether the console's own Next and Previous pistons step through generals or the sequencer [8].

Hauptwerk has both: its registration sequencer offers 1,000 random-access frames, and documentation says you can reach any frame in at most three presses with 30 pistons devoted to the stepper [1].

The practical risk is well known. An organist who presses Next once too many or twice by accident gets the wrong registration, and "you would be screwed" in performance [18]. Interview material from organ teaching makes the same point: a sequencer is a safety net for a planned recital, but it demands care [18]. Standard advice is to practise piston changes until they are muscle memory, and to mark them on the score [17].

Implications:
- The sequencer must show its current step in large type, and the next step should be visible before the press.
- Users need "step back" and "re-enter this step" as first-class actions, not just forward and back.
- Insert/delete on a frame sequence is valuable but must be reversible.

### 1.3 Crescendo pedal, Walze and tutti

The crescendo is the most misunderstood control for software designers. A crescendo pedal (or German Walze / Rollschweller) adds stops in a fixed order as it is pushed forward, and removes them in reverse as it is pulled back [10][11]. It does not change the volume of the pipes already sounding. Stops drawn by hand stay on when the pedal is closed [13][15]. The Wikipedia summary notes that the physical knobs usually do not move, so an indicator light or bar graph is needed to show the position [11].

Key facts to design around:

- **Stage-based, not continuous.** Each step adds one stop or a group. The Walze on a Palace of Arts sample set has 61 stages (00–60) with a user-editable program, and a step can be toggled between two programs [14].
- **Stored stages can contain several stops.** Craftsman describes a crescendo as a sequence of stored stages, each recalled like a general piston as the shoe opens, while the stop tabs stay still [10].
- **Hand-drawn stops stay on.** A crescendo added to a registration does not cancel it. In GrandOrgue, the crescendo sits on top of the hand registration and returning to zero restores it [15].
- **Not every sample set has one.** GrandOrgue's documentation is explicit that a crescendo exists only if the sample set's organ definition defines it [15]. Users cannot tell by looking.
- **Walze mechanics fail.** A commissioning report for a 1990s-era Walcker organ found about 100 Walze station screws loose, causing wobble when the roller was turned, and contacts that needed cleaning [16]. This is a reminder that the crescendo is a mechanical and electrical interface that wears; software versions may need diagnostics too.

**Tutti** (or Sforzando) is a piston or toe stud that selects full organ. Wikipedia and organ manuals describe it as a single-press full-organ state [12]. Note that Sforzando and tutti are often implemented as a momentary push that returns on release, not as a toggle [7][12]. Schwellwerk should make that choice explicit per button.

The Walze's stop-by-stop behaviour matters for musical timing. A roller introduces stops one at a time, so a change of colour takes time, while a coupler or combination pedal can bring a whole group in on one beat [10]. A software crescendo should support both: stage-based groups for planned changes and single-stop steps for gradual builds.

### 1.4 Cancel, reversibles, toe studs and momentary controls

These controls make up a large share of a console's expression and need explicit semantics in software:

- **General cancel.** Clears all stops that were set by pistons, though it may not clear stops set by hand [17]. Organ Works notes that ventils can be turned off by General Cancel, and that a ventil with no action still has to be told not to turn anything on, "otherwise the software gets confused" [6]. That is a warning about implicit state.
- **Reversibles.** Couplers and tabs that toggle on and off: Great-to-Pedal and Sforzando are the common ones [13]. Hauptwerk has 60 master reversible combinations that can toggle one switch or several at once [3]. The choice between "toggle one switch" and "set several" changes how an organist thinks about a button, so the UI must show which it is.
- **Momentary couplers.** A pizzicato coupler sounds only while held, with an adjustable duration [6]. Sostenuto holds notes that were already sounding when the toe stud went down; sustain holds notes played while it is down [6]. These are the features a home player never sees until they need them.
- **Toe studs.** The Allen manual describes toe studs on each side of the expression and crescendo shoes, set in the same manner as thumb pistons [19]. The Consort 34 DLX gives 8 divisional toe pistons to pedal and next/Gt-to-Ped/Sw-to-Ped toe pistons [45]. Toe studs are therefore a second place for the same combination memory, and players expect them to work as the thumb pistons do.
- **Expression pedals.** A swell box changes loudness by opening louvers. It is the main dynamic control on most organs [13][19].

Organ Works also describes **lighted pistons as feedback** and **soft switches** that the builder can configure: whether MIDI stops are non-coupling, and whether sforzandos are accumulative [6]. These are small flags, but they change behaviour, and the organist has no easy way to see them in software.

---

## 2. VPO hardware in practice

### 2.1 Console-building approaches

The DIY path is common enough that forums have a standard set of questions: which keyboard, which pedalboard, how many stops, and how to get the MIDI in [43][44][42].

- **Stop-tab encoders.** Roy Creek Ranch built a stop-tab encoder for 48 tabs using one Teensy 4.0 and three MCP23017 I/O expanders over I²C. Each tab sends CC 127 on and CC 0 off, and Hauptwerk learns the CC numbers. The firmware adds debounce, per-input lockout to suppress chatter, a power-up MIDI "panic" to avoid stuck notes, and an OLED for status [34]. This is a good reference for a "what should a console encoder do" list.
- **Universal MIDI Encoder.** The Hauptwerk Hardware encoder costs £112 and handles up to 444 inputs, with configuration over USB and a wiring check [35][36]. Its manual describes support for keyboards, pedalboards, stops, pistons and expression shoes [35].
- **MIDI keyboards.** Classic Organ Works' CMK keyboards are described as a standard for Hauptwerk-based virtual organs [54]. Organforum threads ask about Arturia Keylab-type keyboards and Launchpads as cheaper console parts [43][44].

Problems that recur:
- **Stop tab LEDs and lamp feedback.** A user who wanted lights on a Launchpad wrote that they had "never found a way to make Organteq set the lights" [49]. Feedback to the console is missing from most DIY MIDI setups.
- **Couplers do not send MIDI.** On a Viscount Cantorum Duo, couplers link manuals inside the instrument but send no MIDI, so a VPO cannot see them [49].
- **Physical stops are limited as MIDI assignments.** The same Organteq user noted that using the built-in stops as MIDI assignments is limiting [49].

### 2.2 Touch screens, tablets and second displays

Touch control of stops is a common approach for a serious home VPO. Hauptwerk's Touch Menu is designed for touch screens and tablets, with tabs for everything on the main menu and piston toolbars [4]. Its features page notes that iPad use needs a third-party secondary-display program because Hauptwerk does not run on mobile devices [4].

Workarounds people use:
- **Duet Display** on an iPad as a touch second screen. One user said touch control "makes a world of difference" compared with a mouse [58].
- **TouchOSC** with a layout made in an editor, which talks to Hauptwerk through a bridge [57][59].
- **MIDI Designer Pro** on iPad, priced at $25, with a stepper function design for a Schantz organ [57].
- **MIDIstops**, a free Windows program for custom tablet layouts [56]. **OrganAssist** offers a similar layout tool for Mac [56].

Hauptwerk's advanced edition supports up to four console views on multiple monitors, and some virtual instruments have both left and right stop jambs [4]. A German forum thread notes that Hauptwerk's standard console view is detailed and not built for small tablet screens [56].

A newer pattern is **a web console on the local network**. Masterpiece, a Hauptwerk-format and GrandOrgue-format player, offers a console in a phone or tablet browser, with an OpenAPI description, learnable Quit and Power-off buttons, and lamps that show load progress [55]. This is vendor material, but it is the right direction: a control surface that is not tied to a specific computer screen.

Touch needs hardware sensitivity. Content's Cambiare console uses automotive-grade touchscreens because quick registration changes need high sensitivity [51]. Content also states that it does not expose the Hauptwerk interface directly and instead provides a "Content User Interface" with an organised layout [51]. That is the clearest statement I found of a console maker deciding to hide a complex VPO behind its own UI.

### 2.3 Turnkey MIDI consoles and price points

| Product | Format | Price (as listed) | Notes from source |
|---|---|---|---|
| Viscount Consort 34 DLX | 2 manuals, 34 tilt tabs, Physis Plus modelling | £14,500 | 99 general, 16 divisional memories; next/previous thumb pistons for generals [45] |
| Viscount Consort 51 DLX | 3 manuals, 51 stops | £22,500 | 99 general, 16 divisional; reversers; 8.2 surround [46] |
| Viscount Cantorum Trio Plus | 3 manuals, 46 stops, portable | £3,077 (Thomann UK, incl. VAT) | Free editor; a user complained of an awkward menu and a poor display [48] |
| Viscount Cantorum Duo Plus | 2 manuals, 30 voices | $2,444 (Thomann) | Reviewer: long start-up time, poor display, unlit buttons, awkward parameter editing [47] |
| Content Cambiare MIDI Console 200TP60 | MIDI console for Hauptwerk/Sweelinq | CHF 6,620 | Touchscreens optional; customer supplies computer and audio [50] |
| Content Cambiare 300TP60 | MIDI console | CHF 7,170 | As above [50] |
| Content Cambiare console (South Africa listing) | Three-manual, configurable MIDI console | Price on request | Advertises USB-MIDI and compatibility with Hauptwerk, Sweelinq and GrandOrgue [52] |
| Arnold Organs basic MIDI console | 2 manuals, 32-note pedalboard | "starts under $5,000" | Hauptwerk console [53] |

Two observations from this table matter:

1. **Most turnkey consoles are priced as furniture, not software.** Buyers are paying for the wood, the keybed and the pedalboard. The software layer is a cost the buyer must add or accept.
2. **The Viscount reviews show the UX cost of a built-in engine.** Reviewers complain about start-up time, display quality, unlit buttons and menu-driven parameter editing [47][48]. A VPO that is fast to start and clear on a screen would beat these on the very points that users complain about.

Viscount's own Cantorum Trio material is a useful reference for layout: stops grouped into three sections, an automatic pedal function, and a piston sequencer with Previous/Next and memory-bank buttons [48].

---

## 3. VPO software pain points

### 3.1 Audio device and channel setup

This is where most new users get stuck.

- **Driver choice.** Hauptwerk documentation says a manufacturer ASIO driver is strongly recommended over DirectSound, which provides one stereo output only in Hauptwerk [5]. ASIO4All can help with built-in audio [5]. Users still ask about the right device in their first week [30].
- **Buffer size.** Some interface drivers ignore the buffer size an application requests, and use their own control-panel value instead [24]. Hauptwerk's guide notes that you can verify the buffer in the log [24]. A user should not need to read a log file to change latency.
- **Output channel mapping.** A common failure is channels 3–4 showing no sound because the mixer routes everything to 1 and 2 [30]. A Hauptwerk user described a "five software mixers" signal chain from voicing to output and recommended sticking to the factory presets [30]. The Hauptwerk Advanced guide describes 128 mixer presets and per-preset routing to device channels [3].
- **Wrong output device.** A Hauptwerk user found that the output was set to ReaRoute ASIO, a virtual cable into REAPER, so nothing reached the speakers [22]. The fix was to choose the real device. The symptom ("organ loads, stops light up, nothing sounds") is common enough that Jasberger wrote a three-step checklist for it [22].
- **VST and DAW integration.** Users running Hauptwerk as a VST inside Sibelius, Reaper or Dorico hit "MIDI arrives but no sound" [60][61]. One fix was right-clicking each manual to auto-detect the channel, then playing the highest and lowest keys [61]. Dorico users must place stop changes on the pedal staff so they use one channel [60].

### 3.2 MIDI setup and MIDI learn

The consistent theme is **assignment by hand, with no feedback**.

- **Hauptwerk** can auto-detect manuals and pedals if you right-click and play the top and bottom key [61]. It also has a MIDI Learn system for stops and pistons [4]. Its documentation covers MIDI channel setup, auto-detect and the per-key/trigger settings [1][3].
- **GrandOrgue** uses a right-click → "Listen for event" → press a key flow for every element on the organ screen, and stores the mapping on save [26][27]. Its quick-start asks the user to connect a keyboard, install drivers, and then right-click the manual [27]. Lars notes that the device may need re-configuring when the keyboard or pedalboard changes [26].
- **GrandOrgue MIDI issues.** A GitHub issue (#1762) asks users to enable "Log midi events" and post exact MIDI messages from a Launchpad [29]. A YouTube video on GrandOrgue 3.14.1 lists MIDI setup issues with Novation Launchpads [74]. Users get stuck on device-specific MIDI behaviour that the software does not show.
- **Channel and port conflicts.** On Hauptwerk, a MIDI port that another program has open can stop audio altogether [22]. The Hauptwerk guide notes that the program needs exclusive access to configured MIDI and audio devices [5].
- **Schwellwerk should not repeat this.** An "auto-detect" that works after a right-click and two key presses is good; it must also be visible, reversible and explained.

### 3.3 Load times and memory

- **RAM.** Hauptwerk loads sample data into memory for playback [2][33]. The organ can fail to load with "no memory left" even when Task Manager appears to show free memory [33]. A Hauptwerk guide recommends closing unnecessary applications or rebooting in that case [24].
- **Cache.** A Facebook user found that a Hauptwerk organ loaded slowly every time until both Hauptwerk and the organ were on the same drive [32]. The Lars VPO site says the GrandOrgue cache uses more disk space but with lossless compression gives "substantial" load-time gains [26].
- **Start-up organ.** A user asks how to keep an organ loaded or load one at startup, and search results surfaced the setting as an option [32].
- **Practical budgets.** The Organforum thread on a large Hauptwerk setup notes that loading large sets from a hard disk can take several times longer than the OS [31]. Users with 16 GB of RAM describe that as a minimum for their setup [59].
- **Sweelinq's claims.** Sweelinq says its instruments "load in a flash" and that users can switch organs in seconds [37][38]. These are vendor-supplied testimonials and I could not verify the times.

### 3.4 Stop-change crackle and performance

This is the most important specific finding for Schwellwerk, because it is the failure the congregation hears.

- **The symptom.** A Hauptwerk owner heard crackles or spikes "every time you pull a stop", and first considered buying a new computer [20]. The cause was that Hauptwerk had never run at real-time priority, because on Windows that setting needs administrator rights [21]. A Task Scheduler entry that starts Hauptwerk as an administrator at sign-in fixed it [21].
- **The meters.** Hauptwerk's toolbar shows CPU, RAM (free GB) and polyphony. The Jasberger guide's reading rule is: if CPU goes red when you change stops, the processor is the limit; if polyphony goes red and CPU does not, raise the polyphony limit; if free GB is near zero, the organ does not fit [20]. This is a good diagnostic pattern and it is the right model for Schwellwerk's status display.
- **Buffer trade-off.** A larger audio buffer absorbs stop-change bursts but adds delay between key and sound. Hauptwerk shows the delay on screen [20]. Lars describes the same trade-off in GrandOrgue ("Samples/Buffer" affects latency, and too low makes the sound break up) and adds the interpolation choice (polyphase sounds better and uses more CPU) [26].
- **Multiplicative cost of perspectives.** Each microphone perspective loaded multiplies CPU and memory [20]. Reverb inside the VPO adds load on top of a wet sample set [20][23]. A Hauptwerk user found their full organ sounded "sour" because the sample set's room reverb was stacked on Hauptwerk's reverb; the fix was to turn Hauptwerk's reverb down and save it per organ [23].
- **Multichannel linking.** Hauptwerk's multichannel sets require adjusting volume and detuning per audio group, because there is no linking mechanism [25]. A user who wants to boost one stop must change each group [25].
- **Volume limits.** Digital output above full scale produces "very unpleasant" spikes, so sample set volume must be set to avoid clipping [25].

### 3.5 Reliability and silent failure

- **MIDI port blocking audio.** When Hauptwerk could not open a MIDI IN port, it stopped audio in the same second, with only a short error on screen [22].
- **Log-file dependence.** Hauptwerk's log is the place to check whether real-time priority is in effect and what buffer the driver is using [21][24]. Asking a non-expert user to read a log is not a support model.
- **Driver and mixer chains.** Users describe outputs that are silent for no clear reason, and a multi-layer mixer that is hard to follow [30]. Hauptwerk's own support advice is a long checklist, including disabling network adapters and Windows sounds [24].
- **The 1-star review.** A GrandOrgue reviewer said the program "wasted about 700" for them because the organ would not connect and help was not available [28].

Schwellwerk should plan for these failures as normal events and design explicit recovery paths.

### 3.6 Settings dialogs and complexity

- **Hauptwerk's advanced routing** is opt-in: the "Simplify" preference can hide the advanced audio routing and disable master reversibles [3]. This is progressive disclosure done right, and it is a good pattern.
- **Hauptwerk's per-organ reverb** arrived in version 9. Before that, users had to assign a separate mixer preset per organ, and a changed routing preset could silence speakers [23].
- **Lars's GrandOrgue guide** points to five separate places to set things up: Audio/Midi settings with Audio Output and Options tabs, the Temperaments menu, the Organ Settings dialog for pitch and gain, the Panel menu for generals and divisionals, and right-click on each element to map MIDI [26]. Experienced users cope; new users do not.

### 3.7 Libraries and the organ browser

- A user who loads a sample set in Sweelinq can switch between organs in seconds, which several testimonials cite [37][38]. This is the most-praised feature in Sweelinq's testimonials, and it depends on a fast, simple library browser.
- Hauptwerk and GrandOrgue both use file-based organ definitions. Hauptwerk's guide describes a 'configuration' and organ-level settings that persist, and GrandOrgue saves per-organ settings through "Save" [26].

---

## 4. Lessons from modern audio software

These products are not organ software. Their UX lessons still apply.

### 4.1 MIDI learn: one mode, visible state

Ableton's MIDI Map Mode is the clearest MIDI-learn model I found.
- Turn on the mode with one switch (Ctrl+M / Cmd+M). Everything that can be mapped turns blue [66].
- Click a control, move a hardware knob, and the mapping appears in a Mapping Browser with the control, the parameter path, the name, and min/max [67].
- Min and max can be edited; a context-menu command inverts them; Backspace or Delete removes a mapping [67].
- Remote can be enabled per MIDI port, and the manual notes that a note assigned to remote control is no longer available to play [66][68][69].

The "note assigned to remote control is no longer available to play" point maps directly to organ keyboards. A keyboard note mapped to a stop switch should not silently stop playing music. Ableton's solution is to warn and to reserve a dedicated range [69].

Kontakt, by comparison, has a right-click "MIDI learn" that worked for some instruments and not others. One user reported that it did not work for instruments built on the Native UI toolkit, and the workaround was a separate "MIDI automation" tab with a Learn button that can be locked for multiple parameters [64]. Kontakt users also report that the feature is missing from some instruments and that the mapping is lost when the user saves over a factory preset [64].

### 4.2 Takeover modes for physical controls

Ableton's "Pick-Up", "Value Scaling" and "None" modes decide what happens when a physical knob's position does not match the software value. "None" responds immediately and "can cause abrupt jumps after bank or state changes" [69].

For an organ this is the same problem as a drawknob that does not match a preset. If a piston recalls a registration, the physical stop tabs must not jump; they must show the new state. Hauptwerk's console pages show the same state across pages [4][73]. Schwellwerk should decide, for each physical control, whether it moves the state immediately or waits to pick up. The organ should follow the state, not the reverse.

### 4.3 Browsers: one place, not seven

Kontakt users complain about the number of browsers. One reviewer lists a side browser, library browser, rack browser, files browser, Quickload browser, snapshots browser, module preset browsers and instrument-specific preset browsers, and asks for "one browser to rule them all" [62]. Another reports that third-party libraries do not show their folder structure [62]. Kontakt's browser documentation lists tag, brand, product and bank filters, favourites and user presets [65].

For Schwellwerk: one organ browser, tag-based filtering (era, builder, room, size), favourites, and a folder view that matches how the organ's samples are organised.

### 4.4 Quick touch and instrument feel

Pianoteq's review in Sound on Sound describes the interface as "easy, quick and intuitive to use" and says it "works beautifully via a touch interface" [70]. That is the bar for a touch-first VPO.

### 4.5 Reliability of libraries

A Kontakt user reported that Quickload settings were lost when a drive was missing, and that the workaround was to avoid the database [63]. This is the same issue as Hauptwerk's cache: a saved state that depends on paths and disks breaks silently. Schwellwerk should store organ state with the organ, and handle missing files with a clear prompt.

---

## 5. Accessibility

The honest finding is that I found little organist-specific accessibility research. What I did find:

- **Screen readers need text.** The AFB describes screen readers as converting screen content to speech or braille, and braille displays as a way to read the same text [72]. A console that is only an image of drawknobs gives a screen reader nothing to read.
- **Organ consoles are multi-keyboard spatial layouts.** A Zynthian forum thread on accessibility for sight-impaired users notes that an organ console "covers multiple keyboards 'Manuals'" and that a screen reader needs a degree of structure to make the layout usable [71]. This is the one piece of organ-specific accessibility discussion I found.
- **Stop lists in text.** The Hauptwerk Heppenheim help page describes the drawknobs as images on several pages, with a cancel button on each page that has combination buttons [73]. A text stop list is the obvious addition.
- **Visual feedback is the default.** Lit pistons, stop-tab positions, crescendo bar graphs and status lights are all visual [6][11][34]. Every one of those needs a non-colour and non-visual equivalent (text, sound, MIDI out).
- **Hardware is hard to see and reach.** A reviewer of a Viscount Cantorum Trio noted that all sockets and switches are at the back of the instrument, which is awkward in a flat, which makes the console hard to plug in [48]. A reviewer of the Duo said the display was low resolution and the buttons unlit [47]. These are visibility problems that affect older players too.

Recommended checks for Schwellwerk, to be validated with organists who use screen readers, low vision, or limited hand/foot mobility:
- Every control reachable by keyboard and by MIDI, with a text label.
- A text stop list and combination summary.
- Lamp and LED states also available as text and via a status readout.
- Scalable UI, high-contrast themes, and no meaning carried by colour alone.
- Audio cues for a stop change, a sequencer step, and a load complete (optional, off by default).

---

## 6. What would make an organist adopt a VPO in minutes

Two different users judge the first session differently.

**The church organist** judges by the first hymn. The questions are: does the first stop change click, does the piston work when I press it, does the organ stay up through the service, and can the volunteer who runs the system do the basic job? Their adoption trigger is reliability and a second-screen or console view that does not require the mouse [20][21][30]. Their concern is that a crackle at a hymn change ends the trial.

**The home hobbyist** judges by whether it sounds like the organ they know from a recording. Their adoption trigger is a bundled organ that sounds good on headphones, a quick start with their own MIDI keyboard, and a way to learn the combination system without reading a 200-page manual [1][3][45]. They also do not want to pay for a computer upgrade [20].

A plausible "minutes" flow, drawn from the successful patterns above:

1. Launch. Show the organ gallery with a play-able sample of each organ. The default is a bundled organ with its own console layout.
2. Auto-detect MIDI. Ask the user to press the lowest and highest key on each manual and pedal, as Hauptwerk users do [61]. Show which key lit which manual.
3. Auto-detect audio. Play a test tone on each output, and ask "did you hear that?" for each channel. Offer "use headphones" or "use speakers".
4. Load with progress, and let the user play the first division while the rest loads.
5. First stop change. Give a one-button "try a registration" and show the combination action.

Each step must be skippable and reversible. A church organist will not wait for a sample set to load before playing, and a hobbyist will not read a manual to find the combination set.

---

## Implications for Schwellwerk

Priorities are P0 (needed for a usable first release), P1 (strongly recommended), P2 (later).

### Principles

1. **The console is the product.** Combination action, sequencer, crescendo and cancel behave as an organist expects, and appear on screen as the console does.
2. **Stop changes must never crackle silently.** Monitor audio health continuously and report what is wrong in plain language.
3. **Every failure names its fix.** "Could not open MIDI port X. Another program is using it. Close it, or untick it in Settings → MIDI." Not "ERR 3807".
4. **Every control is MIDI-learnable with a visible mapping list and a conflict warning.**
5. **Progressive disclosure.** Simple by default; advanced routing, mixer presets and temperaments are one click away and can be hidden.
6. **The organ state belongs to the organ.** Save combinations, sequencer frames, crescendo programs and mappings inside the organ's state, and handle missing files without losing them.

### Features

**Combination action and sequencer (P0)**
- Generals and divisionals, with set-by-hold capture on screen and on MIDI.
- Lit pistons showing the last one pressed; a memory-level indicator.
- Sequencer with two modes: "general-piston next/previous" for familiarity, and a frame sequencer with insert, delete, edit and undo.
- A "stepper affects" setting: console Next/Prev step generals or sequence frames [8].
- A "cancel" that behaves the same way every time, with a documented scope (what it clears and what it does not).

**Crescendo (P0)**
- Stage-based crescendo with editable stages, a position readout and "next stage" preview.
- A per-stage choice: add a group, add one stop, or remove.
- A play-through mode to hear the whole sequence without a pedal [15].
- A visible position bar, and MIDI output of the position so a physical bar graph can follow it [6][11].

**MIDI learn (P0)**
- One-mode MIDI map, modelled on Ableton's MIDI Map Mode: click a target, press a control, see it listed [66][67].
- Min/max and invert per mapping; delete with a key.
- A live MIDI monitor showing incoming events, as GrandOrgue's "Log midi events" and Roy Creek's OLED status do [29][34].
- Warnings when a key is mapped to a stop or when two devices use the same channel [66][69].
- Startup MIDI "panic" (all notes off, all controllers reset) [34].

**Audio setup and health (P0)**
- Device picker with a per-channel test tone and an "is this correct?" prompt.
- Channel mapping with a simple stereo default; multichannel behind an advanced toggle [3].
- Real-time priority requested automatically, with an explanation of any admin requirement [21].
- A diagnostic panel with the three-meter model (CPU, memory, polyphony) and the "which one is it" rule [20].
- Automatic recovery when a MIDI port is busy: keep audio running and show the conflict [22].

**Load time and memory (P0)**
- Progressive load: a usable division or partial organ plays while the rest loads.
- Persistent cache on the same drive as the organ, with a visible warning if they are on different drives [32].
- A "start with last organ" option [32].
- A memory check before load, with the free-GB figure and a clear reason if it will not fit [24][33].

**Touch and remote (P1)**
- Touch-first console views sized for a tablet, and a portrait option [4].
- A web console on the local network for phones and tablets, with learnable Quit and Power-off buttons [55].
- Second-display console views for multi-monitor setups [4].
- A "performance mode" that hides menus and keeps only the console.

**Settings UX (P1)**
- Per-organ settings that save with the organ, including reverb and mixer presets [23].
- A "Revert to recommended" button on every panel.
- Search across all settings.
- Undo for destructive changes (delete sequencer frame, clear mappings).

**Library and browser (P1)**
- One organ browser with tags (era, builder, room, size), favourites and a folder view.
- Preview of each organ with a short sound clip before loading [37].

**Hardware interface (P1)**
- Document and support the stop-tab and pedal encoder approach [34][35].
- Output lamp/LED messages so hardware can show the state: last piston, sequencer step, crescendo position, SFZ/tutti [6].
- Console-backup to a file, so a lightning strike does not lose the combination memory [6].

**Accessibility (P1 for basics, P2 for the rest)**
- Keyboard and MIDI control for every function, with text labels.
- Text stop list and combination summary.
- Colour-independent status, scalable fonts and a high-contrast theme.
- Audio cues for stop changes and sequencer steps, off by default.

### Things to avoid

- Hiding the sequencer model behind a single "sequence" concept. Users need to know whether they are on a general or a frame.
- Multiple browsers (Kontakt pattern) and multiple places to set the same thing (GrandOrgue pattern).
- A "learn" that only works for some controls.
- Silent audio failures or unexplained log files as the only diagnostic.
- A crescendo that is only a fader; organists expect stage-based behaviour [10][15].

---

## Open questions

1. **Do organists want a frame sequencer, or only general-piston next/previous?** The forum material suggests both are used, but I found no usage data. Schwellwerk could ship both and log which one is used.
2. **What is the acceptable first-sound time for a church service?** I did not find a published number. A test with real church organists would settle it.
3. **How should lamps and lit pistons appear on a touch screen versus a physical console?** The answer affects whether the console needs a bidirectional MIDI protocol.
4. **Can Schwellwerk offer a crescendo without a sample set that defines one?** GrandOrgue says a crescendo exists only if the ODF defines one [15]. Schwellwerk could define it per organ, or derive one from the stop list.
5. **Which accessibility needs matter most?** Screen-reader users, low-vision users and limited-mobility users have different needs. I found no organist-specific survey. This needs direct engagement with users.
6. **Is there a market for a turnkey Schwellwerk console?** The Content and Viscount examples suggest yes at the top end. A cheaper encoder-and-keyboard kit might be the wedge for hobbyists [34][35][36].
7. **What exactly do users mean by "reliability"?** The forum material points to stop-change crackle, silent audio and load failures. Schwellwerk should instrument these and report them as metrics, not only as anecdotes.
8. **Do Hauptwerk and GrandOrgue organ files need to be importable?** Switching costs are likely high. If import matters, the console layout and mapping rules in those files become part of the compatibility target.

---

## Sources

1. Hauptwerk Installation and User Guide, v9.0.1 (search excerpts: registration combinations, combination stepper). http://downloadhauptwerk.com/documents/hw9/HauptwerkInstallationAndUserGuide.pdf
2. Hauptwerk Installation and User Guide, 2023 edition (excerpts: MIDI keyboards and organ consoles, quick start, audio device and channels). https://www.hauptwerk.com/wp-content/uploads/dlm_uploads/2023/08/HauptwerkInstallationAndUserGuide.pdf
3. Hauptwerk Advanced User Guide, v9 (excerpts: master reversible combinations, advanced audio routing, mixer presets). http://downloadhauptwerk.com/documents/hw9/HauptwerAdvancedUserGuide.pdf
4. Hauptwerk, "Features" (touch menu, multi-monitor, St Anne's demo organ, MIDI Learn). https://www.hauptwerk.com/features
5. Hauptwerk Installation and User Guide, v5.0.1 (excerpts: ASIO drivers, exclusive device access, design tools). http://downloadhauptwerk.com/hauptwerk/HauptwerkInstallationAndUserGuide_v5.0.1.pdf
6. Organ Works, "Lesser Known Features of a Classic System Part 2" (ventils, lighted pistons, sostenuto, sustain, MIDI expression on crescendo, console backup, soft switches). https://www.organworks.com/index.php/articles/243-lesser-known-features-of-a-classic-system-part-2
7. Organ Works, "The Registration Quick Step" (registration sequencer vs general piston sequencer). https://www.organworks.com/index.php/articles/261-the-registration-quick-step
8. Plenum User Guide, "Registrations" (generals, divisionals, 1,000-frame sequencer, stepper affects). https://plenum-studio.com/help/playing/registration
9. Organist's Reference Manual L030 (registration sequencer, any-piston sequencer, UP/DOWN/SEQ). http://orgues.free.fr/stjoseph/ORM_L030.pdf
10. Craftsman Pipe Organs, "Organ Console Controls: Expression, Crescendo and Tutti" (crescendo stages, Walze, reversibles). https://www.craftsmanpipeorgans.com/console-electrical-control-systems/console-fundamentals/expression-shoes-crescendo-tutti-reversibles
11. Wikipedia, "Crescendo pedal". https://en.wikipedia.org/wiki/Crescendo_pedal
12. Wikipedia, "Organ console" (pistons, toe studs, tutti/sforzando, enclosure). https://en.wikipedia.org/wiki/Organ_console
13. Brigham Young University, "Organ Types and Components" (console, combination action, crescendo, reversibles). https://www.organ.byu.edu/orpipe.html
14. Inspired Acoustics, "Palace of Arts Budapest Pipe Organ Samples / Crescendo wheel (Walze)". https://inspiredacoustics.com/en/helpcenter/question/pab-crescendo-wheel-walze
15. GrandOrgue, "How to Use the Crescendo in GrandOrgue". https://grandorgue.com/grandorgue-crescendo
16. Gerhard Walcker-Mayer Orgelbau, commissioning documentation for Walcker Opus 2534. https://walcker.com/downloads/2534.pdf
17. Organduo, "How to use pistons to change registration on the organ" (set and cancel steps, sequencer, practice). https://www.organduo.lt/blog/how-to-use-pistons-to-change-registration-on-the-organ
18. Organduo, "SOPP269" (interview on sequencers and pistons). https://www.organduo.lt/blog/sopp269-i-have-a-suggestion-for-your-program-is-to-diversify-the-focus-to-other-kinds-of-instruments-especially-large-british-and-american-instruments-that-have-pistons-and-toe-studs-secrets-of-organ-playing-when-you-practice-miracles-happen
19. Allen Organ Company, owner's manual excerpt (toe studs). https://www.allenorgan.com/support/ownersmanuals/03300083-4m.pdf
20. Jasberger Music, "How to Get Rid of CPU Spikes in Hauptwerk (Before You Buy a New Computer)". https://jasbergermusic.com/blogs/hauptwerk/how-to-get-rid-of-cpu-spikes-in-hauptwerk
21. Jasberger Music, "Hauptwerk Crackles or Spikes When You Pull a Stop? Check This Setting First". https://jasbergermusic.com/blogs/hauptwerk/hauptwerk-crackles-cpu-spikes-stop-changes
22. Jasberger Music, "Hauptwerk Loads but Makes No Sound? Three Things to Check". https://jasbergermusic.com/blogs/hauptwerk/hauptwerk-no-sound-three-things-to-check
23. Jasberger Music, "Hauptwerk Sounds Muddy on Full Organ? Check the Reverb, Then Save It Per Organ". https://jasbergermusic.com/blogs/hauptwerk/hauptwerk-muddy-full-organ-reverb-per-organ
24. MIDIWorks, "Steps for Optimizing Hauptwerk's Audio in Windows". https://us.midiworks.ca/index.php/support/hauptwerk/101-steps-for-optimizing-hauptwerks-audio-in-windows
25. Piotr Grabowski, "Quick Start Guide" (Virtual Pipe Organ sample sets: polyphony, multichannel, volume). https://piotrgrabowski.pl/quick-start-guide/
26. Lars, "Using GrandOrgue", Lars virtual pipe organ site. https://familjenpalo.se/vpo/usinggo/
27. GrandOrgue Wiki, Home (quick-start guide). https://sourceforge.net/p/ourorgan/wiki/Home/
28. SourceForge, GrandOrgue reviews (ratings and user comments). https://sourceforge.net/projects/ourorgan/reviews/
29. GrandOrgue GitHub, issue #1762, "Multiple Issues with MIDI setups" (search snippet only; fetch timed out). https://github.com/GrandOrgue/grandorgue/issues/1762
30. The Organ Forum, "Hauptwerk Audio Setup confusion". https://organforum.com/forums/forum/organ-building-repair-restoration/virtual-organs/832210-hauptwerk-audio-setup-confusion
31. The Organ Forum, "Hardware requirements for a largish Hauptwerk setup" (search snippet). https://organforum.com/forums/forum/organ-building-repair-restoration/virtual-organs/807536-hardware-requirements-for-a-largish-hauptwerk-setup
32. Hauptwerk Virtual Organ Users (Facebook group), post on slow loading and same-drive cache. https://www.facebook.com/groups/42378139859/posts/10163717256374860/
33. Inspired Acoustics, "FAQ for Hauptwerk Sample Sets / Sample set RAM requirements" (search snippet). https://inspiredacoustics.com/en/helpcenter/question/hauptwerk-ram
34. Roy Creek Ranch, "Building a Great Virtual Pipe Organ: Stop Tab MIDI Encoder". https://roycreekranch.com/2026/02/08/building-a-great-virtual-pipe-organ-stop-tab-midi-encoder/
35. Hauptwerk Hardware, "Universal MIDI Encoder" user manual. https://hauptwerkhardware.com/downloads/universalMidiEncoderUserManual.pdf
36. Hauptwerk Hardware, "Universal Midi Encoder" product page (price, inputs). https://www.hauptwerkhardware.com/product/universal-midi-encoder
37. Sweelinq, "About". https://www.sweelinq.com/about/
38. Sweelinq, home page (testimonials, library, free trial). https://www.sweelinq.com/
39. Reddit r/organ, "Virtual pipe organ: Hauptwerk, GrandOrgue or Sweeling?" (search snippet). https://www.reddit.com/r/organ/comments/1gbqczl/virtual_pipe_organ_hauptwerk_grandorgue_or/
40. Reddit r/organ, "Question about Hauptwerk software" (search snippet). https://www.reddit.com/r/organ/comments/1fxxmga/question_about_hauptwerk_software/
41. Reddit r/organ, "What are your experiences with virtual organs?" (search snippet). https://www.reddit.com/r/organ/comments/1dmydrd/what_are_your_experiences_with_virtual_organs/
42. Reddit r/organ, "Digital Pipe Organ Advice Please" (search snippet). https://www.reddit.com/r/organ/comments/1g3uhhp/digital_pipe_organ_advice_please/
43. The Organ Forum, "noob best midi keyboard for VO" (search snippet). https://organforum.com/forums/forum/organ-building-repair-restoration/virtual-organs/832727-noob-best-midi-keyboard-for-vo
44. The Organ Forum, "Newbie VPO Adventure Advice" (search snippet). https://organforum.com/forums/forum/organ-building-repair-restoration/virtual-organs/803089-newbie-vpo-adventure-advice
45. Viscount Organs, "Consort 34 DLX". https://viscountorgans.net/products/consort-34-dlx/
46. Viscount Organs, "Consort 51 DLX". https://viscountorgans.net/products/consort-51-dlx
47. Thomann, "Viscount Cantorum Duo Plus" (customer reviews, specifications, price). https://www.thomannmusic.com/viscount_cantorum_duo_plus.htm
48. Thomann UK, "Viscount Cantorum Trio Plus" (customer reviews, specifications, price). https://www.thomann.co.uk/viscount_cantorum_trio_plus.htm
49. Modartt Organteq user forum, "Viscount Cantorum as Organteq Console". https://forum.modartt.com/viewtopic.php?id=9611
50. Content Organs, "Cambiare MIDI Console". https://www.contentorgans.com/en/cambiare-organs/cambiare-midi-console
51. Content Organs, "What is Hauptwerk?" (touchscreens, Content User Interface). https://www.contentorgans.com/en/what-is-hauptwerk-
52. Content Organs South Africa / L'Organaro, "Content Cambiare Midi Console". https://www.content-organs.co.za/products/cambiare-midi-console
53. Arnold Organs, home page (basic MIDI console price). https://arnoldorgans.com/
54. Classic Organ Works, "Hardware" (CMK keyboards). https://www.organworks.com/index.php/products/hardware
55. Masterpiece, "Free pipe organ player for Hauptwerk-format and GrandOrgue sample sets" (web console, OpenAPI, lamps). https://masterpieceorgan.com/
56. Sakralorgelforum, "Kompaktes Registerlayout in Hauptwerk" (MIDIstops, OrganAssist, TouchOSC). https://www.sakralorgelforum.net/t3104f2192-Kompaktes-Registerlayout-in-Hauptwerk.html
57. Hauptwerk Virtual Organ Users (Facebook group), MIDI Designer Pro posts. https://www.facebook.com/groups/42378139859/posts/10157722030789860
58. Zauberflote620 blog, "Expansion 2016: 2: Displays" (Duet Display). https://zauberflote620.wordpress.com/2016/02/21/expansion-2016-2-displays
59. Organduo, "Our Hauptwerk Setup" (16 GB RAM, iPad, Duet Display). http://www.organduo.lt/tools.html
60. Steinberg Forums, "Dorico and Hauptwerk". https://forums.steinberg.net/t/dorico-and-hauptwerk/716345
61. VI-Control, "Hauptwerk: Received MIDI data from the VST link but no sound is playing?". https://vi-control.net/community/threads/hauptwerk-recieved-midi-data-from-the-vst-link-but-no-sound-is-playing.103911
62. Native Instruments Community, "Is it just me, or does Kontakt 8 suck?". https://community.native-instruments.com/discussion/43422/is-it-just-me-or-does-kontakt-8-suck
63. Native Instruments Community, "UI/UX Feedback. Your thoughts?". https://community.native-instruments.com/discussion/37014/ui-ux-feedback-your-thoughts/p1
64. Native Instruments Community, "Midi learn funtion not working" (Kontakt 7). https://community.native-instruments.com/discussion/7127/midi-learn-funtion-not-working
65. Native Instruments, Kontakt manual, "Browser and presets". https://native-instruments.com/ni-tech-manuals/kontakt-manual/en/browser-and-presets
66. Ableton, "Making custom MIDI Mappings". https://help.ableton.com/hc/en-us/articles/360000038859-Making-custom-MIDI-Mappings
67. Ableton, "MIDI and Key Remote Control" (Live 12 manual, Mapping Browser). https://www.ableton.com/en/manual/midi-and-key-remote-control/
68. Ableton, "Live's MIDI Settings". https://help.ableton.com/hc/en-us/articles/209774205-Live-s-MIDI-Preferences
69. abletonlive.net, "MIDI Mapping Ableton Live for Performance" (Remote on input, pick-up and value scaling, remote notes). https://abletonlive.net/midi-mapping-ableton-live-performance
70. Sound on Sound, "Modartt Pianoteq 8" (review). https://www.soundonsound.com/reviews/modartt-pianoteq-8
71. Zynthian Discourse, "Accessibility for sight impaired users" (page 5). https://discourse.zynthian.org/t/accessibility-for-sight-impaired-users/5899?page=5
72. American Foundation for the Blind, "Screen Readers". https://afb.org/blindness-and-low-vision/using-technology/assistive-technology-products/screen-readers
73. Inspired Acoustics, "Heppenheim Pipe Organ Samples / Stops" (stop-page description and synchronized console pages). https://inspiredacoustics.com/index.php/en/helpcenter/question/hep-stops
74. YouTube, "Current MIDI Setup Issues with GrandOrgue 3.14.1-1" (search result summary). https://www.youtube.com/watch?v=-ECGCLHDWVo
