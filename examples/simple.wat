(module
  (import "env" "read_sensor" (func $read_sensor (param i32) (result i32)))
  (import "env" "log" (func $log (param i32 i32)))
  
  (memory 1)
  (export "memory" (memory 0))
  (export "main" (func $main))
  
  (func $main
    ;; Read temperature sensor (ID 0)
    i32.const 0
    call $read_sensor
    drop           ;; consume the return value
    
    ;; Log the result
    i32.const 0    ;; message pointer
    i32.const 20   ;; message length
    call $log
  )
)