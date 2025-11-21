#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Symbol, symbol_short};

const POLL_DATA: Symbol = symbol_short!("POLLDATA");

#[contracttype]
#[derive(Clone)]
pub struct Poll {
    pub poll_id: u64,
    pub title: Symbol,
    pub yes_votes: u64,
    pub no_votes: u64,
    pub is_active: bool,
}

#[contract]
pub struct CryptoPollCouncil;

#[contractimpl]
impl CryptoPollCouncil {
    // Create a new poll for council voting
    pub fn create_poll(env: Env, poll_id: u64, title: Symbol) {
        let poll = Poll {
            poll_id,
            title,
            yes_votes: 0,
            no_votes: 0,
            is_active: true,
        };
        env.storage().instance().set(&poll_id, &poll);
    }

    // Cast a vote on an active poll
    pub fn cast_vote(env: Env, poll_id: u64, vote: bool) {
        let mut poll: Poll = env.storage().instance().get(&poll_id).unwrap();
        assert!(poll.is_active, "Poll is not active");
        
        if vote {
            poll.yes_votes += 1;
        } else {
            poll.no_votes += 1;
        }
        
        env.storage().instance().set(&poll_id, &poll);
    }

    // Close a poll to stop accepting new votes
    pub fn close_poll(env: Env, poll_id: u64) {
        let mut poll: Poll = env.storage().instance().get(&poll_id).unwrap();
        poll.is_active = false;
        env.storage().instance().set(&poll_id, &poll);
    }

    // Get poll results and status
    pub fn get_poll_results(env: Env, poll_id: u64) -> Option<Poll> {
        env.storage().instance().get(&poll_id)
    }
}
