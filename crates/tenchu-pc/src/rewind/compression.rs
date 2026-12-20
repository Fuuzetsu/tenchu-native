//! One bounded job lets the next Xbox tick run while LZ4 compresses the
//! previous delta. No game state or renderer objects leave the main thread.
use super::Block;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use tenchu_assets::Result;

pub(super) struct Worker {
    input: SyncSender<Vec<u8>>,
    output: Receiver<(Block, Vec<u8>)>,
}
impl Worker {
    pub fn start() -> Option<Self> {
        let (input, requests) = sync_channel::<Vec<u8>>(1);
        let (responses, output) = sync_channel(1);
        std::thread::Builder::new()
            .name("rewind".into())
            .spawn(move || {
                for bytes in requests {
                    if responses.send((Block::compress(&bytes), bytes)).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self { input, output })
    }

    pub fn submit(&self, bytes: Vec<u8>) -> Result<usize> {
        let reserved = bytes.capacity() + lz4_flex::block::get_maximum_output_size(bytes.len());
        self.input
            .send(bytes)
            .map_err(|_| "Rewind compressor stopped")?;
        Ok(reserved)
    }

    pub fn finish(&self) -> Result<(Block, Vec<u8>)> {
        self.output
            .recv()
            .map_err(|_| "Rewind compressor stopped".into())
    }
}
