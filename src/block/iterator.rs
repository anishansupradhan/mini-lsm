// Copyright (c) 2022-2026 Alex Chi Z
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License. 

use std::sync::Arc;

use crate::key::{KeySlice, KeyVec};
use bytes::Buf;

use super::Block;


/// Iterates on a block.
pub struct BlockIterator {
    /// The internal `Block`, wrapped by an `Arc`
    block: Arc<Block>,
    /// The current key, empty represents the iterator is invalid
    key: KeyVec,
    /// the current value range in the block.data, corresponds to the current key
    value_range: (usize, usize),
    /// Current index of the key-value pair, should be in range of [0, num_of_elements)
    idx: usize,
    /// The first key in the block
    first_key: KeyVec,
}

impl BlockIterator {
    fn new(block: Arc<Block>) -> Self {
        Self {
            block,
            key: KeyVec::new(),
            value_range: (0, 0),
            idx: 0,
            first_key: KeyVec::new(),
        }
    }

    /// Creates a block iterator and seek to the first entry.
    pub fn create_and_seek_to_first(block: Arc<Block>) -> Self {
        let mut b = Self::new(block);
        b.seek_to_first();
        b
    }

    /// Creates a block iterator and seek to the first key that >= `key`.
    pub fn create_and_seek_to_key(block: Arc<Block>, key: KeySlice) -> Self {
        let mut b = Self::new(block);
        b.seek_to_key(key);
        b
    }

    /// Returns the key of the current entry.
    pub fn key(&self) -> KeySlice<'_> {
        self.key.as_key_slice()
    }

    /// Returns the value of the current entry.
    pub fn value(&self) -> &[u8] {
        &self.block.data[self.value_range.0..self.value_range.1]
    }

    /// Returns true if the iterator is valid.
    /// Note: You may want to make use of `key`
    pub fn is_valid(&self) -> bool {
        if self.key.is_empty(){

            return false
        }
        true
    }

    fn set_key_value(&mut self, idx: usize) { 
        if idx >= self.block.offsets.len(){
            self.key.clear();
            return
        }
        let start = self.block.offsets[idx] as usize;
        let len = (&self.block.data[start..]).get_u16() as usize; // use & for a borrow to slices
        self.key.set_from_slice(KeySlice::from_slice(&self.block.data[start+2..start+len+2]));

        let val_len = (&self.block.data[start+len+2..]).get_u16() as usize; // use & for address to slices
        self.value_range.0 = start+len+2+2;
        self.value_range.1 = self.value_range.0 + val_len;
        self.idx = idx;
    }

    /// Seeks to the first key in the block.
    pub fn seek_to_first(&mut self) {
        self.set_key_value(0)
    }

    /// Move to the next key in the block.
    pub fn next(&mut self) {
        self.set_key_value(self.idx+1)
    }

    /// Seek to the first key that >= `key`.
    /// Note: You should assume the key-value pairs in the block are sorted when being added by
    /// callers.
    pub fn seek_to_key(&mut self, key: KeySlice) { // TODO: maybe do a binary search for the idx
        let length = self.block.offsets.len();
        for i in 0..length { 
            self.set_key_value(i);
            if self.key.raw_ref() >= key.raw_ref(){
                return 
            }
        } 
        self.key.clear();
    }
}
