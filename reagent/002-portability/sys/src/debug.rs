use crate::mem::mem_read;
use crate::Context;
use protocol::from_bytes;
use wasmtime::Caller;

pub fn create_inspect_func() -> impl Fn(Caller<'_, Context>, u32) + Send + Sync + 'static {
    |_caller: Caller<'_, Context>, val: u32| println!("{}", val)
}

pub fn create_trace_func() -> impl Fn(Caller<'_, Context>, u32) + Send + Sync + 'static {
    |mut caller: Caller<'_, Context>, val: u32| match mem_read(&mut caller, val, |bytes| {
        from_bytes::<Vec<u8>>(&bytes).map_err(|e| e.into())
    }) {
        Ok(bytes) => println!("{:?}", bytes),
        Err(e) => eprintln!("{}", e),
    }
}

pub fn create_log_func() -> impl Fn(Caller<'_, Context>, u32) + Send + Sync + 'static {
    |mut caller: Caller<'_, Context>, ptr: u32| match mem_read(&mut caller, ptr, |bytes| {
        from_bytes::<String>(&bytes).map_err(|e| e.into())
    }) {
        Ok(string) => println!("{}", string),
        Err(e) => eprintln!("{}", e),
    }
}
