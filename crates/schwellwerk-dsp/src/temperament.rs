//! Historical organ temperaments and continuous reference pitch (`A4` Hz).
//!
//! Grounded in `research/12-tuning-temperaments.md`. Because Schwellwerk's
//! resampler uses an `f64` continuous phase accumulator, changing temperament
//! or `A4` reference pitch takes effect live with `< 0.0001 cent` accuracy
//! and zero sample reloading.

/// Supported historical and modern organ temperaments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Temperament {
    #[default]
    Original,
    Equal,
    WerckmeisterIII,
    KirnbergerIII,
    Vallotti,
    YoungII,
    MeantoneQuarter,
    SilbermannSixth,
    Pythagorean,
    Custom,
}

impl Temperament {
    pub const ALL: [Self; 10] = [
        Self::Original,
        Self::Equal,
        Self::WerckmeisterIII,
        Self::KirnbergerIII,
        Self::Vallotti,
        Self::YoungII,
        Self::MeantoneQuarter,
        Self::SilbermannSixth,
        Self::Pythagorean,
        Self::Custom,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Equal => "equal",
            Self::WerckmeisterIII => "werckmeister3",
            Self::KirnbergerIII => "kirnberger3",
            Self::Vallotti => "vallotti",
            Self::YoungII => "young2",
            Self::MeantoneQuarter => "meantone_quarter",
            Self::SilbermannSixth => "silbermann_sixth",
            Self::Pythagorean => "pythagorean",
            Self::Custom => "custom",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s {
            "equal" => Self::Equal,
            "werckmeister3" => Self::WerckmeisterIII,
            "kirnberger3" => Self::KirnbergerIII,
            "vallotti" => Self::Vallotti,
            "young2" => Self::YoungII,
            "meantone_quarter" => Self::MeantoneQuarter,
            "silbermann_sixth" => Self::SilbermannSixth,
            "pythagorean" => Self::Pythagorean,
            "custom" => Self::Custom,
            _ => Self::Original,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Original => "Original organ tuning",
            Self::Equal => "Equal (12-TET)",
            Self::WerckmeisterIII => "Werckmeister III (1691)",
            Self::KirnbergerIII => "Kirnberger III (1779)",
            Self::Vallotti => "Vallotti (1754)",
            Self::YoungII => "Young II (1799)",
            Self::MeantoneQuarter => "Quarter-Comma Meantone",
            Self::SilbermannSixth => "Silbermann 1/6-Comma",
            Self::Pythagorean => "Pythagorean",
            Self::Custom => "Custom temperament",
        }
    }

    /// Cent deviations from 12-TET for pitch classes `[C, C#, D, Eb, E, F, F#, G, G#, A, Bb, B]`
    /// anchored at `A = 0.0 cents` (standard organ tuning convention).
    pub fn offsets_from_et_cents(self) -> [f64; 12] {
        // Syntonic comma = 1200 * log2(81/80) = 21.5062895967 cents
        // Pythagorean comma = 1200 * log2(531441/524288) = 23.4600103846 cents
        match self {
            Self::Original | Self::Equal | Self::Custom => [0.0; 12],
            // Werckmeister III (1691): 4 fifths tempered by 1/4 Pythagorean comma (C-G, G-D, D-A, B-F#)
            Self::WerckmeisterIII => [
                5.865, -3.910, 1.955, 1.955, -1.955, 3.910, -1.955, 3.910, -1.955, 0.0, 1.955,
                0.0,
            ],
            // Kirnberger III (1779): 4 fifths C-G-D-A-E tempered by 1/4 syntonic comma (pure C-E third!)
            Self::KirnbergerIII => [
                10.265, 0.490, 3.422, 6.354, -3.422, 8.310, 0.490, 6.843, 2.445, 0.0, 6.354,
                -1.467,
            ],
            // Vallotti (1754): 6 diatonic fifths F-C-G-D-A-E-B tempered by 1/6 Pythagorean comma
            Self::Vallotti => [
                5.865, 0.0, 1.955, 3.910, -1.955, 7.820, -1.955, 3.910, 1.955, 0.0, 5.865, -3.910,
            ],
            // Young II (1799): 6 fifths C-G-D-A-E-B-F# tempered by 1/6 Pythagorean comma
            Self::YoungII => [
                5.865, -1.955, 1.955, 1.955, -1.955, 3.910, -3.910, 3.910, 0.0, 0.0, 1.955, -3.910,
            ],
            // 1/4-Comma Meantone (Aaron 1523): 11 fifths tempered by 1/4 syntonic comma (696.578c),
            // giving pure 5:4 major thirds (386.314c) and G#-Eb wolf fifth.
            Self::MeantoneQuarter => {
                // Anchored at A = 0.0c: fifth = 696.5784284662c -> -3.4215715338c per fifth
                let f = -3.421_571_533_8;
                [
                    -3.0 * f, // C = +10.265c
                    4.0 * f,  // C# = -13.686c
                    -1.0 * f, // D = +3.422c
                    -6.0 * f, // Eb = +20.529c
                    1.0 * f,  // E = -3.422c
                    -4.0 * f, // F = +13.686c
                    3.0 * f,  // F# = -10.265c
                    -2.0 * f, // G = +6.843c
                    5.0 * f,  // G# = -17.108c
                    0.0,      // A = 0.0c
                    -5.0 * f, // Bb = +17.108c
                    2.0 * f,  // B = -6.843c
                ]
            }
            // Silbermann 1/6-Comma Meantone: 11 fifths tempered by 1/6 syntonic comma (-1.629c from ET)
            Self::SilbermannSixth => {
                let f = -1.629_372_362_6;
                [
                    -3.0 * f,
                    4.0 * f,
                    -1.0 * f,
                    -6.0 * f,
                    1.0 * f,
                    -4.0 * f,
                    3.0 * f,
                    -2.0 * f,
                    5.0 * f,
                    0.0,
                    -5.0 * f,
                    2.0 * f,
                ]
            }
            // Pythagorean (pure 3:2 = 701.955c fifths from Eb to G#, anchored at A = 0.0c)
            Self::Pythagorean => {
                let f = 1.955_000_865_4;
                [
                    -3.0 * f,
                    4.0 * f,
                    -1.0 * f,
                    -6.0 * f,
                    1.0 * f,
                    -4.0 * f,
                    3.0 * f,
                    -2.0 * f,
                    5.0 * f,
                    0.0,
                    -5.0 * f,
                    2.0 * f,
                ]
            }
        }
    }

    /// Total cent shift to apply to a pipe at `midi_note` given desired `a4_hz`,
    /// organ recorded base pitch `base_a4_hz`, and optional `custom_offsets` (used when `self == Custom`).
    #[inline]
    pub fn retune_cents_with_custom(
        self,
        midi_note: u8,
        a4_hz: f64,
        base_a4_hz: f64,
        custom_offsets: &[f64; 12],
    ) -> f64 {
        let pitch_shift = if a4_hz > 100.0 && base_a4_hz > 100.0 {
            1200.0 * (a4_hz / base_a4_hz).log2()
        } else {
            0.0
        };
        if self == Self::Original {
            return pitch_shift;
        }
        let pc = (midi_note % 12) as usize;
        let offset = if self == Self::Custom {
            custom_offsets[pc]
        } else {
            self.offsets_from_et_cents()[pc]
        };
        offset + pitch_shift
    }

    /// Total cent shift to apply to a pipe at `midi_note` given desired `a4_hz`
    /// and the organ's recorded base pitch `base_a4_hz` (e.g. `440.0` or `436.0`).
    #[inline]
    pub fn retune_cents(self, midi_note: u8, a4_hz: f64, base_a4_hz: f64) -> f64 {
        self.retune_cents_with_custom(midi_note, a4_hz, base_a4_hz, &[0.0; 12])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_comma_meantone_produces_pure_major_thirds() {
        let m = Temperament::MeantoneQuarter.offsets_from_et_cents();
        // C (0) to E (4): 400 + (m[4] - m[0]) should equal exact 5:4 = 386.313714 cents!
        let c_e = 400.0 + (m[4] - m[0]);
        let pure_major_third = 1200.0 * (5.0_f64 / 4.0).log2();
        assert!(
            (c_e - pure_major_third).abs() < 1e-4,
            "expected pure 5:4 third {pure_major_third:.4}c, got {c_e:.4}c"
        );
    }

    #[test]
    fn kirnberger_iii_has_pure_c_major_third_and_zero_a_anchor() {
        let k = Temperament::KirnbergerIII.offsets_from_et_cents();
        assert_eq!(k[9], 0.0);
        let c_e = 400.0 + (k[4] - k[0]);
        let pure_third = 1200.0 * (5.0_f64 / 4.0).log2();
        assert!((c_e - pure_third).abs() < 0.01);
    }

    #[test]
    fn baroque_a415_shifts_approx_minus_one_semitone() {
        let shift = Temperament::Original.retune_cents(69, 415.3047, 440.0);
        assert!((shift - (-100.0)).abs() < 0.01);
    }
}
