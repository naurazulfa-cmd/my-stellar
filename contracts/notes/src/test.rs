#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

#[test]
fn test_voting_flow() {
    let env = Env::default();
    let contract_id = env.register_contract(None, VotingContract);
    let client = VotingContractClient::new(&env, &contract_id);

    let voter1 = Address::generate(&env);
    let voter2 = Address::generate(&env);

    let alice = String::from_str(&env, "Alice");
    let bob = String::from_str(&env, "Bob");

    client.add_candidate(&alice);
    client.add_candidate(&bob);

    client.vote(&voter1, &alice);
    client.vote(&voter2, &alice);

    assert_eq!(client.get_votes(&alice), 2);
    assert_eq!(client.get_votes(&bob), 0);
}