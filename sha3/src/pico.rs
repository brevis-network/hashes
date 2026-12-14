extern "C" {
    fn syscall_keccak_permute(state: *mut [u64; 25]);
}

#[inline]
pub(crate) fn keccak_permute(state: &mut [u64; 25]) {
    // SAFETY: The syscall reads and overwrites exactly these 25 aligned lanes.
    unsafe {
        syscall_keccak_permute(state);
    }
}
