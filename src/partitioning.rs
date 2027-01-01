use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io,
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::Path,
    process::{Command, Stdio},
};

use color_eyre::eyre::{Ok, OptionExt, Result, eyre};
use gpt::{
    GptConfig, disk::LogicalBlockSize, mbr::ProtectiveMBR, partition::Partition, partition_types,
};
use uuid::Uuid;

#[derive(Debug)]
enum Operation {
    NewTable,
    Create {
        guid: Uuid,
        start: u64,
        size: u64,
        name: String,
    },
    Delete {
        guid: Uuid,
    },
    Format {
        guid: Uuid,
    },
}

pub type PartTable = BTreeMap<u32, Partition>;

pub struct Pending {
    original: Option<PartTable>,
    size: u64,
    lbs: LogicalBlockSize,
    operations: Vec<Operation>,
}

impl Pending {
    pub fn new(original: Option<PartTable>, disk_size: u64, lbs: LogicalBlockSize) -> Self {
        Self {
            original,
            size: disk_size,
            lbs,
            operations: Vec::new(),
        }
    }

    pub fn push(&mut self, op: Operation) -> Result<()> {
        self.operations.push(op);
        if let Err(e) = self.layout() {
            self.operations.pop();
            return Err(e);
        }
        Ok(())
    }

    pub fn layout(&self) -> Result<PartTable> {
        let mut table = self.original.clone();
        for op in &self.operations {
            if let Operation::NewTable = op {
                table = Some(PartTable::new());
                continue;
            }
            let t = table
                .as_mut()
                .ok_or_eyre("Not GPT. Overwrite with new table first.")?;
            match op {
                Operation::NewTable => unreachable!(),
                Operation::Create {
                    guid,
                    start,
                    size,
                    name,
                } => self.create(t, *guid, *start, *size, name)?,
                Operation::Delete { guid } => {
                    let id = find(t, *guid)?;
                    t.remove(&id);
                }
                Operation::Format { guid } => {
                    find(t, *guid)?;
                }
            }
        }
        Ok(table.unwrap_or_default())
    }

    pub fn create(
        &self,
        t: &mut PartTable,
        guid: Uuid,
        start: u64,
        size: u64,
        name: &str,
    ) -> Result<()> {
        let end = start.checked_add(size).ok_or_eyre("size overflows")?;
        if size == 0 || start % (1024 * 1024) != 0 || size % (1024 * 1024) != 0 {
            return Err(eyre!("not in MiB"));
        }
        if start < MIB || end > self.size.saturating_sub(MIB) {
            return Err(eyre!("not in usable area"));
        }

        let lbs = self.lbs.as_u64();
        let (first_lba, last_lba) = (start / lbs, end / lbs - 1);
        if t.values()
            .any(|p| first_lba <= p.last_lba && p.first_lba <= last_lba)
        {
            return Err(eyre!("partition overlaps an existing one"));
        }

        let id = (1..=128)
            .find(|i| !t.contains_key(i))
            .ok_or_eyre("table is full")?;
        t.insert(
            id,
            Partition {
                part_type_guid: partition_types::LINUX_FS,
                part_guid: guid,
                first_lba,
                last_lba,
                flags: 0,
                name: name.into(),
            },
        );
        Ok(())
    }

    pub fn write_data(&self, path: &str) -> Result<()> {
        let target_disk = self.layout()?;
        let new_table = self
            .operations
            .iter()
            .any(|o| matches!(o, Operation::NewTable));

        let mut file = open_disk_exclusive(path)?;
        if read_table(&mut file, self.lbs)? != self.original {
            return Err(eyre!("disk modified by something else"));
        }

        if new_table || self.original.as_ref() != Some(&target_disk) {
            // write disk partitions with some black magic
            let cfg = GptConfig::new().writable(true).logical_block_size(self.lbs);
            let mut disk = if new_table {
                let lbas = self.size / self.lbs.as_u64() - 1;
                ProtectiveMBR::with_lb_size(u32::try_from(lbas).unwrap_or(u32::MAX))
                    .overwrite_lba0(&mut file)?;
                cfg.create_from_device(&mut file, None)?
            } else {
                cfg.open_from_device(&mut file)?
            };
            disk.update_partitions(target_disk.clone())?;
            disk.write()?;
            file.sync_all()?;
            reread_table(&file)?;
        }

        drop(file);

        for oper in &self.operations {
            let Operation::Format { guid } = oper else {
                continue;
            };
            let Some(part) = target_disk.values().find(|p| p.part_guid == *guid) else {
                continue;
            };

            let dev = partition_node(path, part.first_lba * self.lbs.as_u64())?;
            let out = Command::new("mkfs.ext4")
                .args(["-q", "-F", &dev])
                .stdin(Stdio::null())
                .output()?;
            if !out.status.success() {
                return Err(eyre!("{dev}: {}", String::from_utf8_lossy(&out.stderr)).into());
            }
        }
        Ok(())
    }
}

pub fn open_disk_exclusive(path: &str) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_EXCL)
        .open(path)
        .map_err(|e| match e.raw_os_error() {
            Some(libc::EBUSY) => io::Error::new(e.kind(), format!("{path} is in use")),
            _ => e,
        })
}

const MIB: u64 = 1024 * 1024;

fn find(t: &PartTable, guid: Uuid) -> Result<u32> {
    t.iter()
        .find(|(_, p)| p.part_guid == guid)
        .map(|(id, _)| *id)
        .ok_or_else(|| eyre!("no such partition"))
}

pub fn read_table(file: &mut File, lbs: LogicalBlockSize) -> Result<Option<PartTable>> {
    use std::io::{Read, Seek, SeekFrom};
    let mut sig = [0u8; 8];
    file.seek(SeekFrom::Start(lbs.as_u64()))?;
    file.read_exact(&mut sig)?;
    let primary = &sig == b"EFI PART";
    file.seek(SeekFrom::End(-(lbs.as_u64() as i64)))?;
    file.read_exact(&mut sig)?;
    if !primary && &sig != b"EFI PART" {
        return Ok(None);
    }
    let disk = GptConfig::new()
        .logical_block_size(lbs)
        .only_valid_headers(true)
        .open_from_device(file)?;
    Ok(Some(
        disk.partitions()
            .iter()
            .filter(|(_, p)| p.is_used())
            .map(|(i, p)| (*i, p.clone()))
            .collect(),
    ))
}

fn reread_table(file: &File) -> std::io::Result<()> {
    const BLKRRPART: u32 = 0x125F;
    match unsafe { libc::ioctl(file.as_raw_fd(), BLKRRPART as _) } {
        0 => std::result::Result::Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

fn partition_node(disk: &str, start: u64) -> Result<String> {
    let real = fs::canonicalize(disk)?;
    let name = real.file_name().ok_or_eyre("bad path")?;
    for entry in fs::read_dir(Path::new("/sys/class/block").join(name))? {
        let entry = entry?;
        if !entry.path().join("partition").exists() {
            continue;
        }
        // sysfs always counts in 512-byte units
        let s: u64 = fs::read_to_string(entry.path().join("start"))?
            .trim()
            .parse()?;
        if s * 512 == start {
            return Ok(format!("/dev/{}", entry.file_name().to_string_lossy()));
        }
    }
    Err(eyre!("kernel did not create the partition node"))
}
