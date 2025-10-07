pub const IMPORTS: &str = r#"
        ;; $sys.argv
        ;; Params: {idx: u32}, Returns: {value: ptr(String), error: u32}
        (import "sys" "argv" (func $sys.argv (param i32) (result i32 i32)))

        ;; $sys.resv
        ;; Params: {val: u32}, Returns: {void}
        (import "sys" "resv" (func $sys.resv (param i32)))

        ;; $sys.nil
        ;; Params: {void}, Returns: {nil: u32}
        (import "sys" "nil" (func $sys.nil (result i32)))

        ;; $sys.alloc
        ;; Params: {size: u32}, Returns: {ptr: u32}
        (import "sys" "alloc" (func $sys.alloc (param i32) (result i32)))
        
        ;; $dbg.inspect
        ;; Params: {val: u32}, Returns: {void}
        (import "dbg" "inspect" (func $dbg.inspect (param i32)))

        ;; $dbg.trace
        ;; Params: {val: u32}, Returns: {void}
        (import "dbg" "trace" (func $dbg.trace (param i32)))
       
        ;; $dbg.log
        ;; Params: {loc: ptr(String)}, Returns: {void}
        (import "dbg" "log" (func $dbg.log (param i32)))

        ;; $kv.get
        ;; Params: {key: ptr(Bytes)}, Returns: {value: ptr(Bytes), error: u32}
        (import "kv" "get" (func $kv.get (param i32) (result i32 i32)))

        ;; $kv.set
        ;; Params: {key: ptr(Bytes), value: ptr(Bytes)}, Returns: {error: u32}
        (import "kv" "set" (func $kv.set (param i32 i32) (result i32)))

        ;; $fs.read
        ;; Params: {path: ptr(String)}, Returns: {content: ptr(String), error: u32}
        (import "fs" "read" (func $fs.read (param i32) (result i32 i32)))
        
        ;; $fs.write
        ;; Params: {path: ptr(String), content: ptr(String)}, Returns: {error: u32}
        (import "fs" "write" (func $fs.write (param i32 i32) (result i32)))
        
        ;; $fs.append
        ;; Params: {path: ptr(String), content: ptr(String)}, Returns: {error: u32}
        (import "fs" "append" (func $fs.append (param i32 i32) (result i32)))

        ;; $fs.rm
        ;; Params: {path: ptr(String)}, Returns: {error: u32}
        (import "fs" "rm" (func $fs.rm (param i32) (result i32)))

        ;; $algo.lzw_compress
        ;; Params: {ptr: ptr(Bytes)}, Returns: {res_ptr: ptr(Bytes), err: u32}
        (import "algo" "lzw_compress" (func $algo.lzw_compress (param i32) (result i32 i32)))
        "#;
pub const MEMDECL: &str = r#"
        (memory $mem.tape 1)
        (export "mem.tape" (memory $mem.tape))
        "#;
pub const RUNDECL: &str = r#"
        ;; A helper function to find the minimum of two i32 values.
        ;; Uses unsigned comparison as distances are always non-negative.
        (func $min (param $a i32) (param $b i32) (result i32)
            (if (result i32) (i32.lt_u (local.get $a) (local.get $b))
            (then (local.get $a))
            (else (local.get $b))
        )
        )

        ;; A helper function to find the minimum of three i32 values.
        (func $min3 (param $a i32) (param $b i32) (param $c i32) (result i32)
            (call $min (call $min (local.get $a) (local.get $b)) (local.get $c))
        )

        (func $run (result i32)
            {main}
        )
        (export "run" (func $run))
        "#;
