const fs = require("fs");
const { execSync } = require("child_process");

// --- 1. Mimic the Rust Runner's WAT Templates ---
// These are copied directly from `sys/src/decl.rs` to ensure the generated
// Wasm module has the exact same structure as the one created by the Rust runner.

const IMPORTS = `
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
`;

const MEMDECL = `
    (memory $mem.tape 1)
    (export "mem.tape" (memory $mem.tape))
`;

const RUNDECL = `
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
`;

// --- 2. Setup: Assemble the full WAT and compile to .wasm ---
const bodyWatFile = "lev.wat";
const tempWatFile = "lev.temp.wat";
const wasmFile = "lev.wasm";

try {
  console.log(`Reading Wasm body from ${bodyWatFile}...`);
  const levWatBody = fs.readFileSync(bodyWatFile, "utf8");

  // Inject the body into the main run function template
  const runDeclWithBody = RUNDECL.replace("{main}", levWatBody);

  // Assemble the complete module definition
  const fullWatModule = `(module\n${IMPORTS}\n${MEMDECL}\n${runDeclWithBody}\n)`;

  console.log(`Writing complete module to ${tempWatFile}...`);
  fs.writeFileSync(tempWatFile, fullWatModule);

  console.log(`Compiling ${tempWatFile} to ${wasmFile} using wat2wasm...`);
  execSync(`wat2wasm ${tempWatFile} -o ${wasmFile}`);
  console.log("Compilation successful.");
} catch (error) {
  console.error(
    `Error during compilation. Make sure 'wat2wasm' is installed and in your PATH.`,
  );
  console.error(error.stderr ? error.stderr.toString() : error);
  process.exit(1);
}

// --- 3. Run the Wasm module ---
async function runWasm() {
  let memory; // Will hold the Wasm instance's memory
  let heapPointer = 1024; // A simple heap pointer for our allocator
  let finalResult = null;

  // The host functions that the Wasm module will call.
  const importObject = {
    sys: {
      alloc: (size) => {
        const currentPointer = heapPointer;
        heapPointer += size;
        const currentBufferSize = memory.buffer.byteLength;
        if (heapPointer > currentBufferSize) {
          const pagesNeeded = Math.ceil(
            (heapPointer - currentBufferSize) / 65536,
          );
          memory.grow(pagesNeeded);
        }
        return currentPointer;
      },
      argv: (index) => {
        const args = process.argv.slice(2);
        if (index >= args.length) {
          return [0, 5]; // Return pointer 0 and error code EBOUND (5)
        }
        const argString = args[index];
        const textEncoder = new TextEncoder();
        const stringBytes = textEncoder.encode(argString);
        const totalSize = 4 + stringBytes.length;
        const ptr = importObject.sys.alloc(totalSize);

        const view = new DataView(memory.buffer);
        view.setUint32(ptr, stringBytes.length, true); // true for little-endian
        const wasmMemoryBytes = new Uint8Array(
          memory.buffer,
          ptr + 4,
          stringBytes.length,
        );
        wasmMemoryBytes.set(stringBytes);
        return [ptr, 0]; // Return pointer and success code (0)
      },
      resv: (ptr) => {
        const view = new DataView(memory.buffer);
        const length = view.getUint32(ptr, true);
        if (length === 4) {
          finalResult = view.getUint32(ptr + 4, true);
        }
      },
      nil: () => 0, // Not used by lev.wat, but defined in imports
    },
  };

  try {
    const wasmBuffer = fs.readFileSync(wasmFile);
    const { instance } = await WebAssembly.instantiate(
      wasmBuffer,
      importObject,
    );

    // Crucially, we get the memory *exported by the instance* and use it for all host operations.
    memory = instance.exports["mem.tape"];
    if (!memory) {
      throw new Error("Wasm module did not export memory 'mem.tape'");
    }

    console.log("\nRunning wasm module...");
    const exitCode = instance.exports.run();
    console.log(`Wasm module finished with exit code: ${exitCode}`);

    if (exitCode === 0 && finalResult !== null) {
      console.log(`Obtained value: ${finalResult}`);
    } else if (exitCode !== 0) {
      console.error(`Wasm program exited with an error code: ${exitCode}`);
    }
  } catch (error) {
    console.error("An error occurred while running the wasm module:", error);
  } finally {
    // Clean up temporary files
    fs.unlinkSync(tempWatFile);
    fs.unlinkSync(wasmFile);
    console.log(`\nCleaned up ${tempWatFile} and ${wasmFile}.`);
  }
}

// --- 4. Entry Point ---
if (process.argv.length < 4) {
  console.log("\nUsage: node lev.js <string1> <string2>");
  // Clean up compiled files even on usage error
  if (fs.existsSync(tempWatFile)) fs.unlinkSync(tempWatFile);
  if (fs.existsSync(wasmFile)) fs.unlinkSync(wasmFile);
  process.exit(1);
}

runWasm();
