//! The image cut out of the ELF, as `objcopy -O binary` cuts it.

use anyhow::Result;

use crate::image::elf::Elf;

/// The image the VM loads, as `objcopy -O binary` cuts it: every allocated
/// section with contents, at its load address less the lowest one, with
/// zeros in the gaps.
pub fn flatten(elf: &Elf) -> Result<Vec<u8>> {
    let mut placed = Vec::new();
    for section in &elf.sections {
        if section.is_allocated() && section.has_contents() && section.size > 0 {
            placed.push((elf.load_address(section), elf.contents(section)?));
        }
    }
    let Some(lowest) = placed.iter().map(|(address, _)| *address).min() else {
        anyhow::bail!("the ELF has no sections to load");
    };
    let mut image = Vec::new();
    for (address, bytes) in placed {
        let start = usize::try_from(address - lowest)?;
        let end = start + bytes.len();
        if image.len() < end {
            image.resize(end, 0);
        }
        image[start..end].copy_from_slice(bytes);
    }
    Ok(image)
}
