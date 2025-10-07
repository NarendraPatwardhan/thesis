mod c;
mod debug;
mod decl;
mod fs;
mod kv;
mod mem;
mod status;

pub use crate::c::create_const_func; // To allow users to define their own constants
pub use crate::status::*; // To allow users to use the status codes
pub use mem::*; // To allow users to read and write to memory

use anyhow::Result;
use protocol::{from_bytes, to_bytes};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::HashMap;

pub struct Context {
    pub top: u32,
    setup: bool,
    pub consts: HashMap<Vec<u8>, u32>,
    pub argv: Vec<u32>,
    pub resc: u32,
    pub conn: rusqlite::Connection,
}

impl Context {
    pub fn new() -> Result<Self> {
        let conn = rusqlite::Connection::open_in_memory()?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS kv (key BLOB PRIMARY KEY, value BLOB)",
            [],
        )?;
        Ok(Self {
            top: 0,
            setup: false,
            consts: HashMap::new(),
            argv: Vec::new(),
            resc: 0,
            conn,
        })
    }

    pub fn arg<T>(&mut self, val: T) -> Result<()>
    where
        T: Serialize,
    {
        let val = protocol::to_bytes(&val)?;
        let key = protocol::to_bytes(&format!("arg{}", self.argv.len()))?;
        self.conn.execute(
            "INSERT OR REPLACE INTO kv (key, value) VALUES (?1, ?2)",
            [key, val],
        )?;
        self.argv.push(0);
        Ok(())
    }
}

pub struct Program {
    imports: String,
    memdecl: String,
    rundecl: String,
}

impl Program {
    pub fn new() -> Self {
        Self {
            imports: decl::IMPORTS.into(),
            memdecl: decl::MEMDECL.into(),
            rundecl: decl::RUNDECL.into(),
        }
    }

    pub fn add_import(&mut self, import: &str) {
        self.imports.push_str(import);
    }

    pub fn write(&mut self, value: &str) {
        self.rundecl = self.rundecl.replace("{main}", value);
    }

    fn compile(&self) -> String {
        format!(
            "(module\n{}\n{}\n{})",
            self.imports, self.memdecl, self.rundecl,
        )
    }
}

impl Default for Program {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Runner {
    engine: wasmtime::Engine,
    store: wasmtime::Store<Context>,
    pub linker: wasmtime::Linker<Context>,
    pub program: Program,
}

impl Runner {
    pub fn new(body: &str, args: Vec<&str>) -> Result<Self> {
        let mut program = Program::default();
        program.write(body);
        let engine = wasmtime::Engine::default();
        let mut ctx = Context::new()?;
        for arg in args {
            ctx.arg(arg)?;
        }
        let store = wasmtime::Store::new(&engine, ctx);

        let mut linker = wasmtime::Linker::new(&engine);
        linker.func_wrap("sys", "argv", c::create_argv_func())?;
        linker.func_wrap("sys", "resv", c::create_resv_func())?;
        linker.func_wrap("sys", "nil", c::create_nil_func())?;
        linker.func_wrap("sys", "alloc", c::create_alloc_func())?;
        linker.func_wrap("dbg", "inspect", debug::create_inspect_func())?;
        linker.func_wrap("dbg", "trace", debug::create_trace_func())?;
        linker.func_wrap("dbg", "log", debug::create_log_func())?;
        linker.func_wrap("kv", "get", kv::create_get_func())?;
        linker.func_wrap("kv", "set", kv::create_set_func())?;
        linker.func_wrap("fs", "read", fs::create_read_func())?;
        linker.func_wrap("fs", "write", fs::create_write_func())?;
        linker.func_wrap("fs", "append", fs::create_append_func())?;
        linker.func_wrap("fs", "rm", fs::create_rm_func())?;
        linker.func_wrap("algo", "lzw_compress", c::create_lzw_compress_func())?;

        Ok(Self {
            engine,
            store,
            linker,
            program,
        })
    }

    pub fn run(&mut self) -> Result<u32> {
        let module = wasmtime::Module::new(&self.engine, self.program.compile())?;
        let instance = self.linker.instantiate(&mut self.store, &module)?;
        let run = instance.get_typed_func::<(), u32>(&mut self.store, "run")?;
        let rcode = run.call(&mut self.store, ())?;
        Ok(rcode)
    }

    pub fn results<T: DeserializeOwned>(&mut self) -> Result<Vec<T>> {
        let mut results = Vec::new();
        let count = self.store.data().resc;

        for i in 0..count {
            let key = to_bytes(&format!("res{}", i))?;
            let value_bytes: Vec<u8> = self.store.data_mut().conn.query_row(
                "SELECT value FROM kv WHERE key = ?1",
                [key],
                |row| row.get(0),
            )?;

            let value: T = from_bytes(&value_bytes)?;
            results.push(value);
        }

        Ok(results)
    }
}
