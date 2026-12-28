//! Diagnostics tab: live engine telemetry, hybrid memory footprint, Hauptwerk XML
//! import summary/warnings, and windchest physics inspection.

use crate::state::AppState;
use crate::style;
use rune::{Color, Cx, El, ScrollSpec, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize};

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let k = style::kit(cx.system_dark());
    let mut body = col()
        .w_full()
        .max_w(860.0)
        .px(32.0)
        .pt(28.0)
        .pb(48.0)
        .gap(24.0)
        .child(style::page_title(k, "Diagnostics"));

    // 0. Plain-language health summary (actionable reassurance before technical telemetry)
    let has_dropouts = s.session.is_some()
        && (s.telemetry.deadline_misses > 0 || s.telemetry.stream_underruns > 0);
    let (dot_col, summary_title, summary_sub, show_fix) = if let Some(err) = &s.error_message {
        (
            Color::srgb(style::BAD),
            "Attention needed".to_owned(),
            err.clone(),
            true,
        )
    } else if has_dropouts {
        (
            k.c.text_accent,
            "Audio dropouts detected".to_owned(),
            "Try Balanced or Safe response speed in Audio settings.".to_owned(),
            true,
        )
    } else if s.session.is_some() {
        (
            Color::srgb(style::OK),
            "Audio running smoothly".to_owned(),
            "No dropouts or missed audio deadlines.".to_owned(),
            false,
        )
    } else if s.organ.is_some() {
        (
            k.c.text_accent,
            "Audio not running".to_owned(),
            "Select an output device in Audio settings to start playback.".to_owned(),
            true,
        )
    } else {
        (
            k.c.border_strong,
            "Audio idle".to_owned(),
            "Open an organ to start live playback and diagnostics.".to_owned(),
            false,
        )
    };
    body = body.child(
        row()
            .w_full()
            .px(16.0)
            .py(14.0)
            .gap(12.0)
            .center_y()
            .radius(10.0)
            .fill(k.c.surface_raised_base)
            .child(style::dot(dot_col, 9.0))
            .child(
                col()
                    .gap(2.0)
                    .grow(1.0)
                    .min_w(0.0)
                    .child(text(summary_title).font(k.ty.body_medium).color(k.c.text_base))
                    .child(
                        text(summary_sub)
                            .font(k.ty.text_small)
                            .color(k.c.text_muted)
                            .wrap(),
                    ),
            )
            .children(show_fix.then(|| {
                Button::new("Audio settings")
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut AppState, tx: &mut Tx| s.open_settings("audio", tx))
                    .build(k)
            })),
    );

    // 1. Live Engine Telemetry
    if let Some(sess) = &s.session {
        let t = s.telemetry;
        let budget_us = if t.sample_rate > 0 {
            (t.buffer_frames as f64 * 1_000_000.0 / t.sample_rate as f64) as u32
        } else {
            0
        };
        let saved_pct = if s.full_equiv_mb > 0.1 {
            (1.0 - s.resident_mb / s.full_equiv_mb) * 100.0
        } else {
            0.0
        };
        let val = |v: String, c: Color| text(v).font(k.ty.ui_medium).color(c);

        body = body.child(style::group(
            k,
            "Real-time audio engine",
            vec![
                style::row_of(
                    k,
                    "Output device",
                    val(
                        format!("{} @ {} Hz ({} frames)", sess.device_name, t.sample_rate, t.buffer_frames),
                        k.c.text_base,
                    ),
                ),
                style::row_of(
                    k,
                    "Active voices",
                    val(
                        format!(
                            "{} sustain · {} release (peak {})",
                            t.active_sustain_voices, t.active_release_voices, t.peak_voices
                        ),
                        k.c.text_base,
                    ),
                ),
                style::row_of(
                    k,
                    "Disk streaming",
                    val(
                        format!(
                            "{} active slots · {} underruns",
                            t.active_stream_slots, t.stream_underruns
                        ),
                        if t.stream_underruns > 0 {
                            Color::srgb(style::BAD)
                        } else {
                            Color::srgb(style::OK)
                        },
                    ),
                ),
                style::row_of(
                    k,
                    "Callback timing",
                    val(
                        format!(
                            "last {} µs · max {} µs · budget {} µs · {} misses",
                            t.callback_last_us, t.callback_max_us, budget_us, t.deadline_misses
                        ),
                        if t.deadline_misses > 0 {
                            Color::srgb(style::BAD)
                        } else {
                            Color::srgb(style::OK)
                        },
                    ),
                ),
                style::row_of(
                    k,
                    "Memory footprint (hybrid disk streaming)",
                    val(
                        format!(
                            "{:.1} MB resident vs {:.1} MB full PCM ({:.1}% saved) · loaded in {:.2} s",
                            s.resident_mb, s.full_equiv_mb, saved_pct, s.load_secs
                        ),
                        k.c.text_accent,
                    ),
                ),
                style::row_of(
                    k,
                    "Primary windchest pressure",
                    val(format!("{:.1} Pa", t.primary_chest_pressure_pa), k.c.text_base),
                ),
            ],
        ));
    } else {
        let status = if s.organ.is_some() {
            "Stopped — no audio output active."
        } else {
            "Idle — open an organ to start real-time audio."
        };
        body = body.child(style::group(
            k,
            "Real-time audio engine",
            vec![style::row_of(k, "Status", style::dim_text(k, status))],
        ));
    }

    // 2. Loaded Organ & Import Report
    if let Some(organ) = &s.organ {
        let mut rows = vec![
            style::row_of(
                k,
                "Organ",
                text(format!(
                    "{} · base pitch {:.1} Hz",
                    organ.metadata.name, organ.metadata.base_pitch_hz
                ))
                .font(k.ty.ui_medium)
                .color(k.c.text_base),
            ),
            style::row_of(
                k,
                "Disposition",
                text(format!(
                    "{} manuals · {} stops · {} ranks · {} pipes · {} combinations",
                    organ.manuals.len(),
                    organ
                        .stops
                        .iter()
                        .filter(|s| s.kind == schwellwerk_core::StopKind::Musical)
                        .count(),
                    organ.ranks.len(),
                    organ.ranks.iter().map(|r| r.pipes.len()).sum::<usize>(),
                    organ.combinations.len(),
                ))
                .font(k.ty.ui)
                .color(k.c.text_muted),
            ),
            style::row_of(
                k,
                "Pipe families",
                {
                    let flues = organ
                        .ranks
                        .iter()
                        .filter(|r| r.pipe_family == schwellwerk_core::PipeFamily::Flue)
                        .count();
                    let reeds = organ
                        .ranks
                        .iter()
                        .filter(|r| r.pipe_family == schwellwerk_core::PipeFamily::Reed)
                        .count();
                    let percs = organ
                        .ranks
                        .iter()
                        .filter(|r| r.pipe_family == schwellwerk_core::PipeFamily::Percussion)
                        .count();
                    text(format!("{flues} flue · {reeds} reed · {percs} percussion ranks"))
                        .font(k.ty.ui)
                        .color(k.c.text_muted)
                },
            ),
            style::row_of(
                k,
                "Windchests & perspectives",
                text(format!(
                    "{} windchests · {} perspective(s) ({})",
                    organ.windchests.len(),
                    organ.perspective_names.len().max(1),
                    if organ.perspective_names.is_empty() {
                        "Main".into()
                    } else {
                        organ.perspective_names.join(", ")
                    }
                ))
                .font(k.ty.ui)
                .color(k.c.text_muted),
            ),
        ];

        if let Some(report) = &s.import_report {
            let import_label = match s
                .organ_path
                .as_deref()
                .and_then(|p| p.extension())
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .as_deref()
            {
                Some("organ") => "GrandOrgue .organ import",
                Some("orgue") => "GrandOrgue .orgue import",
                Some(ext) if ext.contains("hauptwerk") || ext == "xml" => "Hauptwerk XML import",
                _ => "Organ import",
            };
            rows.push(style::row_of(
                k,
                import_label,
                text(format!(
                    "{} objects · {} warnings",
                    report.total_objects,
                    report.warnings.len()
                ))
                .font(k.ty.ui)
                .color(if report.warnings.is_empty() {
                    Color::srgb(style::OK)
                } else {
                    k.c.text_accent
                }),
            ));
        }
        body = body.child(style::group(k, "Loaded organ", rows));

        if let Some(report) = &s.import_report
            && !report.warnings.is_empty()
        {
            let warn_rows: Vec<El> = report
                .warnings
                .iter()
                .take(40)
                .map(|w| {
                    row()
                        .w_full()
                        .px(16.0)
                        .py(8.0)
                        .child(
                            text(w.clone())
                                .font(k.ty.text_small)
                                .color(k.c.text_muted)
                                .wrap(),
                        )
                })
                .collect();
            body = body.child(style::group(
                k,
                &format!("Import warnings (showing up to 40 of {})", report.warnings.len()),
                warn_rows,
            ));
        }
    }

    // 3. XDG Paths Summary
    body = body.child(style::group(
        k,
        "XDG Base Directory paths",
        vec![
            style::row_of(
                k,
                "Config file",
                text(style::shorten_home(&s.xdg.config_file()))
                    .font(k.ty.text_small)
                    .color(k.c.text_muted),
            ),
            style::row_of(
                k,
                "Organs directory",
                text(style::shorten_home(&s.xdg.organs_dir()))
                    .font(k.ty.text_small)
                    .color(k.c.text_muted),
            ),
            style::row_of(
                k,
                "Impulse responses directory",
                text(style::shorten_home(&s.xdg.ir_dir()))
                    .font(k.ty.text_small)
                    .color(k.c.text_muted),
            ),
            style::row_of(
                k,
                "Registrations directory",
                text(style::shorten_home(&s.xdg.registrations_dir()))
                    .font(k.ty.text_small)
                    .color(k.c.text_muted),
            ),
            style::row_of(
                k,
                "Cache directory",
                text(style::shorten_home(&s.xdg.cache_dir))
                    .font(k.ty.text_small)
                    .color(k.c.text_muted),
            ),
        ],
    ));

    col()
        .key("diagnostics")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .items_center()
        .fill(k.c.bg_base)
        .scroll(ScrollSpec::default())
        .child(body)
}
