use std::collections::HashMap;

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

pub fn create_lzw_compress_func(
) -> impl Fn(Caller<'_, Context>, u32) -> (u32, u32) + Send + Sync + 'static {
    |mut caller: Caller<'_, Context>, ptr: u32| -> (u32, u32) {
        // Read the length-prefixed input data from Wasm memory
        let data = match mem_read(&mut caller, ptr, |bytes| {
            protocol::from_bytes::<Vec<u8>>(&bytes).map_err(|e| e.into())
        }) {
            Ok(data) => data,
            Err(_) => return (0, ETRFM),
        };

        // 1. Initialize dictionary with all single-byte values
        let mut dict_size: u16 = 256;
        let mut dictionary: HashMap<Vec<u8>, u16> =
            (0..=255u8).map(|i| (vec![i], i as u16)).collect();

        let mut w = Vec::new();
        let mut result_codes = Vec::<u16>::new();

        // 2. Iterate through input data
        for &byte in &data {
            let mut wc = w.clone();
            wc.push(byte);

            if dictionary.contains_key(&wc) {
                w = wc;
            } else {
                result_codes.push(dictionary[&w]);

                // Add new sequence to dictionary, checking for size limit
                if dict_size < u16::MAX {
                    dictionary.insert(wc, dict_size);
                    dict_size += 1;
                }

                w = vec![byte];
            }
        }

        // 3. Output code for the last remaining sequence
        if !w.is_empty() {
            result_codes.push(dictionary[&w]);
        }

        // 4. Convert the Vec<u16> of codes into a flat Vec<u8> (little-endian)
        let mut output_bytes = Vec::with_capacity(result_codes.len() * 2);
        for code in result_codes {
            output_bytes.extend_from_slice(&code.to_le_bytes());
        }

        // 5. Write the final length-prefixed byte slice back to Wasm memory
        match mem_write(&mut caller, output_bytes, |v| {
            to_bytes(&v).map_err(|e| e.into())
        }) {
            Ok(result_ptr) => (result_ptr, SUCCESS),
            Err(_) => (0, ENOMEM),
        }
    }
}
