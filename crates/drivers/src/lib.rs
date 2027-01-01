//! The device drivers of BatteryHub. They wait for answers and are not ours, so they belong into a process of their own.
use std::ffi::{c_char, CStr};
use std::time::Duration;

extern "C" {
    fn drivers_look(during_audio: bool, next: *mut u32) -> *const c_char;
    fn drivers_idle() -> u32;
    fn drivers_stop();
}

/// The one who asks the devices. There must not be two of them, and it stays on its thread.
pub struct Drivers(std::marker::PhantomData<*const ()>);
impl Drivers {
    /// `None` when there is one already, or has been.
    pub fn start() -> Option<Self> {
        static TAKEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        (!TAKEN.swap(true, std::sync::atomic::Ordering::Relaxed)).then_some(Self(std::marker::PhantomData))
    }
    /// Ask all devices, which takes seconds. The answer is JSON on one line, and how long to wait until the next time. The G435 falls silent
    /// for a moment when it is asked, and is only asked while it plays nothing unless `during_audio` is set.
    pub fn look(&mut self, during_audio: bool) -> (String, Duration) {
        let mut next = 0;
        // It stays until the next call, which cannot come before this one is done.
        let text = unsafe { CStr::from_ptr(drivers_look(during_audio, &mut next)) }.to_string_lossy().into_owned();
        (text, Duration::from_millis(next.into()))
    }
    /// For how long nobody has touched anything, controllers included.
    pub fn idle(&mut self) -> Duration {
        Duration::from_millis(unsafe { drivers_idle() }.into())
    }
}
impl Drop for Drivers {
    fn drop(&mut self) {
        unsafe { drivers_stop() }
    }
}
