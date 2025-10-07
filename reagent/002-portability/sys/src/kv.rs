use crate::mem::{mem_read, mem_write};
use crate::status::{ENOENT, ENOMEM, ETRFM, SUCCESS};
use crate::Context;
use protocol::from_bytes;
use wasmtime::Caller;

pub fn create_set_func() -> impl Fn(Caller<'_, Context>, u32, u32) -> u32 + Send + Sync + 'static {
    |mut caller: Caller<'_, Context>, key_ptr: u32, value_ptr: u32| -> u32 {
        let key = match mem_read(&mut caller, key_ptr, |bytes| {
            from_bytes::<Vec<u8>>(&bytes).map_err(|e| e.into())
        }) {
            Ok(key) => key,
            Err(_) => return ETRFM,
        };
        let value = match mem_read(&mut caller, value_ptr, |bytes| {
            from_bytes::<Vec<u8>>(&bytes).map_err(|e| e.into())
        }) {
            Ok(value) => value,
            Err(_) => return ETRFM,
        };
        match caller.data().conn.execute(
            "INSERT OR REPLACE INTO kv (key, value) VALUES (?1, ?2)",
            [key, value],
        ) {
            Ok(_) => SUCCESS,
            Err(_) => ENOMEM,
        }
    }
}

pub fn create_get_func() -> impl Fn(Caller<'_, Context>, u32) -> (u32, u32) + Send + Sync + 'static
{
    |mut caller: Caller<'_, Context>, key_ptr: u32| -> (u32, u32) {
        let key = match mem_read(&mut caller, key_ptr, |bytes| {
            from_bytes::<Vec<u8>>(&bytes).map_err(|e| e.into())
        }) {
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
        if let Some(ptr) = caller.data().consts.get(&value) {
            return (*ptr, SUCCESS);
        }
        match mem_write(&mut caller, value, Ok) {
            Ok(ptr) => (ptr, SUCCESS),
            Err(_) => (0, ENOMEM),
        }
    }
}
