//! Release gate for the route-split web build (docs/web-release.md, "Route
//! splitting"): fails if two data symbols of the linked wasm share bytes.
//!
//! ```text
//! cargo run -p knotwork-studio --example split_check -- <target>/wasm32-unknown-unknown/wasm-release/knotwork-studio.wasm
//! ```
//!
//! dx's splitter (wasm-split-cli 0.7.10) zeroes the bytes of each data symbol
//! only a route module uses, in the main module, until that module loads. If
//! such a symbol overlaps one the main module uses — wasm-ld tail-merges
//! NUL-terminated constants such as `format!` templates — the main module's
//! constant reads as zeros at start-up (`format!` returns `""`; Dioxus
//! template paths go wrong). `build.rs` links the split build with `-O0`,
//! which turns that merging off; this check reads the linking section that
//! `--emit-relocs` keeps in the pre-split wasm and proves no overlap is left.
//!
//! Std only: a minimal reader of the `linking` custom section's symbol table
//! (tool-conventions Linking.md).

use std::process::ExitCode;

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, pos: 0 }
    }

    fn done(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn byte(&mut self) -> Result<u8, String> {
        let b = *self.bytes.get(self.pos).ok_or("unexpected end of wasm")?;
        self.pos += 1;
        Ok(b)
    }

    fn leb(&mut self) -> Result<u64, String> {
        let (mut value, mut shift) = (0u64, 0u32);
        loop {
            let b = self.byte()?;
            value |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(value);
            }
            shift += 7;
            if shift > 63 {
                return Err("LEB128 too long".into());
            }
        }
    }

    fn usize(&mut self) -> Result<usize, String> {
        usize::try_from(self.leb()?).map_err(|e| e.to_string())
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.pos.checked_add(n).filter(|e| *e <= self.bytes.len()).ok_or("unexpected end of wasm")?;
        let s = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    fn name(&mut self) -> Result<String, String> {
        let n = self.usize()?;
        Ok(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
}

/// A defined data symbol: segment, offset in the segment, size, name.
struct DataSym {
    segment: usize,
    offset: usize,
    size: usize,
    name: String,
}

const SYMTAB: u8 = 8;
const KIND_DATA: u8 = 1;
const KIND_SECTION: u8 = 3;
const UNDEFINED: u64 = 0x10;
const EXPLICIT_NAME: u64 = 0x40;

/// The defined, non-empty data symbols of the `linking` section.
fn data_symbols(wasm: &[u8]) -> Result<Vec<DataSym>, String> {
    if wasm.get(..4) != Some(b"\0asm") {
        return Err("not a wasm module".into());
    }
    let mut r = Reader::new(&wasm[8..]);
    while !r.done() {
        let id = r.byte()?;
        let len = r.usize()?;
        let mut section = Reader::new(r.take(len)?);
        if id != 0 || section.name()? != "linking" {
            continue;
        }
        let _version = section.leb()?;
        while !section.done() {
            let kind = section.byte()?;
            let len = section.usize()?;
            let mut sub = Reader::new(section.take(len)?);
            if kind != SYMTAB {
                continue;
            }
            let mut out = Vec::new();
            for _ in 0..sub.leb()? {
                let kind = sub.byte()?;
                let flags = sub.leb()?;
                match kind {
                    KIND_DATA => {
                        let name = sub.name()?;
                        if flags & UNDEFINED == 0 {
                            let (segment, offset, size) = (sub.usize()?, sub.usize()?, sub.usize()?);
                            if size > 0 {
                                out.push(DataSym { segment, offset, size, name });
                            }
                        }
                    }
                    KIND_SECTION => {
                        sub.leb()?;
                    }
                    _ => {
                        sub.leb()?;
                        if flags & UNDEFINED == 0 || flags & EXPLICIT_NAME != 0 {
                            sub.name()?;
                        }
                    }
                }
            }
            return Ok(out);
        }
    }
    Err("no `linking` symbol table: was the wasm linked with --emit-relocs (dx build --wasm-split)?".into())
}

/// Pairs of data symbols that share bytes, as report lines.
fn overlaps(mut syms: Vec<DataSym>) -> Vec<String> {
    syms.sort_by_key(|s| (s.segment, s.offset, s.size));
    let mut out = Vec::new();
    // The symbol reaching furthest so far in the current segment.
    let mut reach: Option<usize> = None;
    for (i, s) in syms.iter().enumerate() {
        if let Some(j) = reach {
            let p = &syms[j];
            if p.segment == s.segment && s.offset < p.offset + p.size {
                out.push(format!(
                    "segment {}: {} [{}..{}) overlaps {} [{}..{})",
                    s.segment,
                    s.name,
                    s.offset,
                    s.offset + s.size,
                    p.name,
                    p.offset,
                    p.offset + p.size
                ));
            }
        }
        if reach.is_none_or(|j| syms[j].segment != s.segment || s.offset + s.size > syms[j].offset + syms[j].size) {
            reach = Some(i);
        }
    }
    out
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: split_check <pre-split wasm>");
        return ExitCode::from(2);
    };
    let syms = match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| data_symbols(&b)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("split_check: {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let n = syms.len();
    let bad = overlaps(syms);
    if bad.is_empty() {
        println!("split_check: {n} data symbols, none share bytes");
        return ExitCode::SUCCESS;
    }
    for line in bad.iter().take(20) {
        eprintln!("  {line}");
    }
    eprintln!(
        "split_check: FAIL — {} of {n} data symbols share bytes with another; dx's splitter would zero live \
         constants in the main module (apps/studio/build.rs, docs/web-release.md)",
        bad.len()
    );
    ExitCode::FAILURE
}
