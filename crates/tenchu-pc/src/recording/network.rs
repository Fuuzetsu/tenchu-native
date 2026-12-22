//! Confirmed multiplayer inputs, replayable through the existing demo exporter.
use crate::netplay::{protocol::Configuration, rollback};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tenchu_assets::Result;
use tenchu_core::game::{Game, coop::Command};

#[derive(Clone, Serialize, Deserialize)]
pub struct Frame {
    pub commands: Vec<Command>,
    pub restart: bool,
    pub reset_flags: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Recording {
    pub format: u8,
    pub configuration: Configuration,
    pub names: Vec<String>,
    pub frames: Vec<Frame>,
    pub checksums: BTreeMap<usize, [u8; 32]>,
}

impl Recording {
    pub fn validate(&self) -> Result<()> {
        self.configuration.validate()?;
        let count = usize::from(self.configuration.players);
        if self.format != 1
            || self.names.len() != count
            || self.frames.len() > 9000
            || self.frames.iter().any(|f| f.commands.len() != count)
            || !self.checksums.contains_key(&0)
        {
            return Err("Invalid multiplayer recording".into());
        }
        Ok(())
    }

    pub fn verify(&self, frame: usize, game: &mut Game) -> Result<()> {
        if let Some(expected) = self.checksums.get(&frame) {
            let snapshot = rollback::capture(game, &mut crate::rewind::Recorder::default())?;
            if rollback::fingerprint(&snapshot)? != *expected {
                return Err(format!("Multiplayer recording differs at frame {frame}"));
            }
        }
        Ok(())
    }
}

impl Frame {
    pub fn advance(&self, game: &mut Game, initial: &crate::rewind::Snapshot) -> Result<()> {
        if self.restart {
            *game = initial.decode()?;
        }
        if self.reset_flags {
            game.reset_arena_flags();
        }
        game.step_coop(&self.commands)
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub struct Capture {
    pub recording: Recording,
    path: std::path::PathBuf,
    flushed: usize,
}

#[cfg(not(target_arch = "wasm32"))]
impl Capture {
    pub fn new(configuration: Configuration, names: &[String]) -> Result<Option<Self>> {
        let Some(directory) = std::env::var_os("TENCHU_NETWORK_RECORDING") else {
            return Ok(None);
        };
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let path = directory.join(format!("network-{time}-{}.json", std::process::id()));
        eprintln!("Recording confirmed network inputs: {}", path.display());
        Ok(Some(Self {
            recording: Recording {
                format: 1,
                configuration,
                names: names.to_vec(),
                frames: Vec::new(),
                checksums: BTreeMap::new(),
            },
            path,
            flushed: 0,
        }))
    }

    pub fn frame(&mut self, at: usize, frame: Frame) {
        if at < 9000 {
            self.recording.frames.truncate(at);
            self.recording.frames.push(frame);
            self.recording.checksums.retain(|&tick, _| tick <= at);
        }
    }

    pub fn checksum(&mut self, frame: usize, hash: [u8; 32]) {
        if frame <= 9000 {
            self.recording.checksums.insert(frame, hash);
        }
    }

    pub fn flush(&mut self, confirmed: i32) -> Result<()> {
        // Keep a complete, verified checkpoint at the end. Predicted inputs are
        // replaced on rollback and never included in the exported prefix.
        let end = self
            .recording
            .checksums
            .keys()
            .copied()
            .filter(|&f| f <= confirmed.max(0) as usize && f <= self.recording.frames.len())
            .max()
            .unwrap_or(0);
        if end < self.flushed + 30 {
            return Ok(());
        }
        let data = Recording {
            format: 1,
            configuration: self.recording.configuration.clone(),
            names: self.recording.names.clone(),
            frames: self.recording.frames[..end].to_vec(),
            checksums: self
                .recording
                .checksums
                .range(..=end)
                .map(|(&f, &hash)| (f, hash))
                .collect(),
        };
        let temporary = self.path.with_extension("tmp");
        std::fs::write(
            &temporary,
            serde_json::to_vec(&data).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(temporary, &self.path).map_err(|e| e.to_string())?;
        self.flushed = end;
        Ok(())
    }
}

pub struct Replay {
    pub recording: Recording,
    pub initial: crate::rewind::Snapshot,
    pub start: usize,
}

impl Replay {
    pub fn advance(&self, game: &mut Game, tick: u64) -> Result<()> {
        let frame = self.start + tick as usize;
        let input = self
            .recording
            .frames
            .get(frame)
            .ok_or("End of multiplayer recording")?;
        input.advance(game, &self.initial)?;
        self.recording.verify(frame + 1, game)
    }
}
