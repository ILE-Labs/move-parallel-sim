module 0x42::ConflictLab {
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

    // TX_C: Reads GlobalConfig (Should be SAFE with TX_A, but W-R with TX_D)
    public fun is_paused(addr: address): bool acquires GlobalConfig {
        exists<GlobalConfig>(addr) && borrow_global<GlobalConfig>(addr).paused
    }

    // TX_D: Writes to GlobalConfig (Should trigger W-R Conflict with TX_C)
    public entry fun set_paused(addr: address, status: bool) acquires GlobalConfig {
        let c = borrow_global_mut<GlobalConfig>(addr);
        c.paused = status;
    }
}
