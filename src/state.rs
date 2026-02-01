use linera_sdk::views::{RegisterView, RootView, ViewStorageContext};

#[derive(RootView)]
pub struct SignalRelayState {
    pub last_pair: RegisterView<String>,
    pub last_direction: RegisterView<String>,
    pub last_price: RegisterView<String>,
    pub signal_count: RegisterView<u64>,
}
