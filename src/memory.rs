//! Hands memory the app no longer uses back to the system.
//!
//! Starting up needs several times the memory that playing music does, and
//! Windows leaves what a program has freed with it. Elsewhere the system's
//! own allocator does this well enough, so these do nothing.

/// Gives back what the heaps hold but do not use. Takes a few milliseconds.
pub fn give_back() {
    #[cfg(windows)]
    windows::give_back();
}

/// Also lets every page not in use now leave physical memory. A page needed
/// again comes back by itself, so this is for a window nobody sees, and once
/// after the start.
pub fn rest() {
    #[cfg(windows)]
    windows::rest();
}

#[cfg(windows)]
mod windows {
    use windows_sys::Win32::System::Memory::{
        GetProcessHeaps, HeapCompact, HeapOptimizeResources, HeapSetInformation,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};

    /// `HEAP_OPTIMIZE_RESOURCES_INFORMATION`, version 1.
    #[repr(C)]
    struct Optimize {
        version: u32,
        flags: u32,
    }

    pub fn give_back() {
        let what = Optimize {
            version: 1,
            flags: 0,
        };
        // SAFETY: with no heap named, every heap drops its caches; the
        // structure outlives the call and its size is given.
        unsafe {
            HeapSetInformation(
                std::ptr::null_mut(),
                HeapOptimizeResources,
                std::ptr::from_ref(&what).cast(),
                size_of::<Optimize>(),
            );
        }
        let mut heaps = [std::ptr::null_mut(); 64];
        // SAFETY: at most as many handles are written as the array holds, and
        // the answer says how many there are. Only heaps of this process are
        // compacted, under each heap's own lock.
        unsafe {
            let count = GetProcessHeaps(heaps.len() as u32, heaps.as_mut_ptr()) as usize;
            if count <= heaps.len() {
                for heap in &heaps[..count] {
                    HeapCompact(*heap, 0);
                }
            }
        }
    }

    pub fn rest() {
        give_back();
        // SAFETY: asks about this process alone; the largest size for both
        // bounds means "as little as possible for now".
        unsafe {
            SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_is_in_use_survives() {
        let kept: Vec<Vec<u8>> = (0..64).map(|index| vec![index; 40_000]).collect();
        let freed: Vec<Vec<u8>> = (0..64).map(|_| vec![7; 400_000]).collect();
        drop(freed);
        super::give_back();
        super::rest();
        for (index, block) in kept.iter().enumerate() {
            assert!(block.iter().all(|byte| usize::from(*byte) == index));
        }
    }
}
