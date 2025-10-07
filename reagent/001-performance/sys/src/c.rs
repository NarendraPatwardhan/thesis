use crate::mem::{mem_get, mem_read, mem_write};
use crate::status::{EBOUND, ENOENT, ENOMEM, ETRFM, SUCCESS};
use crate::Context;
use protocol::to_bytes;
use serde::Serialize;
use wasmtime::Caller;

pub fn create_alloc_func() -> impl Fn(Caller<'_, Context>, u32) -> u32 + Send + Sync + 'static {
    |mut caller: Caller<'_, Context>, size: u32| -> u32 {
        let mem = match mem_get(&mut caller) {
            Ok(mem) => mem,
            Err(_) => return 0,
        };

        let top = caller.data().top;
        // Check for potential overflow before adding
        let ntop = match top.checked_add(size) {
            Some(ntop) => ntop,
            None => return 0, // Allocation too large, return failure
        };

        let pages = mem.size(&mut caller);
        let npages = ((ntop as u64 + 65535) / 65536) as u64;

        if npages > pages {
            let delta = npages - pages;
            if mem.grow(&mut caller, delta).is_err() {
                return 0; // Return 0 on allocation failure
            }
        }

        caller.data_mut().top = ntop;
        top // Return the pointer to the start of the allocated block
    }
}

pub fn create_argv_func() -> impl Fn(Caller<'_, Context>, u32) -> (u32, u32) + Send + Sync + 'static
{
    |mut caller: Caller<'_, Context>, idx: u32| -> (u32, u32) {
        let nargs = caller.data().argv.len();
        if !caller.data().setup {
            for i in 0..nargs {
                let key = match to_bytes(&format!("arg{}", i)) {
                    Ok(key) => key,
                    Err(_) => return (0, ETRFM),
                };
                let value: Vec<u8> = match caller.data().conn.query_row(
                    "SELECT value FROM kv WHERE key = ?1",
                    [key],
                    |row| row.get(0),
                ) {
                    Ok(value) => value,
                    Err(_) => return (0, ENOENT),
                };
                match mem_write(&mut caller, value, Ok) {
                    Ok(ptr) => caller.data_mut().argv[i] = ptr,
                    Err(_) => return (0, ENOMEM),
                }
            }
            caller.data_mut().setup = true;
        }
        if idx as usize >= nargs {
            return (0, EBOUND);
        }
        (caller.data().argv[idx as usize], SUCCESS)
    }
}

pub fn create_resv_func() -> impl Fn(Caller<'_, Context>, u32) + Send + Sync + 'static {
    |mut caller: Caller<'_, Context>, ptr: u32| {
        let value = match mem_read(&mut caller, ptr, |bytes| Ok(bytes)) {
            Ok(v) => v,
            Err(_) => return,
        };

        let res_idx = caller.data().resc;
        let key = match to_bytes(&format!("res{}", res_idx)) {
            Ok(k) => k,
            Err(_) => return,
        };

        let _ = caller.data_mut().conn.execute(
            "INSERT OR REPLACE INTO kv (key, value) VALUES (?1, ?2)",
            [key, value],
        );

        caller.data_mut().resc += 1;
    }
}

pub fn create_nil_func() -> impl Fn(Caller<'_, Context>) -> u32 + Send + Sync + 'static {
    |mut caller: Caller<'_, Context>| -> u32 {
        let bytes: Vec<u8> = vec![1, 0, 0, 0, 0];
        let key = bytes.clone();
        if let Some(ptr) = caller.data().consts.get(&key) {
            *ptr
        } else {
            match mem_write(&mut caller, bytes, Ok) {
                Ok(ptr) => {
                    caller.data_mut().consts.insert(key, ptr);
                    ptr
                }
                Err(_) => 0,
            }
        }
    }
}

pub fn create_const_func<T>(val: T) -> impl Fn(Caller<'_, Context>) -> u32
where
    T: Serialize + Send + Sync + 'static,
{
    move |mut caller: Caller<'_, Context>| -> u32 {
        let bytes = match to_bytes(&val) {
            Ok(bytes) => bytes,
            Err(e) => {
                eprintln!("{}", e);
                return 0;
            }
        };
        let key = bytes.clone();
        if let Some(ptr) = caller.data().consts.get(&key) {
            *ptr
        } else {
            match mem_write(&mut caller, bytes, Ok) {
                Ok(ptr) => {
                    caller.data_mut().consts.insert(key, ptr);
                    ptr
                }
                Err(e) => {
                    eprintln!("{}", e);
                    0
                }
            }
        }
    }
}
