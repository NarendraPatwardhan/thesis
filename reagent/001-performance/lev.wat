;; -----------------------------------------------------------------------------
;; Levenshtein Distance for the Sys Wasm Framework
;; -----------------------------------------------------------------------------
;;
;; Description:
;; This program calculates the Levenshtein distance between two ASCII strings
;; provided as command-line arguments.
;;
;; It adheres to the framework's specific conventions:
;; - Reads arguments using `$sys.argv`.
;; - Allocates memory for its data structures using `$sys.alloc`.
;; - Returns the final result by serializing it to memory and passing a
;;   pointer to `$sys.resv`.
;; - The function's final return value is a status code (0 for success).
;;
;; Usage:
;; > run ./levenshtein.wat "kitten" "sitting"
;; Return code: 0
;; Levenshtein Distance: 3
;;
;; -----------------------------------------------------------------------------

;; --- Variable Declarations (all at the top of the function) ---
(local $err i32)
(local $s1_ptr i32) (local $s1_len i32)
(local $s2_ptr i32) (local $s2_len i32)
(local $prev_row_ptr i32) (local $curr_row_ptr i32)
(local $i i32) (local $j i32)
(local $c1 i32) (local $c2 i32)
(local $cost_sub i32) (local $cost_ins i32) (local $cost_del i32)
(local $temp_ptr i32)
(local $final_dist i32)
(local $result_ptr i32)
(local $row_size i32)

;; --- 1. Get arguments and their lengths ---
(call $sys.argv (i32.const 0))
(local.set $err)(local.set $s1_ptr)
(if (i32.ne (local.get $err) (i32.const 0)) (then (return (i32.const 5))))
(call $sys.argv (i32.const 1))
(local.set $err)(local.set $s2_ptr)
(if (i32.ne (local.get $err) (i32.const 0)) (then (return (i32.const 5))))
(local.set $s1_len (i32.load (local.get $s1_ptr)))
(local.set $s2_len (i32.load (local.get $s2_ptr)))

;; --- 2. Ensure s1 is longer (space optimization) ---
(if (i32.lt_u (local.get $s1_len) (local.get $s2_len))
    (then
        (local.set $temp_ptr (local.get $s1_ptr))
        (local.set $s1_ptr (local.get $s2_ptr))
        (local.set $s2_ptr (local.get $temp_ptr))
        (local.set $temp_ptr (local.get $s1_len))
        (local.set $s1_len (local.get $s2_len))
        (local.set $s2_len (local.get $temp_ptr))
    )
)

;; --- 3. Compute the final distance ---
(if (i32.eqz (local.get $s2_len))
    (then
        (local.set $final_dist (local.get $s1_len))
    )
    (else
        (local.set $row_size (i32.mul (i32.add (local.get $s2_len) (i32.const 1)) (i32.const 4)))
        (local.set $prev_row_ptr (call $sys.alloc (local.get $row_size)))
        (local.set $curr_row_ptr (call $sys.alloc (local.get $row_size)))
        (if (i32.eqz (local.get $prev_row_ptr)) (then (return (i32.const 2))))
        (if (i32.eqz (local.get $curr_row_ptr)) (then (return (i32.const 2))))

        (local.set $j (i32.const 0))
        (loop $init_loop
            (i32.store (i32.add (local.get $prev_row_ptr) (i32.mul (local.get $j) (i32.const 4))) (local.get $j))
            (local.set $j (i32.add (local.get $j) (i32.const 1)))
            (br_if $init_loop (i32.le_u (local.get $j) (local.get $s2_len)))
        )

        (local.set $i (i32.const 1))
        (loop $outer_loop
            (i32.store (local.get $curr_row_ptr) (local.get $i))
            (local.set $c1 (i32.load8_u (i32.add (i32.add (local.get $s1_ptr) (i32.const 4)) (i32.sub (local.get $i) (i32.const 1)))))
            
            (local.set $j (i32.const 1))
            (loop $inner_loop
                (local.set $c2 (i32.load8_u (i32.add (i32.add (local.get $s2_ptr) (i32.const 4)) (i32.sub (local.get $j) (i32.const 1)))))
                
                ;; Cost of Deletion (cell above) = previous_row[j] + 1
                (local.set $cost_del (i32.add (i32.const 1)
                    (i32.load (i32.add (local.get $prev_row_ptr) (i32.mul (local.get $j) (i32.const 4))))
                ))
                ;; Cost of Insertion (cell to the left) = current_row[j-1] + 1
                (local.set $cost_ins (i32.add (i32.const 1)
                    (i32.load (i32.add (local.get $curr_row_ptr) (i32.mul (i32.sub (local.get $j) (i32.const 1)) (i32.const 4))))
                ))
                ;; Cost of Substitution (cell diagonal) = previous_row[j-1] + cost
                (local.set $cost_sub
                    (i32.add
                        (i32.ne (local.get $c1) (local.get $c2))
                        (i32.load (i32.add (local.get $prev_row_ptr) (i32.mul (i32.sub (local.get $j) (i32.const 1)) (i32.const 4))))
                    )
                )

                (i32.store (i32.add (local.get $curr_row_ptr) (i32.mul (local.get $j) (i32.const 4)))
                    (call $min3 (local.get $cost_ins) (local.get $cost_del) (local.get $cost_sub))
                )

                (local.set $j (i32.add (local.get $j) (i32.const 1)))
                (br_if $inner_loop (i32.le_u (local.get $j) (local.get $s2_len)))
            )

            (local.set $temp_ptr (local.get $prev_row_ptr))
            (local.set $prev_row_ptr (local.get $curr_row_ptr))
            (local.set $curr_row_ptr (local.get $temp_ptr))

            (local.set $i (i32.add (local.get $i) (i32.const 1)))
            (br_if $outer_loop (i32.le_u (local.get $i) (local.get $s1_len)))
        )
        
        (local.set $final_dist
            (i32.load (i32.add (local.get $prev_row_ptr) (i32.mul (local.get $s2_len) (i32.const 4))))
        )
    )
)

;; --- 8. Serialize final result and call resv ---
(local.set $result_ptr (call $sys.alloc (i32.const 8)))
(if (i32.eqz (local.get $result_ptr)) (then (return (i32.const 2))))
(i32.store (local.get $result_ptr) (i32.const 4))
(i32.store (i32.add (local.get $result_ptr) (i32.const 4)) (local.get $final_dist))
(call $sys.resv (local.get $result_ptr))

;; --- 9. Return success code (0) ---
(i32.const 0)
