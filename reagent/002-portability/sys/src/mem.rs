use super::Context;
use anyhow::{anyhow, Result};
use wasmtime::{Caller, Memory};

pub fn mem_get<T>(caller: &mut Caller<'_, T>) -> Result<Memory> {
    caller
        .get_export("mem.tape")
        .and_then(|ext| ext.into_memory())
        .ok_or_else(|| anyhow!("Memory not found"))
}

pub fn mem_read<T, F>(caller: &mut Caller<'_, Context>, ptr: u32, transform: F) -> Result<T>
where
    F: FnOnce(Vec<u8>) -> Result<T>,
{
    let mem = mem_get(caller)?;
    let data = mem.data(caller);
    let len = i32::from_le_bytes(data[ptr as usize..ptr as usize + 4].try_into()?) as usize;
    let bytes = data[ptr as usize..ptr as usize + 4 + len].to_vec();
    transform(bytes)
}

pub fn mem_put<T, F>(
    caller: &mut Caller<'_, Context>,
    ptr: u32,
    value: T,
    transform: F,
) -> Result<()>
where
    F: FnOnce(T) -> Result<Vec<u8>>,
{
    let mem = mem_get(caller)?;
    let bytes = transform(value)?;
    mem.write(caller, ptr as usize, &bytes)?;
    Ok(())
}

pub fn mem_alloc(caller: &mut Caller<'_, Context>, data: &[u8]) -> Result<u32> {
    let mem = mem_get(caller)?;
    let top = caller.data().top;
    let ntop = top + data.len() as u32;
    let pages = mem.size(&mut *caller);
    let npages = ((ntop + 65535) / 65536) as u64;
    if npages > pages {
        let delta = npages - pages;
        mem.grow(&mut *caller, delta)?;
    }
    caller.data_mut().top = ntop;
    Ok(top)
}

pub fn mem_write<T, F>(caller: &mut Caller<'_, Context>, value: T, transform: F) -> Result<u32>
where
    F: FnOnce(T) -> Result<Vec<u8>>,
{
    let mem = mem_get(caller)?;
    let data = transform(value)?;
    let top = caller.data().top;
    let ntop = top + data.len() as u32;
    let pages = mem.size(&mut *caller);
    let npages = ((ntop + 65535) / 65536) as u64;
    if npages > pages {
        let delta = npages - pages;
        mem.grow(&mut *caller, delta)?;
    }
    caller.data_mut().top = ntop;
    mem.write(caller, top as usize, &data)?;
    Ok(top)
}
