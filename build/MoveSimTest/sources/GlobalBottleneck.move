module 0x42::GlobalBottleneck {

    /// A global resource that tracks total interactions.
    /// This is the "Hotspot" that causes the W-W conflict.
    struct ProtocolStats has key {
        total_transactions: u64,
    }

    struct UserBalance has key {
        amount: u64,
    }

    /// Functional Goal: Deposit tokens and increment the global counter.
    /// This looks fine to a junior dev, but it's a parallel nightmare.
    public entry fun deposit(addr: address, amount: u64) acquires ProtocolStats, UserBalance {
        
        // 1. Update User Balance (Safe if users are different)
        // (Assuming the balance resource was created during account initialization)
        let balance = borrow_global_mut<UserBalance>(addr);
        balance.amount = balance.amount + amount;

        // 2. Update Global Stats (The Bottleneck)
        // Every single 'deposit' call across the entire network 
        // must wait in line to touch this one resource.
        let stats = borrow_global_mut<ProtocolStats>(@0x42);
        stats.total_transactions = stats.total_transactions + 1;
    }
}
