#![allow(unused)]
pub struct BufferReader<'a, T> {
    buffer: &'a [T],
    pub cursor: usize,
}

impl<'a, T> BufferReader<'a, T> {
    pub fn new(buffer: &'a [T]) -> Self {
        Self { buffer, cursor: 0 }
    }

    pub fn slice_to_cursor(&self, start: usize) -> &'a [T] {
        &self.buffer[start..self.cursor]
    }

    pub fn is_eof(&self) -> bool {
        self.cursor >= self.buffer.len()
    }
    
    pub fn read(&mut self) -> Option<&T> {
        if self.is_eof() { return None; };

        let item = &self.buffer[self.cursor];
        self.cursor += 1;

        Some(item)
    }
    
    pub fn peek(&self) -> Option<&T> {
        if self.is_eof() { return None };
        Some(&self.buffer[self.cursor])
    }

    pub fn peek_next(&self) -> Option<&T> {
        if self.cursor + 1 >= self.buffer.len() { return None };
        Some(&self.buffer[self.cursor + 1])
    }

    pub fn peek_back(&self) -> Option<&T> {
        if self.cursor == 0 { return None };
        Some(&self.buffer[self.cursor - 1])
    }

    pub fn matches(&mut self, expected: impl PartialEq<T>) -> bool {
        if self.is_eof() { return false };

        let Some(next) = self.peek() else { return false };
        if expected != *next { return false };

        self.cursor += 1;
        true
    }

    pub fn skip_until(&mut self, target: impl PartialEq<T>) -> bool {
        while !self.is_eof() {
            if self.read().map_or(false, |e| { target == *e }) { return true; };
        }

        false
    }
}
