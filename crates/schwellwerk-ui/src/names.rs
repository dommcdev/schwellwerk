//! Human-friendly device names for audio outputs and MIDI keyboards.
//!
//! Raw backend strings from `cpal` and `midir` (e.g. `pipewire`, `sysdefault:CARD=PCH`,
//! `Midi-Bridge:Keystation 61 MK3 (capture)`, `Yamaha P-125:Yamaha P-125 MIDI 1 24:0`)
//! are turned into concise, recognizable labels for primary surfaces. Raw identifiers
//! remain visible in Diagnostics.

/// Clean a MIDI port name by stripping driver prefixes, PipeWire bridge prefixes,
/// direction tags, ALSA `client:port` numbers (`24:0`), and duplicated `client:client port` prefixes.
pub fn midi_clean(name: &str) -> String {
    let mut s = name.trim();
    if let Some((system, rest)) = s.split_once(": ")
        && !system.contains(' ')
        && system.len() <= 12
    {
        s = rest;
    }
    s = s.strip_prefix("Midi-Bridge:").unwrap_or(s);
    for suffix in [" (capture)", " (playback)"] {
        s = s.strip_suffix(suffix).unwrap_or(s);
    }

    let mut out = s.trim().to_owned();
    if let Some((rest, addr)) = out.rsplit_once(' ') {
        let is_alsa_addr = addr.split_once(':').is_some_and(|(a, b)| {
            !a.is_empty()
                && !b.is_empty()
                && a.chars().all(|c| c.is_ascii_digit())
                && b.chars().all(|c| c.is_ascii_digit())
        });
        if is_alsa_addr {
            out = rest.trim().to_owned();
        }
    }

    if let Some((client, port)) = out.split_once(':') {
        let (client, port) = (client.trim(), port.trim());
        if !client.is_empty() && port.starts_with(client) {
            out = port.to_owned();
        }
    }
    out
}

/// Concise hardware name for a MIDI keyboard (e.g. `"Keystation 61 MK3"`).
pub fn midi_short(name: &str) -> String {
    let cleaned = midi_clean(name);
    let stripped = match port_of(&cleaned) {
        Some((dev, _)) => dev,
        None => cleaned,
    };
    let stripped = match stripped.rsplit_once(':') {
        Some((client, port))
            if !client.trim().is_empty()
                && matches!(
                    port.trim().to_ascii_lowercase().as_str(),
                    "out" | "in" | "output" | "input" | "midi_out" | "midi_in" | "capture" | "playback"
                ) =>
        {
            client.trim().to_owned()
        }
        _ => stripped,
    };
    stripped
        .strip_suffix(" MIDI 1")
        .unwrap_or(&stripped)
        .trim()
        .to_owned()
}

fn port_of(s: &str) -> Option<(String, String)> {
    let open = s.rfind('(')?;
    let port = s[open + 1..].strip_suffix(')')?;
    let device = s[..open].trim();
    (!device.is_empty() && !port.is_empty()).then(|| (device.to_owned(), port.to_owned()))
}

/// True for software loopback ports like ALSA's `Midi Through`.
pub fn is_virtual_midi(name: &str) -> bool {
    let compact: String = name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    compact.contains("midithrough")
}

/// Distinct physical keyboard names from a list of connected MIDI ports.
pub fn distinct_keyboards(ports: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for p in ports {
        if is_virtual_midi(p) {
            continue;
        }
        let label = midi_short(p);
        if !label.is_empty() && !out.iter().any(|x: &String| x.eq_ignore_ascii_case(&label)) {
            out.push(label);
        }
    }
    out
}

/// Friendly label for an audio output device reported by `cpal`.
pub fn audio_friendly(raw: &str) -> String {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if trimmed.is_empty() || lower == "default" || lower == "system default" {
        return "System default".into();
    }
    if lower == "pipewire" {
        return "PipeWire".into();
    }
    if lower == "pulse" || lower == "pulseaudio" {
        return "PulseAudio".into();
    }
    if lower == "jack" || lower.starts_with("jack:") {
        return "JACK".into();
    }
    // Strip ALSA prefixes like `sysdefault:CARD=Generic`, `front:CARD=PCH,DEV=0`, `plughw:CARD=...`
    if let Some((_, rest)) = trimmed.split_once("CARD=") {
        let card = rest.split(',').next().unwrap_or(rest).trim();
        let prefix = trimmed.split(':').next().unwrap_or("");
        let suffix = match prefix {
            "hdmi" => " (HDMI)",
            "iec958" => " (Digital)",
            "surround51" | "surround71" => " (Surround)",
            _ => "",
        };
        if !card.is_empty() {
            return format!("{card}{suffix}");
        }
    }
    // Strip `"RtAudio: alsa: ..."` style prefixes
    trimmed.rsplit(": ").next().unwrap_or(trimmed).to_owned()
}

/// Filter out noisy low-level ALSA virtual PCM aliases (`null`, `lavrate`, `samplerate`, `speex*`, `upmix`, `vdownmix`, `oss`, `surround*`, `dmix`, `dsnoop`)
/// so the audio device list stays clean and human-readable.
pub fn is_user_facing_audio_device(raw: &str) -> bool {
    let l = raw.trim().to_ascii_lowercase();
    if l.is_empty() {
        return false;
    }
    const HIDDEN: &[&str] = &[
        "null",
        "lavrate",
        "samplerate",
        "speexrate",
        "speex",
        "upmix",
        "vdownmix",
        "oss",
        "dsnoop",
        "dmix",
        "surround21",
        "surround40",
        "surround41",
        "surround50",
        "surround51",
        "surround71",
        "iec958",
    ];
    !HIDDEN.iter().any(|h| l == *h || l.starts_with(&format!("{h}:")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_alsa_and_pipewire_midi_names() {
        assert_eq!(
            midi_short("Yamaha P-125:Yamaha P-125 MIDI 1 24:0"),
            "Yamaha P-125"
        );
        assert_eq!(
            midi_short("jack: Midi-Bridge:Keystation 61 MK3 (capture)"),
            "Keystation 61 MK3"
        );
        assert!(is_virtual_midi("Midi Through:Midi Through Port-0 14:0"));
    }

    #[test]
    fn humanizes_audio_devices_and_filters_alsa_noise() {
        assert_eq!(audio_friendly("default"), "System default");
        assert_eq!(audio_friendly("pipewire"), "PipeWire");
        assert_eq!(audio_friendly("sysdefault:CARD=PCH"), "PCH");
        assert_eq!(audio_friendly("hdmi:CARD=NVidia,DEV=0"), "NVidia (HDMI)");
        assert!(!is_user_facing_audio_device("lavrate"));
        assert!(!is_user_facing_audio_device("surround71:CARD=PCH,DEV=0"));
        assert!(is_user_facing_audio_device("pipewire"));
        assert!(is_user_facing_audio_device("default"));
    }
}
