#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;

use linera_sdk::{
    linera_base_types::WithContractAbi,
    views::{RootView, View},
    Contract, ContractRuntime,
};
use signal_relay::{Operation, Message};
use self::state::SignalRelayState;

pub struct SignalRelayContract {
    state: SignalRelayState,
    runtime: ContractRuntime<Self>,
}

linera_sdk::contract!(SignalRelayContract);

impl WithContractAbi for SignalRelayContract {
    type Abi = signal_relay::SignalRelayAbi;
}

impl Contract for SignalRelayContract {
    type Message = Message;
    type Parameters = ();
    type InstantiationArgument = ();
    type EventValue = ();

    async fn load(runtime: ContractRuntime<Self>) -> Self {
        let state = SignalRelayState::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        SignalRelayContract { state, runtime }
    }

    async fn instantiate(&mut self, _argument: Self::InstantiationArgument) {
    }

    async fn execute_operation(&mut self, operation: Self::Operation) {
        match operation {
            Operation::PublishSignal { pair, direction, price } => {
                self.state.last_pair.set(pair);
                self.state.last_direction.set(direction);
                self.state.last_price.set(price);
                let count = self.state.signal_count.get();
                self.state.signal_count.set(count + 1);
            }
            Operation::Subscribe => {}
        }
    }

    async fn execute_message(&mut self, message: Self::Message) {
        match message {
            Message::Signal { pair, direction, price } => {
                self.state.last_pair.set(pair);
                self.state.last_direction.set(direction);
                self.state.last_price.set(price);
                let count = self.state.signal_count.get();
                self.state.signal_count.set(count + 1);
            }
            Message::Subscribe => {}
        }
    }

    async fn store(mut self) {
        self.state.save().await.expect("Failed to save state");
    }
}
