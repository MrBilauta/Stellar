#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, symbol_short};

// Store device payment records
#[contracttype]
#[derive(Clone)]
pub struct DevicePayment {
    pub device_id: Address,      // Unique device identifier
    pub total_paid: i128,         // Total amount paid by device
    pub usage_count: u64,         // Number of times device has paid
    pub last_payment_time: u64,   // Timestamp of last payment
}

// Mapping device address to payment record
#[contracttype]
pub enum PaymentBook {
    Device(Address)
}

// Store total platform statistics
const PLATFORM_STATS: Symbol = symbol_short!("P_STATS");

#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_devices: u64,       // Total registered devices
    pub total_payments: i128,     // Total payments collected
    pub total_transactions: u64,  // Total number of transactions
}

#[contract]
pub struct IoTMicropaymentContract;

#[contractimpl]
impl IoTMicropaymentContract {

    // Function 1: Register a new IoT device
    pub fn register_device(env: Env, device_id: Address) {
        device_id.require_auth(); // Ensure device owner authorization
        
        let key = PaymentBook::Device(device_id.clone());
        
        // Check if device already exists
        let existing: Option<DevicePayment> = env.storage().instance().get(&key);
        
        if existing.is_none() {
            // Create new device record
            let device_payment = DevicePayment {
                device_id: device_id.clone(),
                total_paid: 0,
                usage_count: 0,
                last_payment_time: 0,
            };
            
            // Update platform stats
            let mut stats = Self::get_platform_stats(env.clone());
            stats.total_devices += 1;
            
            env.storage().instance().set(&key, &device_payment);
            env.storage().instance().set(&PLATFORM_STATS, &stats);
            env.storage().instance().extend_ttl(5000, 5000);
            
            log!(&env, "Device registered: {:?}", device_id);
        } else {
            log!(&env, "Device already registered");
            panic!("Device already registered!");
        }
    }

    // Function 2: Process micropayment from IoT device
    pub fn process_payment(env: Env, device_id: Address, amount: i128) {
        device_id.require_auth(); // Ensure device owner authorization
        
        // Validate payment amount
        if amount <= 0 {
            log!(&env, "Invalid payment amount");
            panic!("Payment amount must be positive!");
        }
        
        let key = PaymentBook::Device(device_id.clone());
        let mut device_payment: DevicePayment = env.storage().instance()
            .get(&key)
            .unwrap_or_else(|| panic!("Device not registered!"));
        
        let current_time = env.ledger().timestamp();
        
        // Update device payment record
        device_payment.total_paid += amount;
        device_payment.usage_count += 1;
        device_payment.last_payment_time = current_time;
        
        // Update platform stats
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_payments += amount;
        stats.total_transactions += 1;
        
        env.storage().instance().set(&key, &device_payment);
        env.storage().instance().set(&PLATFORM_STATS, &stats);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Payment processed: {} stroops from device {:?}", amount, device_id);
    }

    // Function 3: View device payment history
    pub fn view_device_payment(env: Env, device_id: Address) -> DevicePayment {
        let key = PaymentBook::Device(device_id.clone());
        
        env.storage().instance().get(&key).unwrap_or(DevicePayment {
            device_id: device_id.clone(),
            total_paid: 0,
            usage_count: 0,
            last_payment_time: 0,
        })
    }

    // Function 4: View platform statistics
    pub fn get_platform_stats(env: Env) -> PlatformStats {
        env.storage().instance().get(&PLATFORM_STATS).unwrap_or(PlatformStats {
            total_devices: 0,
            total_payments: 0,
            total_transactions: 0,
        })
    }
}