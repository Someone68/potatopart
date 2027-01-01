use std::{
    fs::File,
    io::{self, Read},
};

pub(crate) fn whole_disk_fs(path: &str) -> io::Result<Option<&'static str>> {
    let mut b = [0u8; 4096];
    File::open(path)?.read_exact(&mut b)?;

    Ok(if &b[3..11] == b"NTFS    " {
        Some("NTFS")
    } else if &b[3..11] == b"EXFAT   " {
        Some("exFAT")
    } else if &b[82..87] == b"FAT32" || &b[54..57] == b"FAT" {
        Some("FAT")
    } else if &b[0..6] == b"LUKS\xba\xbe" {
        Some("LUKS")
    } else if &b[0..4] == b"XFSB" {
        Some("XFS")
    } else if &b[512..520] == b"LABELONE" {
        Some("LVM")
    } else if b[0x438..0x43a] == [0x53, 0xef] {
        Some("ext2/3/4")
    } else {
        None
    })
}
