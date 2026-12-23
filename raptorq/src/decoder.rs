// Copyright 2026 The raptorq-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! The decoder of an object: the packets of each source block, and the object again once every block is decoded.
//! This file is in the Rust dialect, checked at run time and tested against the crate; each block is decoded by the
//! proved `block.rt`.

use crate::base::{int_div_ceil, partition, EncodingPacket, ObjectTransmissionInformation};
use crate::block;

/// The decoder of an object
pub struct Decoder {
    config: ObjectTransmissionInformation,
    block_decoders: Vec<SourceBlockDecoder>,
    blocks: Vec<Option<Vec<u8>>>,
}

impl Decoder {
    pub fn new(config: ObjectTransmissionInformation) -> Decoder {
        let t = config.symbol_size() as u64;
        assert!(t != 0);
        let kt = int_div_ceil(config.transfer_length(), t);
        let (kl, ks, zl, zs) = partition(kt, config.source_blocks() as u32);
        let mut decoders = Vec::new();
        let mut blocks = Vec::new();
        let mut i = 0;
        while i < zl + zs {
            let symbols = if i < zl { kl } else { ks };
            decoders.push(SourceBlockDecoder::new((i % 256) as u8, &config, symbols as u64 * t));
            blocks.push(None);
            i += 1;
        }
        Decoder { config, block_decoders: decoders, blocks }
    }

    /// Takes a packet, and gives the object once every source block can be decoded
    pub fn decode(&mut self, packet: EncodingPacket) -> Option<Vec<u8>> {
        self.add_new_packet(packet);
        self.get_result()
    }

    pub fn add_new_packet(&mut self, packet: EncodingPacket) {
        let block_number = packet.payload_id.source_block_number() as usize;
        assert!(block_number < self.blocks.len());
        if self.blocks[block_number].is_none() {
            let mut one = Vec::new();
            one.push(packet);
            self.blocks[block_number] = self.block_decoders[block_number].decode(one);
        }
    }

    pub fn get_result(&self) -> Option<Vec<u8>> {
        let mut result = Vec::new();
        let mut i = 0;
        while i < self.blocks.len() {
            match &self.blocks[i] {
                Some(block) => {
                    let mut x = 0;
                    while x < block.len() {
                        result.push(block[x]);
                        x += 1;
                    }
                }
                None => return None,
            }
            i += 1;
        }
        let length = self.config.transfer_length();
        if (result.len() as u64) > length {
            result.truncate(length as usize);
        }
        Some(result)
    }
}

/// The decoder of one source block
pub struct SourceBlockDecoder {
    source_block_id: u8,
    symbol_size: u16,
    num_sub_blocks: u16,
    symbol_alignment: u8,
    source_block_symbols: u32,
    // The encoding symbol ids received, in order, and their symbols one after another
    esis: Vec<u32>,
    datas: Vec<u8>,
    // The ids received, sorted
    seen: Vec<u32>,
    source_count: u32,
}

impl SourceBlockDecoder {
    pub fn new(source_block_id: u8, config: &ObjectTransmissionInformation, block_length: u64) -> SourceBlockDecoder {
        let t = config.symbol_size() as u64;
        assert!(t != 0);
        SourceBlockDecoder {
            source_block_id,
            symbol_size: config.symbol_size(),
            num_sub_blocks: config.sub_blocks(),
            symbol_alignment: config.symbol_alignment(),
            source_block_symbols: int_div_ceil(block_length, t),
            esis: Vec::new(),
            datas: Vec::new(),
            seen: Vec::new(),
            source_count: 0,
        }
    }

    // Whether esi is new, which then is recorded
    fn insert(&mut self, esi: u32) -> bool {
        let mut lo = 0;
        let mut hi = self.seen.len();
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.seen[mid] < esi {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo < self.seen.len() && self.seen[lo] == esi {
            return false;
        }
        self.seen.insert(lo, esi);
        true
    }

    // Symbol i of the block put back in its sub-blocks
    fn unpack_sub_blocks(&self, result: &mut Vec<u8>, symbol: &[u8], symbol_index: usize) {
        let alignment = self.symbol_alignment as usize;
        assert!(alignment != 0);
        let (tl, ts, nl, ns) = partition((self.symbol_size as usize / alignment) as u32, self.num_sub_blocks as u32);
        let mut symbol_offset = 0;
        let mut sub_block_offset = 0;
        let mut sub_block = 0;
        while sub_block < nl + ns {
            let bytes = if sub_block < nl { tl as usize * alignment } else { ts as usize * alignment };
            let start = sub_block_offset + bytes * symbol_index;
            let mut b = 0;
            while b < bytes {
                result[start + b] = symbol[symbol_offset + b];
                b += 1;
            }
            symbol_offset += bytes;
            sub_block_offset += bytes * self.source_block_symbols as usize;
            sub_block += 1;
        }
    }

    /// Takes packets of this block, and gives the block once it can be decoded
    pub fn decode(&mut self, packets: Vec<EncodingPacket>) -> Option<Vec<u8>> {
        let t = self.symbol_size as usize;
        let mut i = 0;
        while i < packets.len() {
            let id = packets[i].payload_id;
            assert!(id.source_block_number() == self.source_block_id);
            let esi = id.encoding_symbol_id();
            if self.insert(esi) {
                let data = packets[i].data();
                assert!(data.len() >= t);
                self.esis.push(esi);
                let mut b = 0;
                while b < t {
                    self.datas.push(data[b]);
                    b += 1;
                }
                if esi < self.source_block_symbols {
                    self.source_count += 1;
                }
            }
            i += 1;
        }
        let k = self.source_block_symbols;
        if self.seen.len() < k as usize {
            return None;
        }
        assert!(k <= 56403 && t <= 65535 && self.datas.len() == self.esis.len() * t);
        assert!(block::all_small(&self.esis));
        let symbols = block::decode(k, t, &self.esis, &self.datas)?;
        if self.num_sub_blocks <= 1 {
            return Some(symbols);
        }
        let mut result = Vec::new();
        let mut x = 0;
        while x < symbols.len() {
            result.push(0);
            x += 1;
        }
        let mut s = 0;
        while s < k as usize {
            let mut symbol = Vec::new();
            let mut b = 0;
            while b < t {
                symbol.push(symbols[s * t + b]);
                b += 1;
            }
            self.unpack_sub_blocks(&mut result, &symbol, s);
            s += 1;
        }
        Some(result)
    }
}
