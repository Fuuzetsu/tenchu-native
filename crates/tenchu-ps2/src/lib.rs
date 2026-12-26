#[cfg(all(target_arch = "mips", target_vendor = "sony"))]
mod gs;
#[cfg(all(target_arch = "mips", target_vendor = "sony"))]
mod platform;

#[cfg(any(test, all(target_arch = "mips", target_vendor = "sony")))]
mod cache;
#[cfg(any(test, all(target_arch = "mips", target_vendor = "sony")))]
mod page;
