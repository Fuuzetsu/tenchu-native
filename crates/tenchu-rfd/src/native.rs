use crate::{Host, State, host::Memory};
use std::{
    ffi::{CStr, c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::NonNull,
};
use tenchu_assets::{ReadAt, Result};

type Callback = unsafe extern "C" fn(*mut c_void, *mut u8, u32, u32, u32, u32, u32, u32) -> u64;

unsafe extern "C" {
    fn rfd_new(callback: Callback) -> *mut c_void;
    fn rfd_run(
        instance: *mut c_void,
        context: *mut c_void,
        pads: *const u32,
        edit: u32,
        state: *mut State,
        size: u32,
    ) -> *const c_char;
    fn rfd_memory(instance: *mut c_void, size: *mut u32) -> *mut u8;
    fn rfd_free(instance: *mut c_void);
}

struct Context<'a, S> {
    host: &'a mut Host<S>,
    error: Option<String>,
}

unsafe extern "C" fn request<S: ReadAt>(
    ctx: *mut c_void,
    data: *mut u8,
    size: u32,
    op: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) -> u64 {
    // The instance yields its fixed linear memory synchronously. Native
    // callbacks cannot reenter it and never retain slices across calls.
    let ctx = unsafe { &mut *ctx.cast::<Context<'_, S>>() };
    let mut ram = Memory(unsafe { std::slice::from_raw_parts_mut(data, size as usize) });
    match catch_unwind(AssertUnwindSafe(|| {
        ctx.host.request(&mut ram, op, [a, b, c, d])
    })) {
        Ok(Ok(value)) => return u64::from(value),
        Ok(Err(error)) => ctx.error = Some(error),
        Err(_) => ctx.error = Some(format!("RFD host service {op} panicked")),
    }
    u64::MAX
}

pub struct Runtime<S>(NonNull<c_void>, std::marker::PhantomData<S>);

impl<S: ReadAt> Runtime<S> {
    pub fn new() -> Result<Self> {
        // Only a Host<S> can be passed to this instance and its callback.
        let instance = NonNull::new(unsafe { rfd_new(request::<S>) })
            .ok_or("Could not allocate RFD runtime")?;
        Ok(Self(instance, std::marker::PhantomData))
    }

    pub(crate) fn memory(&mut self) -> Memory<'_> {
        let mut size = 0;
        // The exclusive runtime borrow excludes both ticks and callbacks.
        // Its fixed store lives until the instance is dropped.
        let p = unsafe { rfd_memory(self.0.as_ptr(), &mut size) };
        Memory(unsafe { std::slice::from_raw_parts_mut(p, size as usize) })
    }

    pub fn run(&mut self, host: &mut Host<S>, pads: Option<&[[u32; 3]; 4]>) -> Result<State> {
        // The C trap handler has one jump target per thread. A user-provided
        // media callback must not overwrite the suspended instance's target.
        thread_local! {static ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };}
        if ACTIVE.replace(true) {
            return Err("Reentrant RFD update".into());
        }
        let instance = self.0;
        let mut ctx = Context { host, error: None };
        let mut state = State::default();
        // All input and output buffers outlive this synchronous call.
        let trap = unsafe {
            rfd_run(
                instance.as_ptr(),
                (&raw mut ctx).cast(),
                pads.map_or(std::ptr::null(), |p| p.as_ptr().cast()),
                u32::from(ctx.host.tools.edit.is_some()),
                &mut state,
                size_of::<State>() as u32,
            )
        };
        ACTIVE.set(false);
        if let Some(error) = ctx.error {
            return Err(error);
        }
        if !trap.is_null() {
            // wasm_rt_strerror returns a static C string.
            let reason = unsafe { CStr::from_ptr(trap) }.to_string_lossy();
            return Err(format!("RFD stopped: {reason}"));
        }
        Ok(state)
    }
}

impl<S> Drop for Runtime<S> {
    fn drop(&mut self) {
        // Sole owner of the instance allocated by rfd_new.
        unsafe { rfd_free(self.0.as_ptr()) };
    }
}
