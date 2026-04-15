#![no_std]

use soroban_sdk::{
    contract, contractimpl, Address, Env, String, Vec, symbol_short
};

#[contract]
pub struct VotingContract;

#[contractimpl]
impl VotingContract {

    pub fn add_candidate(env: Env, name: String) {
        let key = symbol_short!("cands");

        let mut candidates: Vec<String> = env
            .storage()
            .instance()
            .get(&key)
            .unwrap_or(Vec::new(&env));

        if !candidates.contains(&name) {
            candidates.push_back(name);
            env.storage().instance().set(&key, &candidates);
        }
    }

    pub fn get_candidates(env: Env) -> Vec<String> {
        let key = symbol_short!("cands");

        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(Vec::new(&env))
    }

    pub fn vote(env: Env, voter: Address, candidate: String) {
        voter.require_auth();

        let voted_key = (symbol_short!("voted"), voter.clone());

        let has_voted: bool = env
            .storage()
            .instance()
            .get(&voted_key)
            .unwrap_or(false);

        if has_voted {
            panic!("already voted");
        }

        let candidates_key = symbol_short!("cands");

        let candidates: Vec<String> = env
            .storage()
            .instance()
            .get(&candidates_key)
            .unwrap_or(Vec::new(&env));

        if !candidates.contains(&candidate) {
            panic!("candidate not found");
        }

        let vote_key = (symbol_short!("vote"), candidate.clone());

        let votes: u32 = env
            .storage()
            .instance()
            .get(&vote_key)
            .unwrap_or(0);

        env.storage().instance().set(&vote_key, &(votes + 1));
        env.storage().instance().set(&voted_key, &true);
    }

    pub fn get_votes(env: Env, candidate: String) -> u32 {
        let vote_key = (symbol_short!("vote"), candidate);

        env.storage()
            .instance()
            .get(&vote_key)
            .unwrap_or(0)
    }

    pub fn has_voted(env: Env, voter: Address) -> bool {
        let voted_key = (symbol_short!("voted"), voter);

        env.storage()
            .instance()
            .get(&voted_key)
            .unwrap_or(false)
    }
}