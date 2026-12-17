# Tuning, Temperaments, and Pitch in Pipe Organs and Virtual Pipe Organ Engines

## Executive Summary

Pitch and tuning on a pipe organ are never a single static grid of frequencies. Historically, organs spanned nearly a fourth in absolute pitch standard—from French *ton de chapelle* near $A_4 = 392\text{ Hz}$ to North German *Chorton* above $489\text{ Hz}$—and employed dozens of unequal temperaments whose interval beat rates shape both harmonic color and the acoustic fusion of mutation and mixture ranks [1][2][3][4]. Physically, real organ pipes are living, thermally sensitive acoustic oscillators: flue pipes sharpen by roughly $+2.91\text{ cents}/^\circ\text{C}$ as the speed of sound rises in warm air, whereas brass reed tongues soften slightly with heat (roughly $-0.29$ to $-0.40\text{ cents}/^\circ\text{C}$ uncoupled), causing reeds and flues—and vertically stratified or enclosed divisions—to drift apart in real time [5][6][7][8]. Even immediately after a master tuner finishes setting the bearings on the Principal $4'$ or $8'$, individual pipes retain $\pm 2$ to $\pm 5\text{ cents}$ of stochastic mistuning, while adjacent pipes on the same windchest undergo nonlinear acoustic phase-locking that softens harsh initial beats into an organic, shimmering chorus [9][10][11].

Current virtual pipe organ (VPO) engines—principally GrandOrgue and Hauptwerk—handle retuning through real-time sample-rate resampling, but both exhibit structural weaknesses that degrade sound quality, authenticity, and usability. Direct inspection of GrandOrgue's source code (`commit 2bdd789c`) reveals a 13-bit fixed-point resampling phase increment (`UPSAMPLE_BITS = 13`) that quantizes every pipe's pitch to coarse $0.21\text{–}0.46\text{ cent}$ steps, an 8-tap Lanczos polyphase filter prone to aliasing on high mixtures, a naive $\pm 1\text{ cent}$ per-note-on randomizer, and a retuning equation that strips out a sampled organ's natural pipe-to-pipe mistuning whenever the user switches away from "Original temperament" [12]. Hauptwerk improves interpolation fidelity, adds load-time random detuning and Scala `.scl` import, and supports sample-set-level pipe-coupling sliders, yet still forces an awkward tradeoff between rigid mathematical temperaments and authentic organ imperfections while relying on naive resampling that shifts reed resonator formants when transposing across historical pitch standards [11][13][14].

For **Schwellwerk**, a 10x improvement in tuning fidelity and usability comes from five architectural decisions:
1. A **64-bit floating-point phase accumulator with high-order bandlimited polyphase sinc resampling** (32–64 taps, $>120\text{ dB}$ stopband attenuation) to eliminate pitch quantization and high-harmonic aliasing completely.
2. A **decomposed three-layer pitch model** separating original temperament, natural per-pipe imperfection ($\delta_{\text{nat}}$), and target temperament delta—allowing organists to retune any sample set to any temperament *while preserving the real instrument's natural pipe-by-pipe mistuning*.
3. **Neighbor-pipe semitone borrowing plus fractional resampling** for large pitch-standard conversions (e.g., $465\text{ Hz} \to 415\text{ Hz}$), keeping per-pipe resampling within $\pm 50\text{ cents}$ and preventing reed formant distortion.
4. An optional **physics-based thermal and division-stratification drift engine** (with differential flue, full-reed, and short-reed thermal coefficients and a one-click "touch up reeds" control).
5. **First-class microtuning and historical workflow support**: native Scala `.scl`/`.kbm`, MTS-ESP live synchronization, split-sharp enharmonic mappings, harmonic-locked mutation tuning, progressive celeste generators, and an interactive beat-rate / Tonnetz visualizer.

---

## 1. Historical Organ Temperaments

### 1.1 Mathematical Foundations: Commas and Pure Intervals

Every keyboard tuning system exists to resolve the fundamental mathematical incompatibility between powers of $2$ (octaves, ratio $2:1$), powers of $3$ (perfect fifths, ratio $3:2$), and powers of $5$ (pure major thirds, ratio $5:4$). Using the logarithmic cent scale ($1200\text{ cents} = 1\text{ octave}$, $\Delta c = 1200\log_2(f_2/f_1)$), three foundational discrepancies govern all Western organ temperaments [15][16]:

* **Pure fifth ($3:2$):** $1200\log_2(3/2) = 701.955\text{ cents}$.
* **Pure major third ($5:4$):** $1200\log_2(5/4) = 386.314\text{ cents}$.
* **Pythagorean comma ($\text{PC}$):** Twelve pure fifths exceed seven octaves by $(3/2)^{12} / 2^7 = 531441/524288 \approx \mathbf{23.460\text{ cents}}$.
* **Syntonic comma ($\text{SC}$, Comma of Didymus):** Four pure fifths (minus two octaves, i.e., a Pythagorean ditone $81:64 = 407.820\text{ c}$) exceed a pure $5:4$ major third by $81/80 \approx \mathbf{21.506\text{ cents}}$.
* **Schisma:** The difference between the two commas: $\text{PC} - \text{SC} \approx \mathbf{1.954\text{ cents}}$ (nearly identical to $1/12$ of a Pythagorean comma, $1.955\text{ c}$).

Because organ pipes sustain tones indefinitely with strong, stable upper harmonics (unlike the decaying inharmonic partials of a piano), interval beating in a pipe organ is dramatically more exposed than on any other keyboard instrument [3][17]. Temperament choice therefore directly governs the harmonic clarity of the instrument.

### 1.2 Major Organ Temperaments

1. **Quarter-Comma Meantone (Pietro Aaron, 1523):** The dominant Renaissance and early-Baroque organ temperament across Europe [12][18]. Eleven fifths from $E\flat$ to $G\sharp$ are uniformly narrowed by $\frac{1}{4}\text{ SC}$ ($5.377\text{ c}$), yielding fifths of $696.578\text{ c}$ so that eight major thirds ($E\flat\text{–}G$ through $E\text{–}G\sharp$) are **mathematically pure ($386.314\text{ c}$, beatless)** [12][16]. The accumulated deficit concentrates in a single unusable **wolf fifth** ($G\sharp\text{–}E\flat = 737.637\text{ c}$, $+35.68\text{ c}$ wide), and the four remaining "major thirds" (e.g., $B\text{–}E\flat$, $G\sharp\text{–}C$) are diminished fourths of $427.37\text{ c}$. Historic organs frequently added **split sharp keys** (*subsemitonia*, e.g., separate $D\sharp/E\flat$ and $G\sharp/A\flat$ pipes) to extend meantone's usable key range.
2. **Sixth-Comma Meantone / Silbermann Variants:** Popular in late-17th and 18th-century Saxony and France (associated with Gottfried Silbermann and French *tempérament ordinaire* modifications) [12][18]. Narrowing eleven fifths by $\frac{1}{6}\text{ PC}$ ($3.910\text{ c}$, giving $698.045\text{ c}$ fifths; or $\frac{1}{6}\text{ SC}$ in alternative reconstructions) yields moderately sweet major thirds of $392.18\text{ c}$ ($+5.87\text{ c}$ wide) while shrinking the $G\sharp\text{–}E\flat$ wolf to $721.51\text{ c}$ ($+19.55\text{ c}$ wide)—still too rough for tonic triads in $A\flat$ or $F\sharp$ major, but far gentler in passing modulations [12].
3. **Werckmeister III (Andreas Werckmeister, *Musicalische Temperatur*, 1691):** The archetypal North German Baroque **well temperament** (*Wohltemperierung*), suited to Buxtehude and Arp Schnitger organs [12][16]. Four fifths ($C\text{–}G$, $G\text{–}D$, $D\text{–}A$, and $B\text{–}F\sharp$) are narrowed by $\frac{1}{4}\text{ PC}$ ($5.865\text{ c}$, to $696.090\text{ c}$); all other eight fifths are pure ($701.955\text{ c}$) [16]. All 24 keys are playable without a wolf, with $C\text{–}E$ and $F\text{–}A$ thirds at $390.22\text{ c}$ (sweet, slow beats) and remote thirds ($F\sharp\text{–}A\sharp$, $A\flat\text{–}C$) reaching Pythagorean width ($407.82\text{ c}$), giving stark key coloration (*Tonartencharakteristik*).
4. **Kirnberger II (1771) and Kirnberger III (1779):** Proposed by J. S. Bach's pupil Johann Philipp Kirnberger [16]. Both guarantee a **pure $5:4$ major third on $C\text{–}E$ ($386.31\text{ c}$)** by distributing the syntonic comma across the $C\text{–}E$ chain and absorbing the remaining schisma ($1.954\text{ c}$) in $F\sharp\text{–}C\sharp$. Kirnberger II splits the syntonic comma across just two fifths ($D\text{–}A$ and $A\text{–}E$ narrowed by $\frac{1}{2}\text{ SC} = 10.75\text{ c}$ each—producing noticeably gritty fifths), whereas **Kirnberger III** spreads it evenly across four fifths ($C\text{–}G$, $G\text{–}D$, $D\text{–}A$, $A\text{–}E$ narrowed by $\frac{1}{4}\text{ SC} = 5.377\text{ c}$ each, exactly like 1/4-comma meantone on the diatonic core) while keeping the rest pure except the schisma-tempered $F\sharp\text{–}C\sharp$ [12][16].
5. **Vallotti (Francesco Antonio Vallotti, c. 1754):** One of the smoothest, most symmetrical circulating temperaments, widely favored on Italian and general-purpose Baroque organs [12][18]. Six consecutive fifths ($F\text{–}C\text{–}G\text{–}D\text{–}A\text{–}E\text{–}B$) are narrowed by $\frac{1}{6}\text{ PC}$ ($3.910\text{ c}$ each, to $698.045\text{ c}$), and the remaining six fifths ($B\text{–}F\sharp\text{–}C\sharp\text{–}G\sharp\text{–}E\flat\text{–}B\flat\text{–}F$) are pure. Central major thirds ($F$, $C$, $G$) measure $392.18\text{ c}$ and progress monotonically outward to $407.82\text{ c}$ on $F\sharp$ and $B$. *(Note: GrandOrgue's built-in "Valotti" [sic] uses slightly non-standard cent offsets—e.g., $C = +6.13\text{ c}$, $F = +8.17\text{ c}$—derived from an approximate Tartini–Vallotti table rather than exact $\frac{1}{6}\text{ PC}$ [12].)*
6. **Young II (Thomas Young, *Philosophical Transactions of the Royal Society*, 1799):** Structurally identical to Vallotti rotated one step sharpward around the circle of fifths: six consecutive fifths ($C\text{–}G\text{–}D\text{–}A\text{–}E\text{–}B\text{–}F\sharp$) are narrowed by $\frac{1}{6}\text{ PC}$, while the six flat-side fifths ($F\sharp\text{–}C\sharp\text{–}G\sharp\text{–}E\flat\text{–}B\flat\text{–}F\text{–}C$) are pure [19]. This centers the sweetest thirds on $C$, $G$, and $D$ rather than $F$, $C$, and $G$, matching late-18th-century English organ and Classical repertoire.
7. **Neidhardt (Johann Georg Neidhardt, 1724 & 1732):** Neidhardt published a graded family of circular temperaments using multiples of $\frac{1}{12}\text{ PC}$ ($0$, $\frac{1}{12}$, and $\frac{1}{6}\text{ PC}$), explicitly matched to civic musical complexity: *für ein Dorf* (Village), *für eine kleine Stadt* (Small Town), *für eine große Stadt* (Large City), and *für den Hof* (Court = Equal Temperament) [12][20]. For example, *Neidhardt 1724 Kleine Stadt* (labeled `Neidhardt I (1724)` in GrandOrgue) narrows four fifths ($C\text{–}G\text{–}D\text{–}A\text{–}E$) by $\frac{1}{6}\text{ PC}$, four ($E\text{–}B$, $B\text{–}F\sharp$, $G\sharp\text{–}E\flat$, $E\flat\text{–}B\flat$) by $\frac{1}{12}\text{ PC}$, and leaves four pure; *Große Stadt* (`Neidhardt II (1724)`) smooths further to three $\frac{1}{6}\text{ PC}$, six $\frac{1}{12}\text{ PC}$, and three pure fifths [12]. *(Important caveat: Neidhardt reassigned these civic labels in his 1732 revision, causing widespread numbering discrepancies across modern VPO software tables.)*
8. **Bach / Lehman (Bradley Lehman, 2005) & Kellner (1977):** In a landmark two-part *Early Music* study, Bradley Lehman decoded the calligraphic loops on the 1722 title page of J. S. Bach's *Das Wohltemperirte Clavier* as a practical tuning diagram [1][21]. Its fifth structure narrows five consecutive fifths ($F\text{–}C\text{–}G\text{–}D\text{–}A\text{–}E$) by $\frac{1}{6}\text{ PC}$, leaves three ($E\text{–}B\text{–}F\sharp\text{–}C\sharp$) pure, narrows three ($C\sharp\text{–}G\sharp\text{–}E\flat\text{–}B\flat$) by $\frac{1}{12}\text{ PC}$, and—uniquely—**widens** $B\flat\text{–}F$ by $\frac{1}{12}\text{ PC}$ ($+1.955\text{ c}$ above pure, or $703.91\text{ c}$) to close the circle [1][12]. This compresses the worst major thirds down to just $401.96\text{ c}$ (almost identical to ET!) while keeping $C$ and $F$ major at a lush $392.18\text{ c}$. Herbert Anton Kellner's competing 1977 Bach reconstruction narrows five fifths ($C\text{–}G$, $G\text{–}D$, $D\text{–}A$, $A\text{–}E$, $B\text{–}F\sharp$) by $\frac{1}{5}\text{ PC}$ ($4.692\text{ c}$), keeping seven fifths pure [12].
9. **12-Tone Equal Temperament (12-TET):** Every fifth is narrowed uniformly by $\frac{1}{12}\text{ PC}$ ($1.955\text{ c}$) to exactly $700.000\text{ c}$, and every major third is $400.000\text{ c}$ ($+13.686\text{ c}$ wider than pure $5:4$). Adopted gradually on European organs during the 19th century (e.g., Cavaillé-Coll, Walcker, Willis) as chromatic Romantic modulation became standard, 12-TET eliminates key coloration and wolf intervals at the cost of fast-beating major thirds across all keys [16][18].

### 1.3 Exact Cent-Deviation & Key-Interval Comparison Table

All values below are computed directly from exact comma definitions (anchored at **$A = 0.00\text{ cents}$**, showing deviation from 12-TET in cents) and cross-verified against GrandOrgue's `GOTemperamentList.cpp` [12]:

| Temperament | C | C♯ | D | E♭ | E | F | F♯ | G | G♯ | A | B♭ | B | G♯–E♭ 5th | C–E M3 | F–A M3 | G–B M3 | F♯–A♯ M3 | A♭–C M3 |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **Equal (12-TET)** | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | **0.00** | 0.00 | 0.00 | 700.00 | 400.00 | 400.00 | 400.00 | 400.00 | 400.00 |
| **1/4-Comma Meantone (1523)** | +10.26 | -13.69 | +3.42 | +20.53 | -3.42 | +13.69 | -10.26 | +6.84 | -17.11 | **0.00** | +17.11 | -6.84 | **737.64** | **386.31** | **386.31** | **386.31** | 427.37 | 427.37 |
| **1/6-Comma Meantone (PC)** | +5.87 | -7.82 | +1.96 | +11.73 | -1.96 | +7.82 | -5.87 | +3.91 | -9.78 | **0.00** | +9.78 | -3.91 | **721.51** | 392.18 | 392.18 | 392.18 | 415.64 | 415.64 |
| **Werckmeister III (1691)** | +11.73 | +1.96 | +3.91 | +5.87 | +1.96 | +9.78 | 0.00 | +7.82 | +3.91 | **0.00** | +7.82 | +3.91 | 701.96 | 390.22 | 390.22 | 396.09 | 407.82 | 407.82 |
| **Kirnberger II (1771)** | +4.89 | -4.89 | +8.80 | -0.98 | -8.80 | +2.93 | -4.89 | +6.84 | -2.93 | **0.00** | +0.98 | -6.84 | 701.96 | **386.31** | 397.07 | **386.31** | 405.87 | 407.82 |
| **Kirnberger III (1779)** | +10.26 | +0.49 | +3.42 | +4.40 | -3.42 | +8.31 | +0.49 | +6.84 | +2.44 | **0.00** | +6.35 | -1.47 | 701.96 | **386.31** | 391.69 | 391.69 | 405.87 | 407.82 |
| **Vallotti (1754)** | +5.87 | 0.00 | +1.96 | +3.91 | -1.96 | +7.82 | -1.96 | +3.91 | +1.96 | **0.00** | +5.87 | -3.91 | 701.96 | 392.18 | 392.18 | 392.18 | 407.82 | 403.91 |
| **Young II (1799)** | +5.87 | -3.91 | +1.96 | 0.00 | -1.96 | +3.91 | -5.87 | +3.91 | -1.96 | **0.00** | +1.96 | -3.91 | 701.96 | 392.18 | 396.09 | 392.18 | 407.82 | 407.82 |
| **Neidhardt 1724 (Kleine Stadt)** | +5.87 | 0.00 | +1.96 | +1.96 | -1.96 | +3.91 | -1.96 | +3.91 | +1.96 | **0.00** | +1.96 | -1.96 | 700.00 | 392.18 | 396.09 | 394.13 | 403.91 | 403.91 |
| **Neidhardt 1724 (Große Stadt)** | +5.87 | +1.96 | +1.96 | +3.91 | 0.00 | +5.87 | +1.96 | +3.91 | +1.96 | **0.00** | +5.87 | +1.96 | 701.96 | 394.13 | 394.13 | 398.04 | 403.91 | 403.91 |
| **Lehman–Bach (2005)** | +5.87 | +3.91 | +1.96 | +3.91 | -1.96 | +7.82 | +1.96 | +3.91 | +3.91 | **0.00** | +3.91 | 0.00 | 700.00 | 392.18 | 392.18 | 396.09 | 401.96 | 401.96 |
| **Kellner (1977)** | +8.21 | -1.56 | +2.74 | +2.35 | -2.74 | +6.26 | -3.52 | +5.47 | +0.39 | **0.00** | +4.30 | -0.78 | 701.96 | 389.05 | 393.74 | 393.74 | 407.82 | 407.82 |

*(Reference: Pure 3:2 fifth = $701.96\text{ c}$; Pure 5:4 major third = $386.31\text{ c}$; Pythagorean major third = $407.82\text{ c}$.)*

### 1.4 Interaction Between Temperament, Timbre, Mutations, and Mixtures

As Colin Pykett demonstrates in *Temperament and Timbre*, the perceived character of an organ temperament is inseparable from stop registration [3]. Beats between tempered intervals occur primarily between coincident upper harmonics—the 3rd and 2nd harmonics for a fifth, and the 5th and 4th harmonics for a major third. Consequently:
* **Stopped wide-scale flutes** (Gedackt, Bourdon), which possess predominantly odd harmonics with weak 2nd, 4th, and 5th partials, mask temperament roughness and make even extreme meantone intervals sound benign [3].
* **Principals, narrow strings, reeds, and mixtures** boast powerful upper partials that expose every cent of tempering immediately [3].

A critical organ-building rule governs **mutation stops**—*Nazard* ($2\frac{2}{3}'$, 3rd harmonic), *Tierce* ($1\frac{3}{5}'$, 5th harmonic), *Larigot* ($1\frac{1}{3}'$, 6th harmonic), and *Septième* ($1\frac{1}{7}'$, 7th harmonic)—as well as **mixtures** [22]. Because mutations exist to synthesize and reinforce the natural harmonic series of the key being pressed, organ builders tune every mutation pipe **pure (beatless) to the 8′ unison of that same key**, *not* to the tempered pitch of the sounding note name [12][22]:
* Pressing $C_3$ with an $8'$ Bourdon + $2\frac{2}{3}'$ Nazard + $1\frac{3}{5}'$ Tierce sounds $C_3$, pure $G_4$ ($+701.955\text{ c}$ above $C_3$ octave), and pure $E_5$ ($+386.314\text{ c}$ above $C_5$).
* In **12-TET**, however, pressing a $C$-major triad ($C\text{–}E\text{–}G$) with a pure Tierce active pits the pure $E$ harmonic of the $C$ key ($386.31\text{ c}$) directly against the equal-tempered $E$ key ($400.00\text{ c}$)—a jarring **$13.69\text{ cent}$ clash** that explains why Tierces and *Cornet* stops are reserved for monophonic solos in modern equal-tempered registrations yet blend into polyphonic chords on meantone organs [3][22].
* **Mixtures** present a related nuance: fifth-sounding ranks in a *Mixtur* or *Scharf* are tuned pure ($+1.955\text{ c}$ sharp of 12-TET) relative to each key's unison, meaning a mixture pipe on $C$ sounding $G$ differs by $1.955\text{ c}$ (in ET) to $5.87\text{ c}$ (in Werckmeister III) from an octave pipe on $G$. This explains why compound *Mixtures* must never be blindly retuned as independent tempered notes, and why VPOs must distinguish unison/octave ranks from harmonic mutation ranks [12].

---

## 2. Historical Organ Pitch Standards

Before international standardization in the 20th century, Europe operated under a structured ecosystem of regional and functional pitch standards. In his landmark survey *A History of Performing Pitch: The Story of "A"* (2002), Bruce Haynes cataloged roughly 1,400 surviving historical instruments—organs, woodwinds, and pitch pipes—demonstrating that pitch names like *Chorton* and *Kammerton* denoted functional relationships that shifted by city and century rather than single universal frequencies [2][4].

| Pitch Standard / Historical Context | Typical $A_4$ (Hz) | Offset vs. $A=440$ (cents) | Historical Organ Examples & Repertoire |
| :--- | :---: | :---: | :--- |
| **French *Ton de chapelle* / Low *Kammerton*** | $\sim 392\text{ Hz}$ | $-200\text{ c}$ ($\approx -2\text{ ST}$) | French Classical organs (Couperin, de Grigny), Andreas Silbermann (Strasbourg) [2][4] |
| **Baroque *Kammerton* (Modern Early-Music Std.)** | $415\text{ Hz}$ | $-101\text{ c}$ ($\approx -1\text{ ST}$) | Dresden / Gottfried Silbermann Hofkirche, modern Baroque chamber standard [2][4] |
| **Classical / French *Diapason Normal* (1859)** | $435\text{ Hz}$ | $-20\text{ c}$ | Cavaillé-Coll Romantic organs (Paris, post-1859 law), mid-19th c. Europe [4] |
| **Modern Concert Pitch (ISO 16, 1939/1955)** | $440\text{ Hz}$ | $0\text{ c}$ | Modern pipe organs, international orchestral & VPO baseline [4][23] |
| **Modern European Orchestral Pitch** | $442\text{–}443\text{ Hz}$ | $+8\text{ to }+12\text{ c}$ | Contemporary European concert hall organs (Berlin, Vienna) [4] |
| **German *Chorton* / *Cornett-ton*** | $465\text{–}467\text{ Hz}$ | $+96\text{ to }+103\text{ c}$ ($\approx +1\text{ ST}$) | Weimar & Leipzig organs (J. S. Bach cantatas), Central/North German Baroque [2][4] |
| **High North German *Chorton* (Schnitger)** | $485\text{–}500\text{ Hz}$ | $+169\text{ to }+221\text{ c}$ ($\approx +2\text{ ST}$) | Arp Schnitger organs (e.g., St. Jacobi Hamburg $\approx 489\text{ Hz}$); bright projection & reduced tin/lead cost [2] |

Two historical practices directly inform VPO design:
1. **Multi-pitch coexistence:** In 18th-century Germany, church organs stood at high *Chorton* ($\sim 465\text{ Hz}$) for brilliant projection and lower pipe-metal cost, while chamber woodwinds played a whole step lower at *Kammerton* ($\sim 415\text{ Hz}$) or even *Tief-Kammerton* ($\sim 392\text{ Hz}$) [2][4]. Composers like J. S. Bach wrote transposed organ continuo parts, and builders occasionally installed dedicated *Kammerton* stops (such as a *Gedackt* pitched a whole tone below the rest of the organ) or mechanical transposing keyboards [2].
2. **Transposition vs. continuous pitch shifting:** Shifting a $465\text{ Hz}$ Schnitger sample set down to $415\text{ Hz}$ requires a **$-197\text{ cent}$** shift—nearly two full semitones! As Section 6.4 demonstrates, achieving a $200\text{ cent}$ shift via naive playback-rate resampling severely warps pipe scaling, attack transients, and reed formants, whereas shifting by an integer number of semitones (mapping key $k$ to pipe $k-2$) plus a tiny $+3\text{ cent}$ residual resample preserves physical pipe acoustics almost intact.

---

## 3. How Organ Tuners Tune

### 3.1 Laying the Bearings and Beat-Rate Physics

Traditional organ tuning by ear begins by **"laying the bearings"**—establishing the 12-note temperament within a single central octave (typically $C_4\text{–}C_5$ or $F_3\text{–}F_4$) on an open metal **Principal $4'$** (or Principal $8'$) of the Great division [24]. Principals are chosen because their rich, steady harmonic series generates crisp, unambiguous beats between upper partials, whereas wide flutes lack strong upper harmonics and reeds are too thermally unstable to serve as a reference [3][24].

When two harmonic tones with fundamentals $f_1$ and $f_2$ sound simultaneously, their coincident harmonics $m f_1$ and $n f_2$ interfere at beat rate:
$$f_{\text{beat}} = |m f_1 - n f_2|$$
Specifically:
* **Tempered fifth ($3:2$):** $f_{\text{beat}} = |3 f_1 - 2 f_2|$ (beating between the 3rd harmonic of the lower note and 2nd harmonic of the upper note).
* **Tempered fourth ($4:3$):** $f_{\text{beat}} = |4 f_1 - 3 f_2|$.
* **Tempered major third ($5:4$):** $f_{\text{beat}} = |5 f_1 - 4 f_2|$.

At middle $C_4 = 261.63\text{ Hz}$ (for $A_4 = 440\text{ Hz}$), concrete beat rates reveal why tuners monitor both fifths and check-thirds:
* **12-TET $C_4\text{–}G_4$ fifth** ($-1.955\text{ c}$ narrow): **$0.89\text{ Hz}$** (less than one slow pulse per second).
* **12-TET $C_4\text{–}E_4$ major third** ($+13.686\text{ c}$ wide): **$10.38\text{ Hz}$** (fast, shimmering roughness—rising to $20.76\text{ Hz}$ an octave higher!).
* **Werckmeister III $C_4\text{–}G_4$ fifth** ($-5.865\text{ c}$ narrow): **$2.65\text{ Hz}$**.
* **Werckmeister III $C_4\text{–}E_4$ major third** ($+3.91\text{ c}$ wide): **$2.96\text{ Hz}$** (less than one-third the beat speed of 12-TET!).
* **1/4-Comma Meantone $C_4\text{–}E_4$ major third:** **$0.00\text{ Hz}$** (completely beatless).

### 3.2 Expanding Across Ranks: Flues, Mutations, and Reeds

Once the Principal bearings octave is verified via check-thirds and check-sixths, the tuner copies it across the compass strictly by **beatless octaves** (note that unlike pianos, organ pipes have strictly harmonic integer overtones with zero string-stiffness inharmonicity, so organs do *not* use Railsback octave stretching—octaves are tuned pure $2:1$, though Colin Pykett has experimentally explored digital impure-octave temperaments [25]). Next, the remaining stops are tuned against the reference Principal in a deliberate acoustic sequence:
1. **Unison and octave flues** ($8'$, $4'$, $2'$, $16'$): tuned via metal tuning sleeves/scrolls, tuning cones (flaring/coning open metal pipe tops), or wooden stoppers. Wide soft flutes are tuned against the $4'$ Principal rather than the $8'$ so the Principal's harmonics expose faint unison beats cleanly.
2. **Mutations and mixtures** ($2\frac{2}{3}'$, $1\frac{3}{5}'$, $1\frac{1}{3}'$, Mixtur): tuned **pure (zero beats)** to the reference $8'$ or $4'$ unison of each key [22].
3. **Reed pipes tuned last** (*Trumpet*, *Oboe*, *Posaune*, *Cromorne*, *Vox Humana*): tuned by tapping the brass tuning wire up (flatter, longer vibrating tongue) or down (sharper, shorter tongue) against the unison Principal [7][24]. Reeds are tuned last because body heat from the tuner and slight room temperature changes cause flues to drift while reeds stay anchored; furthermore, reeds' dense upper harmonics make even a $1\text{–}2\text{ cent}$ discrepancy jump out immediately [7][24].

### 3.3 Undulating Ranks (Celestes): Progressive vs. Constant-Cent Tuning

Deliberately detuned ranks—*Voix Céleste* (a narrow string tuned sharp), *Unda Maris* (a soft string, Dulciana, or flute tuned flat), and Italian *Voce Umana / Piffaro* (Principal-toned celeste)—create acoustic motion through controlled beating ($\Delta f = |f_2 - f_1|$) against a partner rank [26][27][28].

Because $\Delta f \approx f_1 \cdot \frac{\Delta c}{1731.23}$, a **constant-cent** detuning doubles its beat rate every octave: a $+10\text{ cent}$ offset beats at a sluggish $0.75\text{ Hz}$ at $C_3$ ($130.8\text{ Hz}$) but a frantic $12.1\text{ Hz}$ at $C_7$ ($2093\text{ Hz}$), sounding like an anxious tremulant in the treble [26]. Master organ builders (such as E. M. Skinner, who famously specified $\sim 1\text{ Hz}$ sharp at middle $C_4$) therefore use **progressive celeste tuning**, constraining the physical beat rate to roughly **$0.5\text{–}5\text{ Hz}$** across the compass [26][27]:
* **Tenor/Bass ($C_3$, $130.8\text{ Hz}$):** $0.8\text{–}1.5\text{ Hz}$ beat $\Rightarrow$ **$11\text{–}20\text{ cents}$** offset (many celestes begin at tenor $C$ because lower pipes either beat too slowly or sound audibly out of tune).
* **Middle $C_4$ ($261.6\text{ Hz}$):** $1.0\text{–}2.5\text{ Hz}$ beat $\Rightarrow$ **$7\text{–}16\text{ cents}$** offset [26].
* **Treble ($C_6$, $1046.5\text{ Hz}$):** $2.5\text{–}4.5\text{ Hz}$ beat $\Rightarrow$ **$4\text{–}7\text{ cents}$** (narrowing to $2\text{–}3\text{ cents}$ at top $C_7$) [26].

In VPOs, simulating or generating a synthetic celeste by applying a uniform rank-wide cent offset reproduces the amateur constant-cent flaw; Schwellwerk should instead support a **progressive beat-rate curve** (Hz vs. MIDI note) alongside genuine sampled celestes.

---

## 4. Natural Mistuning, Pipe Coupling, and Acoustic Life

### 4.1 Typical Cent Deviations in Real Pipe Organs

A paradox well known to organ builders and VPO engineers alike is that **a mathematically perfectly tuned pipe organ sounds thin, static, and synthetic** [11][13]. Even immediately after a thorough tuning, real pipes deviate from nominal theoretical frequencies due to:
* Finite human beat-judging accuracy and subtle differences in harmonic phase alignment across ranks;
* Micro-gradients in wind pressure across windchest channels and windways;
* Variations in pipe metallurgy, mouth cut-up, toe-hole regulation, and local air currents inside the case.

Acoustic analyses of sampled real pipe organs (e.g., Sonus Paradisi's in-situ measurements of European historic organs) show that typical **per-pipe natural mistuning** spans **$\pm 2$ to $\pm 5\text{ cents}$** on freshly tuned instruments, and often **$\pm 5$ to $\pm 10\text{ cents}$** across aged ranks, reed stops, and multi-rank mixtures [11][13]. Psychoacoustically, human pitch JND (Just Noticeable Difference) for complex harmonic tones is $1\text{–}3\text{ cents}$ sequentially, yet simultaneous ensemble deviations within $\pm 2\text{–}5\text{ cents}$ across spatially separated pipes are perceived not as "out of tune," but as warmth, spatial depth, and living choral breadth—preventing identical-frequency harmonics from summing with rigid, phase-locked comb-filtering.

### 4.2 Nonlinear Acoustic Coupling and Phase-Locking

Equally important is that real organ pipes are **not independent oscillators**. Landmark experimental and theoretical studies by Markus Abel, Steffen Bergweiler, Karsten Ahnert, and R. Gerhard-Multhaupt (*JASA* 2006; *Physical Review Letters* 2009) modeled closely spaced flue pipes as delay-coupled self-sustained Van der Pol oscillators [9][10]. Their findings carry profound implications for VPO realism:
* **Arnold tongues (frequency locking):** When two pipes of nearly identical pitch stand close together on a windchest, acoustic waves radiating from their mouths (with propagation delay $\tau = d/c$) and shared windchest pressure ripples pull the two air jets into **mutual synchronization** [9][10]. Within the locking range (typically fractions of a Hertz up to a few Hertz—corresponding to a few cents up to tens of cents depending on register and spacing), the frequency difference $\Delta \nu$ collapses to zero [9][10].
* **Transient-to-steady convergence:** In real organ speech, slight detuning produces lively beating during the initial attack transient, which then **softens or stabilizes over the first few hundred milliseconds to a second** as acoustic coupling draws nearby pipes into phase coherence [11]. This is why static detuning in naive digital organs sounds rough or "honky-tonk," whereas real organs sound vibrant yet settled [11].
* **Antiphase destructive interference:** At very close spacing and near-zero detuning, two unison pipes can lock in **antiphase**, severely reducing radiated acoustic power—historically misdescribed as "oscillation death" by Rayleigh and Bouasse, but shown by Abel et al. to be stable antiphase synchronization [9]. Organ builders intentionally stagger unison pipe placement across opposite sides of the windchest (or alternate *C* and *C♯* sides) to avoid destructive phase-locking while retaining gentle choral coupling.

---

## 5. Environmental Physics: Temperature, Humidity, and Division Drift

### 5.1 Flue Pipes: Speed of Sound vs. Metal Expansion

The fundamental frequency of an open flue pipe of effective acoustic length $L_{\text{eff}}$ is $f = \frac{c}{2 L_{\text{eff}}}$ (or $\frac{c}{4 L_{\text{eff}}}$ for a stopped pipe), where $c$ is the speed of sound in air [5]. Because air behaves nearly as an ideal gas, $c = \sqrt{\gamma R T / M} \propto \sqrt{T}$ (where $T$ is absolute temperature in Kelvin; linearly $c \approx 331.4 + 0.606\,\theta\text{ m/s}$ near room temperature) [5]. Differentiating logarithmically at $20^\circ\text{C}$ ($T_0 = 293.15\text{ K}$):
$$\frac{\Delta f_{\text{air}}}{f} \approx \frac{1}{2}\frac{\Delta T}{T_0} = \frac{1}{586.3}\text{ K}^{-1} \approx +0.1706\%/^\circ\text{C}$$
Converting to cents ($\Delta c = \frac{1200}{\ln 2}\frac{\Delta f}{f} \approx 1731.23\,\frac{\Delta f}{f}$):
$$\left(\frac{dc}{dT}\right)_{\text{air column}} = \mathbf{+2.953\text{ cents}/^\circ\text{C}} \quad (+1.640\text{ cents}/^\circ\text{F})$$

Thermal expansion of the pipe metal itself opposes this slightly. Organ pipe metal (tin–lead alloys: tin $\alpha \approx 2.2 \times 10^{-5}\text{ K}^{-1}$, lead $\alpha \approx 2.9 \times 10^{-5}\text{ K}^{-1}$, spotted metal $\alpha \approx 2.5 \times 10^{-5}\text{ K}^{-1}$) lengthens $L$ with heat, shifting pitch by $-1731.23 \times 2.5\times 10^{-5} = \mathbf{-0.043\text{ cents}/^\circ\text{C}}$—barely $1.5\%$ of the air-column effect [5][6]. The net thermal drift of a flue pipe is therefore:
$$\left(\frac{dc}{dT}\right)_{\text{flue}} \approx \mathbf{+2.91\text{ cents}/^\circ\text{C}} \quad (\text{commonly quoted as }\approx +3\text{ cents}/^\circ\text{C}\text{ or }\approx +1.6\text{–}2\text{ cents}/^\circ\text{F}) \text{ [6][7]}$$

A $5^\circ\text{C}$ warming of a church sanctuary between morning rehearsal and a crowded Sunday service sharpens the entire flue chorus by **$\sim +14.6\text{ cents}$** (nearly a sixth of a semitone), and a $10^\circ\text{C}$ seasonal swing shifts it by **$\sim +29.1\text{ cents}$**!

### 5.2 Reed Pipes: Brass Tongue Elasticity vs. Resonator Coupling

Organ reed pipes are dual oscillators: a mechanically vibrating brass tongue coupled to an acoustic air-column resonator [5][8]. The natural frequency of a clamped cantilever brass tongue of thickness $t$, vibrating length $L$, density $\rho$, and Young's modulus $E$ scales as [5][8]:
$$f_{\text{tongue}} \propto \frac{t}{L^2}\sqrt{\frac{E}{\rho}}$$
Unlike air, brass becomes slightly *less* stiff as temperature increases: the relative temperature coefficient of Young's modulus for brass and copper alloys is $\frac{1}{E}\frac{dE}{dT} \approx -3.5 \times 10^{-4}\text{ to }-4.8 \times 10^{-4}\text{ K}^{-1}$ [8]. Accounting for isotropic thermal expansion ($\alpha_{\text{brass}} \approx 1.9 \times 10^{-5}\text{ K}^{-1}$, contributing $+0.5\alpha$), the uncoupled frequency drift of a free brass reed tongue is:
$$\left(\frac{dc}{dT}\right)_{\text{free brass tongue}} = 1731.23 \times \left(\frac{1}{2}\frac{1}{E}\frac{dE}{dT} + \frac{1}{2}\alpha_{\text{brass}}\right) \approx \mathbf{-0.29\text{ to }-0.40\text{ cents}/^\circ\text{C}}$$

In a real reed pipe, the brass tongue couples to its resonator air column (which wants to sharpen at $+2.95\text{ cents}/^\circ\text{C}$). The resulting net drift depends strongly on **resonator length and coupling strength** [5][7][8]:
* **Fractional-length / short-resonator reeds** (*Regal*, *Vox Humana*, *Rankett*): weak acoustic feedback from the tiny resonator; pitch stays nearly fixed or drifts slightly **flat** ($\approx -0.3\text{ to }+0.3\text{ cents}/^\circ\text{C}$).
* **Full-length reeds** (*Trumpet*, *Trompette*, *Oboe*, *Posaune*, *Clarion*): moderate resonator pulling; pitch rises gently ($\approx +0.5\text{ to }+1.3\text{ cents}/^\circ\text{C}$), still lagging flues by roughly **$1.6\text{ to }2.4\text{ cents}/^\circ\text{C}$**.

Consequently, when a hall warms by just **$3^\circ\text{C}$**, the flues rise by $+8.7\text{ cents}$ while a *Vox Humana* stays flat ($-0.5\text{ c}$) and a *Trumpet* rises only $+2.5\text{ c}$—opening a **$6\text{–}9\text{ cent}$ rift** between flues and reeds [6][7]. Organists universally exclaim that *"the reeds went flat,"* even though the flues actually moved sharp while the reeds stayed behind [6][7]!

### 5.3 Humidity Effects

Water vapor ($\text{H}_2\text{O}$, molar mass $18.015\text{ g/mol}$) is lighter than dry air ($28.97\text{ g/mol}$), so humid air is slightly less dense and transmits sound faster. At $20^\circ\text{C}$ (saturation vapor pressure $2338\text{ Pa}$, mole fraction $x_{\text{sat}} = 0.0231$, slight reduction in adiabatic index $\gamma$ from $1.400$ to $1.398$), moving from $0\%$ to $100\%$ relative humidity increases the speed of sound by $+0.38\%$, or **$+6.59\text{ cents}$** ($\approx \mathbf{+0.66\text{ cents per }10\%\text{ RH}}$). At typical indoor swings ($30\% \to 60\%$ RH), the acoustic air-composition shift is only $\sim +2\text{ cents}$—far smaller than temperature—but prolonged dry winter heating shrinks wooden windchests, pipe stoppers, and racks, inducing mechanical tuning slips and wind leaks [6][7].

### 5.4 Thermal Stratification and Inter-Division Drift

Large pipe organs occupy three-dimensional architectural volumes, creating **division-to-division tuning drift** even when the thermostat at pew level reads steady [6][7]:
* **Vertical stratification:** Warm air pools near vaults and ceilings; a vertical gradient of $2\text{–}5^\circ\text{C}$ between a low *Positiv/Choir* division and a high *Oberwerk* or upper *Swell* chamber produces **$6\text{–}15\text{ cents}$** of inter-division offset!
* **Swell-box trapping:** An enclosed Swell or Solo box with closed shades acts as an insulated chamber, lagging behind sudden HVAC heating or cooling cycles by hours. Opening the louvers mixes room air into the box, causing the Swell flues to drift audibly over several minutes of playing [7].
* **Blower air-intake mismatch:** If the blower draws cool basement air while the sanctuary is heated (or vice versa), pipes sound flat on initial wind induction as cooler wind fills the resonators, sharpening gradually as ambient air dominates.

---

## 6. Real-Time Retuning in Virtual Pipe Organs

### 6.1 GrandOrgue Deep-Dive (Direct Source Code Analysis)

Direct inspection of the GrandOrgue C++ codebase (`https://github.com/GrandOrgue/grandorgue`, commit `2bdd789c`) reveals a mature, thoughtfully engineered ODF tuning hierarchy paired with several subtle DSP and modeling limitations [12]:

1. **Temperament Inventory & User Format:** `GOTemperamentList.cpp` hardcodes **106 built-in temperaments** (`Original temperament`, `Equal temperament`, 1/4-, 1/5-, 1/6-, and variable-comma meantones, Pythagorean, Just, Well-tempered systems including Werckmeister III–VI, Kirnberger III, Neidhardt I–III, Lehman–Bach, Kellner, and "Valotti") [12]. Custom temperaments (`GOTemperamentUser.cpp`) store exactly 12 floating-point cent offsets (`Offset0`–`Offset11`, clamped to $\pm 1200\text{ c}$). GrandOrgue has **no native Scala `.scl` or `.kbm` importer**, limiting it strictly to 12-note octave-repeating scales [12].
2. **Hierarchical Pipe-Config Tuning Tree:** `GOPipeConfigNode.h` implements an additive configuration tree spanning Organ $\to$ Windchest $\to$ Rank $\to$ Pipe (`GetEffectiveSum`), maintaining two parallel tuning paths [12]:
   * **Original-based path:** `PitchTuning` (ODF) + `ManualTuning` (GUI), used when `Original temperament` is selected.
   * **Temperament-based path:** `PitchCorrection` (ODF) + `AutoTuningCorrection` (GUI), used when *any* other temperament is selected.
3. **Exact Retuning Formula (`GOSoundingPipe.cpp`, lines 375–390, 532–561):**
   When a non-original temperament is active, GrandOrgue pulls each pipe back to theoretical 12-TET using pitch metadata embedded in the WAV `smpl` chunk (`dwMIDIUnityNote` and `dwMIDIPitchFraction`, parsed in `GOWave.cpp` as `dwMIDIPitchFraction / UINT_MAX * 100.0`, or ODF overrides `Pipe999MIDIKeyNumber` / `Pipe999MIDIPitchFraction`) and then applies the target temperament offset [12]:
   $$\Delta c_{\text{auto}} = 1200\log_2\!\left(\frac{\text{HarmonicNumber}}{8}\right) + 100\cdot(k_{\text{pipe}} - k_{\text{sample}}) - f_{\text{sample}} + \text{PitchCorrection}_{\text{eff}} + \text{AutoTuningCorrection}_{\text{eff}} + T_{\text{target}}(k_{\text{pipe}} \bmod 12)$$
   The `HarmonicNumber` term ($= 64 / \text{foot-length}$, e.g., `8` for $8'$, `16` for $4'$, `24` for $2\frac{2}{3}'$ Nazard, `40` for $1\frac{3}{5}'$ Tierce) is an acoustically sound design: it automatically computes exact just harmonic intervals ($1200\log_2(24/8) = +1901.955\text{ c}$ for Nazard; $1200\log_2(40/8) = +2786.314\text{ c}$ for Tierce) anchored to the **key's** temperament offset $T_{\text{target}}(k_{\text{pipe}} \bmod 12)$, keeping mutations pure to the unison in every temperament [12]! Pipes marked `AcceptsRetuning=N` (percussion, Zimbelstern, noise effects) skip temperament retuning.
4. **Four Technical Flaws Exposed in GrandOrgue's Codebase:**
   * **Coarse Fixed-Point Pitch Quantization (`GOSoundResample.h` & `.cpp`):** GrandOrgue computes `m_Tuning = pow(pow(2, 1.0/1200.0), cent)` (`GOSoundProvider.cpp:168`), then converts the resampling factor into a fixed-point integer increment using `UPSAMPLE_BITS = 13` (`UPSAMPLE_FACTOR = 8192`): `m_FractionIncrement = roundf(factor * 8192)` [12]. At 1:1 sample rate ($44.1 \to 44.1\text{ kHz}$ or $48 \to 48\text{ kHz}$), 1 LSB equals $1200\log_2(8193/8192) = \mathbf{0.211\text{ cents}}$! Worse, playing $44.1\text{ kHz}$ samples on a $96\text{ kHz}$ audio interface drops `m_FractionIncrement` to $\sim 3763$, enlarging the pitch quantization step to **$0.460\text{ cents}$** (and $0.423\text{ cents}$ for $48 \to 96\text{ kHz}$)! Subtle temperament distinctions (such as schisma-level $1.95\text{ c}$ offsets or slow celeste beat rates) are visibly stepped.
   * **Short 8-Tap Polyphase Filter (`GOSoundResample.h:36`):** GrandOrgue offers only 2-point linear interpolation (`LINEAR_POINTS = 2`) or an 8-tap Lanczos-windowed Nyquist sinc filter (`POLYPHASE_POINTS = 8`) [12]. An 8-tap windowed sinc has a wide transition band and modest stopband rejection (typically $-45$ to $-55\text{ dB}$), allowing high-frequency aliasing foldback on bright mixtures and shrill upper reeds when pitched upward or across sample-rate conversions.
   * **Unrealistic Per-Keystroke Randomizer (`GOSoundOrganEngine.cpp:256-263`):** `GetRandomFactor()` draws a uniform random value in $\pm 1\text{ cent}$ on every `CreateTaskSample()` call when `RandomizeSpeaking` is enabled [12]. Real organ pipes do not randomly jump $\pm 1\text{ cent}$ on every keystroke; they possess *persistent* per-pipe mistuning ($\pm 2\text{–}5\text{ c}$) plus wind-pressure-correlated pitch sag. Furthermore, if `m_ReleaseAlignmentEnabled` is false (or unsupported), `StopSample` initializes the release stream with `this_pipe->GetTuning()` *without* the attack's random factor (`GOSoundOrganEngine.cpp:649`), risking a subtle pitch jump at key release [12].
   * **Loss of Original Mistuning on Retune:** Because `GetAutoTuningPitchOffset()` subtracts the *entire* recorded `dwMIDIPitchFraction` of every pipe, switching from `Original temperament` to any other temperament completely erases the instrument's authentic per-pipe imperfections (detailed in Section 6.3).

### 6.2 Hauptwerk Architecture and User Experience

Hauptwerk (Milan Digital Audio) provides a more extensive tuning feature set—documented across its feature overview and Sonus Paradisi's technical guides—while sharing several fundamental sample-engine constraints [11][13][14]:
* **Original Organ Tuning vs. Temperament Retuning:** Hauptwerk supports `OriginalOrganTemperament` (preserving the instrument's exact recorded pitches and natural $\pm 3\text{ c}$ imperfections) alongside dozens of built-in historical temperaments and **Scala `.scl` file import** (`File | Install organ, sample set, temperament or impulse response...`) [13][14][29].
* **Dynamic Pitch Modulation & Random Detuning:** Hauptwerk combines load-time **random pipe detuning** (generating persistent per-pipe offsets within configurable bounds), **real-time wind-model pitch sag**, **tremulant pitch/amplitude modulation**, and—on advanced Sonus Paradisi sets—custom **Pipe Coupling / Detuning** sliders and optional **"Fine Tuned Mixtures"** alternates [11][13][14].
* **Per-Pipe Voicing & Usability Friction:** Hauptwerk's Advanced Pipe Voicing screen exposes individual pipe pitch offsets in cents alongside global master pitch controls [14]. However, Sonus Paradisi explicitly warns users *against* manually dragging individual pipes in Voicing to "fix" tuning, because random detuning, wind-model pitch excursions, temperament switches, and preset reloads interact opaquely with manual voicing overrides [13].
* **Resampling Engine Evolution:** Because Hauptwerk continuously resamples every active voice (for temperament, master pitch, wind sag, random detune, and tremulant), older versions (Hauptwerk v4) exhibited audible aliasing and out-of-tune spurious high partials on mixtures and aliquots under heavy repitching [13]. Hauptwerk v6/v7+ introduced selectable **"Higher definition" real-time pitch-shifting interpolation** and $96\text{ kHz}$ support specifically to suppress resampling distortion on bright upper ranks [14].

### 6.3 The "Original-Tuning-Preserving" Problem

Both GrandOrgue and Hauptwerk suffer from a classic conceptual conflation when retuning a sampled organ. Consider a historic pipe organ originally tuned in Werckmeister III (or irregular historical meantone) and sampled in situ. The true recorded pitch $P_{\text{rec}}(r, k)$ of rank $r$, key $k$ is actually a **sum of five distinct physical components**:
$$P_{\text{rec}}(r, k) = P_{\text{ref}} + H(r) + T_{\text{orig}}(k \bmod 12) + \delta_{\text{div}}(d) + \delta_{\text{nat}}(r, k)$$
where:
* $P_{\text{ref}}$ is the organ's nominal reference pitch (e.g., $A_4 = 465\text{ Hz}$);
* $H(r)$ is the rank's exact harmonic offset (e.g., $0\text{ c}$ for $8'$, $+1901.955\text{ c}$ for a pure $2\frac{2}{3}'$ Nazard, or progressive beat offset for a celeste);
* $T_{\text{orig}}(k \bmod 12)$ is the **systematic temperament** the organ was tuned to during sampling;
* $\delta_{\text{div}}(d)$ is any systematic thermal/division offset recorded during the session;
* $\delta_{\text{nat}}(r, k)$ is the **organic, stochastic per-pipe mistuning** ($\pm 2\text{–}5\text{ c}$) that gives the real instrument its unmistakable choral life.

When a VPO switches from "Original temperament" to a target temperament $T_{\text{target}}$ by reading each WAV file's exact measured pitch $P_{\text{rec}}(r, k)$ and shifting by:
$$\Delta_{\text{naive}}(r, k) = \big(P_{\text{target\_ref}} + H(r) + T_{\text{target}}(k \bmod 12)\big) - P_{\text{rec}}(r, k)$$
it **cancels out $\delta_{\text{nat}}(r, k)$ and $\delta_{\text{div}}(d)$ along with $T_{\text{orig}}$**! Every unison rank collapses onto identical mathematical frequencies, destroying the organ's recorded chorus effect and forcing the user to turn on *synthetic* random detuning just to restore life.

The mathematically clean solution—**Original-Imperfection-Preserving (Delta) Retuning**—requires knowing (or estimating from the rank's median per-pitch-class deviations) the organ's recorded baseline temperament $T_{\text{orig}}$:
$$\delta_{\text{nat}}(r, k) = P_{\text{rec}}(r, k) - \big(P_{\text{ref}} + H(r) + T_{\text{orig}}(k \bmod 12)\big)$$
Then retuning to any target temperament $T_{\text{target}}$ applies:
$$\Delta_{\text{schwellwerk}}(r, k) = (P_{\text{target\_ref}} - P_{\text{ref}}) + \big(T_{\text{target}}(k \bmod 12) - T_{\text{orig}}(k \bmod 12)\big) - (1 - \alpha)\,\delta_{\text{nat}}(r, k)$$
where $\alpha \in [0, 1]$ is a continuous **"Original Imperfection" blend parameter** (default $\alpha = 1.0$):
* At $\alpha = 1.0$, switching from Werckmeister III to Vallotti or Equal Temperament shifts each pitch class cleanly by $T_{\text{target}} - T_{\text{orig}}$ while **100% preserving every individual pipe's authentic recorded micro-mistuning**!
* At $\alpha = 0.0$, the engine collapses to clinical mathematical perfection (equivalent to GrandOrgue's current behavior), useful for users who explicitly want a freshly tuned studio aesthetic.
* Even for legacy Hauptwerk/GrandOrgue sample sets that do *not* declare $T_{\text{orig}}$ in metadata, $T_{\text{orig}}(p)$ for each pitch class $p \in \{0,\dots,11\}$ can be automatically inferred at load time as the **robust median** (or trimmed mean) of $P_{\text{rec}}(r, k) - H(r) - 100 k$ across the organ's Principal/foundation flue ranks!

### 6.4 DSP Quality of Pitch Shifting by Resampling: Formants, Algorithms, and Acceptable Budgets

Real-time pitch shifting in VPOs almost universally uses **time-domain bandlimited resampling** (varying sample playback rate by factor $R = 2^{\Delta c / 1200}$) [30]. Understanding both its DSP accuracy and its acoustic validity is critical.

#### A. Why Resampling Beats Phase Vocoders / PSOLA for Small Shifts
Formant-preserving algorithms (phase vocoders with spectral-envelope warping, TD-PSOLA, or sinusoidal+residual decomposition) decouple fundamental frequency from spectral envelope, which is ideal for solo singing voices. On a pipe organ, however, phase vocoders and PSOLA suffer from severe drawbacks at small tuning shifts ($\pm 5$ to $\pm 30\text{ cents}$):
1. **Transient smearing:** STFT windowing blurs the crisp $5\text{–}30\text{ ms}$ labial chiff and reed attack transient.
2. **Phase dispersion / metallic phasiness:** Modifying bin phases destroys the exact harmonic phase coherence of sustained pipes and causes audible artifacts when summing 50–300 simultaneous polyphonic voices.
3. **Loop-point disruption and CPU cost:** Sample-accurate sustain loops and aligned release crossfades become far harder to maintain, at 10–50× the CPU cost of polyphase FIR resampling.

Consequently, **high-order bandlimited resampling** remains the gold standard for small-to-moderate VPO retuning—provided the interpolation kernel is high quality and shift magnitudes stay within physical formant bounds.

#### B. Formant Shift & Acceptable Cent Budgets (Flues vs. Reeds vs. Mixtures)
Naive resampling scales every frequency component—fundamental $f_0$, harmonics, pipe-body formants, chiff noise bandwidth, and even the recorded room acoustics / early reflections baked into wet samples—by the same factor $R = 2^{\Delta c / 1200}$ [30]. How much shift is acceptable depends sharply on pipe family:

| Pipe Family | Acoustic Physics Under Resampling | Transparent Range | Acceptable Limit | Degradation Beyond Limit |
| :--- | :--- | :---: | :---: | :--- |
| **Flue Pipes** (Principals, Flutes, Strings) | Resonator length and cutoff scale naturally with pitch; moderate resampling mimics a slightly longer/shorter pipe or temperature shift [5]. | $\pm 15\text{–}20\text{ c}$ | $\pm 35\text{–}50\text{ c}$ | Beyond $\pm 100\text{ c}$, mouth-noise bandwidth, chiff duration, and wet-sample room modes shift noticeably ("chipmunk/giant" scaling). |
| **Reed Pipes** (Trumpet, Oboe, Crumhorn, Vox Humana) | Dual exciter–resonator system with prominent fixed vocal/nasal **formant peaks** determined by shallot + resonator geometry [5][8]. | $\pm 10\text{–}15\text{ c}$ | $\pm 20\text{–}30\text{ c}$ | Beyond $\pm 40\text{–}50\text{ c}$, resonator formant peaks shift off their physical character; *Vox Humana* and *Oboe* sound pinched or hollow. |
| **Multi-Rank Mixtures** (recorded together in 1 WAV) | Resampling scales all constituent pipes identically, preserving internal pure fifths/octaves. | $\pm 15\text{ c}$ | $\pm 30\text{ c}$ | High-frequency harmonics near Nyquist alias harshly unless a $>100\text{ dB}$ stopband resampler is used [13]; wet room tail stretches/compresses. |
| **Percussion / Chimes / Zimbelstern** | Inharmonic partials and metallic resonances. | $0\text{ c}$ (disable retuning) | $\pm 10\text{ c}$ | Unnatural metallic pitch/decay shift; must honor `AcceptsRetuning = false` [12]. |

#### C. Resampling Kernel Requirements
To be truly transparent at up to $96\text{ kHz}$ with bright mixtures (significant energy up to $16\text{–}20\text{ kHz}$) and simultaneous polyphony exceeding 500 voices:
* **Phase accumulator precision:** Must be **64-bit IEEE double** (or 32.32 fixed-point), giving sub-$10^{-7}\text{ cent}$ pitch resolution—completely eliminating GrandOrgue's $0.21\text{–}0.46\text{ cent}$ quantization [12].
* **Interpolation kernel:** Replace 2-tap linear and 8-tap Lanczos filters with a **Kaiser- or Blackman-Harris-windowed polyphase sinc resampler** (e.g., 16-tap "Performance" tier with $>90\text{ dB}$ stopband rejection; 32-to-64-tap "Reference/Studio" tier with $>120\text{ dB}$ stopband rejection, vectorized with AVX2/NEON SIMD FMA instructions) [30].
* **Upward pitch-shift anti-aliasing:** When resampling upward ($R > 1$, raising pitch), the sinc low-pass cutoff must be scaled by $1/R$ (e.g., via a small bank of precomputed cutoff-scaled polyphase tables for $R \le 1.0$, $1.0 < R \le 1.06$, $1.06 < R \le 1.15$) so upper harmonics never fold back across Nyquist!
* **Wet-sample reverb consideration:** Shifting a wet (church-reverb-baked) sample by $-200\text{ cents}$ lengthens its reverb tail by $+12.2\%$ and shifts early-reflection room modes downward by a whole tone. Using **dry samples + real-time convolution reverb** completely decouples pipe retuning from room acoustics—another major architectural advantage when retuning dry sample sets.

---

## 7. Implications for Schwellwerk

To achieve a genuine 10x improvement in sound quality, performance, and usability over Hauptwerk and GrandOrgue, Schwellwerk's tuning and pitch subsystem should be designed around six core architectural pillars:

### 7.1 Zero-Quantization, Anti-Aliased SIMD Polyphase Resampler
* Use a **double-precision (or 32.32 fixed-point) phase accumulator** per voice so every temperament offset, beat rate, thermal drift, and wind-sag excursion renders with zero pitch stepping at any sample rate ($44.1\text{–}192\text{ kHz}$).
* Implement a **SIMD-accelerated (AVX2/AVX-512/NEON) Kaiser-windowed polyphase sinc resampler** with selectable quality profiles (e.g., 16-tap Fast / 32-tap High / 64-tap Mastering, $>120\text{ dB}$ SNR) and dynamic cutoff scaling for upward pitch shifts ($R > 1$) so high mixtures and reeds never alias.
* **Exact attack-to-release phase-increment handoff:** Release streams must inherit the exact final effective pitch ratio of their parent attack stream (including temperament, thermal drift, natural imperfection, and instantaneous wind sag at the moment of key release), eliminating audible release pitch glitches.

### 7.2 Three-Layer Decomposed Pitch Model (Solving Original-Tuning Preservation)
Store and compute every pipe's target cent offset as an explicit, inspectable sum of independent layers:
$$\Delta c_{\text{total}}(r, k, t) = \underbrace{\Delta c_{\text{master}}}_{\text{Global } A_4 \text{ pitch}} + \underbrace{\Delta c_{\text{temp}}(r, k)}_{\text{Target} - \text{Original}} - \underbrace{(1 - \alpha)\,\delta_{\text{nat}}(r, k)}_{\text{Imperfection blend}} + \underbrace{\delta_{\text{env}}(r, d, t)}_{\text{Thermal/Humidity}} + \underbrace{\delta_{\text{dyn}}(r, k, t)}_{\text{Wind + Coupling}} + \underbrace{\delta_{\text{user}}(r, k)}_{\text{Voicing override}}$$
* **Automatic $T_{\text{orig}}$ inference** for third-party/legacy sample sets: at load time, compute the robust median pitch deviation per pitch class across Principal/foundation ranks to separate the recorded organ's original temperament $T_{\text{orig}}$ from its per-pipe natural imperfection $\delta_{\text{nat}}(r, k)$.
* Expose a clean **"Authentic Imperfection" slider ($0\text{–}100\%$)** rather than forcing an all-or-nothing choice between "Original Organ Tuning" and sterile mathematical grids.
* For **synthetic naturalness** on hyper-clean or physical-modeled ranks, generate *persistent* per-pipe Gaussian mistuning ($\sigma \approx 1.5\text{–}2.5\text{ c}$, seeded deterministically per organ/preset) rather than GrandOrgue's per-keystroke uniform randomizer.

### 7.3 Hybrid Semitone-Borrowing Pitch Standard Converter
When the user shifts global pitch standard by more than $\pm 50\text{ cents}$ (e.g., playing a $465\text{ Hz}$ Schnitger organ at $A=415\text{ Hz}$, $-197\text{ c}$, or $A=440\text{ Hz}$, $-96\text{ c}$):
* Offer a **"Formant-Safe Pitch Conversion" mode** (on by default for shifts $>50\text{ c}$, especially for reed ranks): shift MIDI-to-pipe lookup by $n = \text{round}(\Delta c / 100)$ integer semitones (borrowing the adjacent recorded pipe!) and resample only by the residual $\Delta c_{\text{rem}} = \Delta c - 100 n \in [-50, +50]\text{ cents}$.
* At compass extremes (top/bottom $n$ keys where no neighbor pipe exists), gracefully fall back to resampling with an optional gentle spectral-tilt compensation filter.
* Keep **pure resampling** available as an explicit option when a user wants to preserve exact historic pipe scaling at a nearby pitch (e.g., $440 \leftrightarrow 435\text{ Hz}$, only $20\text{ c}$).

### 7.4 Living Acoustic Environment: Thermal, Humidity, and Division Drift Engine
Turn the physics of Section 5 into an optional, musically inspiring **"Living Organ" simulation** (disabled by default for sterile studio work, toggleable with a single preset):
* **Room Temperature ($\Delta T$ in $^\circ\text{C}$):** Drives flue ranks at $+2.91\text{ c}/^\circ\text{C}$, full-length reeds at $+0.8\text{ c}/^\circ\text{C}$ (configurable per rank family), and short-resonator reeds (*Regal*, *Vox Humana*) at $-0.2\text{ c}/^\circ\text{C}$, reproducing the iconic real-world flue-vs-reed drift.
* **Division Stratification & Swell Box Thermal Lag:** Assign each division an elevation offset ($\Delta T_{\text{div}}$) and Swell enclosures a slow thermal time constant that equilibrates gradually when louvers are opened.
* **"Touch Up Reeds" / "Tune Organ" action:** A single button instantaneously trims reed ranks back to the current flue pitch (just as an organist or organ technician touches up the reeds before a concert!).
* **Coupled-Pipe Phase-Locking (optional DSP module):** For unison ranks on the same windchest within a configurable locking window ($\sim 2\text{–}6\text{ c}$), gently pull instantaneous voice frequencies toward their weighted mean over a $150\text{–}400\text{ ms}$ time constant—reproducing the real transient-beating-to-settled-shimmer evolution observed by Abel et al. [9][11] without needing expensive full physical modeling.

### 7.5 First-Class Historical, Microtonal, and Mutation Support
* **Native Scala `.scl` + `.kbm` support** [29][31], **MIDI Tuning Standard (MTS)** [32], and **ODDSound MTS-ESP** [33] client/master integration—supporting non-12-EDO scales, split-sharp historic meantone keyboards ($D\sharp/E\flat$, $G\sharp/A\flat$ via separate keys or MIDI foot-switch/pedal toggling), and seamless integration with DAWs and microtonal controllers.
* **Explicit Rank Harmonic Roles:** Every rank carries metadata (`Unison/Octave`, `Pure Mutation` with rational ratio `3/2`, `5/4`, `7/4`, `Compound Mixture`, `Progressive Celeste`, or `Non-Tuned Percussion`), with an optional toggle to compare **Pure vs. Tempered Mutations** in real time.
* **Built-in Progressive Celeste Voicing:** Allow organists or sample-set creators to derive or fine-tune undulating ranks using a **beat-rate curve in Hz** (e.g., $1.0\text{ Hz}$ at $C_3$ rising smoothly to $3.0\text{ Hz}$ at $C_6$) rather than raw cents.

### 7.6 Usability: Interactive Temperament & Tuning Workbench
Replace GrandOrgue's nested text menus and Hauptwerk's cryptic voicing dialogs with an intuitive, musician-friendly interface:
* **Repertoire-aware temperament browser:** Filter and preview built-in historical temperaments by era, region, and composer (*North German Baroque*, *French Classical*, *Bach*, *English Classical*, *Romantic*) with clear badges showing wolf intervals, purest keys, and maximum third width.
* **Live Tonnetz / Circle-of-Fifths & Beat-Rate Visualizer:** Display each fifth's comma fraction and each major triad's exact beat rate (in Hz at $C_4$) as the user auditions chords in real time—making historical temperament selection immediately intelligible even to organists without acoustics training (inspired by Sonus Paradisi's standalone Temperament Generator [34], built natively into the organ console).
* **Unified Non-Destructive Voicing Stack:** Clearly separate *Sample Set Base*, *Temperament*, *Imperfection*, *Environment*, and *User Voicing* offsets in the per-pipe inspector, showing the exact cent contribution of each layer so manual per-pipe tweaks never mysteriously fight or get overwritten by random detuning or reloads.

---

## 8. Open Questions

1. **Automated Estimation of $T_{\text{orig}}$ on Irregular Historic Sample Sets:** When importing legacy Hauptwerk or GrandOrgue sample sets that lack explicit `OriginalTemperament` metadata, how reliably does a per-pitch-class median across Principal ranks recover $T_{\text{orig}}$ vs. $\delta_{\text{nat}}$ when an organ was recorded slightly out of tune or with different temperaments across divisions? Testing against a benchmark of 10–15 real European sample sets is needed.
2. **Baked Multi-Rank Mixture Samples Under Temperament Changes:** Many sample sets record a 4-rank *Mixtur* as a single combined WAV per key rather than separate ranks. When retuning a *Mixtur* recorded in 1/4-comma meantone into Equal Temperament, its internal pure fifths/octaves shift cleanly as a block, *except* if a Tierce-mixture (*Sesquialtera*, *Carillon*) or rank-specific mistuning is baked in. Can lightweight harmonic partial separation or rank-decomposed sampling standards solve this cleanly?
3. **Formant-Preserving Hybrid Pitch Shifting for Large Reed Shifts Without Neighbor Borrowing:** If a user shifts a *Vox Humana* or *Oboe* by $+75\text{ cents}$ on a rank with missing/defective neighbor pipes (or wants continuous glissando-like pitch calibration without semitone-crossing timbre jumps across the $\pm 50\text{ c}$ boundary), is a minimum-phase cepstral/LPC spectral-envelope correction filter applied post-resampling perceptually transparent enough—and cheap enough in CPU—compared to neighbor-pipe borrowing?
4. **Hysteresis at the $\pm 50\text{ cent}$ Neighbor-Pipe Borrowing Boundary:** If a user sweeps master pitch smoothly past $+50\text{ cents}$, switching from pipe $k$ to pipe $k+1$ changes pipe timbre abruptly. Should neighbor-pipe borrowing only be engaged for discrete pitch-standard presets (e.g., $415 / 435 / 440 / 465\text{ Hz}$), or crossfaded smoothly?
5. **Real-Time Computational Budget for Acoustic Pipe Coupling:** Simulating true pairwise Arnold-tongue synchronization across $N$ simultaneous pipes scales as $O(N^2)$ naively, but grouping by windchest + pitch-class neighborhood ($|f_i - f_j| < \Delta f_{\text{lock}}$) reduces it to near-$O(N)$. What exact locking bandwidth (in cents) and convergence time constant (ms) maximize perceived realism in blind A/B listening tests without accidentally locking intentional *Voix Céleste* ranks?
6. **Perceptual Validation of Thermal Drift Realism:** How many degrees of simulated flue-vs-reed drift (and Swell-box thermal lag) enhance musical immersion versus becoming an annoyance during long practice sessions? User-testing sensible default ranges (e.g., $\pm 1.5^\circ\text{C}$ subtle "warm church" drift vs. dramatic $\pm 5^\circ\text{C}$ demonstration mode) will be essential.

---

## Sources

1. Bradley Lehman, *"Bach's extraordinary temperament: our Rosetta Stone — 1,"* *Early Music*, Vol. 33, Issue 1 (Feb 2005), pp. 3–23 — https://doi.org/10.1093/earlyj/33.1.3
2. Bruce Haynes, *A History of Performing Pitch: The Story of "A"* (Scarecrow Press, 2002); summarized in Wikipedia, *"Concert pitch"* — https://en.wikipedia.org/wiki/Concert_pitch
3. Colin Pykett, *"Temperament and Timbre — interactions between temperament and registration on the organ"* — https://www.colinpykett.org.uk/temperament-and-timbre.htm
4. Wikipedia, *"A440 (pitch standard)"* (ISO 16 & historical standards) — https://en.wikipedia.org/wiki/A440_(pitch_standard)
5. Neville H. Fletcher & Thomas D. Rossing, *The Physics of Musical Instruments* (Springer-Verlag, 1991/1998) — https://doi.org/10.1007/978-1-4612-2980-3
6. Muller Pipe Organ Company, *"Temperature and Tuning"* — https://www.mullerpipeorgan.com/temperature-and-tuning/ (and *"A Matter of Degree"* — https://www.mullerpipeorgan.com/a-matter-of-degree/)
7. Craftsman Pipe Organs, *"Temperature Drift in Organ Reeds, Flues and Percussion"* — https://www.craftsmanpipeorgans.com/temperature-drift-in-organ-reeds-flues-and-percussion/
8. Judit Angster, Péter Rucz, and András Miklós, *"Acoustics of Organ Pipes and Future Trends in the Research,"* *Acoustics Today*, Vol. 13, Issue 1 (Spring 2017), pp. 10–18 — https://acousticstoday.org/acoustics-organ-pipes-judit-angster/
9. Markus Abel, Steffen Bergweiler, and R. Gerhard-Multhaupt, *"Synchronization of organ pipes: experimental observations and modeling,"* *Journal of the Acoustical Society of America* (JASA), Vol. 119, Issue 4 (April 2006), pp. 2467–2475 — https://doi.org/10.1121/1.2170441 (arXiv preprint: https://arxiv.org/abs/physics/0506094)
10. Markus Abel, Karsten Ahnert, and Steffen Bergweiler, *"Synchronization of Sound Sources,"* *Physical Review Letters*, 103, 114301 (2009) — https://doi.org/10.1103/PhysRevLett.103.114301
11. Sonus Paradisi, *"Pipe Coupling Phenomenon"* — https://www.sonusparadisi.cz/en/blog/pipe-coupling-phenomenon/
12. GrandOrgue Source Code (commit `2bdd789c`, inspected locally at `~/dev/external/grandorgue`): `src/core/temperaments/GOTemperamentList.cpp`, `GOTemperamentUser.cpp`, `src/grandorgue/model/GOSoundingPipe.cpp`, `src/grandorgue/model/pipe-config/GOPipeConfigNode.h`, `src/grandorgue/sound/GOSoundOrganEngine.cpp`, `src/grandorgue/sound/playing/GOSoundResample.h` & `.cpp`, `src/core/GOWave.cpp`, `help/grandorgue.xml` — https://github.com/GrandOrgue/grandorgue
13. Sonus Paradisi, *"How to Make a Hauptwerk Sample Set Sound Perfectly in Tune"* — https://www.sonusparadisi.cz/en/blog/how-to-make-a-hauptwerk-sample-set-sound-perfectly-in-tune/
14. Milan Digital Audio, *Hauptwerk Virtual Pipe Organ — Features & Documentation* — https://hauptwerk.com/features (portal: https://www.hauptwerk.com/)
15. Colin Pykett, *"Early keyboard temperaments — their development and cultural environment"* — https://www.colinpykett.org.uk/early-keyboard-temperaments.htm
16. Colin Pykett, *"A handy guide to choosing temperaments for the practical musician"* — https://www.colinpykett.org.uk/handy-guide-to-temperaments.htm
17. Colin Pykett, *"Padghams 'Well-Tempered Organ'"* — https://www.colinpykett.org.uk/padghams-well-tempered-organ.htm
18. Colin Pykett, *"Samuel Sebastian Wesley and keyboard temperaments in Victorian Britain"* — https://www.colinpykett.org.uk/sswesley-temperaments.htm
19. Colin Pykett, *"More on Handel's temperament"* — https://www.colinpykett.org.uk/handeltemp.htm
20. Colin Pykett, *"A Dorset Temperament"* — https://www.colinpykett.org.uk/a_dorset_temperament.htm
21. Bradley Lehman, *"Bach's extraordinary temperament: our Rosetta Stone — 2,"* *Early Music*, Vol. 33, Issue 2 (May 2005), pp. 211–232 — https://doi.org/10.1093/earlyj/33.2.211
22. Edward L. Stauff, *Encyclopedia of Organ Stops* — *"Nasard"* (https://www.organstops.org/n/Nasard.html) and *"Tierce"* (https://www.organstops.org/t/Tierce.html)
23. Wikipedia, *"Scientific pitch"* — https://en.wikipedia.org/wiki/Scientific_pitch
24. Craftsman Pipe Organs, *"Pipe Organ Pitch, Temperament, and Tuning"* — https://www.craftsmanpipeorgans.com/pipe-organ-pitch-temperament-and-tuning/
25. Colin Pykett, *"Keyboard Temperaments with Impure Octaves"* — https://www.colinpykett.org.uk/impureoctaves.htm
26. Edward L. Stauff, *Encyclopedia of Organ Stops* — *"Celeste"* — https://www.organstops.org/c/Celeste.html
27. Edward L. Stauff, *Encyclopedia of Organ Stops* — *"Voix Céleste"* — https://www.organstops.org/v/VoixCeleste.html
28. Edward L. Stauff, *Encyclopedia of Organ Stops* — *"Unda Maris"* — https://www.organstops.org/u/UndaMaris.html
29. Huygens-Fokker Foundation, *Scala Scale File Format Specification (`.scl`)* — https://www.huygens-fokker.org/scala/scl_format.html
30. Julius O. Smith III, *The Digital Audio Resampling Home Page* (CCRMA, Stanford University) — https://ccrma.stanford.edu/~jos/resample/ (Bandlimited Interpolation: https://ccrma.stanford.edu/~jos/resample/What_Is_Bandlimited_Interpolation_.html)
31. Huygens-Fokker Foundation, *Scala Keyboard Mapping Documentation (`.kbm`)* — https://www.huygens-fokker.org/scala/help.htm#mappings
32. The MIDI Association, *MIDI Tuning Standard / Microtuning* — https://midi.org/
33. ODDSound, *MTS-ESP Microtuning Framework* — https://github.com/ODDSound/MTS-ESP
34. Sonus Paradisi, *Temperament Generator Software & Blog* — https://www.sonusparadisi.cz/en/software/temperament-generator/ (overview: https://www.sonusparadisi.cz/en/blog/sonus-paradisi-temperament-generator-and-analyzer/)
