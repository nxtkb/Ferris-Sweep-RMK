// Published 0.9.0 schema IDs. Keep old flash readable without rewriting any
// record on an ordinary boot. Each macro chunk has a fixed 32-byte encoding.
// A larger buffer can read all old chunks, but an older image must not
// mistake a larger store for the original. Other format changes need review.
pub(super) const fn identity(_peripheral: bool, bytes: usize, combo: usize, patterns: usize) -> (u32, u32) {
    core::assert!(combo == 4 && patterns == 8 && bytes >= 256 && bytes <= 8192 && bytes % 32 == 0);
    let original: u32 = 0x0b29_4e6e;
    let current = if bytes == 256 { original } else { original ^ 0xa500_0000 ^ bytes as u32 };
    (current, original)
}
