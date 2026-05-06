#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, Env, Map, Symbol,
};

#[contracttype]
#[derive(Clone)]
pub struct RoyaltyConfig {
    pub creator: Address,
    pub bps: u32, // basis points, e.g. 500 = 5%
}

#[contracttype]
#[derive(Clone)]
pub struct RoyaltySplit {
    pub creator_amount: i128,
    pub seller_amount: i128,
}

const CONFIGS: Symbol = symbol_short!("CONFIGS");
const TOKEN: Symbol = symbol_short!("TOKEN");

#[contract]
pub struct RoyaltyEngine;

#[contractimpl]
impl RoyaltyEngine {
    pub fn initialize(env: Env, token_contract: Address) {
        assert!(!env.storage().instance().has(&TOKEN), "already initialized");
        env.storage().instance().set(&TOKEN, &token_contract);
    }

    pub fn set_royalty(env: Env, caller: Address, event_id: u64, creator: Address, bps: u32) {
        caller.require_auth();
        assert!(bps <= 3000, "royalty must be <= 30%");
        let mut configs: Map<u64, RoyaltyConfig> = env
            .storage()
            .persistent()
            .get(&CONFIGS)
            .unwrap_or(Map::new(&env));
        configs.set(event_id, RoyaltyConfig { creator, bps });
        env.storage().persistent().set(&CONFIGS, &configs);
    }

    /// Calculate split without executing transfer (pure computation).
    pub fn calculate(env: Env, event_id: u64, sale_price: i128) -> RoyaltySplit {
        let configs: Map<u64, RoyaltyConfig> = env
            .storage()
            .persistent()
            .get(&CONFIGS)
            .unwrap_or(Map::new(&env));
        let config = configs.get(event_id).expect("royalty not configured");
        let creator_amount = sale_price * config.bps as i128 / 10000;
        RoyaltySplit {
            creator_amount,
            seller_amount: sale_price - creator_amount,
        }
    }

    /// Distribute royalty: transfers from payer to creator and seller.
    pub fn distribute(
        env: Env,
        payer: Address,
        seller: Address,
        event_id: u64,
        sale_price: i128,
    ) {
        payer.require_auth();
        let configs: Map<u64, RoyaltyConfig> = env
            .storage()
            .persistent()
            .get(&CONFIGS)
            .unwrap_or(Map::new(&env));
        let config = configs.get(event_id).expect("royalty not configured");

        let token_addr: Address = env.storage().instance().get(&TOKEN).expect("no token");
        let token = token::Client::new(&env, &token_addr);

        let creator_amount = sale_price * config.bps as i128 / 10000;
        let seller_amount = sale_price - creator_amount;

        token.transfer(&payer, &seller, &seller_amount);
        if creator_amount > 0 {
            token.transfer(&payer, &config.creator, &creator_amount);
        }
    }

    pub fn get_royalty(env: Env, event_id: u64) -> RoyaltyConfig {
        let configs: Map<u64, RoyaltyConfig> = env
            .storage()
            .persistent()
            .get(&CONFIGS)
            .unwrap_or(Map::new(&env));
        configs.get(event_id).expect("royalty not configured")
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn test_calculate_royalty() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, RoyaltyEngine);
        let client = RoyaltyEngineClient::new(&env, &id);

        let token = Address::generate(&env);
        let caller = Address::generate(&env);
        let creator = Address::generate(&env);

        client.initialize(&token);
        client.set_royalty(&caller, &1u64, &creator, &500u32); // 5%

        let split = client.calculate(&1u64, &10_000_000i128);
        assert_eq!(split.creator_amount, 500_000);
        assert_eq!(split.seller_amount, 9_500_000);
    }

    #[test]
    #[should_panic(expected = "royalty must be <= 30%")]
    fn test_royalty_cap() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, RoyaltyEngine);
        let client = RoyaltyEngineClient::new(&env, &id);

        let token = Address::generate(&env);
        let caller = Address::generate(&env);
        let creator = Address::generate(&env);

        client.initialize(&token);
        client.set_royalty(&caller, &1u64, &creator, &5000u32); // 50% — should fail
    }
}
