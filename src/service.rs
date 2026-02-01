#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;

use std::sync::Arc;
use async_graphql::{EmptySubscription, Object, Schema};
use linera_sdk::{
    linera_base_types::WithServiceAbi,
    views::{View, RootView},
    Service, ServiceRuntime,
};
use signal_relay::Operation;
use self::state::SignalRelayState;

pub struct SignalRelayService {
    state: SignalRelayState,
    runtime: Arc<ServiceRuntime<Self>>,
}

linera_sdk::service!(SignalRelayService);

impl WithServiceAbi for SignalRelayService {
    type Abi = signal_relay::SignalRelayAbi;
}

impl Service for SignalRelayService {
    type Parameters = ();

    async fn new(runtime: ServiceRuntime<Self>) -> Self {
        let state = SignalRelayState::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        SignalRelayService {
            state,
            runtime: Arc::new(runtime),
        }
    }

    async fn handle_query(&self, query: Self::Query) -> Self::QueryResponse {
        Schema::build(
            QueryRoot {
                last_pair: self.state.last_pair.get().clone(),
                last_direction: self.state.last_direction.get().clone(),
                last_price: self.state.last_price.get().clone(),
                signal_count: *self.state.signal_count.get(),
            },
            MutationRoot { runtime: self.runtime.clone() },
            EmptySubscription,
        )
        .finish()
        .execute(query)
        .await
    }
}

struct QueryRoot {
    last_pair: String,
    last_direction: String,
    last_price: String,
    signal_count: u64,
}

#[Object]
impl QueryRoot {
    async fn last_pair(&self) -> &str { &self.last_pair }
    async fn last_direction(&self) -> &str { &self.last_direction }
    async fn last_price(&self) -> &str { &self.last_price }
    async fn signal_count(&self) -> u64 { self.signal_count }
}

struct MutationRoot {
    runtime: Arc<ServiceRuntime<SignalRelayService>>,
}

#[Object]
impl MutationRoot {
    async fn publish_signal(&self, pair: String, direction: String, price: String) -> Vec<u8> {
        let op = Operation::PublishSignal { pair, direction, price };
        self.runtime.schedule_operation(&op);
        Vec::new()
    }
}
