use crate::mem::{mem_read, mem_write};
use crate::status::{EACCESS, ENOENT, ENOMEM, ETRFM, SUCCESS};
use crate::Context;
use anyhow::anyhow;
use protocol::{from_bytes, to_bytes};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
};
use wasmtime::Caller;

fn is_relative<P: AsRef<std::path::Path>>(path: P) -> bool {
    path.as_ref().is_relative()
}

pub fn create_read_func() -> impl Fn(Caller<'_, Context>, u32) -> (u32, u32) + Send + Sync + 'static
{
    |mut caller: Caller<'_, Context>, ptr: u32| -> (u32, u32) {
        let path = match mem_read(&mut caller, ptr, |bytes| {
            from_bytes::<String>(&bytes).map_err(|_| anyhow!("Invalid UTF-8"))
        }) {
            Ok(path) => path,
            Err(_) => return (0, ETRFM),
        };
        if !is_relative(&path) {
            return (0, EACCESS);
        }
        let mut file = match OpenOptions::new().read(true).open(&path) {
            Ok(file) => file,
            Err(_) => return (0, ENOENT),
        };
        let mut content = Vec::new();
        if file.read_to_end(&mut content).is_err() {
            return (0, EACCESS);
        }
        match mem_write(&mut caller, content, |v| to_bytes(&v).map_err(|e| e.into())) {
            Ok(ptr) => (ptr, 0),
            Err(_) => (0, ENOMEM),
        }
    }
}

pub fn create_write_func() -> impl Fn(Caller<'_, Context>, u32, u32) -> u32 + Send + Sync + 'static
{
    |mut caller: Caller<'_, Context>, path_ptr: u32, content_ptr: u32| -> u32 {
        let path = match mem_read(&mut caller, path_ptr, |bytes| {
            from_bytes::<String>(&bytes).map_err(|_| anyhow!("Invalid UTF-8"))
        }) {
            Ok(path) => path,
            Err(_) => return ETRFM,
        };
        if !is_relative(&path) {
            return EACCESS;
        }
        let content = match mem_read(&mut caller, content_ptr, |bytes| {
            from_bytes::<Vec<u8>>(&bytes).map_err(|_| anyhow!("Invalid UTF-8"))
        }) {
            Ok(content) => content,
            Err(_) => return ETRFM,
        };
        let mut file = match OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(_) => return ENOENT,
        };
        if file.write_all(&content).is_err() {
            return EACCESS;
        }
        SUCCESS
    }
}

pub fn create_append_func() -> impl Fn(Caller<'_, Context>, u32, u32) -> u32 + Send + Sync + 'static
{
    |mut caller: Caller<'_, Context>, path_ptr: u32, content_ptr: u32| -> u32 {
        let path = match mem_read(&mut caller, path_ptr, |bytes| {
            from_bytes::<String>(&bytes).map_err(|_| anyhow!("Invalid UTF-8"))
        }) {
            Ok(path) => path,
            Err(_) => return ETRFM,
        };
        if !is_relative(&path) {
            return EACCESS;
        }
        let content = match mem_read(&mut caller, content_ptr, |bytes| {
            from_bytes::<Vec<u8>>(&bytes).map_err(|_| anyhow!("Invalid UTF-8"))
        }) {
            Ok(content) => content,
            Err(_) => return ETRFM,
        };
        let mut file = match OpenOptions::new().append(true).create(true).open(&path) {
            Ok(file) => file,
            Err(_) => return ENOENT,
        };
        if file.write_all(&content).is_err() {
            return EACCESS;
        }
        SUCCESS
    }
}

pub fn create_rm_func() -> impl Fn(Caller<'_, Context>, u32) -> u32 + Send + Sync + 'static {
    |mut caller: Caller<'_, Context>, ptr: u32| -> u32 {
        let path = match mem_read(&mut caller, ptr, |bytes| {
            from_bytes::<String>(&bytes).map_err(|_| anyhow!("Invalid UTF-8"))
        }) {
            Ok(path) => path,
            Err(_) => return ETRFM,
        };
        if !is_relative(&path) {
            return EACCESS;
        }
        match std::fs::remove_file(&path) {
            Ok(_) => SUCCESS,
            Err(_) => ENOENT,
        }
    }
}
