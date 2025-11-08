(module
  (import "env" "send_alert" (func $send_alert (param i32 i32 i32)))
  (import "env" "log" (func $log (param i32 i32)))
  
  (memory 1)
  (export "memory" (memory 0))
  (export "main" (func $main))
  
  (func $main
    ;; Log start
    i32.const 0
    i32.const 13
    call $log
    
    ;; Send info alert (level 0)
    i32.const 16
    i32.const 12
    i32.const 0
    call $send_alert
    
    ;; Send warning alert (level 1)
    i32.const 32
    i32.const 15
    i32.const 1
    call $send_alert
    
    ;; Send critical alert (level 2)
    i32.const 48
    i32.const 16
    i32.const 2
    call $send_alert
  )
  
  (data (i32.const 0) "Alert system")
  (data (i32.const 16) "Info message")
  (data (i32.const 32) "Warning message")
  (data (i32.const 48) "Critical message")
)
