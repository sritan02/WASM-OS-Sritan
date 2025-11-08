(module
  (import "env" "log" (func $log (param i32 i32)))
  
  (memory 1)
  (export "memory" (memory 0))
  (export "main" (func $main))
  
  (func $main
    ;; Calculate 10 + 20
    i32.const 10
    i32.const 20
    i32.add
    
    ;; Store result
    i32.const 0
    i32.store
    
    ;; Calculate 50 * 2
    i32.const 50
    i32.const 2
    i32.mul
    
    ;; Store result
    i32.const 4
    i32.store
    
    ;; Log results
    i32.const 8
    i32.const 18
    call $log
  )
  
  (data (i32.const 8) "Math calculations")
)
