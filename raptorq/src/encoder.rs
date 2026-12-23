// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! The encoder of an object: its split into source blocks, the sub-blocks of each symbol, and the packets. This file
//! is in the Rust dialect, checked at run time and tested against the crate; the symbols themselves come from the
//! proved `block.rt`.

use crate::base::{int_div_ceil, partition, EncodingPacket, ObjectTransmissionInformation, PayloadId};
use crate::block;
use crate::params::Params;

/// The start and end of each source block in the object, as the crate computes them
pub fn calculate_block_offsets(data: &[u8], config: &ObjectTransmissionInformation) -> Vec<(usize, usize)> {
    let t = config.symbol_size() as u64;
    assert!(t != 0);
    let kt = int_div_ceil(config.transfer_length(), t);
    let (kl, ks, zl, zs) = partition(kt, config.source_blocks() as u32);
    let mut data_index = 0;
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < zl {
        let offset = kl as usize * config.symbol_size() as usize;
        blocks.push((data_index, data_index + offset));
        data_index += offset;
        i += 1;
    }
    let mut i = 0;
    while i < zs {
        let offset = ks as usize * config.symbol_size() as usize;
        if data_index + offset > data.len() {
            assert!(kt as usize * config.symbol_size() as usize > data.len());
        }
        blocks.push((data_index, data_index + offset));
        data_index += offset;
        i += 1;
    }
    blocks
}

/// The encoder of an object
#[derive(Clone)]
pub struct Encoder {
    config: ObjectTransmissionInformation,
    blocks: Vec<SourceBlockEncoder>,
}

impl Encoder {
    /// It panics as the crate does if data and config don't fit together.
    pub fn new(data: &[u8], config: ObjectTransmissionInformation) -> Encoder {
        let offsets = calculate_block_offsets(data, &config);
        let mut blocks = Vec::new();
        let mut i = 0;
        while i < offsets.len() {
            let (start, end) = offsets[i];
            let mut block = Vec::new();
            if end > data.len() {
                assert!(start <= data.len());
                let mut x = start;
                while x < data.len() {
                    block.push(data[x]);
                    x += 1;
                }
                while x < end {
                    block.push(0);
                    x += 1;
                }
            } else {
                assert!(start <= end);
                let mut x = start;
                while x < end {
                    block.push(data[x]);
                    x += 1;
                }
            }
            blocks.push(SourceBlockEncoder::new((i % 256) as u8, &config, &block));
            i += 1;
        }
        Encoder { config, blocks }
    }

    /// The encoder with the parameters of `ObjectTransmissionInformation::with_defaults`
    pub fn with_defaults(data: &[u8], maximum_transmission_unit: u16) -> Encoder {
        let config = ObjectTransmissionInformation::with_defaults(data.len() as u64, maximum_transmission_unit);
        Encoder::new(data, config)
    }

    pub fn get_config(&self) -> ObjectTransmissionInformation {
        self.config
    }

    /// The source packets of each block, then repair_packets_per_block repair packets of it
    pub fn get_encoded_packets(&self, repair_packets_per_block: u32) -> Vec<EncodingPacket> {
        let mut packets = Vec::new();
        let mut i = 0;
        while i < self.blocks.len() {
            let mut source = self.blocks[i].source_packets();
            packets.append(&mut source);
            let mut repair = self.blocks[i].repair_packets(0, repair_packets_per_block);
            packets.append(&mut repair);
            i += 1;
        }
        packets
    }

    pub fn get_block_encoders(&self) -> &Vec<SourceBlockEncoder> {
        &self.blocks
    }
}

/// The encoder of one source block: its source symbols, after the sub-blocks are interleaved, and its intermediate
/// symbols
#[derive(Clone)]
pub struct SourceBlockEncoder {
    source_block_id: u8,
    k: u32,
    t: usize,
    source_symbols: Vec<u8>,
    intermediate_symbols: Vec<u8>,
}

/// The symbols of a block: for sub-blocks, symbol i is the i-th piece of each sub-block, one after another
pub(crate) fn create_symbols(config: &ObjectTransmissionInformation, data: &[u8]) -> Vec<u8> {
    let symbol_size = config.symbol_size() as usize;
    assert!(symbol_size != 0);
    assert!(data.len() % symbol_size == 0);
    let symbol_count = data.len() / symbol_size;
    let mut symbols = Vec::new();
    if config.sub_blocks() > 1 {
        let alignment = config.symbol_alignment() as usize;
        assert!(alignment != 0);
        let mut x = 0;
        while x < data.len() {
            symbols.push(0);
            x += 1;
        }
        let (tl, ts, nl, ns) = partition((symbol_size / alignment) as u32, config.sub_blocks() as u32);
        let mut offset = 0;
        let mut symbol_offset = 0;
        let mut sub_block = 0;
        while sub_block < nl + ns {
            let bytes = if sub_block < nl { tl as usize * alignment } else { ts as usize * alignment };
            let mut symbol_index = 0;
            while symbol_index < symbol_count {
                let dest_start = symbol_index * symbol_size + symbol_offset;
                let mut b = 0;
                while b < bytes {
                    symbols[dest_start + b] = data[offset + b];
                    b += 1;
                }
                offset += bytes;
                symbol_index += 1;
            }
            symbol_offset += bytes;
            sub_block += 1;
        }
        assert!(offset == data.len());
    } else {
        let mut x = 0;
        while x < data.len() {
            symbols.push(data[x]);
            x += 1;
        }
    }
    symbols
}

impl SourceBlockEncoder {
    /// It panics if the block has more than 56403 symbols or isn't whole symbols.
    pub fn new(source_block_id: u8, config: &ObjectTransmissionInformation, data: &[u8]) -> SourceBlockEncoder {
        let source_symbols = create_symbols(config, data);
        let t = config.symbol_size() as usize;
        let k = source_symbols.len() / t;
        assert!(k <= 56403);
        let k = k as u32;
        assert!(t <= 65535 && source_symbols.len() == k as usize * t);
        let intermediate_symbols = match block::intermediate(k, t, &source_symbols) {
            Some(c) => c,
            None => {
                assert!(false);
                Vec::new()
            }
        };
        SourceBlockEncoder { source_block_id, k, t, source_symbols, intermediate_symbols }
    }

    /// Packet i carries source symbol i
    pub fn source_packets(&self) -> Vec<EncodingPacket> {
        let mut packets = Vec::new();
        let mut i = 0;
        while i < self.k as usize {
            let mut data = Vec::new();
            let mut b = 0;
            while b < self.t {
                data.push(self.source_symbols[i * self.t + b]);
                b += 1;
            }
            packets.push(EncodingPacket::new(PayloadId::new(self.source_block_id, i as u32), data));
            i += 1;
        }
        packets
    }

    /// The repair packets with encoding symbol ids K + start_repair_symbol_id onwards
    pub fn repair_packets(&self, start_repair_symbol_id: u32, packets: u32) -> Vec<EncodingPacket> {
        assert!(self.k <= 56403);
        let prm = Params::new(self.k);
        assert!(self.intermediate_symbols.len() == prm.l as usize * self.t);
        let mut result = Vec::new();
        let mut i = 0;
        while i < packets {
            let isi = start_repair_symbol_id + prm.k_prime + i;
            let data = block::symbol(&prm, &self.intermediate_symbols, self.t, isi);
            result.push(EncodingPacket::new(PayloadId::new(self.source_block_id, self.k + start_repair_symbol_id + i), data));
            i += 1;
        }
        result
    }
}
