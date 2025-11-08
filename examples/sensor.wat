(module
  (import "env" "read_sensor" (func $read_sensor (param i32) (result i32)))
  (import "env" "log" (func $log (param i32 i32)))
  (import "env" "send_alert" (func $send_alert (param i32 i32 i32)))
  
  (memory 1)
  (export "memory" (memory 0))
  (export "main" (func $main))
  
  (func $main
    ;; Read temperature sensor (ID 0)
    i32.const 0
    call $read_sensor
    drop
    
    ;; Read humidity sensor (ID 1)
    i32.const 1
    call $read_sensor
    drop
    
    ;; Log message
    i32.const 8
    i32.const 15
    call $log
    
    ;; Send alert
    i32.const 24
    i32.const 20
    i32.const 2
    call $send_alert
  )
  
  (data (i32.const 8) "Sensor reading")
  (data (i32.const 24) "High temperature!")
)
