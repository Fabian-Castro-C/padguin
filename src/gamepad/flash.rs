//! The flash memory of a virtual gamepad, which drivers read to know how to
//! understand it.

/// What erased memory looks like.
const ERASED: u8 = 0xFF;

/// Data and where it starts.
pub type Region = (u32, Vec<u8>);

/// Everything outside of `regions` is erased.
pub fn read(regions: &[Region], address: u32, size: u8) -> Vec<u8> {
    let byte = |at: u32| {
        let find = |(start, data): &Region| {
            let index = at.checked_sub(*start)?;
            data.get(index as usize).copied()
        };
        regions.iter().find_map(find).unwrap_or(ERASED)
    };
    (0..size.into())
        .map(|i| byte(address.wrapping_add(i)))
        .collect()
}

#[cfg(test)]
#[path = "../../tests/gamepad/flash.rs"]
mod tests;
