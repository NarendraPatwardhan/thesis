;; -----------------------------------------------------------------------------
;; LZW Compression Test
;; -----------------------------------------------------------------------------
;;
;; Description:
;; This program takes a single string argument from the command line, passes it
;; to a host function for LZW compression, and then uses `$dbg.trace` to print
;; the raw bytes of the compressed result to the console.
;;
;; Usage:
;; > run ./lzw_test.wat "SOME_STRING"
;;
;; -----------------------------------------------------------------------------

;; --- Variable Declarations ---
(local $err i32)
(local $arg_ptr i32)
(local $compressed_ptr i32)

;; --- 1. Get string from command-line arguments ---
;; Get the pointer to the first argument (index 0).
(call $sys.argv (i32.const 0))
(local.set $err)
(local.set $arg_ptr)
;; Check if getting the argument failed. EBOUND is 5.
(if (i32.ne (local.get $err) (i32.const 0))
    (then (return (i32.const 5)))
)

;; --- 2. Call the host function to perform LZW compression ---
(call $algo.lzw_compress (local.get $arg_ptr))
(local.set $err)
(local.set $compressed_ptr)
;; Check if the compression failed.
(if (i32.ne (local.get $err) (i32.const 0))
    (then (return (local.get $err)))
)

;; --- 3. Print the raw bytes of the compressed data ---
;; Use $dbg.trace because the output is binary, not necessarily a valid string.
;; This will print the byte array, e.g., `[84, 0, 79, 0, ...]`
(call $dbg.trace (local.get $compressed_ptr))

;; --- 4. Return success code ---
;; We are not returning the data via `resv` this time, just debugging it.
(i32.const 0)
