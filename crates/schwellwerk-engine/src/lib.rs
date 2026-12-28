//! Schwellwerk real-time-safe polyphonic organ engine, hybrid disk streamer,
//! real-time audio/MIDI host, and deterministic offline renderer.

pub mod engine;
pub mod realtime;
pub mod recorder;
pub mod sample_bank;
pub mod streaming;
pub mod voice;

pub use engine::{EngineConfig, EngineMetrics, OrganEngine};
pub use realtime::{
    AudioCommand, EngineTelemetry, LiveAudioSession, MidiControlAction, MidiControlBinding,
    MidiEnclosureBinding, MidiEventKind, MidiEventRecord, MidiManualBinding, MidiTrigger,
    OrganController, RealtimeError, list_audio_output_devices, list_midi_input_ports,
};
pub use sample_bank::{
    LoadPolicy, LoadProgress, LoadSnapshot, LoadStage, LoadedPipeSamples, LoadedSample, SampleBank,
    SampleBankError, SampleId,
};
pub use streaming::{STREAM_RING_FRAMES, StreamHandle, StreamPool};
pub use voice::{Voice, VoiceKind};
