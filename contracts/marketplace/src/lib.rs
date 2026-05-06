#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, BytesN, Env, Map, Symbol,
};

#[contracttype]
#[derive(Clone)]
pub struct Listing {
    pub ticket_id: u64,
    pub seller: Address,
    pub price: i128,
    pub event_id: BytesN<32>,
}

#[contracttype]
#[derive(Clone)]
pub struct EventConfig {
    pub creator: Address,
    pub original_price: i128,
    pub resale_cap_bps: u32,
    pub royalty_bps: u32,
}

const LISTINGS: Symbol = symbol_short!("LISTINGS");
const EVENTS: Symbol = symbol_short!("EVENTS");
const NFT: Symbol = symbol_short!("NFT");
const TOKEN: Symbol = symbol_short!("TOKEN");

#[contract]
pub struct Marketplace;

#[contractimpl]
impl Marketplace {
    pub fn initialize(env: Env, nft_contract: Address, token_contract: Address) {
        assert!(!env.storage().instance().has(&NFT), "already initialized");
        env.storage().instance().set(&NFT, &nft_contract);
        env.storage().instance().set(&TOKEN, &token_contract);
    }

    /// Register event config (called by factory after event creation).
    pub fn register_event(env: Env, caller: Address, event_id: BytesN<32>, config: EventConfig) {
        caller.require_auth();
        let mut events: Map<BytesN<32>, EventConfig> = env
            .storage()
            .persistent()
            .get(&EVENTS)
            .unwrap_or(Map::new(&env));
        events.set(event_id, config);
        env.storage().persistent().set(&EVENTS, &events);
    }

    /// List a ticket for resale. Enforces resale price cap.
    pub fn list(env: Env, seller: Address, ticket_id: u64, price: i128, event_id: BytesN<32>) {
        seller.require_auth();
        assert!(price > 0, "price must be > 0");

        let events: Map<BytesN<32>, EventConfig> = env
            .storage()
            .persistent()
            .get(&EVENTS)
            .unwrap_or(Map::new(&env));
        let config = events.get(event_id.clone()).expect("event not registered");

        // Anti-scalping: enforce resale cap
        let max_price = config.original_price * config.resale_cap_bps as i128 / 10000;
        assert!(price <= max_price, "price exceeds resale cap");

        let mut listings: Map<u64, Listing> = env
            .storage()
            .persistent()
            .get(&LISTINGS)
            .unwrap_or(Map::new(&env));
        listings.set(
            ticket_id,
            Listing { ticket_id, seller, price, event_id },
        );
        env.storage().persistent().set(&LISTINGS, &listings);
    }

    /// Buy a listed ticket. Splits payment: royalty to creator, remainder to seller.
    pub fn buy(env: Env, buyer: Address, ticket_id: u64) {
        buyer.require_auth();

        let mut listings: Map<u64, Listing> = env
            .storage()
            .persistent()
            .get(&LISTINGS)
            .expect("no listings");
        let listing = listings.get(ticket_id).expect("listing not found");

        let events: Map<BytesN<32>, EventConfig> = env
            .storage()
            .persistent()
            .get(&EVENTS)
            .unwrap_or(Map::new(&env));
        let config = events.get(listing.event_id.clone()).expect("event not found");

        let token_addr: Address = env.storage().instance().get(&TOKEN).expect("no token");
        let token = token::Client::new(&env, &token_addr);

        // Split payment
        let royalty = listing.price * config.royalty_bps as i128 / 10000;
        let seller_amount = listing.price - royalty;

        // Transfer payment from buyer
        token.transfer(&buyer, &listing.seller, &seller_amount);
        if royalty > 0 {
            token.transfer(&buyer, &config.creator, &royalty);
        }

        // Transfer NFT from seller to buyer
        let nft_addr: Address = env.storage().instance().get(&NFT).expect("no nft");
        let nft = ticket_nft_interface::Client::new(&env, &nft_addr);
        nft.transfer(&listing.seller, &buyer, &ticket_id);

        // Remove listing
        listings.remove(ticket_id);
        env.storage().persistent().set(&LISTINGS, &listings);
    }

    pub fn cancel_listing(env: Env, seller: Address, ticket_id: u64) {
        seller.require_auth();
        let mut listings: Map<u64, Listing> = env
            .storage()
            .persistent()
            .get(&LISTINGS)
            .expect("no listings");
        let listing = listings.get(ticket_id).expect("listing not found");
        assert!(listing.seller == seller, "not seller");
        listings.remove(ticket_id);
        env.storage().persistent().set(&LISTINGS, &listings);
    }

    pub fn get_listing(env: Env, ticket_id: u64) -> Listing {
        let listings: Map<u64, Listing> = env
            .storage()
            .persistent()
            .get(&LISTINGS)
            .unwrap_or(Map::new(&env));
        listings.get(ticket_id).expect("listing not found")
    }
}

mod ticket_nft_interface {
    use soroban_sdk::{contractclient, Address, Env};

    #[contractclient(name = "Client")]
    pub trait TicketNFT {
        fn transfer(env: Env, from: Address, to: Address, ticket_id: u64);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn test_list_enforces_resale_cap() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, Marketplace);
        let client = MarketplaceClient::new(&env, &id);

        let nft = Address::generate(&env);
        let token = Address::generate(&env);
        let creator = Address::generate(&env);
        let seller = Address::generate(&env);
        let event_id = BytesN::from_array(&env, &[1u8; 32]);

        client.initialize(&nft, &token);
        client.register_event(
            &creator,
            &event_id,
            &EventConfig {
                creator: creator.clone(),
                original_price: 10_000_000,
                resale_cap_bps: 15000, // 150%
                royalty_bps: 500,
            },
        );

        // 150% of 10_000_000 = 15_000_000 — should succeed
        client.list(&seller, &1u64, &15_000_000i128, &event_id);
        let listing = client.get_listing(&1u64);
        assert_eq!(listing.price, 15_000_000);
    }

    #[test]
    #[should_panic(expected = "price exceeds resale cap")]
    fn test_list_rejects_over_cap() {
        let env = Env::default();
        env.mock_all_auths();
        let id = env.register_contract(None, Marketplace);
        let client = MarketplaceClient::new(&env, &id);

        let nft = Address::generate(&env);
        let token = Address::generate(&env);
        let creator = Address::generate(&env);
        let seller = Address::generate(&env);
        let event_id = BytesN::from_array(&env, &[1u8; 32]);

        client.initialize(&nft, &token);
        client.register_event(
            &creator,
            &event_id,
            &EventConfig {
                creator: creator.clone(),
                original_price: 10_000_000,
                resale_cap_bps: 15000,
                royalty_bps: 500,
            },
        );

        // 200% — should fail
        client.list(&seller, &1u64, &20_000_001i128, &event_id);
    }
}
