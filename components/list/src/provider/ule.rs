// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[cfg(target_endian = "little")]
use crate::provider::SerdeDFA;
use crate::provider::{
    ConditionalListJoinerPattern, ListFormatterPatterns, ListJoinerPattern, SpecialCasePattern,
};
use core::fmt;
use icu_provider::prelude::*;
use icu_provider::ule::MaybeAsVarULE;
#[cfg(feature = "datagen")]
use icu_provider::ule::MaybeEncodeAsVarULE;
use zerovec::VarZeroCow;
#[cfg(feature = "datagen")]
use zerovec::ule::EncodeAsVarULE;
use zerovec::ule::{UleError, VarULE};

const FLAG_HAS_START: u8 = 1 << 0;
const FLAG_HAS_PAIR: u8 = 1 << 1;
const FLAG_START_HAS_AFFIX: u8 = 1 << 2;
const FLAG_END_HAS_AFFIX: u8 = 1 << 3;
const FLAG_PAIR_HAS_AFFIX: u8 = 1 << 4;
const FLAG_END_HAS_SPECIAL: u8 = 1 << 5;
const FLAG_PAIR_HAS_SPECIAL: u8 = 1 << 6;
const FLAG_HAS_PREFIX: u8 = 1 << 7;

const SC_FLAG_HAS_AFFIX: u8 = 1 << 0;

/// Compact [`VarULE`] encoding of [`ListFormatterPatterns`] used by baked
/// [`DataForVarULEs`](icu_provider::baked::zerotrie::DataForVarULEs) storage.
///
/// Wire format (all integers canonical unsigned LEB128 unless noted):
/// 1. `flags: u8` (`FLAG_*` bitmask).
/// 2. Optional joiner index bytes for `start`, `end.default`, and `pair.default` when their
///    `*_HAS_AFFIX` bit is set (`[index_0: u8, index_1: u8]` if `FLAG_HAS_PREFIX`, else
///    `[index_1: u8]`).
/// 3. Optional special-case headers for `end` (`FLAG_END_HAS_SPECIAL`) and `pair`
///    (`FLAG_PAIR_HAS_SPECIAL`): `sc_flags: u8` (`SC_FLAG_HAS_AFFIX` bit only), optional pattern
///    affix indices, `dfa_len: varint`, and little-endian `regex_automata::dfa::sparse::DFA`
///    bytes. On big-endian targets, [`ZeroFrom`](zerofrom::ZeroFrom) drops special cases to
///    `None`, matching [`SerdeDFA`](crate::provider::SerdeDFA)'s binary deserialization behavior.
/// 4. `(K - 1)` varint byte lengths for the `K` present UTF-8 strings (`middle`, `end.default`,
///    and optional `start`, `pair.default`, `end.special_case`, `pair.special_case` in that
///    order); the final string consumes the remainder of the slice.
///
/// Common patterns (`start == middle`, `pair == None`, no special cases, no affixes) encode as
/// `1 + 1 + middle.len() + end.len()` bytes (e.g., 9 bytes for German `", "` / `" und "`).
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. While the serde representation of data structs is guaranteed
/// to be stable, their Rust representation might not be. Use with caution.
/// </div>
#[derive(PartialEq, Eq)]
#[repr(transparent)]
pub struct ListFormatterPatternsULE {
    // Safety invariant: `bytes` passed `validate_bytes`, so `parse_raw(&self.bytes)` returns
    // `Some`, every string slice is valid UTF-8, every joiner's `index_0` and `index_1` lie on
    // UTF-8 char boundaries with `index_0 <= index_1 <= len <= u8::MAX`, and on little-endian
    // targets every special case's `dfa_bytes` slice is a valid sparse DFA.
    bytes: [u8],
}

impl fmt::Debug for ListFormatterPatternsULE {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ListFormatterPatternsULE")
            .field(&&self.bytes)
            .finish()
    }
}

struct ParsedSpecial<'a> {
    #[cfg_attr(target_endian = "big", expect(dead_code))]
    dfa_bytes: &'a [u8],
    affix: Option<(u8, u8)>,
    pattern: &'a [u8],
}

type ParsedJoiner<'a> = (&'a [u8], Option<(u8, u8)>);

struct ParsedRaw<'a> {
    flags: u8,
    middle: &'a [u8],
    start: Option<ParsedJoiner<'a>>,
    end: ParsedJoiner<'a>,
    end_special: Option<ParsedSpecial<'a>>,
    pair: Option<ParsedJoiner<'a>>,
    pair_special: Option<ParsedSpecial<'a>>,
}

#[inline]
fn take_u8(input: &mut &[u8]) -> Option<u8> {
    let (&first, rest) = input.split_first()?;
    *input = rest;
    Some(first)
}

#[inline]
fn take_slice<'a>(input: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    let (head, rest) = input.split_at_checked(len)?;
    *input = rest;
    Some(head)
}

/// Reads a canonical unsigned LEB128 `usize` (rejects overlong encodings and overflow).
fn take_varint(input: &mut &[u8]) -> Option<usize> {
    let mut value: usize = 0;
    let mut shift: u32 = 0;
    loop {
        let byte = take_u8(input)?;
        let low = (byte & 0x7F) as usize;
        if byte & 0x80 == 0 && shift > 0 && low == 0 {
            return None;
        }
        let shifted = low.checked_shl(shift)?;
        if shifted >> shift != low {
            return None;
        }
        value |= shifted;
        if byte & 0x80 == 0 {
            return Some(value);
        }
        shift = shift.checked_add(7)?;
    }
}

#[inline]
fn take_affix(input: &mut &[u8], has_prefix: bool) -> Option<(u8, u8)> {
    let index_0 = if has_prefix { take_u8(input)? } else { 0 };
    let index_1 = take_u8(input)?;
    Some((index_0, index_1))
}

type ParsedSpecialHeader<'a> = (&'a [u8], Option<(u8, u8)>);

fn take_special_header<'a>(
    input: &mut &'a [u8],
    has_prefix: bool,
) -> Option<ParsedSpecialHeader<'a>> {
    let sc_flags = take_u8(input)?;
    if sc_flags & !SC_FLAG_HAS_AFFIX != 0 {
        return None;
    }
    let affix = if sc_flags & SC_FLAG_HAS_AFFIX != 0 {
        Some(take_affix(input, has_prefix)?)
    } else {
        None
    };
    let dfa_len = take_varint(input)?;
    let dfa_bytes = take_slice(input, dfa_len)?;
    Some((dfa_bytes, affix))
}

// # Safety-usable invariant
// Parses `bytes` structurally into its header fields and sub-slices covering the entire buffer.
// Callers of `validate_bytes` additionally verify UTF-8, char-boundary indices, canonical flags,
// and sparse DFA validity.
fn parse_raw<'a>(mut input: &'a [u8]) -> Option<ParsedRaw<'a>> {
    let flags = take_u8(&mut input)?;
    let has_start = flags & FLAG_HAS_START != 0;
    let has_pair = flags & FLAG_HAS_PAIR != 0;
    let start_has_affix = flags & FLAG_START_HAS_AFFIX != 0;
    let end_has_affix = flags & FLAG_END_HAS_AFFIX != 0;
    let pair_has_affix = flags & FLAG_PAIR_HAS_AFFIX != 0;
    let end_has_special = flags & FLAG_END_HAS_SPECIAL != 0;
    let pair_has_special = flags & FLAG_PAIR_HAS_SPECIAL != 0;
    let has_prefix = flags & FLAG_HAS_PREFIX != 0;

    if (start_has_affix && !has_start) || ((pair_has_affix || pair_has_special) && !has_pair) {
        return None;
    }

    let start_affix = if start_has_affix {
        Some(take_affix(&mut input, has_prefix)?)
    } else {
        None
    };
    let end_affix = if end_has_affix {
        Some(take_affix(&mut input, has_prefix)?)
    } else {
        None
    };
    let pair_affix = if pair_has_affix {
        Some(take_affix(&mut input, has_prefix)?)
    } else {
        None
    };

    let end_sc_hdr = if end_has_special {
        Some(take_special_header(&mut input, has_prefix)?)
    } else {
        None
    };
    let pair_sc_hdr = if pair_has_special {
        Some(take_special_header(&mut input, has_prefix)?)
    } else {
        None
    };

    let str_count = 2usize
        + usize::from(has_start)
        + usize::from(has_pair)
        + usize::from(end_has_special)
        + usize::from(pair_has_special);

    let mut lens = [0usize; 6];
    let mut read_idx = 0usize;
    while read_idx < str_count - 1 {
        *lens.get_mut(read_idx)? = take_varint(&mut input)?;
        read_idx += 1;
    }

    let mut cur = 0usize;
    let mut next_str = |rest: &mut &'a [u8]| -> Option<&'a [u8]> {
        let out = if cur + 1 == str_count {
            let tail = *rest;
            *rest = &[];
            tail
        } else {
            let len = *lens.get(cur)?;
            take_slice(rest, len)?
        };
        cur += 1;
        Some(out)
    };

    let middle = next_str(&mut input)?;
    let end_str = next_str(&mut input)?;
    let start = if has_start {
        Some((next_str(&mut input)?, start_affix))
    } else {
        None
    };
    let pair = if has_pair {
        Some((next_str(&mut input)?, pair_affix))
    } else {
        None
    };
    let end_special = if let Some((dfa_bytes, affix)) = end_sc_hdr {
        Some(ParsedSpecial {
            dfa_bytes,
            affix,
            pattern: next_str(&mut input)?,
        })
    } else {
        None
    };
    let pair_special = if let Some((dfa_bytes, affix)) = pair_sc_hdr {
        Some(ParsedSpecial {
            dfa_bytes,
            affix,
            pattern: next_str(&mut input)?,
        })
    } else {
        None
    };

    Some(ParsedRaw {
        flags,
        middle,
        start,
        end: (end_str, end_affix),
        end_special,
        pair,
        pair_special,
    })
}

fn validate_joiner(bytes: &[u8], affix: Option<(u8, u8)>, saw_prefix: &mut bool) -> Option<()> {
    let s = core::str::from_utf8(bytes).ok()?;
    let (idx0, idx1) = match affix {
        Some((i0, i1)) => {
            if i0 == 0 && usize::from(i1) == s.len() {
                return None;
            }
            if i0 != 0 {
                *saw_prefix = true;
            }
            (usize::from(i0), usize::from(i1))
        }
        None => {
            if s.len() > usize::from(u8::MAX) {
                return None;
            }
            (0, s.len())
        }
    };
    if idx0 <= idx1 && idx1 <= s.len() && s.is_char_boundary(idx0) && s.is_char_boundary(idx1) {
        Some(())
    } else {
        None
    }
}

fn validate_special(sc: &ParsedSpecial<'_>, saw_prefix: &mut bool) -> Option<()> {
    validate_joiner(sc.pattern, sc.affix, saw_prefix)?;
    #[cfg(target_endian = "little")]
    regex_automata::dfa::sparse::DFA::from_bytes(sc.dfa_bytes).ok()?;
    Some(())
}

// SAFETY: `ListFormatterPatternsULE` is `#[repr(transparent)]` over `[u8]` (1-byte aligned, no
// padding or uninitialized bytes). `validate_bytes` checks every byte of the slice, rejects
// non-canonical flags/varints/affixes so byte equality equals semantic equality, and
// `from_bytes_unchecked` returns a transparent pointer cast to the exact same slice.
unsafe impl VarULE for ListFormatterPatternsULE {
    fn validate_bytes(bytes: &[u8]) -> Result<(), UleError> {
        let err = || UleError::parse::<Self>();
        let parsed = parse_raw(bytes).ok_or_else(err)?;
        core::str::from_utf8(parsed.middle).map_err(|_| err())?;
        let mut saw_prefix = false;
        if let Some((start_bytes, start_affix)) = parsed.start {
            validate_joiner(start_bytes, start_affix, &mut saw_prefix).ok_or_else(err)?;
            if start_affix.is_none() && start_bytes == parsed.middle {
                return Err(err());
            }
        } else if parsed.middle.len() > usize::from(u8::MAX) {
            return Err(err());
        }
        validate_joiner(parsed.end.0, parsed.end.1, &mut saw_prefix).ok_or_else(err)?;
        if let Some(ref sc) = parsed.end_special {
            validate_special(sc, &mut saw_prefix).ok_or_else(err)?;
        }
        if let Some((pair_bytes, pair_affix)) = parsed.pair {
            validate_joiner(pair_bytes, pair_affix, &mut saw_prefix).ok_or_else(err)?;
        }
        if let Some(ref sc) = parsed.pair_special {
            validate_special(sc, &mut saw_prefix).ok_or_else(err)?;
        }
        let has_prefix = parsed.flags & FLAG_HAS_PREFIX != 0;
        if has_prefix != saw_prefix {
            return Err(err());
        }
        Ok(())
    }

    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self {
        // SAFETY: `ListFormatterPatternsULE` is `#[repr(transparent)]` over `[u8]`, and the
        // caller guarantees `bytes` satisfies `validate_bytes`.
        unsafe { &*(bytes as *const [u8] as *const Self) }
    }
}

impl<'a> zerofrom::ZeroFrom<'a, ListFormatterPatternsULE> for ListFormatterPatterns<'a> {
    fn zero_from(other: &'a ListFormatterPatternsULE) -> Self {
        let parsed = match parse_raw(&other.bytes) {
            Some(parsed) => parsed,
            None => {
                debug_assert!(false, "ListFormatterPatternsULE invariant violated");
                // SAFETY: `ListFormatterPatternsULE`'s type invariant guarantees `validate_bytes`
                // accepted `&other.bytes`, which calls `parse_raw` and requires `Some`.
                unsafe { core::hint::unreachable_unchecked() }
            }
        };

        let make_str = |bytes: &'a [u8]| -> VarZeroCow<'a, str> {
            // SAFETY: `ListFormatterPatternsULE`'s type invariant guarantees every string slice
            // returned by `parse_raw` passed `core::str::from_utf8`.
            unsafe { VarZeroCow::from_bytes_unchecked(bytes) }
        };

        let make_joiner = |bytes: &'a [u8], affix: Option<(u8, u8)>| -> ListJoinerPattern<'a> {
            let (index_0, index_1) = affix.unwrap_or((0, bytes.len() as u8));
            ListJoinerPattern {
                string: make_str(bytes),
                index_0,
                index_1,
            }
        };

        #[cfg(target_endian = "little")]
        let make_special = |sc: ParsedSpecial<'a>| -> Option<SpecialCasePattern<'a>> {
            // SAFETY: `validate_bytes` verified `DFA::from_bytes(sc.dfa_bytes).is_ok()` on
            // little-endian targets.
            let condition = unsafe { SerdeDFA::from_dfa_bytes_unchecked(sc.dfa_bytes) };
            Some(SpecialCasePattern {
                condition,
                pattern: make_joiner(sc.pattern, sc.affix),
            })
        };
        #[cfg(target_endian = "big")]
        let make_special = |_sc: ParsedSpecial<'a>| -> Option<SpecialCasePattern<'a>> {
            // Sparse DFAs are stored as little-endian bytes; match `SerdeDFA::maybe_deserialize`
            // by dropping special cases on big-endian targets.
            None
        };

        let middle = make_str(parsed.middle);
        let start = match parsed.start {
            Some((bytes, affix)) => make_joiner(bytes, affix),
            None => make_joiner(parsed.middle, None),
        };
        let end = ConditionalListJoinerPattern {
            default: make_joiner(parsed.end.0, parsed.end.1),
            special_case: parsed.end_special.and_then(make_special),
        };
        let pair = parsed
            .pair
            .map(|(bytes, affix)| ConditionalListJoinerPattern {
                default: make_joiner(bytes, affix),
                special_case: parsed.pair_special.and_then(make_special),
            });

        ListFormatterPatterns {
            start,
            middle,
            end,
            pair,
        }
    }
}

impl MaybeAsVarULE for ListFormatterPatterns<'_> {
    type EncodedStruct = ListFormatterPatternsULE;
}

#[cfg(feature = "datagen")]
impl MaybeEncodeAsVarULE for ListFormatterPatterns<'_> {
    type EncodeableStruct<'b>
        = &'b Self
    where
        Self: 'b;

    fn maybe_as_encodeable<'b>(&'b self) -> Option<Self::EncodeableStruct<'b>> {
        Some(self)
    }
}

#[cfg(feature = "datagen")]
fn varint_len(mut value: usize) -> usize {
    let mut len = 1;
    while value >= 0x80 {
        value >>= 7;
        len += 1;
    }
    len
}

#[cfg(feature = "datagen")]
fn write_varint(dst: &mut [u8], pos: &mut usize, mut value: usize) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        if let Some(slot) = dst.get_mut(*pos) {
            *slot = byte;
        }
        *pos += 1;
        if value == 0 {
            break;
        }
    }
}

#[cfg(feature = "datagen")]
fn joiner_has_affix(j: &ListJoinerPattern<'_>) -> bool {
    j.index_0 != 0 || usize::from(j.index_1) != j.string.len()
}

#[cfg(feature = "datagen")]
fn special_header_len(sc: &SpecialCasePattern<'_>, has_prefix: bool) -> usize {
    let mut len = 1; // sc_flags
    if joiner_has_affix(&sc.pattern) {
        len += if has_prefix { 2 } else { 1 };
    }
    let dfa_len = sc.condition.deref().write_to_len();
    len + varint_len(dfa_len) + dfa_len
}

#[cfg(feature = "datagen")]
fn compute_flags(p: &ListFormatterPatterns<'_>) -> (u8, bool) {
    let start_has_affix_raw = joiner_has_affix(&p.start);
    let has_start = start_has_affix_raw || *p.start.string != *p.middle;
    let start_has_affix = has_start && start_has_affix_raw;
    let end_has_affix = joiner_has_affix(&p.end.default);
    let has_pair = p.pair.is_some();
    let pair_has_affix = p
        .pair
        .as_ref()
        .is_some_and(|pair| joiner_has_affix(&pair.default));
    let end_has_special = p.end.special_case.is_some();
    let pair_has_special = p
        .pair
        .as_ref()
        .is_some_and(|pair| pair.special_case.is_some());

    let has_prefix = (start_has_affix && p.start.index_0 != 0)
        || (end_has_affix && p.end.default.index_0 != 0)
        || p.pair
            .as_ref()
            .is_some_and(|pair| pair_has_affix && pair.default.index_0 != 0)
        || p.end
            .special_case
            .as_ref()
            .is_some_and(|sc| sc.pattern.index_0 != 0)
        || p.pair
            .as_ref()
            .and_then(|pair| pair.special_case.as_ref())
            .is_some_and(|sc| sc.pattern.index_0 != 0);

    let mut flags = 0u8;
    if has_start {
        flags |= FLAG_HAS_START;
    }
    if has_pair {
        flags |= FLAG_HAS_PAIR;
    }
    if start_has_affix {
        flags |= FLAG_START_HAS_AFFIX;
    }
    if end_has_affix {
        flags |= FLAG_END_HAS_AFFIX;
    }
    if pair_has_affix {
        flags |= FLAG_PAIR_HAS_AFFIX;
    }
    if end_has_special {
        flags |= FLAG_END_HAS_SPECIAL;
    }
    if pair_has_special {
        flags |= FLAG_PAIR_HAS_SPECIAL;
    }
    if has_prefix {
        flags |= FLAG_HAS_PREFIX;
    }
    (flags, has_prefix)
}

#[cfg(feature = "datagen")]
fn collect_strings<'a>(p: &'a ListFormatterPatterns<'a>, flags: u8) -> ([&'a [u8]; 6], usize) {
    let mut out: [&'a [u8]; 6] = [
        p.middle.as_bytes(),
        p.end.default.string.as_bytes(),
        &[],
        &[],
        &[],
        &[],
    ];
    let mut n = 2;
    if flags & FLAG_HAS_START != 0 {
        if let Some(slot) = out.get_mut(n) {
            *slot = p.start.string.as_bytes();
        }
        n += 1;
    }
    if let Some(ref pair) = p.pair {
        if let Some(slot) = out.get_mut(n) {
            *slot = pair.default.string.as_bytes();
        }
        n += 1;
    }
    if let Some(ref sc) = p.end.special_case {
        if let Some(slot) = out.get_mut(n) {
            *slot = sc.pattern.string.as_bytes();
        }
        n += 1;
    }
    if let Some(sc) = p.pair.as_ref().and_then(|pair| pair.special_case.as_ref()) {
        if let Some(slot) = out.get_mut(n) {
            *slot = sc.pattern.string.as_bytes();
        }
        n += 1;
    }
    (out, n)
}

// SAFETY: Delegates directly to `ListFormatterPatterns`'s `EncodeAsVarULE` impl.
#[cfg(feature = "datagen")]
unsafe impl EncodeAsVarULE<ListFormatterPatternsULE> for &ListFormatterPatterns<'_> {
    fn encode_var_ule_as_slices<R>(&self, f: impl FnOnce(&[&[u8]]) -> R) -> R {
        (**self).encode_var_ule_as_slices(f)
    }

    fn encode_var_ule_len(&self) -> usize {
        (**self).encode_var_ule_len()
    }

    fn encode_var_ule_write(&self, dst: &mut [u8]) {
        (**self).encode_var_ule_write(dst)
    }
}

// SAFETY: `encode_var_ule_len` computes the exact byte count written by `encode_var_ule_write`,
// and `encode_var_ule_write` initializes every byte of `dst` with a canonical encoding accepted
// by `ListFormatterPatternsULE::validate_bytes`.
#[cfg(feature = "datagen")]
unsafe impl EncodeAsVarULE<ListFormatterPatternsULE> for ListFormatterPatterns<'_> {
    fn encode_var_ule_as_slices<R>(&self, _: impl FnOnce(&[&[u8]]) -> R) -> R {
        // Unreachable because `encode_var_ule_len` and `encode_var_ule_write` are provided.
        unreachable!()
    }

    fn encode_var_ule_len(&self) -> usize {
        let (flags, has_prefix) = compute_flags(self);
        let affix_size = if has_prefix { 2 } else { 1 };
        let mut len = 1; // flags
        if flags & FLAG_START_HAS_AFFIX != 0 {
            len += affix_size;
        }
        if flags & FLAG_END_HAS_AFFIX != 0 {
            len += affix_size;
        }
        if flags & FLAG_PAIR_HAS_AFFIX != 0 {
            len += affix_size;
        }
        if let Some(ref sc) = self.end.special_case {
            len += special_header_len(sc, has_prefix);
        }
        if let Some(sc) = self.pair.as_ref().and_then(|p| p.special_case.as_ref()) {
            len += special_header_len(sc, has_prefix);
        }
        let (strs, n) = collect_strings(self, flags);
        for (i, s) in strs.iter().take(n).enumerate() {
            if i + 1 < n {
                len += varint_len(s.len());
            }
            len += s.len();
        }
        len
    }

    fn encode_var_ule_write(&self, dst: &mut [u8]) {
        let (flags, has_prefix) = compute_flags(self);
        let mut pos = 0usize;
        let write_byte = |buf: &mut [u8], p: &mut usize, b: u8| {
            if let Some(slot) = buf.get_mut(*p) {
                *slot = b;
            }
            *p += 1;
        };
        let write_slice = |buf: &mut [u8], p: &mut usize, src: &[u8]| {
            if let Some(target) = buf.get_mut(*p..*p + src.len()) {
                target.copy_from_slice(src);
            }
            *p += src.len();
        };
        let write_affix = |buf: &mut [u8], p: &mut usize, j: &ListJoinerPattern<'_>| {
            if has_prefix {
                write_byte(buf, p, j.index_0);
            }
            write_byte(buf, p, j.index_1);
        };
        let write_special = |buf: &mut [u8], p: &mut usize, sc: &SpecialCasePattern<'_>| {
            let has_affix = joiner_has_affix(&sc.pattern);
            let sc_flags = if has_affix { SC_FLAG_HAS_AFFIX } else { 0 };
            write_byte(buf, p, sc_flags);
            if has_affix {
                write_affix(buf, p, &sc.pattern);
            }
            let bytes = sc.condition.deref().to_bytes_little_endian();
            write_varint(buf, p, bytes.len());
            write_slice(buf, p, &bytes);
        };

        write_byte(dst, &mut pos, flags);
        if flags & FLAG_START_HAS_AFFIX != 0 {
            write_affix(dst, &mut pos, &self.start);
        }
        if flags & FLAG_END_HAS_AFFIX != 0 {
            write_affix(dst, &mut pos, &self.end.default);
        }
        if flags & FLAG_PAIR_HAS_AFFIX != 0
            && let Some(ref pair) = self.pair
        {
            write_affix(dst, &mut pos, &pair.default);
        }
        if let Some(ref sc) = self.end.special_case {
            write_special(dst, &mut pos, sc);
        }
        if let Some(sc) = self.pair.as_ref().and_then(|p| p.special_case.as_ref()) {
            write_special(dst, &mut pos, sc);
        }
        let (strs, n) = collect_strings(self, flags);
        for (i, s) in strs.iter().take(n).enumerate() {
            if i + 1 < n {
                write_varint(dst, &mut pos, s.len());
            }
        }
        for s in strs.iter().take(n) {
            write_slice(dst, &mut pos, s);
        }
        debug_assert_eq!(pos, dst.len());
    }
}

#[cfg(all(test, feature = "datagen"))]
mod tests {
    use super::*;
    use zerofrom::ZeroFrom;
    use zerovec::ule::encode_varule_to_box;

    fn assert_roundtrip(patterns: &ListFormatterPatterns<'static>) {
        let boxed = encode_varule_to_box(patterns);
        let raw = boxed.as_bytes();
        ListFormatterPatternsULE::validate_bytes(raw).expect("encoded VarULE must validate");
        let parsed = ListFormatterPatternsULE::parse_bytes(raw).unwrap();
        let decoded = ListFormatterPatterns::zero_from(parsed);
        assert_eq!(&decoded, patterns);
    }

    #[test]
    fn roundtrip_common_and_edge_cases() {
        // Common CLDR case (e.g. German): 1B flags + 1B middle_len + 2B ", " + 5B " und " = 9B.
        let de =
            ListFormatterPatterns::try_new("{0}, {1}", "{0}, {1}", "{0} und {1}", "{0} und {1}")
                .unwrap();
        assert_eq!(encode_varule_to_box(&de).as_bytes().len(), 9);
        assert_roundtrip(&de);

        // Distinct pair pattern (e.g. English wide).
        let en =
            ListFormatterPatterns::try_new("{0}, {1}", "{0}, {1}", "{0}, and {1}", "{0} and {1}")
                .unwrap();
        assert_roundtrip(&en);

        // Distinct start != middle (e.g. Tatar unit narrow).
        let tt =
            ListFormatterPatterns::try_new("{0}, {1}", "{0} {1}", "{0} {1}", "{0} {1}").unwrap();
        assert_roundtrip(&tt);

        // Suffix after {1} (e.g. Mongolian or).
        let mn = ListFormatterPatterns::try_new(
            "{0}, {1}",
            "{0}, {1}",
            "{0}, {1} зэргийн аль нэг",
            "{0}, {1} зэргийн аль нэг",
        )
        .unwrap();
        assert_roundtrip(&mn);

        // Prefixes and suffixes on start, end, and pair.
        assert_roundtrip(&crate::patterns::test::test_patterns_general());

        // Conditional regex DFA.
        let conditional = crate::patterns::test::test_patterns_conditional();
        #[cfg(target_endian = "little")]
        assert_roundtrip(&conditional);
        #[cfg(target_endian = "big")]
        {
            let boxed = encode_varule_to_box(&conditional);
            let parsed = ListFormatterPatternsULE::parse_bytes(boxed.as_bytes()).unwrap();
            let decoded = ListFormatterPatterns::zero_from(parsed);
            assert!(decoded.end.special_case.is_none());
        }
    }

    #[test]
    fn rejects_malformed_and_non_canonical_bytes() {
        // Empty
        assert!(ListFormatterPatternsULE::validate_bytes(&[]).is_err());
        // START_HAS_AFFIX without HAS_START
        assert!(ListFormatterPatternsULE::validate_bytes(&[FLAG_START_HAS_AFFIX, 0]).is_err());
        // PAIR_HAS_SPECIAL without HAS_PAIR
        assert!(ListFormatterPatternsULE::validate_bytes(&[FLAG_PAIR_HAS_SPECIAL, 0]).is_err());
        // HAS_PREFIX set with no non-zero index_0
        assert!(ListFormatterPatternsULE::validate_bytes(&[FLAG_HAS_PREFIX, 0]).is_err());
        // Non-canonical HAS_START duplicating middle
        assert!(
            ListFormatterPatternsULE::validate_bytes(&[FLAG_HAS_START, 1, 1, b',', b'x', b','])
                .is_err()
        );
        // Invalid UTF-8
        assert!(ListFormatterPatternsULE::validate_bytes(&[0, 1, 0xFF, b'a']).is_err());
        // Overlong varint
        assert!(ListFormatterPatternsULE::validate_bytes(&[0, 0x81, 0x00, b'a']).is_err());
        // Reserved bit set in special-case flags
        assert!(
            ListFormatterPatternsULE::validate_bytes(&[FLAG_END_HAS_SPECIAL, 0x02, 0, 0, 0])
                .is_err()
        );
        // Invalid DFA bytes on little-endian
        #[cfg(target_endian = "little")]
        assert!(
            ListFormatterPatternsULE::validate_bytes(&[FLAG_END_HAS_SPECIAL, 0, 1, 0xFF, 0, 0])
                .is_err()
        );
    }
}
