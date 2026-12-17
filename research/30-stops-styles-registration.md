# 30 – Stops, tonal families, national styles, and registration practice

Research note for the Schwellwerk VPO project. Scope: how organ stops are classified, how mutation and compound stops work, how the main historical/national styles differ in tonal design and registration, and what this means for a virtual pipe organ. Detailed flue/reed physics lives in `02-flue-pipe-physics.md` and `03-reed-pipe-physics.md`; this note connects those mechanisms to musical identity, stoplists and software design.

**Confidence labels:** **[solid]** = organological/technical consensus, primary documentation, or measured/builder technical evidence; **[workshop]** = widely used builder/organist practice or a plausible interpretation rather than a controlled measurement; **[unsure]** = my inference or a point where sources conflict or are silent.

---

## Summary

1. **Stop names are labels, not physical categories.** A "Flute" may be stopped, open, chimneyed, tapered or harmonic; a "Diapason" may be broad and foundational or narrow and string-like. The useful core classification is by **resonator geometry and excitation** (open/stopped flue, conical/cylindrical reed, beating/free reed) plus **musical function** (foundation, colour, mutation, chorus reed, solo reed). [1][19]
2. **The main functional families are foundations/principals, flutes, strings/celestes and reeds**, with hybrids such as Gemshorn, Spitzflöte and Rohrflöte sitting between them. Mutations, Cornets, Sesquialteras and mixtures are not extra "families" so much as ways of assembling or reinforcing the harmonic series. [2][3][4][5][13][14]
3. **National styles are complete tonal systems**, not just lists of stop names: scaling, mouth width, cutup, wind pressure, action, chest layout, division placement, temperament, room acoustics and repertoire all co-evolve. Silbermann's sound is not simply "French plus North German"; the measured differences are in flueway depth, toe area, cutup and wind pressure as much as in stoplist. [29][30][31]
4. **Registration is orchestration under acoustic constraints.** The same instruction ("Plein jeu", "Grand jeu", "Lleno", "strings and celeste") depends on the actual pipes, tuning, wind and room. Historical registrations are instrument-specific suggestions, not universal presets. [34][48]
5. **The theatre organ is a separate design paradigm worth taking seriously**: unification/extension, a unit-orchestra mentality, heavy tremulants, wide-scale Tibias, imitative reeds and diaphones. It is not a defective classical organ; it optimises different musical and architectural goals. [21][23][25][26][45]
6. **For Schwellwerk, stop/rank structure must be first-class data.** A stop label cannot stand in for rank composition, breaks, scaling, wind sensitivity, enclosure/tremulant behaviour, tuning and provenance. Style-aware presets should be editable knowledge built on that model, not hard-coded stoplists.

---

## Detailed findings

### 1. What actually defines a stop family

**Flue pipes.** **[solid]** An open cylindrical flue resonator supports the complete harmonic series; a stopped pipe suppresses even harmonics and gives the hollow octave-only colour; a chimney or half-stopped pipe restores selected even harmonics. A harmonic flute uses a resonator about twice normal length and overblows at the octave, with a small hole to suppress the node. Conical flues taper toward the top and behave between flute and string families. [1][7][15] This is why "flute" is a family of resonator designs, not one spectrum: stopped Gedackt/Bourdon, open Concert Flute, chimneyed Rohrflöte and overblown Flûte Harmonique have audibly different harmonic structures and blend differently.

**Principals/diapasons** are open flues, usually metal and of moderate scale, with enough upper partials to give pitch and chorus definition without the extreme narrow-scale brilliance of strings. They are the backbone of the classical plenum: 16′, 8′, 4′, 2′ and mixtures form a coherent family because each rank's scaling and mouth are chosen to blend vertically. "Diapason" in English and American usage covers a broad, foundational spectrum from the noble English Open Diapason to the more string-like Horn Diapason and the very large Diaphonic Diapason; the labels do not guarantee one tone. [1][11][42]

**Flutes** generally use wider scales and/or stopped pipes, favouring the fundamental and lower harmonics. Wide scale, low cutup or leathered lips can make a flute powerful as well as sweet; the theatre Tibia is an extreme example. [21] The Rohrflöte's chimney is a small but musically important construction detail: it gives a stopped flute some even harmonics and therefore more presence than a plain stopped flute. [7]

**Strings** use narrow scales, often with slots, beards, bridges or thin walls, to strengthen upper partials. Salicional and Dulciana show that "string" is a continuum: the Salicional is a narrow-scale, string-toned rank, while the Dulciana is a quieter, narrower Diapason-family voice often treated as a string or soft foundation. Gamba, Viole, Céleste and Unda Maris names add further regional and scaling distinctions. Pairing a rank with a slightly sharp or flat partner produces the slow beating of a celeste; this is a property of two ranks and their tuning, not a generic "chorus" effect. **[workshop]** The exact timbral boundaries between these labels are builder- and instrument-dependent. [8][9][16][17][18]

**Hybrids** matter because organ builders use them for blending. The Gemshorn is a tapered conical flue with a flute/string character; the Spitzflöte is usually a sharper taper and tends more toward flute tone; both are often slotted or voiced differently, and sources disagree on the exact dividing line. [13][14] These stops are a warning against forcing every stop into a four-family table.

**Reeds** divide first by excitation (beating/striking versus free reed), then by resonator. Full-length conical reeds such as Trumpet, Posaune and Trombone produce a strong, complete harmonic series and are normally the chorus reeds; short cylindrical or fractional-length resonators such as Regal, Krummhorn, Clarinet, Cromorne and Vox Humana favour particular formants and odd partials. The Oboe is normally a full-length striking reed with a two-part bell, but its tone varies from gentle solo voice to near-Trumpet. The Vox Humana is a regal-class stop, usually capped and very short, and its success depends heavily on a resonant room, distance, enclosure and tremulant. [6][10][11][12][19][22] The detailed coupling, attack and pressure behaviour of these pipes is covered in `03-reed-pipe-physics.md`; for registration, the practical point is that chorus reeds and colour reeds are different tools with different blending rules.

### 2. Mutations, Cornets, Sesquialteras and mixtures

**Mutations** are ranks that reinforce harmonics above the 8′ foundation rather than simply extending the octave compass: 2⅔′ (Twelfth/Nasard, third harmonic), 1⅗′ (Tierce, fifth harmonic), 1⅓′ (Larigot, sixth harmonic), 1⅐′ (Septième, seventh harmonic), and higher or lower variants. Their musical effect depends on the foundation, tuning and scaling; a Tierce is not a small independent "E" stop, it is a colour that makes the fifth harmonic audible. In meantone-type tunings the thirds are pure enough that tierce ranks blend sweetly; in equal temperament they produce the familiar strong, sometimes acrid third colour. [2][29][37]

**The Cornet** is a compound solo/colour stop, classically a French five-rank treble registration: 8′ stopped flute, 4′ principal, 2⅔′ Nasard, 2′ Quarte and 1⅗′ Tierce. French classical Cornets are often wide-scaled and intended for the right hand in the treble; Spanish Cornetas can be multi-rank and used structurally, while English Cornets vary in scaling and voicing. The name does not imply one fixed rank list across Europe. [5][48]

**The Sesquialtera** is commonly a two-rank mutation, 2⅔′ + 1⅗′ (sometimes with an extra 15th or other rank), used in German, Dutch and English organs as a solo colour or as part of a chorus. It is narrower and less complete than a full Cornet; using the names interchangeably loses real information. **[workshop]** Regional naming and actual rank composition vary, so the stop label alone is not enough. [4]

**Mixtures** are compound stops in which one stop control draws several ranks of octave- and fifth-sounding pipes, sometimes with thirds. Names such as Fourniture, Cymbale, Plein Jeu, Mixtur and Scharf describe different composition and break schemes rather than one universal "mixture" sound. The upper ranks break back at set points so that pipes stay within a practical size and the ensemble stays balanced across the compass; the exact break points and rank composition are part of the organ's identity. [1][3] "Plein jeu" can mean the registration of foundations plus mixtures and, in some organs, a mixture stop; "Plein jeu" as a registration should therefore be translated into actual ranks before comparing organs. [3][33][34]

Two design consequences follow. First, **a mixture is not a chord sample**: its ranks must be tunable, regulated and transposable independently, and they interact with the wind supply and the room. Second, **Silbermann's mixtures are deliberately narrow-scaled and powerful**, yet regulated so that they add brightness without masking the 8′ and 4′ principals in the middle compass; this is a voicing/regulation achievement, not just a stoplist fact. [29][30][31]

### 3. National and historical styles as tonal systems

#### Italian Renaissance and Baroque: the separable ripieno

**[solid]** The classical Italian organ builds its principal chorus from separately drawn ranks: Principale, Ottava, Decimaquinta, Decimanona, Vigesimaseconda and higher octave/fifth ranks. The ripieno is therefore a *chorus the player assembles*, not necessarily a single mixture stop, and the traditional rank series is dominated by octaves and fifths rather than thirds. [49][50][51] Antegnati and Diruta describe full and reduced ripieni, combinations with flutes, and the use of the Principale alone or with the Voce Umana for sustained dissonances; Italian flutes are concert/colour stops rather than the foundation of the ripieno. [50]

The Voce Umana/Fiffaro is a principal-toned flue rank tuned slightly off the Principale, producing beats; it is not the same stop as the northern reed Vox Humana. [50] Reeds were relatively uncommon in 17th–18th-century Italian organs; short-resonator regals and Tromboncini appear in some instruments. [49][50] The musical ideal is a transparent, vocal principal chorus with clear polyphonic articulation, supported by the church acoustic and a comparatively restrained harmonic palette. [51]

#### North German and Dutch Baroque: Werkprinzip

North German organs are organised by the **Werkprinzip**: self-contained divisions (Pedal, Oberwerk/Hauptwerk, Rückpositiv, Brustwerk or similar) each with its own plenum, colour and seating position. The pedal is not an afterthought but a full tonal department with its own 16′ foundations, mixtures and reeds, making independent pedal lines and dialogue between divisions practical. [27][28] Schnitger's organs, described in the older literature and modern style surveys, combine bright, articulate principal choruses, rich mutation/mixture colour, strong pedal reeds and a spatial layout that projects each division. [27][28]

This is a **polyphonic, architectural** ideal: registration often contrasts divisions or adds weight by adding a whole Werk's chorus, and the room and case are part of the ensemble. It also explains why "Baroque" registration varies so much between a North German organ and, say, a Silbermann or Italian instrument.

#### Central German and Silbermann: measured regularity

Gottfried Silbermann is often treated as a French-influenced German builder, but the measured picture is more specific. McNeil documents that Silbermann used **three sets of principal scales, wider to narrower**, to differentiate the tonal character of divisions, and used one of the narrower scales for his mixtures. His principal mouths are unusually wide—about 2⁄7 of the pipe circumference in the examples discussed—with deep flueways, relatively open toes, high cutups and relatively high wind pressures: roughly 69 mm at Marmoutier, 76 mm at Rötha, about 90 mm at Großhartmannsdorf and originally 97 mm manuals / 109 mm pedal at Freiberg. [29][30] He retained meantone in many organs, and in village organs often provided only a small pedal department with two or three stops and a permanently available manual-to-pedal coupler. [31][56]

His sound is therefore not a simple blend of French and North German recipes: the combination of wide mouths, deep flueways, open toes and high cutups yields a distinctive power and promptness while his regulation keeps the chorus transparent. [29][30] French-style wide-scale mutations and Cornets, and surviving registration instructions, show the importance of colour and solo combinations alongside the plenum. [32][57] For a VPO, this is a strong argument for exposing scaling, mouth, flueway and wind as *separate* dimensions of tone.

#### French Classical: grammar of the Plein Jeu and Grand Jeu

The French classical organ is divided into Grand Orgue, Positif, Récit (often treble compass), Écho and Pedal, with a clear distinction between foundation stops, mixtures and reeds. Its characteristic registrations are not random collections:

- **Plein jeu**: foundations and mixtures (typically without reeds), building the principal chorus. [33][34]
- **Grand jeu**: foundations plus reeds, often with the Cornet, producing the full, brilliant ensemble. [33][34]
- **Tierce en taille**: a middle-voice colour registration built around a Cornet or mutations with a Cromorne or similar reed. [34]
- Solo and dialogue registrations: Cromorne, Cornet, Voix Humaine with Bourdon and tremulant, echo effects between divisions. [33][34]

Clicquot's Souvigny organ and the surviving French registration tables make the grammar concrete: registration is a sequence of carefully contrasted families, and the same pitch set can sound like a plenum, a grand jeu or a solo depending on which families are drawn. [34][35] The classical French organ has no Romantic swell box; colour comes from stop choice, division and room, not from a continuous expressive crescendo.

#### French Symphonic: Cavaillé-Coll and the expressive orchestra

Cavaillé-Coll transformed the French organ by making the **Récit expressif** and a flexible, symphonic dynamic architecture central. Harmonic flutes, refined reeds, string ranks and undulating stops supply orchestral colours; couplers, octave couplers, ventils and expression pedals let the player build and release a continuous crescendo. [36][37][38] The organ becomes an orchestra under one player's hands: the Grand Orgue provides weight, the Récit provides expressive solo and ensemble colour, and the pedal supplies a full harmonic foundation.

Notre-Dame de Paris's 1867 organ, with five manuals and a very large stoplist, is the familiar emblem of this ideal, but the principle generalises: **registration becomes dynamic orchestration**, with crescendos built by staged additions and expressive shaping, rather than only by switching between historical choruses. [37][38] The sound ideal also values blend and richness across a wide dynamic range, not merely transparency in polyphony.

#### English Cathedral: blended foundations and the Swell

The English cathedral tradition, especially the Willis/Harrison/Lewis lineage, favours a broad, warm, blended Open Diapason chorus, a generous Swell with strings, celestes, Oboe, Vox Humana and chorus reeds, strong Solo/Choir reeds and a 16′/32′ pedal foundation. [39][40][41][60] The characteristic sound is less brittle and less sharply articulated than a neo-Baroque instrument; the Swell box and smooth wind/voicing support long crescendos and accompanied choral repertoire. [39][59]

Large cathedral organs add antiphonal and solo departments, but the musical core is a dignified, singable foundation tone with colourful reeds and strings for contrast. This style shows how **room, liturgy and choral accompaniment** shape registration: the organ is often required to support a choir and congregation rather than to project a polyphonic plenum in a dry acoustic. [41][60]

#### American Classic: Harrison's balance

The "American Classic" is associated especially with G. Donald Harrison's work at Aeolian-Skinner from the 1930s onward. It sought a middle path between the excesses of the symphonic organ and the thinner neo-Baroque reaction: clear, independent principal choruses and mixtures, an independent pedal, low-to-moderate wind pressures, articulate speech and a warm, blended ensemble—but without discarding the colour of strings, celestes and expressive reeds. [42][43][44][58] Later writers describe Harrison's best organs as having a distinctive "American" clarity and blend rather than simply copying either English or German models. [43]

For registration, the American Classic normalises the idea of a **complete chorus plus a colour palette**: you can build a clear plenum, add strings and celestes for shimmer, use solo reeds for colour, and still expect the division to cohere. It is a useful reference for Schwellwerk because it is already a hybrid design philosophy.

#### Spanish and Iberian: divided registers and the reed kingdom

Spanish organs are distinctive for **divided registers** (split manuals enabling bass and treble to use different stops), the **cadereta** (secondary/echo division) and a spectacular **Trompetería de batalla** of horizontal reeds, alongside internal full-length **Trompeta Real** stops and short-resonator **cortos**/regals. The flue plenum uses Lleno/Címbala-type mixtures and Cornetas; the reed family has its own internal hierarchy. [46][47][48]

Registration practice separates the main families more sharply than in a generic classical tutti. In the detailed historical practice documented for Santanyí, the Ple (mixture chorus) is not combined with reeds, the Corneta/Nasards are kept distinct from the Ple, and the reed chorus (*lengüetería*) is built as its own block; divided registers allow a solo in one hand against a different registration in the other. [48] These are not universal laws—practice varies by period, region and instrument—but they show that **family separation and antiphonal colour** are central to the Iberian sound world. [46][47][48]

#### Orgelbewegung and the Neo-Baroque

**[solid]** The 20th-century organ reform movement reacted against the heaviness, opacity and orchestral imitation of the late Romantic organ. It took North German Baroque organs, especially Schnitger, as models, and promoted low wind pressure, mechanical/tracker action, slider chests, minimal nicking, clear articulation, Werkprinzip layout and transparent mixtures; the 1926 Freiburg organ-reform gathering is often treated as a landmark. [52][53][55] **[workshop]** The movement was historically important but its later "neo-Baroque" phase produced instruments that some players found thin, brittle or excessively imitative of a supposed Baroque recipe; critics note that reconstructed "Baroque" voicing can be as much a modern construction as a historical one. [53][54][55]

The practical lesson for Schwellwerk is that **"Baroque" is not one preset** and not identical to the reform-era reaction. Silbermann's measured high pressure and wide mouths, for example, contradict a simple low-pressure, narrow-scale stereotype. [29][30][31]

#### Theatre organ: the unit orchestra

The American theatre organ, associated with Robert Hope-Jones and Wurlitzer and later Compton and Christie, is built around **extension and unification**: a limited number of ranks is made available at many pitches and on several manuals/pedals through electrical action, while percussion and effects broaden the palette. [23][26][45] The sound is also architectural: divisions are enclosed in chambers with shutters, and tremulants are deliberately deep and shaping; the Tibia Clausa is an extremely wide-scale flute whose tone comes alive with tremulation. [21][24][45]

Reeds range from smooth Tuba and powerful English Horn to imitative Vox Humana, Clarinet, Orchestral Oboe, Saxophone and novelty Kinura; a diaphone is a valvular reed-like bass pipe that adds a distinctive 16′ foundation. [19][20][22][25][26] Registration is orchestrally conceived: Tibias and strings form the ensemble body, reeds add brass, Vox Humana and colour reeds add solo/sectional colours, and stopkeys/second-touch/combination actions make rapid changes part of performance. [21][23][45] This is a different musical grammar from the classical plenum, but it is a powerful lesson in the value of flexible rank reuse and real-time playability.

### 4. Registration as orchestration, not a list of stops

Across styles, registration follows three broad operations:

1. **Build the foundation and chorus.** Start from 8′ (and 16′ where appropriate), add octave ranks and mixtures for the desired plenum, and use reeds for weight, edge or climax. The balance depends on scaling and regulation: a mixture added to an already powerful Silbermann principal chorus behaves differently from one added to a gentle flute chorus. [29][30][31]
2. **Add or withhold colour.** Flutes accompany; strings and celestes shimmer; mutations and Cornets supply solo or harmonic colour; solo reeds contrast with chorus reeds. The most important registration decisions are often about what *not* to mix: the French Plein jeu excludes reeds, and Spanish practice often separates the full reed block from the flue/mixture plenum. [33][34][48]
3. **Control weight and space.** Divisions, couplers, swell boxes, wind pressure and the room change the perceived result. A registration that works under a dry, low-reverberation room may muddy under a long reverberation; a Swell box can turn a modest set of ranks into a convincing crescendo; a unified theatre rank behaves differently from a straight rank because of sharing across divisions and pitches. [23][31][37]

Mutation-driven colour is especially tuning-sensitive. Tierce ranks and Cornets depend on the third harmonic's relationship to the tuning system; meantone-oriented organs and equal-tempered instruments will not produce identical sweetness or roughness. [2][29] Likewise, registration instructions from historical sources are often sparse and instrument-specific; the Santanyí study explicitly warns that Baroque registration was experimental and that surviving directions are only basic guidance for local instruments, not a universal code. [48] Modern hymn accompaniment, Bach plenum playing and theatre-organ song accompaniment all use overlapping stop names for different musical ends.

### 5. Why the stop name cannot carry the sound

The same stop name can hide dramatically different acoustic power distributions. Measurements cited by McNeil and Pykett show that a Silbermann Principal has a deliberate change in power across the compass (including a relative dip in the middle), whereas a Cavaillé-Coll Montre and a typical early-20th-century British Open Diapason have different power curves—the British Diapason being comparatively bass-heavy and less transparent in the middle/upper compass. [29][30][31] The cause is the combination of scaling, mouth width, flueway depth, toe area and voicing, interacting with wind pressure and the room.

This has two consequences for virtual organs. First, **a stop is a rank of individually scaled pipes**, not a single oscillator or a single EQ curve. Second, **registration is a mixing and interaction problem**: ranks add in the room, beat against each other, share wind, and change the load on the wind supply and enclosure. A high-quality sample set captures much of this for each recorded pipe and stop, but the engine still has to reproduce rank balance, tuning, wind sag, tremulant, swell and room plausibly when stops are combined.

---

## Implications for Schwellwerk

1. **Make stop and rank separate objects.** A *stop* is a console control with a name, division, pitch label, historical function and optional role tags; a *rank* is an actual set of pipes with pitch, scaling, resonator type, windchest, enclosure/tremulant membership, tuning and provenance. A stop may address one rank, several ranks (mixture/compound), or shared/borrowed ranks (extension/unification). This one decision makes classical, romantic and theatre organs expressible in the same schema.

2. **Do not infer physics from the stop name alone.** Store a physical descriptor where known: family (flue/reed/diaphone), resonator geometry (open, stopped, chimney, conical, harmonic, cylindrical, fractional), rank composition, scaling/scale breaks, mouth/cutup, material, wind pressure, chest and enclosure. Stop names are aliases and search aids; the synthesis/playback engine should consume the physical descriptor and the recorded sample data, with sensible fallbacks when the descriptor is missing or uncertain.

3. **Implement compound stops as rank expanders, not baked chords.** A mixture, Cornet, Sesquialtera or compound reed is expanded into ranks with pitch and break rules for each key. The engine then applies the same tuning, wind, regulation and temperament code as for any other rank. This supports user-created mixtures, historical variants, partial draws, rank outages and future physical modelling without special cases per stop name. Store mixture composition and breaks as versioned data with provenance.

4. **Build a style-aware registration system that explains itself.** Ship editable templates for Plein jeu, Grand jeu, Tierce en taille, Italian full/half ripieno, Spanish Lleno/Corneta/lengüetería, German plenum, English Swell crescendo, American Classic chorus+colour and theatre-organ ensemble. Each template should compute the actual ranks it uses on the current organ, show what is missing or substituted, and let the user edit or override it. Treat historical "rules" as documented practice and hints, not as hard prohibitions; a registration is valid if it makes musical sense on that organ.

5. **Expose reed and wind behaviour as first-class parameters.** Chorus reeds and short-resonator colour reeds differ in coupling, attack, harmonic content, pressure sensitivity and temperature drift. Schwellwerk should let an author or user assign reed class, resonator length/shape, pressure sensitivity and tremulant response, then use those in synthesis and in wind-load calculations. The engine should make pressure changes and wind sag audible where the literature predicts them, rather than applying one global compressor.

6. **Model celestes as two independently tuned ranks.** Undulating stops should be represented by paired ranks with a controlled tuning offset, per-pipe intonation, beating phase and room interaction. A chorus/ensemble effect applied to one rank is not an adequate substitute: real celestes beat differently by pitch, decay with distance, and interact with tremulant and wind. The same mechanism should allow undulating flutes, strings and reeds.

7. **Support extension and unification as a graph, with real consequences.** For theatre organs and duplexed organs, one rank can feed multiple stops, divisions and pitches. Model the rank-to-stop mapping explicitly, including which pipes are shared, how pitch extension works, and how coupling/unification increases polyphony and wind demand. At playback time, voice allocation and release handling should recognise when two drawn stops refer to the same pipe so that tuning, beating and phase are not duplicated accidentally.

8. **Budget polyphony and memory per rank, not just per key.** A 40-rank plenum with mixtures, couplers, long releases and multiple perspectives can produce far more concurrent voices than a simple stop count suggests. Schwellwerk should estimate rank-level CPU/RAM/voice cost before loading or drawing a registration, allow rank-level streaming/caching or selective synthesis, and show the cost of a proposed registration or style template. Performance planning is part of registration usability.

9. **Make authoring and import auditable.** Provide a documented organ-definition schema with stable identifiers, units, versioning and validation. Import legacy sample-set metadata where practical, but mark inferred fields as inferred and retain provenance/confidence. A user should be able to see whether a stop's scaling and reed class came from the sample-set author, from a measured instrument descriptor, or from a heuristic.

10. **Evaluate against real instruments and style-specific tests.** Blind listening and measurements should cover Silbermann principal power/transparency, Cavaillé-Coll reed/string/expression balance, Italian ripieno clarity and Voce Umana beating, Spanish divided-register and reed separation, English Swell smoothness, American Classic chorus/colour blend and theatre-organ unification/tremulant. Test mixture breaks across the compass, tierce tuning in meantone and equal temperament, reed pressure and temperature drift, and mixture/reed response to wind sag. A preset is only as good as the acoustic behaviour it produces.

## Open questions

- How much physical metadata can realistically be recovered from existing sample sets, and how should Schwellwerk present uncertain descriptors without misleading users?
- When should a rank be sample-played and when should it be physically or spectrally modelled, especially for mixtures, borrowed ranks and extreme pitches?
- How can registration suggestions be helpful without becoming historically pedantic or hiding the actual stoplist from the player?
- Which style descriptors are genuinely useful to performers (e.g., "French Classical", "Silbermann", "American Classic") and which are misleading bundles of unrelated traits?

---

## Sources

1. E. L. Stauff / Organ Historical Society, "Flue Timbre and Stop Names": https://organhistoricalsociety.org/OrganHistory/works/works03.htm
2. Edward L. Stauff, "Mutations": http://www.organstops.org/_apps/Mutations.html
3. Edward L. Stauff, "Mixture": http://www.organstops.org/m/Mixture.html
4. Edward L. Stauff, "Sesquialtera": http://www.organstops.org/s/Sesquialtera.html
5. Edward L. Stauff, "Cornet": http://www.organstops.org/c/Cornet.html
6. Edward L. Stauff, "Regal": http://www.organstops.org/r/Regal.html
7. Edward L. Stauff, "Rohrflöte": http://www.organstops.org/r/Rohrflote.html
8. Edward L. Stauff, "Salicional": http://www.organstops.org/s/Salicional.html
9. Edward L. Stauff, "Dulciana": http://www.organstops.org/d/Dulciana.html
10. Edward L. Stauff, "Oboe": http://www.organstops.org/o/Oboe.html
11. Edward L. Stauff, "Trumpet": http://www.organstops.org/t/Trumpet.html
12. Edward L. Stauff, "Vox Humana": http://www.organstops.org/v/VoxHumana.html
13. Edward L. Stauff, "Gemshorn": http://www.organstops.org/g/Gemshorn.html
14. Edward L. Stauff, "Spitzflöte": http://www.organstops.org/s/Spitzflote.html
15. Edward L. Stauff, "Harmonic Flute": http://www.organstops.org/h/HarmonicFlute.html
16. Craftsman Pipe Organs, "String Tone and Undulating Stops": https://www.craftsmanpipeorgans.com/pipe-organ-music-theory/string-tone-and-undulating-stops/
17. Craftsman Pipe Organs, "String Stops: Flue Pipes and Forms": https://www.craftsmanpipeorgans.com/pipe-organ-stops/string-stops-flue-pipes-and-forms/
18. Theatre Organ Fact Finder, "Strings": https://toff.org.uk/strings/
19. Theatre Organ Fact Finder, "Reeds": https://toff.org.uk/reeds/
20. Theatre Organ Fact Finder, "Chorus and Solo Reeds": https://toff.org.uk/pipework/chorus-reeds-2/
21. Theatre Organ Fact Finder, "Tibia": https://toff.org.uk/pipework/tibia/
22. Theatre Organ Fact Finder, "Vox Humana": https://toff.org.uk/pipework/vox-humana/
23. Theatre Organ Fact Finder, "Units and Unification": https://toff.org.uk/miscellaneous/units-and-unification/
24. Theatre Organ Fact Finder, "Tremulant": https://toff.org.uk/chambers/tremulant/
25. Theatre Organ Fact Finder, "Diaphone": https://toff.org.uk/pipework/diaphone/
26. Theatre Organ Fact Finder, "Robert Hope-Jones": https://toff.org.uk/organ-builders/robert-hope-jones/
27. Organ Historical Society, "Seventeenth-Century Germany": https://organhistoricalsociety.org/OrganHistory/history/hist032.htm
28. Pipe Organ Map, "North German Baroque": https://pipeorganmap.com/learn/organ-styles/north-german-baroque
29. Michael McNeil, "The Sound of Gottfried Silbermann, Part 1," The Diapason: https://www.thediapason.com/content/sound-gottfried-silbermann-part-1
30. Michael McNeil, "The Sound of Gottfried Silbermann, Part 2," The Diapason: https://www.thediapason.com/content/sound-gottfried-silbermann-part-2
31. Colin Pykett, "Gottfried Silbermann's Fluework": https://www.colinpykett.org.uk/silfluewk.htm
32. Walcker-Stiftung, "Registrierungsanweisungen ... Großhartmannsdorf 1741 / Fraureuth 1742" (PDF): http://www.walcker-stiftung.de/Downloads/Registrierungsanweisungen/Registrierung_Fraureuth_Grosshartmannsdorf_1741.pdf
33. Organ Historical Society, "French Classical Organ": https://organhistoricalsociety.org/OrganHistory/history/hist029.htm
34. Jeux d'orgues, "Registrations usuelles sur l'orgue de Souvigny" (PDF): https://www.jeuxdorgues.com/img/registrations_usuelles_sur_l_orgue_de_souvigny_v3.pdf
35. France Orgue, "Tables de registrations" (PDF): https://www.france-orgue.fr/disque/pdf/tables_de_registrations.pdf
36. Organ Historical Society, "Aristide Cavaillé-Coll": https://organhistoricalsociety.org/OrganHistory/history/hist056.htm
37. Notre-Dame de Paris, "The Symphonic Organ": https://www.notredamedeparis.fr/en/understand/music/the-symphonic-organ
38. Encyclopaedia Britannica, "Aristide Cavaillé-Coll": https://www.britannica.com/biography/Aristide-Cavaille-Coll
39. Durham Cathedral, "The Cathedral Organ": https://www.durhamcathedral.co.uk/explore/music-at-the-cathedral/cathedral-organ
40. Lincoln Cathedral, "Father Willis Organ": https://lincolncathedral.com/father-willis-organ
41. Pipe Organ Map, "Salisbury Cathedral": https://pipeorganmap.com/organ/salisbury-salisbury-cathedral
42. Pipe Organ Map, "American Classic": https://pipeorganmap.com/learn/organ-styles/american-classic
43. The Diapason, "The Mystique of G. Donald Harrison's Signature Organs, Part 1": https://www.thediapason.com/content/mystique-g-donald-harrison-signature-organs-part-1
44. Craftsman Pipe Organs, "Ernest Skinner, G. Donald Harrison, and the American Classic Transition": https://www.craftsmanpipeorgans.com/organ-builders/skinner-aeolian-skinner/ernest-skinner-g-donald-harrison-american-classic-transition
45. Pipe Organ Map, "American Theatre Organs": https://pipeorganmap.com/learn/organ-styles/american-theatre-organs
46. The Diapason, "The Early Iberian Organ: Design and Disposition": https://www.thediapason.com/content/early-iberian-organ-design-and-disposition
47. OrganArt Media, "Historic Spanish Organs" (PDF): https://www.organartmedia.com/downloads/Historic_Spanish_organs.pdf
48. Sonus Paradisi, "Notes about Historical Registration on the Santanyí Organ": https://www.sonusparadisi.cz/en/blog/notes-about-historical-registration-on-the-santanyi-organ/
49. The Diapason, "The Historical Italian Organ": https://www.thediapason.com/content/historical-italian-organ
50. Craftsman Pipe Organs, "The Italian Ripieno: Reading and Registering the Chorus": https://www.craftsmanpipeorgans.com/pipe-organ-music-theory/italian-ripieno/
51. Greifenberger Institut, "The Italian Organ" (organ introduction): http://www.greifenberger-institut.de/en/wissensvermittlung/orgel/italien/Einfuehrung_italien.php
52. Lawrence Phelps, "A Short History of the Organ Revival": https://lawrencephelps.com/Documents/Articles/ashorthistory.shtml
53. The Diapason, "The German Organ Reform Movement and Its American Adaptation": https://www.thediapason.com/content/german-organ-reform-movement-and-its-american-adaptation
54. Pipe Organ Map, "Neo-Baroque": https://pipeorganmap.com/learn/organ-styles/neo-baroque
55. Wikipedia, "Organ reform movement": https://en.wikipedia.org/wiki/Organ_reform_movement
56. OrganArt Media, "Gottfried Silbermann": https://www.organartmedia.com/en/gottfried-silbermann
57. Greifenberger Institut, "Freiberg Cathedral: Silbermann Organ": https://greifenberger-institut.de/en/wissensvermittlung/orgel/mitteldeutschland/freiberg_text.php
58. Cornell University, "Aeolian-Skinner Organ": https://historicalkeyboards.as.cornell.edu/aeolian-skinner-organ
59. Hereford Cathedral, "Organs": https://www.herefordcathedral.org/organs
60. The Diapason, "British Organ Music Seminar": https://www.thediapason.com/content/british-organ-music-seminar
