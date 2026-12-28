use crate::model::*;
use std::collections::{BTreeMap, BTreeSet};

/// Output action emitted whenever logical organ state transitions affect audio.
#[derive(Debug, Clone, PartialEq)]
pub enum ConsoleAction {
    /// Physical pipe demand transitioned `0 -> >0`.
    PipeOn { pipe: PipeId, velocity: u8 },
    /// Physical pipe demand transitioned `>0 -> 0`.
    PipeOff { pipe: PipeId },
    /// Continuous enclosure target changed (0.0 = closed, 1.0 = open).
    EnclosureChanged { enclosure: EnclosureId, value: f32 },
    /// Tremulant engaged or disengaged.
    TremulantChanged { tremulant: TremulantId, engaged: bool },
}

/// Identifies a physical key currently held on a specific input device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct KeyOrigin {
    device: DeviceId,
    manual: ManualId,
    midi_note: u8,
}

/// Maximum depth for cascaded coupler graph traversal (guards against cycles).
const MAX_COUPLER_DEPTH: usize = 8;

/// Deterministic four-layer console state machine.
///
/// Tracks:
/// 1. Physical device-scoped keys and continuous controls,
/// 2. Logical stop/coupler/tremulant states,
/// 3. Cycle-safe coupler-resolved destination key demands,
/// 4. Reference-counted physical `PipeId` demands.
#[derive(Debug, Clone)]
pub struct ConsoleState {
    /// Held physical keys -> `(sounded_midi_note, velocity)`.
    /// Storing the sounded note at key-down ensures changing transpose mid-chord
    /// always releases the exact pipe that started (zero stuck notes).
    held_keys: BTreeMap<KeyOrigin, (u8, u8)>,
    /// Sustain (CC 64) pedal state per `(device, manual)` and keys latched by sustain.
    sustain_down: BTreeSet<(DeviceId, ManualId)>,
    sustained_keys: BTreeMap<KeyOrigin, (u8, u8)>,
    /// Sostenuto (CC 66) pedal state per `(device, manual)` and keys latched at press time.
    sostenuto_down: BTreeSet<(DeviceId, ManualId)>,
    sostenuto_keys: BTreeMap<KeyOrigin, (u8, u8)>,
    /// Live console transpose in semitones (`-12..=12`).
    transpose_semitones: i8,
    /// Engaged stops (manual hand-drawn layer).
    stops_engaged: BTreeSet<StopId>,
    /// Engaged couplers.
    couplers_engaged: BTreeSet<CouplerId>,
    /// Engaged tremulants.
    tremulants_engaged: BTreeSet<TremulantId>,
    /// Last known enclosure shoe values (0.0..=1.0).
    enclosures: BTreeMap<EnclosureId, f32>,
    /// Enclosures whose owning device disconnected (held at last value, flagged stale).
    stale_enclosures: BTreeSet<EnclosureId>,
    /// Which device last updated each enclosure (for disconnect staleness flagging).
    enclosure_owners: BTreeMap<EnclosureId, DeviceId>,
    /// Currently active physical pipes -> max velocity of active origins.
    active_pipes: BTreeMap<PipeId, u8>,
}

impl ConsoleState {
    /// Initialize console state from an `OrganDefinition`'s defaults.
    pub fn from_organ(organ: &OrganDefinition) -> Self {
        let stops_engaged = organ
            .stops
            .iter()
            .filter(|s| s.default_engaged)
            .map(|s| s.id)
            .collect();
        let couplers_engaged = organ
            .couplers
            .iter()
            .filter(|c| c.default_engaged)
            .map(|c| c.id)
            .collect();
        let tremulants_engaged = organ
            .tremulants
            .iter()
            .filter(|t| t.default_engaged)
            .map(|t| t.id)
            .collect();
        let enclosures = organ
            .enclosures
            .iter()
            .map(|e| (e.id, e.default_position.clamp(0.0, 1.0)))
            .collect();

        Self {
            held_keys: BTreeMap::new(),
            sustain_down: BTreeSet::new(),
            sustained_keys: BTreeMap::new(),
            sostenuto_down: BTreeSet::new(),
            sostenuto_keys: BTreeMap::new(),
            transpose_semitones: 0,
            stops_engaged,
            couplers_engaged,
            tremulants_engaged,
            enclosures,
            stale_enclosures: BTreeSet::new(),
            enclosure_owners: BTreeMap::new(),
            active_pipes: BTreeMap::new(),
        }
    }

    pub fn is_stop_engaged(&self, stop: StopId) -> bool {
        self.stops_engaged.contains(&stop)
    }

    pub fn is_coupler_engaged(&self, coupler: CouplerId) -> bool {
        self.couplers_engaged.contains(&coupler)
    }

    pub fn is_tremulant_engaged(&self, tremulant: TremulantId) -> bool {
        self.tremulants_engaged.contains(&tremulant)
    }

    pub fn enclosure_value(&self, enclosure: EnclosureId) -> f32 {
        self.enclosures.get(&enclosure).copied().unwrap_or(1.0)
    }

    pub fn is_enclosure_stale(&self, enclosure: EnclosureId) -> bool {
        self.stale_enclosures.contains(&enclosure)
    }

    pub fn active_pipe_count(&self) -> usize {
        self.active_pipes.len()
    }

    pub fn is_pipe_sounding(&self, pipe: PipeId) -> bool {
        self.active_pipes.contains_key(&pipe)
    }

    pub fn transpose_semitones(&self) -> i8 {
        self.transpose_semitones
    }

    pub fn set_transpose_semitones(&mut self, semitones: i8) {
        self.transpose_semitones = semitones.clamp(-12, 12);
    }

    /// Press a physical key on `(device, manual, midi_note)`.
    pub fn key_down(
        &mut self,
        organ: &OrganDefinition,
        device: DeviceId,
        manual: ManualId,
        midi_note: u8,
        velocity: u8,
    ) -> Vec<ConsoleAction> {
        if velocity == 0 {
            return self.key_up(organ, device, manual, midi_note);
        }
        let origin = KeyOrigin {
            device,
            manual,
            midi_note,
        };
        let sounded = (midi_note as i16 + self.transpose_semitones as i16).clamp(0, 127) as u8;
        self.held_keys.insert(origin, (sounded, velocity));
        self.reconcile_pipes(organ)
    }

    /// Release a physical key on `(device, manual, midi_note)`.
    pub fn key_up(
        &mut self,
        organ: &OrganDefinition,
        device: DeviceId,
        manual: ManualId,
        midi_note: u8,
    ) -> Vec<ConsoleAction> {
        let origin = KeyOrigin {
            device,
            manual,
            midi_note,
        };
        let Some(prev) = self.held_keys.remove(&origin) else {
            return Vec::new();
        };
        if self.sustain_down.contains(&(device, manual)) {
            self.sustained_keys.insert(origin, prev);
            return Vec::new();
        }
        self.reconcile_pipes(organ)
    }

    /// Press or release Sustain (damper, CC 64) on `(device, manual)`.
    pub fn set_sustain(
        &mut self,
        organ: &OrganDefinition,
        device: DeviceId,
        manual: ManualId,
        down: bool,
    ) -> Vec<ConsoleAction> {
        if down {
            self.sustain_down.insert((device, manual));
            Vec::new()
        } else {
            self.sustain_down.remove(&(device, manual));
            let before = self.sustained_keys.len();
            self.sustained_keys
                .retain(|k, _| !(k.device == device && k.manual == manual));
            if self.sustained_keys.len() == before {
                return Vec::new();
            }
            self.reconcile_pipes(organ)
        }
    }

    /// Press or release Sostenuto (CC 66) on `(device, manual)`:
    /// latches ONLY keys physically held at the instant the pedal goes down.
    pub fn set_sostenuto(
        &mut self,
        organ: &OrganDefinition,
        device: DeviceId,
        manual: ManualId,
        down: bool,
    ) -> Vec<ConsoleAction> {
        if down {
            if self.sostenuto_down.insert((device, manual)) {
                for (&origin, &val) in &self.held_keys {
                    if origin.device == device && origin.manual == manual {
                        self.sostenuto_keys.insert(origin, val);
                    }
                }
            }
            Vec::new()
        } else {
            self.sostenuto_down.remove(&(device, manual));
            let before = self.sostenuto_keys.len();
            self.sostenuto_keys
                .retain(|k, _| !(k.device == device && k.manual == manual));
            if self.sostenuto_keys.len() == before {
                return Vec::new();
            }
            self.reconcile_pipes(organ)
        }
    }

    /// Engage or disengage a stop; reconciles currently held keys immediately.
    pub fn set_stop(
        &mut self,
        organ: &OrganDefinition,
        stop: StopId,
        engaged: bool,
    ) -> Vec<ConsoleAction> {
        let changed = if engaged {
            self.stops_engaged.insert(stop)
        } else {
            self.stops_engaged.remove(&stop)
        };
        if !changed {
            return Vec::new();
        }
        self.reconcile_pipes(organ)
    }

    /// Engage or disengage a coupler; reconciles currently held keys immediately.
    pub fn set_coupler(
        &mut self,
        organ: &OrganDefinition,
        coupler: CouplerId,
        engaged: bool,
    ) -> Vec<ConsoleAction> {
        let changed = if engaged {
            self.couplers_engaged.insert(coupler)
        } else {
            self.couplers_engaged.remove(&coupler)
        };
        if !changed {
            return Vec::new();
        }
        self.reconcile_pipes(organ)
    }

    /// Engage or disengage a tremulant.
    pub fn set_tremulant(
        &mut self,
        tremulant: TremulantId,
        engaged: bool,
    ) -> Vec<ConsoleAction> {
        let changed = if engaged {
            self.tremulants_engaged.insert(tremulant)
        } else {
            self.tremulants_engaged.remove(&tremulant)
        };
        if changed {
            vec![ConsoleAction::TremulantChanged { tremulant, engaged }]
        } else {
            Vec::new()
        }
    }

    /// Update an enclosure shoe position (0.0 = closed, 1.0 = open).
    pub fn set_enclosure(
        &mut self,
        device: DeviceId,
        enclosure: EnclosureId,
        value: f32,
    ) -> Vec<ConsoleAction> {
        let clamped = value.clamp(0.0, 1.0);
        self.stale_enclosures.remove(&enclosure);
        self.enclosure_owners.insert(enclosure, device);
        let prev = self.enclosures.insert(enclosure, clamped);
        if prev != Some(clamped) {
            vec![ConsoleAction::EnclosureChanged {
                enclosure,
                value: clamped,
            }]
        } else {
            Vec::new()
        }
    }

    /// Clear all hand-drawn stops (general cancel).
    pub fn general_cancel(&mut self, organ: &OrganDefinition) -> Vec<ConsoleAction> {
        // Preserve hidden mechanical KeyAction utility stops across General Cancel.
        self.stops_engaged.retain(|sid| {
            organ
                .stop(*sid)
                .is_some_and(|s| s.kind == crate::StopKind::KeyAction)
        });
        self.couplers_engaged.clear();
        self.reconcile_pipes(organ)
    }

    /// Enable or disable all hidden mechanical `KeyAction` utility stops independently of
    /// musical registration.
    pub fn set_key_action_noise_enabled(
        &mut self,
        organ: &OrganDefinition,
        enabled: bool,
    ) -> Vec<ConsoleAction> {
        for st in &organ.stops {
            if st.kind == crate::StopKind::KeyAction {
                if enabled {
                    self.stops_engaged.insert(st.id);
                } else {
                    self.stops_engaged.remove(&st.id);
                }
            }
        }
        self.reconcile_pipes(organ)
    }

    /// Apply an arbitrary `CombinationDefinition` (from XML or user XDG persistence).
    pub fn apply_combination(
        &mut self,
        organ: &OrganDefinition,
        combo: &CombinationDefinition,
    ) -> Vec<ConsoleAction> {
        if combo.is_general_cancel {
            return self.general_cancel(organ);
        }
        for &(sid, on) in &combo.stops {
            if organ
                .stop(sid)
                .is_some_and(|s| s.kind == crate::StopKind::KeyAction)
            {
                continue;
            }
            if on {
                self.stops_engaged.insert(sid);
            } else {
                self.stops_engaged.remove(&sid);
            }
        }
        for &(cid, on) in &combo.couplers {
            if on {
                self.couplers_engaged.insert(cid);
            } else {
                self.couplers_engaged.remove(&cid);
            }
        }
        self.reconcile_pipes(organ)
    }

    /// Recall a combination piston (`CombinationDefinition`), applying its stored
    /// stop/coupler states (or performing general cancel) and reconciling pipes.
    pub fn recall_combination(
        &mut self,
        organ: &OrganDefinition,
        combo_id: u32,
    ) -> Vec<ConsoleAction> {
        let Some(combo) = organ.combinations.iter().find(|c| c.id == combo_id).cloned() else {
            return Vec::new();
        };
        self.apply_combination(organ, &combo)
    }

    /// Capture the current stop/coupler registration into a combination preset.
    pub fn capture_combination(
        &self,
        organ: &OrganDefinition,
        combo_id: u32,
        name: String,
    ) -> CombinationDefinition {
        CombinationDefinition {
            id: combo_id,
            name,
            is_general_cancel: false,
            stops: organ
                .stops
                .iter()
                .filter(|s| s.kind == crate::StopKind::Musical)
                .map(|s| (s.id, self.stops_engaged.contains(&s.id)))
                .collect(),
            couplers: organ
                .couplers
                .iter()
                .map(|c| (c.id, self.couplers_engaged.contains(&c.id)))
                .collect(),
        }
    }

    /// Capture a divisional combination scoped strictly to stops & couplers on `manual_id`.
    pub fn capture_divisional(
        &self,
        organ: &OrganDefinition,
        manual_id: ManualId,
        id: u32,
        name: String,
    ) -> CombinationDefinition {
        CombinationDefinition {
            id,
            name,
            is_general_cancel: false,
            stops: organ
                .stops
                .iter()
                .filter(|s| {
                    s.kind == crate::StopKind::Musical
                        && s.manual_id == manual_id
                        && s.store_in_divisional
                })
                .map(|s| (s.id, self.stops_engaged.contains(&s.id)))
                .collect(),
            couplers: organ
                .couplers
                .iter()
                .filter(|c| c.source_manual == manual_id)
                .map(|c| (c.id, self.couplers_engaged.contains(&c.id)))
                .collect(),
        }
    }

    /// Handle transport disconnect for a specific MIDI device:
    /// - Synthesizes note-offs ONLY for keys held by `device` (leaving other
    ///   devices' overlapping notes untouched).
    /// - Holds enclosures owned by `device` at their last valid value and marks
    ///   them stale (never slamming a swell box shut).
    pub fn disconnect_device(
        &mut self,
        organ: &OrganDefinition,
        device: DeviceId,
    ) -> Vec<ConsoleAction> {
        self.held_keys.retain(|k, _| k.device != device);
        self.sustain_down.retain(|&(d, _)| d != device);
        self.sustained_keys.retain(|k, _| k.device != device);
        self.sostenuto_down.retain(|&(d, _)| d != device);
        self.sostenuto_keys.retain(|k, _| k.device != device);
        for (&enc_id, &owner) in &self.enclosure_owners {
            if owner == device {
                self.stale_enclosures.insert(enc_id);
            }
        }
        self.reconcile_pipes(organ)
    }

    /// Recompute the exact set of physical pipes demanded by all held keys,
    /// active couplers, and active stops, emitting transitions strictly on
    /// `0 -> >0` and `>0 -> 0`.
    fn reconcile_pipes(&mut self, organ: &OrganDefinition) -> Vec<ConsoleAction> {
        // 1. Aggregate physical key velocity per (manual, sounded_midi_note) across devices
        //    (union of physically held keys + sustain-latched + sostenuto-latched keys).
        let mut source_keys: BTreeMap<(ManualId, u8), u8> = BTreeMap::new();
        for (origin, &(sounded_note, vel)) in self
            .held_keys
            .iter()
            .chain(self.sustained_keys.iter())
            .chain(self.sostenuto_keys.iter())
        {
            let entry = source_keys
                .entry((origin.manual, sounded_note))
                .or_insert(0);
            *entry = (*entry).max(vel);
        }

        // 2. Resolve destination key demands through the coupler graph.
        //    Track `(manual, midi_note) -> velocity`.
        let mut dest_keys: BTreeMap<(ManualId, u8), u8> = BTreeMap::new();

        // Check which manuals have UnisonOff engaged.
        let mut unison_off_manuals: BTreeSet<ManualId> = BTreeSet::new();
        for &cid in &self.couplers_engaged {
            if let Some(c) = organ.couplers.iter().find(|c| c.id == cid)
                && c.unison_off
            {
                unison_off_manuals.insert(c.source_manual);
            }
        }

        // Direct (non-coupled) manual key playback (unless UnisonOff).
        for (&(manual, note), &vel) in &source_keys {
            if !unison_off_manuals.contains(&manual) {
                let e = dest_keys.entry((manual, note)).or_insert(0);
                *e = (*e).max(vel);
            }
        }

        // Iterative frontier expansion over engaged couplers with visited-state
        // cycle protection.
        let mut frontier: Vec<(ManualId, u8, u8, bool)> = source_keys
            .iter()
            .map(|(&(m, n), &v)| (m, n, v, false))
            .collect();
        let mut visited: BTreeSet<(ManualId, u8, CouplerId)> = BTreeSet::new();

        for _depth in 0..MAX_COUPLER_DEPTH {
            if frontier.is_empty() {
                break;
            }
            let mut next_frontier = Vec::new();

            // Precompute held-note sets per manual for Bass / Melody couplers.
            let mut manual_notes: BTreeMap<ManualId, Vec<(u8, u8)>> = BTreeMap::new();
            for &(m, n, v, _) in &frontier {
                manual_notes.entry(m).or_default().push((n, v));
            }

            for coupler in &organ.couplers {
                if !self.couplers_engaged.contains(&coupler.id) || coupler.unison_off {
                    continue;
                }
                let Some(candidates) = manual_notes.get(&coupler.source_manual) else {
                    continue;
                };
                let (win_lo, win_hi) = coupler.key_window_midi;
                let in_window: Vec<(u8, u8)> = candidates
                    .iter()
                    .copied()
                    .filter(|&(n, _)| n >= win_lo && n <= win_hi)
                    .collect();
                if in_window.is_empty() {
                    continue;
                }

                let selected: Vec<(u8, u8)> = match coupler.kind {
                    CouplerKind::Normal => in_window,
                    CouplerKind::Bass => in_window
                        .iter()
                        .copied()
                        .min_by_key(|&(n, _)| n)
                        .into_iter()
                        .collect(),
                    CouplerKind::Melody => in_window
                        .iter()
                        .copied()
                        .max_by_key(|&(n, _)| n)
                        .into_iter()
                        .collect(),
                };

                let is_intermanual = coupler.source_manual != coupler.destination_manual;

                for (src_note, vel) in selected {
                    if !visited.insert((coupler.source_manual, src_note, coupler.id)) {
                        continue;
                    }
                    let shifted = src_note as i16 + coupler.destination_keyshift as i16;
                    if !(0..=127).contains(&shifted) {
                        continue;
                    }
                    let dst_note = shifted as u8;
                    let e = dest_keys
                        .entry((coupler.destination_manual, dst_note))
                        .or_insert(0);
                    *e = (*e).max(vel);

                    let allow_cascade = if is_intermanual {
                        coupler.couple_to_subsequent_intermanual
                    } else {
                        coupler.couple_to_subsequent_intramanual
                    };
                    if allow_cascade {
                        next_frontier.push((coupler.destination_manual, dst_note, vel, true));
                    }
                }
            }
            frontier = next_frontier;
        }

        // 3. Map active destination keys through engaged stops -> physical PipeIds.
        let mut desired_pipes: BTreeMap<PipeId, u8> = BTreeMap::new();
        for &stop_id in &self.stops_engaged {
            let Some(stop) = organ.stop(stop_id) else {
                continue;
            };
            let Some(manual) = organ.manual(stop.manual_id) else {
                continue;
            };

            for (&(m, midi_note), &vel) in &dest_keys {
                if m != stop.manual_id {
                    continue;
                }
                if midi_note < manual.first_midi_note {
                    continue;
                }
                let key_idx = (midi_note - manual.first_midi_note) as u16;

                for map in &stop.mappings {
                    if key_idx < map.first_key_index {
                        continue;
                    }
                    let rel = key_idx - map.first_key_index;
                    if rel >= map.pipe_count {
                        continue;
                    }
                    let pipe_index = map.first_pipe_index + rel;
                    let candidate = PipeId {
                        rank: map.rank_id,
                        index: pipe_index,
                    };
                    let Some(phys) = organ.resolve_physical_pipe(candidate) else {
                        continue;
                    };
                    if phys.is_dummy {
                        continue;
                    }
                    let e = desired_pipes.entry(phys.id).or_insert(0);
                    *e = (*e).max(vel);
                }
            }
        }

        // 4. Diff `active_pipes` vs `desired_pipes` deterministically.
        let mut actions = Vec::new();

        // Releases first (positive -> 0).
        for &pipe in self.active_pipes.keys() {
            if !desired_pipes.contains_key(&pipe) {
                actions.push(ConsoleAction::PipeOff { pipe });
            }
        }
        // Attacks second (0 -> positive).
        for (&pipe, &velocity) in &desired_pipes {
            if !self.active_pipes.contains_key(&pipe) {
                actions.push(ConsoleAction::PipeOn { pipe, velocity });
            }
        }

        self.active_pipes = desired_pipes;
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn test_organ() -> OrganDefinition {
        let mut pipes = Vec::new();
        for i in 0..61u16 {
            pipes.push(PipeDefinition {
                id: PipeId { rank: 1, index: i },
                midi_note: 36 + i as u8,
                voicing: VoicingParams::default(),
                layer0_voicing: VoicingParams::default(),
                midi_key_override: None,
                midi_pitch_fraction_override: None,
                attacks: vec![SampleRef::new(PathBuf::from(format!("pipe_{i}.wav")))],
                releases: Vec::new(),
                extra_layers: Vec::new(),
                borrowed_from: None,
                is_dummy: false,
                position_m: None,
                conductance: None,
            });
        }
        let rank1 = RankDefinition {
            id: 1,
            name: "Principal 8'".into(),
            first_midi_note: 36,
            windchest_id: 1,
            voicing: VoicingParams::default(),
            pipe_family: PipeFamily::Flue,
            pipes,
        };
        OrganDefinition {
            metadata: OrganMetadata {
                name: "Test Organ".into(),
                ..Default::default()
            },
            voicing: VoicingParams::default(),
            perspective_names: Vec::new(),
            panels: Vec::new(),
            manuals: vec![
                ManualDefinition {
                    id: 1,
                    name: "Great".into(),
                    first_midi_note: 36,
                    num_logical_keys: 61,
                    first_accessible_key_index: 0,
                    num_accessible_keys: 61,
                    stops: vec![1],
                    couplers: vec![1, 2, 3],
                },
                ManualDefinition {
                    id: 2,
                    name: "Swell".into(),
                    first_midi_note: 36,
                    num_logical_keys: 61,
                    first_accessible_key_index: 0,
                    num_accessible_keys: 61,
                    stops: vec![2],
                    couplers: vec![4],
                },
            ],
            windchests: vec![WindchestDefinition {
                id: 1,
                name: "Main".into(),
                voicing: VoicingParams::default(),
                enclosures: vec![1],
                tremulants: Vec::new(),
                physics: None,
            }],
            enclosures: vec![EnclosureDefinition {
                id: 1,
                name: "Swell Box".into(),
                min_amplitude: 0.15,
                default_position: 1.0,
                low_shelf_attenuation_db: None,
                low_shelf_hz: None,
                high_shelf_attenuation_db: Some(-18.0),
                high_shelf_hz: Some(1200.0),
            }],
            tremulants: Vec::new(),
            ranks: vec![rank1],
            stops: vec![
                // Stop 1 (Great) and Stop 2 (Swell) share physical Rank 1!
                StopDefinition {
                    id: 1,
                    name: "Great Principal 8'".into(),
                    manual_id: 1,
                    kind: crate::StopKind::Musical,
                    default_engaged: true,
                    store_in_divisional: true,
                    store_in_general: true,
                    mappings: vec![StopRankMapping {
                        rank_id: 1,
                        first_pipe_index: 0,
                        pipe_count: 61,
                        first_key_index: 0,
                    }],
                },
                StopDefinition {
                    id: 2,
                    name: "Swell Borrowed 8'".into(),
                    manual_id: 2,
                    kind: crate::StopKind::Musical,
                    default_engaged: true,
                    store_in_divisional: true,
                    store_in_general: true,
                    mappings: vec![StopRankMapping {
                        rank_id: 1,
                        first_pipe_index: 0,
                        pipe_count: 61,
                        first_key_index: 0,
                    }],
                },
            ],
            couplers: vec![
                // Coupler 1: Great -> Swell unison (cascading)
                CouplerDefinition {
                    id: 1,
                    name: "Swell to Great".into(),
                    source_manual: 1,
                    destination_manual: 2,
                    destination_keyshift: 0,
                    unison_off: false,
                    kind: CouplerKind::Normal,
                    key_window_midi: (0, 127),
                    couple_to_subsequent_intermanual: true,
                    couple_to_subsequent_intramanual: false,
                    default_engaged: false,
                },
                // Coupler 2: Great Melody -> Swell +12
                CouplerDefinition {
                    id: 2,
                    name: "Melody Octave".into(),
                    source_manual: 1,
                    destination_manual: 2,
                    destination_keyshift: 12,
                    unison_off: false,
                    kind: CouplerKind::Melody,
                    key_window_midi: (0, 127),
                    couple_to_subsequent_intermanual: false,
                    couple_to_subsequent_intramanual: false,
                    default_engaged: false,
                },
                // Coupler 3: Great Unison Off
                CouplerDefinition {
                    id: 3,
                    name: "Great Unison Off".into(),
                    source_manual: 1,
                    destination_manual: 1,
                    destination_keyshift: 0,
                    unison_off: true,
                    kind: CouplerKind::Normal,
                    key_window_midi: (0, 127),
                    couple_to_subsequent_intermanual: false,
                    couple_to_subsequent_intramanual: false,
                    default_engaged: false,
                },
                // Coupler 4: Swell -> Great unison (forms a cycle with Coupler 1!)
                CouplerDefinition {
                    id: 4,
                    name: "Great to Swell".into(),
                    source_manual: 2,
                    destination_manual: 1,
                    destination_keyshift: 0,
                    unison_off: false,
                    kind: CouplerKind::Normal,
                    key_window_midi: (0, 127),
                    couple_to_subsequent_intermanual: true,
                    couple_to_subsequent_intramanual: false,
                    default_engaged: false,
                },
            ],
            combinations: Vec::new(),
            utility_noises: Vec::new(),
        }
    }

    #[test]
    fn shared_rank_demand_reference_counting() {
        let organ = test_organ();
        let mut console = ConsoleState::from_organ(&organ);
        let c4 = PipeId { rank: 1, index: 24 }; // MIDI 60

        // Play C4 on Great -> emits single PipeOn
        let a1 = console.key_down(&organ, 1, 1, 60, 100);
        assert_eq!(a1, vec![ConsoleAction::PipeOn { pipe: c4, velocity: 100 }]);

        // Play C4 on Swell (borrowing same physical pipe) -> NO duplicate attack!
        let a2 = console.key_down(&organ, 1, 2, 60, 90);
        assert!(a2.is_empty());

        // Release Great C4 -> Swell still holds it, so NO premature release!
        let a3 = console.key_up(&organ, 1, 1, 60);
        assert!(a3.is_empty());
        assert!(console.is_pipe_sounding(c4));

        // Release Swell C4 -> last origin removed, emits exactly one PipeOff!
        let a4 = console.key_up(&organ, 1, 2, 60);
        assert_eq!(a4, vec![ConsoleAction::PipeOff { pipe: c4 }]);
        assert!(!console.is_pipe_sounding(c4));
    }

    #[test]
    fn coupler_cycle_terminates_cleanly() {
        let organ = test_organ();
        let mut console = ConsoleState::from_organ(&organ);
        console.set_coupler(&organ, 1, true);
        console.set_coupler(&organ, 4, true);

        let a = console.key_down(&organ, 1, 1, 60, 100);
        assert_eq!(
            a,
            vec![ConsoleAction::PipeOn {
                pipe: PipeId { rank: 1, index: 24 },
                velocity: 100
            }]
        );
        let b = console.key_up(&organ, 1, 1, 60);
        assert_eq!(
            b,
            vec![ConsoleAction::PipeOff {
                pipe: PipeId { rank: 1, index: 24 }
            }]
        );
    }

    #[test]
    fn melody_coupler_tracks_highest_held_note() {
        let organ = test_organ();
        let mut console = ConsoleState::from_organ(&organ);
        console.set_stop(&organ, 1, false); // silence Great direct so we see Swell melody only
        console.set_coupler(&organ, 2, true);

        // Hold E4 (64) -> Swell plays E5 (76 -> index 40)
        let a1 = console.key_down(&organ, 1, 1, 64, 100);
        assert_eq!(
            a1,
            vec![ConsoleAction::PipeOn {
                pipe: PipeId { rank: 1, index: 40 },
                velocity: 100
            }]
        );

        // Add C5 (72) -> melody shifts to C6 (84 -> index 48), releasing E5
        let a2 = console.key_down(&organ, 1, 1, 72, 100);
        assert_eq!(
            a2,
            vec![
                ConsoleAction::PipeOff {
                    pipe: PipeId { rank: 1, index: 40 }
                },
                ConsoleAction::PipeOn {
                    pipe: PipeId { rank: 1, index: 48 },
                    velocity: 100
                },
            ]
        );

        // Release C5 -> melody returns to E5
        let a3 = console.key_up(&organ, 1, 1, 72);
        assert_eq!(
            a3,
            vec![
                ConsoleAction::PipeOff {
                    pipe: PipeId { rank: 1, index: 48 }
                },
                ConsoleAction::PipeOn {
                    pipe: PipeId { rank: 1, index: 40 },
                    velocity: 100
                },
            ]
        );
    }

    #[test]
    fn device_disconnect_preserves_other_devices_and_enclosure_position() {
        let organ = test_organ();
        let mut console = ConsoleState::from_organ(&organ);
        let c4 = PipeId { rank: 1, index: 24 };

        console.set_enclosure(1, 1, 0.42);
        console.key_down(&organ, 1, 1, 60, 100);
        console.key_down(&organ, 2, 1, 60, 100);

        // Disconnect device 1: C4 stays sounding via device 2; enclosure holds 0.42 & marked stale
        let a1 = console.disconnect_device(&organ, 1);
        assert!(a1.is_empty());
        assert!(console.is_pipe_sounding(c4));
        assert!((console.enclosure_value(1) - 0.42).abs() < 1e-6);
        assert!(console.is_enclosure_stale(1));

        // Disconnect device 2: now C4 releases
        let a2 = console.disconnect_device(&organ, 2);
        assert_eq!(a2, vec![ConsoleAction::PipeOff { pipe: c4 }]);
    }

    #[test]
    fn transpose_mid_chord_releases_exact_started_pipe_without_stuck_notes() {
        let organ = test_organ();
        let mut console = ConsoleState::from_organ(&organ);
        console.set_transpose_semitones(2);

        // Pressing C4 (60) with +2 transpose sounds D4 (62 -> index 26)
        let d4 = PipeId { rank: 1, index: 26 };
        let a1 = console.key_down(&organ, 1, 1, 60, 100);
        assert_eq!(a1, vec![ConsoleAction::PipeOn { pipe: d4, velocity: 100 }]);

        // Change transpose while key 60 is still held!
        console.set_transpose_semitones(-3);
        // Releasing key 60 must release D4 cleanly with zero stuck pipes.
        let a2 = console.key_up(&organ, 1, 1, 60);
        assert_eq!(a2, vec![ConsoleAction::PipeOff { pipe: d4 }]);
        assert_eq!(console.active_pipe_count(), 0);
    }

    #[test]
    fn sustain_and_sostenuto_pedals_latch_and_release_cleanly() {
        let organ = test_organ();
        let mut console = ConsoleState::from_organ(&organ);
        let c4 = PipeId { rank: 1, index: 24 };
        let e4 = PipeId { rank: 1, index: 28 };

        // Sustain holds key released while pedal is down.
        console.set_sustain(&organ, 1, 1, true);
        console.key_down(&organ, 1, 1, 60, 100);
        assert!(console.key_up(&organ, 1, 1, 60).is_empty());
        assert!(console.is_pipe_sounding(c4));
        let rel = console.set_sustain(&organ, 1, 1, false);
        assert_eq!(rel, vec![ConsoleAction::PipeOff { pipe: c4 }]);

        // Sostenuto latches ONLY C4 (held at press time), NOT E4 played afterward.
        console.key_down(&organ, 1, 1, 60, 100);
        console.set_sostenuto(&organ, 1, 1, true);
        assert!(console.key_up(&organ, 1, 1, 60).is_empty());
        console.key_down(&organ, 1, 1, 64, 100);
        let rel_e = console.key_up(&organ, 1, 1, 64);
        assert_eq!(rel_e, vec![ConsoleAction::PipeOff { pipe: e4 }]);
        assert!(console.is_pipe_sounding(c4));
        let rel_c = console.set_sostenuto(&organ, 1, 1, false);
        assert_eq!(rel_c, vec![ConsoleAction::PipeOff { pipe: c4 }]);
        assert_eq!(console.active_pipe_count(), 0);
    }
}
