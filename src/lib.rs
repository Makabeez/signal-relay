#![allow(unused)]
use async_graphql::{Request, Response};
use linera_sdk::abi::{ContractAbi, ServiceAbi};
use serde::{Deserialize, Serialize};

pub struct SignalRelayAbi;

impl ContractAbi for SignalRelayAbi {
    type Operation = Operation;
    type Response = ();
}

impl ServiceAbi for SignalRelayAbi {
    type Query = Request;
    type QueryResponse = Response;
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum Operation {
    PublishSignal { pair: String, direction: String, price: String },
    Subscribe,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum Message {
    Signal { pair: String, direction: String, price: String },
    Subscribe,
}
