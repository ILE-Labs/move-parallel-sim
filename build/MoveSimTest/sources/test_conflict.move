module 0x42::test_conflict {
    struct Counter has key { val: u64 }
    
    public entry fun increment(addr: address) acquires Counter {
        let c = borrow_global_mut<Counter>(addr);
        c.val = c.val + 1;
    }
}
