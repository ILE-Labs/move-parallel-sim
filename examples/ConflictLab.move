module 0x42::ConflictLabExample {
    struct Counter has key { val: u64 }
    struct GlobalConfig has key { paused: bool }

    // TX_A: Writes to Counter
    public entry fun increment_counter(addr: address) acquires Counter {
        let c = borrow_global_mut<Counter>(addr);
        c.val = c.val + 1;
    }

    // TX_B: Also writes to Counter (Should trigger W-W Conflict with TX_A)
    public entry fun reset_counter(addr: address) acquires Counter {
        let c = borrow_global_mut<Counter>(addr);
        c.val = 0;
    }

    // TX_C: Reads GlobalConfig (Safe)
    public entry fun check_config() acquires GlobalConfig {
        let _ = borrow_global<GlobalConfig>(@0x42);
    }
}
