use std::fs;
use std::io::Read;
use std::path::{Component, Path};

use flate2::read::DeflateDecoder;

const CENTRAL_SIGNATURE: u32 = 0x0201_4b50;
const LOCAL_SIGNATURE: u32 = 0x0403_4b50;
const END_SIGNATURE: u32 = 0x0605_4b50;
const MAX_ARCHIVE_SIZE: usize = 128 * 1024 * 1024;
const MAX_FILE_SIZE: usize = 32 * 1024 * 1024;
const MAX_TOTAL_SIZE: usize = 256 * 1024 * 1024;

pub(super) struct ArchiveEntry {
    pub(super) name: String,
    pub(super) data: Vec<u8>,
}

pub(super) fn read_zip(path: &Path) -> Result<Vec<ArchiveEntry>, String> {
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    if bytes.len() > MAX_ARCHIVE_SIZE {
        return Err("ZIP is larger than 128 MiB.".to_owned());
    }
    let end = find_end_record(&bytes).ok_or_else(|| "Invalid ZIP end record.".to_owned())?;
    let entry_count = read_u16(&bytes, end + 10)? as usize;
    let central_size = read_u32(&bytes, end + 12)? as usize;
    let central_offset = read_u32(&bytes, end + 16)? as usize;
    checked_slice(&bytes, central_offset, central_size)?;

    let mut cursor = central_offset;
    let mut total_size = 0_usize;
    let mut entries = Vec::new();
    for _ in 0..entry_count {
        if read_u32(&bytes, cursor)? != CENTRAL_SIGNATURE {
            return Err("Invalid ZIP central directory.".to_owned());
        }
        let flags = read_u16(&bytes, cursor + 8)?;
        let compression = read_u16(&bytes, cursor + 10)?;
        let expected_crc = read_u32(&bytes, cursor + 16)?;
        let compressed_size = read_u32(&bytes, cursor + 20)? as usize;
        let uncompressed_size = read_u32(&bytes, cursor + 24)? as usize;
        let name_len = read_u16(&bytes, cursor + 28)? as usize;
        let extra_len = read_u16(&bytes, cursor + 30)? as usize;
        let comment_len = read_u16(&bytes, cursor + 32)? as usize;
        let local_offset = read_u32(&bytes, cursor + 42)? as usize;
        if flags & 1 != 0 {
            return Err("Encrypted ZIP entries are not supported.".to_owned());
        }
        if compressed_size == u32::MAX as usize || uncompressed_size == u32::MAX as usize {
            return Err("Zip64 archives are not supported.".to_owned());
        }
        let name_bytes = checked_slice(&bytes, cursor + 46, name_len)?;
        let name = String::from_utf8_lossy(name_bytes).replace('\\', "/");
        cursor = cursor
            .checked_add(46 + name_len + extra_len + comment_len)
            .ok_or_else(|| "ZIP directory overflow.".to_owned())?;
        if name.ends_with('/') || !safe_entry_name(&name) {
            continue;
        }
        if uncompressed_size > MAX_FILE_SIZE {
            return Err(format!("ZIP entry is too large: {name}"));
        }
        total_size = total_size
            .checked_add(uncompressed_size)
            .ok_or_else(|| "ZIP expanded size overflow.".to_owned())?;
        if total_size > MAX_TOTAL_SIZE {
            return Err("ZIP expands beyond 256 MiB.".to_owned());
        }
        let data = extract_entry(
            &bytes,
            local_offset,
            compression,
            compressed_size,
            uncompressed_size,
        )?;
        if crc32fast::hash(&data) != expected_crc {
            return Err(format!("ZIP CRC mismatch: {name}"));
        }
        entries.push(ArchiveEntry { name, data });
    }
    Ok(entries)
}

fn extract_entry(
    bytes: &[u8],
    local_offset: usize,
    compression: u16,
    compressed_size: usize,
    uncompressed_size: usize,
) -> Result<Vec<u8>, String> {
    if read_u32(bytes, local_offset)? != LOCAL_SIGNATURE {
        return Err("Invalid ZIP local header.".to_owned());
    }
    let name_len = read_u16(bytes, local_offset + 26)? as usize;
    let extra_len = read_u16(bytes, local_offset + 28)? as usize;
    let data_offset = local_offset
        .checked_add(30 + name_len + extra_len)
        .ok_or_else(|| "ZIP local header overflow.".to_owned())?;
    let compressed = checked_slice(bytes, data_offset, compressed_size)?;
    let data = match compression {
        0 => compressed.to_vec(),
        8 => {
            let mut output = Vec::with_capacity(uncompressed_size);
            DeflateDecoder::new(compressed)
                .read_to_end(&mut output)
                .map_err(|error| format!("ZIP deflate failed: {error}"))?;
            output
        }
        method => return Err(format!("Unsupported ZIP compression method: {method}")),
    };
    if data.len() != uncompressed_size {
        return Err("ZIP entry size mismatch.".to_owned());
    }
    Ok(data)
}

fn find_end_record(bytes: &[u8]) -> Option<usize> {
    let start = bytes.len().saturating_sub(65_557);
    (start..bytes.len().saturating_sub(3))
        .rev()
        .find(|offset| bytes[*offset..].starts_with(&END_SIGNATURE.to_le_bytes()))
}

fn safe_entry_name(name: &str) -> bool {
    !name.is_empty()
        && Path::new(name)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

fn checked_slice(bytes: &[u8], offset: usize, len: usize) -> Result<&[u8], String> {
    let end = offset
        .checked_add(len)
        .ok_or_else(|| "ZIP offset overflow.".to_owned())?;
    bytes
        .get(offset..end)
        .ok_or_else(|| "Unexpected end of ZIP.".to_owned())
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, String> {
    let value: [u8; 2] = checked_slice(bytes, offset, 2)?
        .try_into()
        .map_err(|_| "Invalid ZIP integer.".to_owned())?;
    Ok(u16::from_le_bytes(value))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let value: [u8; 4] = checked_slice(bytes, offset, 4)?
        .try_into()
        .map_err(|_| "Invalid ZIP integer.".to_owned())?;
    Ok(u32::from_le_bytes(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_supplied_connected_skin_pack() {
        let entries = read_zip(Path::new("pixel_skin.zip")).expect("skin ZIP must be readable");
        assert!(
            entries
                .iter()
                .any(|entry| entry.name.ends_with("minos_connected.png"))
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry.name.ends_with("ghost_connected.png"))
        );
    }

    #[test]
    fn reads_supplied_sfx_pack() {
        let entries =
            read_zip(Path::new("Tetrio_retro_pack.zip")).expect("SFX ZIP must be readable");
        assert!(entries.iter().any(|entry| entry.name == "move.wav"));
        assert!(entries.iter().any(|entry| entry.name == "rotate.wav"));
        assert!(entries.iter().any(|entry| entry.name == "harddrop.wav"));
    }
}
